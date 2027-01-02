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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_basic_string_char__ {}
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
pub struct std_greater_std_basic_string_char__ {}
impl std_greater_std_basic_string_char__ {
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
            .is_gt();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_greater_std_pair_long__int__ {}
impl std_greater_std_pair_long__int__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<(Value<i64>, Value<i32>)>>,
        b: LvalueRef<Const<(Value<i64>, Value<i32>)>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return LessThanComparable::is_less(
            ((b).clone()).bind_lvalue_const(),
            ((a).clone()).bind_lvalue_const(),
        );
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
pub struct std_less_std_pair_int__int__ {}
impl std_less_std_pair_int__int__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
        b: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return LessThanComparable::is_less(
            ((a).clone()).bind_lvalue_const(),
            ((b).clone()).bind_lvalue_const(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: __gnu_pbds_detail___tree_iterator_int__true_,
}
impl std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__ {
    pub fn constructor_2(this: Ptr<Self>, mut base: __gnu_pbds_detail___tree_iterator_int__true_) {
        field!(this, base_).write((base).clone());
    }
    pub fn base(this: LvalueRef<Const<Self>>) -> __gnu_pbds_detail___tree_iterator_int__true_ {
        let this = this.const_cast();
        return field!(this, base_).cloned();
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        let position: Value<__gnu_pbds_detail___tree_iterator_int__true_> =
            Rc::new(RefCell::new(field!(this, base_).cloned()));
        __gnu_pbds_detail___tree_iterator_int__true_::operator_dec_8(LvalueRef::bind(
            position.as_pointer(),
        ));
        return LvalueRef::bind(
            ({
                __gnu_pbds_detail___tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                    position.as_pointer(),
                ))
            })
            .const_cast(),
        );
    }
    pub fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__> {
        let this = this.as_pointer();
        __gnu_pbds_detail___tree_iterator_int__true_::operator_dec_8(LvalueRef::bind(field_ptr!(
            this, base_
        )));
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__ {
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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    pub fn constructor_2(this: Ptr<Self>, mut base: std___cpp2rust_tree_iterator_int__true_) {
        field!(this, base_).write((base).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        let position: Value<std___cpp2rust_tree_iterator_int__true_> =
            Rc::new(RefCell::new(field!(this, base_).cloned()));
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
    pub fn operator_post_inc_9(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
        let this = this.as_pointer();
        let mut old: std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ =
            (*this.upgrade().deref()).clone();
        std___cpp2rust_tree_iterator_int__true_::operator_dec_8(LvalueRef::bind(field_ptr!(
            this, base_
        )));
        return old;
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
pub struct std_reverse_iterator___gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_,
}
impl std_reverse_iterator___gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false__ { }
impl IteratorTraits for std_reverse_iterator___gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator___gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_,
}
impl std_reverse_iterator___gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true__ { }
impl IteratorTraits for std_reverse_iterator___gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator___gnu_pbds_detail___tree_iterator_std_pair_int__int___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: __gnu_pbds_detail___tree_iterator_std_pair_int__int___true_,
}
impl std_reverse_iterator___gnu_pbds_detail___tree_iterator_std_pair_int__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator___gnu_pbds_detail___tree_iterator_std_pair_int__int___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_ne_0(
    a: LvalueRef<Const<std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__>>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_0: Value<__gnu_pbds_detail___tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<__gnu_pbds_detail___tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_0 = Rc::new(RefCell::new({
                    std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__::base(
                        LvalueRef::bind((a).clone()),
                    )
                }))
            );
            temporary!(
                __tmp_1 = Rc::new(RefCell::new({
                    std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__::base(
                        LvalueRef::bind((b).clone()),
                    )
                }))
            );
            operator_ne_1(
                LvalueRef::bind(__tmp_0.as_pointer()),
                LvalueRef::bind(__tmp_1.as_pointer()),
            )
        }
    };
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
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    args: RvalueRef<(Value<Vec<i8>>, Value<i32>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__::constructor_1_1(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_hash_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_hash_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_int_::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: LvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    args: LvalueRef<(Value<Vec<i8>>, Value<i32>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<i32>,
) -> Ptr<std___cpp2rust_hash_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_hash_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_int_::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_hash_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_hash_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_int_::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_10(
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
pub fn __cpp2rust_delete_11(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: Ptr<std___cpp2rust_tree_node_int_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_12(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_13(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>,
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
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: Ptr<std___cpp2rust_hash_node_int_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_15(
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
pub fn __cpp2rust_copied_16(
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
pub fn __cpp2rust_same_allocator_18(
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
pub fn __cpp2rust_same_allocator_19(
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
pub fn __cpp2rust_same_allocator_20(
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
pub fn __cpp2rust_takes_memory_21(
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
pub fn __cpp2rust_takes_memory_22(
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
pub fn __cpp2rust_takes_memory_23(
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
pub fn __cpp2rust_move_allocator_24(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_25(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_26(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_27(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_28(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_29(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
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
pub struct std___cpp2rust_key_of_map_int__int_ {}
impl std___cpp2rust_key_of_map_int__int_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<i32>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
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
        field!(this, __node_).write(field!(other, __node_).cloned());
        field!(this, __allocator_).write(field!(other, __allocator_).cloned());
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
        let mut node: Ptr<std___cpp2rust_tree_node_int_> = field!(this, __node_).cloned();
        field!(this, __node_).write(field!(other, __node_).cloned());
        field!(other, __node_).write((node).clone());
        let mut allocator: Ptr<CxxAllocator<i32>> = field!(this, __allocator_).cloned();
        field!(this, __allocator_).write(field!(other, __allocator_).cloned());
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
        if this != (other) {
            {
                std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(this, __node_).cloned()).is_null()) {
            {
                __cpp2rust_delete_11(
                    LvalueRef::bind(field!(this, __allocator_).cloned()),
                    field!(this, __node_).cloned(),
                )
            };
        }
        {
            let __p = field!(this, __allocator_).cloned();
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
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() ) ;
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
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_12 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > = field!(this , __node_).cloned() ;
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
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_13 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_int_>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<i32>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__,
        >,
    ) {
        let other = other.as_pointer();
        field!(this, __node_).write(field!(other, __node_).cloned());
        field!(this, __allocator_).write(field!(other, __allocator_).cloned());
        field!(other, __node_).write(Ptr::<std___cpp2rust_hash_node_int_>::null());
        field!(other, __allocator_).write(Ptr::<CxxAllocator<i32>>::null());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let mut node: Ptr<std___cpp2rust_hash_node_int_> = field!(this, __node_).cloned();
        field!(this, __node_).write(field!(other, __node_).cloned());
        field!(other, __node_).write((node).clone());
        let mut allocator: Ptr<CxxAllocator<i32>> = field!(this, __allocator_).cloned();
        field!(this, __allocator_).write(field!(other, __allocator_).cloned());
        field!(other, __allocator_).write((allocator).clone());
    }
}
impl MoveAssignable
    for std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__
{
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__,
        >,
    ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__>
    {
        let this = this.as_pointer();
        let other = other.as_pointer();
        object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__::constructor_3(RvalueRef::bind((other ).clone() )));
        if this != (other) {
            {
                std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible
    for std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(this, __node_).cloned()).is_null()) {
            {
                __cpp2rust_delete_14(
                    LvalueRef::bind(field!(this, __allocator_).cloned()),
                    field!(this, __node_).cloned(),
                )
            };
        }
        {
            let __p = field!(this, __allocator_).cloned();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl Default
    for std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__
{
    fn default() -> Self {
        {
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__ {
                __node_: Ptr::<std___cpp2rust_hash_node_int_>::null(),
                __allocator_: Ptr::<CxxAllocator<i32>>::null(),
            }
        }
    }
}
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
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { position : <std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { position : <std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub position: std___cpp2rust_hash_iterator_int__true_,
    #[offset(8)]
    pub inserted: bool,
    #[offset(16)]
    #[byte_size(16)]
    pub node: std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__,
}
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int___ { position : <std___cpp2rust_hash_iterator_int__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__ >::default() , } } } }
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
        move_keyed_pair(field_ptr!(this, value), ((args).clone()).bind_rvalue());
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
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
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: RvalueRef<(Value<Vec<i8>>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        move_keyed_pair(field_ptr!(this, value), ((args).clone()).bind_rvalue());
    }
}
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<(Value<Vec<i8>>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(40)]
    pub value: (Value<Vec<i8>>, Value<i32>),
}
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        field!(this, code).write({ (*_a0.upgrade().deref()).code });
        move_keyed_pair(
            field_ptr!(this, value),
            (field_ptr!(_a0, value)).bind_rvalue(),
        );
    }
}
impl std___cpp2rust_hash_node_int_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<i32>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write(args.read());
    }
}
impl std___cpp2rust_hash_node_int_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write(args.read());
    }
}
impl std___cpp2rust_hash_node_int_ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write(args.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_node_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    pub value: i32,
}
pub fn __cpp2rust_next_bucket_count_31(mut n: usize) -> usize {
    if n < 14_usize {
        return ({
            let __idx0 = (n) as usize;
            small_32.with(|rc| rc.borrow()[__idx0])
        }) as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while count > 0_usize {
        let mut half: usize = (count).wrapping_div(2_usize);
        if (({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_33.with(|rc| rc.borrow()[__idx0])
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
            primes_33.with(|rc| rc.borrow()[__idx0])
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
impl std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<(Value<i32>, Value<i32>)>> {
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
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Vec<i8>>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base))) , value) ) ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_>
    {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ {
        let this = this.as_pointer();
        let mut old : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ = (  * this .upgrade().deref()   ).clone() ;
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type DifferenceType = isize;
    type ValueType = (Value<Vec<i8>>, Value<i32>);
    type Pointer = Ptr<(Value<Vec<i8>>, Value<i32>)>;
    type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ {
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
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ {}
impl IteratorTraits
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_
{
    type DifferenceType = isize;
    type ValueType = (Value<Vec<i8>>, Value<i32>);
    type Pointer = Ptr<(Value<Vec<i8>>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_int__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| __p
                .derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(
                    std___cpp2rust_hash_node_int_,
                    __base
                ))),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_int__true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_int__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_int__true_ = (*this.upgrade().deref()).clone();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_int__true_ {
    fn default() -> Self {
        {
            std___cpp2rust_hash_iterator_int__true_ {
                __link_: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
pub fn operator_eq_34(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_ne_35(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_36(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_37(
    a: LvalueRef<
        Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_38(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_int__true_>>,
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
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_,
    #[offset(8)]
    pub __bucket_: usize,
    #[offset(16)]
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___int___false_ {}
impl IteratorTraits
    for std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type DifferenceType = isize;
    type ValueType = (Value<Vec<i8>>, Value<i32>);
    type Pointer = Ptr<(Value<Vec<i8>>, Value<i32>)>;
    type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>)>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_,
    #[offset(8)]
    pub __bucket_: usize,
    #[offset(16)]
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___int___true_ {}
impl IteratorTraits
    for std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___int___true_
{
    type DifferenceType = isize;
    type ValueType = (Value<Vec<i8>>, Value<i32>);
    type Pointer = Ptr<(Value<Vec<i8>>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_iterator_int__true_,
    #[offset(8)]
    pub __bucket_: usize,
    #[offset(16)]
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_int__true_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = ForwardIteratorTag;
}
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
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() );   { __cpp2rust_copied_15 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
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
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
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
} panic!("ub: non-void function does not return a value") } pub fn erase_51 ( this: LvalueRef<Self> , mut position : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let mut next : Ptr< std___cpp2rust_hash_link > = field!(position . __link_ , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__detach ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , ) }   , ) }   ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (next ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_52 ( this: LvalueRef<Self> , first : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , last : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let first : Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ >  = Rc::new(RefCell::new(last)) ;
'loop_: while   { operator_ne_36 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) }   { { temporary!(__tmp_3: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_2: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));MoveAssignable::move_assign((first .as_pointer() ).bind_lvalue(), (temporary!(__tmp_2, std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(__tmp_2.as_pointer(), LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::erase_51 ( LvalueRef::bind(this.clone()) , { ( *first.borrow()  ).clone()  } , ) }   ))) )) )).bind_rvalue()).as_pointer() } ;
} return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), { (*last.borrow()) . __link_ .clone() } ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = this.as_pointer(); let key = key.const_cast(); let mut old_size : usize = field!(this , size_).read() ;
;
;
object!(range,  (Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>)  , |range| ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::equal_range_64 ( LvalueRef::bind(this.clone()) , range.clone() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ); ;
;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::erase_52 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind({ ( *range.borrow()  ).0 .as_pointer()  })) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind({ ( *range.borrow()  ).1 .as_pointer()  })) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) }   ;
return ( old_size ) . wrapping_sub ( field!(this , size_).read() ) ;
} pub fn find_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_91_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) ,   { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) ,  key.read()  , ) }   , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn equal_range_64 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>) > , key: LvalueRef<Const<i32 >>, ) { let this = this.as_pointer(); let key = key.const_cast(); let mut first : Ptr< std___cpp2rust_hash_link > = (  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_91_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) ,   { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) ,  key.read()  , ) }   , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (first ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__after_equal_92_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , (first ).clone() , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  ))) ) ;
return ;
;
} pub fn __detach ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.as_pointer(); let mut bucket : usize =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
let mut previous : Ptr< std___cpp2rust_hash_link > =   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ;
;
;
'loop_: while  { field!(previous , next).cloned()  } != { (link ).clone() }  { previous = field!(previous , next).cloned() ;
} let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut next_bucket : usize = if ! ( ( next ).is_null() ) {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (next ).clone() , ) }   } else { bucket } ;
;
;
if   next_bucket != bucket   { elem!(field!(this , buckets_).cloned() , next_bucket ) .write( (previous ).clone() ) ;
} if (  { (previous ).clone() } == {   elem!(field!(this , buckets_).cloned() , bucket ) .read()    }  ) && (   ( ( next ).is_null() ) || (   next_bucket != bucket   )   ) { elem!(field!(this , buckets_).cloned() , bucket ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} field!(previous , next) .write( (next ).clone() ) ;
field!(link , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_12 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_18 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_4: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_4 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_35 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_4.as_pointer() ) , ) }   } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_31 ( n , ) }   ;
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
if ! ( ( field!(link , next).cloned() ).is_null() ) { let __rhs = (link ).clone() ;
elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( __rhs ) ;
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
} fn __new_77_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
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
} fn __after_equal_92_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut link : Ptr< std___cpp2rust_hash_link > , ) -> Ptr< std___cpp2rust_hash_link > { let this = this.const_cast(); let key = key.const_cast(); 'loop_: while ( ! ( ( link ).is_null() ) ) && (   { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { link = field!(link , next).cloned() ;
} return link ;
} }
impl Destructible for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , hash_) .write( field!(other, hash_).read() ) ;
field!(this , equal_) .write( field!(other, equal_).read() ) ;
  { __cpp2rust_copy_allocator_27 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_24 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_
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
    allocator_: CxxAllocator<(Value<Vec<i8>>, Value<i32>)>,
}
impl std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_basic_string_char__ >>, equal: LvalueRef<Const<std_equal_to_std_basic_string_char__ >>, allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() );   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) }   ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() );   { __cpp2rust_copied_16 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(field!(other, head_).cloned() ); field!(this, buckets_).write(field!(other, buckets_).cloned() ); field!(this, bucket_count_).write(field!(other, bucket_count_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, max_load_factor_).write(field!(other, max_load_factor_).read() ); field!(this, next_resize_).write(field!(other, next_resize_).read() ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), field!(field!(this , head_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this.clone()) , field!(this , bucket_count_).read() , ) }   ;
} pub fn insert_42 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > , value: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) { let this = this.as_pointer(); let value = value.as_pointer(); { let mut code : usize = StringHash::hash( &(*(  { std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast().upgrade().deref())  ) ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > =   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__find_91_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__attach ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) }   , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_19 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_5: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_5 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_37 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_5.as_pointer() ) , ) }   } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() ,   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_31 ( n , ) }   ;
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
} ( { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) }   , ) } ) ;
} else { field!(this , next_resize_) .write(   (   ( field!(this , bucket_count_).read() as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > , mut code : usize , mut hint : Ptr< std___cpp2rust_hash_link > , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); {   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
field!(node , code) .write( code ) ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) , ) }   ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() ) { field!(link , next) .write( field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ) ;
field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( field!(field!(this , head_).cloned() , next).cloned() ) ;
field!(field!(this , head_).cloned() , next) .write( (link ).clone() ) ;
if ! ( ( field!(link , next).cloned() ).is_null() ) { let __rhs = (link ).clone() ;
elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( __rhs ) ;
} elem!(field!(this , buckets_).cloned() , bucket ) .write( field!(this , head_).cloned() ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > , ) { let this = this.as_pointer(); let mut code : usize = StringHash::hash( &(*(  { std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast().upgrade().deref())  ) ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > =   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__find_91_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( found ).is_null() {   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
{   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) }   ;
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
  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base))) , ) }   ;
link = (next ).clone() ;
} field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast();   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this.clone()) , field!(other, bucket_count_).read() , ) }   ;
let mut last : Ptr< std___cpp2rust_hash_link > = field!(this , head_).cloned() ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(other, head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > =   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base))) , value) ) , ) }   ;
;
;
field!(node , code) .write( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base))) , code).read() ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { elem!(field!(this , buckets_).cloned() , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = field!(link , next).cloned() ;
} } field!(this , size_) .write( field!(other, size_).read() ) ;
field!(this , max_load_factor_) .write( field!(other, max_load_factor_).read() ) ;
field!(this , next_resize_) .write( field!(other, next_resize_).read() ) ;
} fn __new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __find_91_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }    } == { bucket  }  ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base))) ;
;
;
if (  { field!(node , code).read()  } == { code  }  ) && (   { std_equal_to_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { return node ;
} link = field!(link , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , hash_) .write( field!(other, hash_).read() ) ;
field!(this , equal_) .write( field!(other, equal_).read() ) ;
  { __cpp2rust_copy_allocator_28 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_25 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_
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
    allocator_: CxxAllocator<i32>,
}
impl std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_int_ >>, allocator: LvalueRef<Const<CxxAllocator<i32> >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() );   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) }   ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() );   { __cpp2rust_copied_17 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(field!(other, head_).cloned() ); field!(this, buckets_).write(field!(other, buckets_).cloned() ); field!(this, bucket_count_).write(field!(other, bucket_count_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, max_load_factor_).write(field!(other, max_load_factor_).read() ); field!(this, next_resize_).write(field!(other, next_resize_).read() ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), field!(field!(this , head_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , field!(this , bucket_count_).read() , ) }   ;
} pub fn insert_41 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_int__true_>, Value<bool>) > , value: LvalueRef<Const<i32 >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut code : usize =   { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) ,  (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast().read()  , ) }   ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_int_ > =   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__find_91_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__attach ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__new_77_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_int_ > , ) { let this = this.const_cast();   { __cpp2rust_delete_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_20 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_6: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_6 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_38 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_6.as_pointer() ) , ) }   } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_int__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() ,   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__new_77_int ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_int__true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} ;
} std___cpp2rust_hash_iterator_int__true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_31 ( n , ) }   ;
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
} ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) }   , ) } ) ;
} else { field!(this , next_resize_) .write(   (   ( field!(this , bucket_count_).read() as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_int_ > , mut code : usize , mut hint : Ptr< std___cpp2rust_hash_link > , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = this.as_pointer(); {   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
field!(node , code) .write( code ) ;
  { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) , ) }   ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() ) { field!(link , next) .write( field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ) ;
field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( field!(field!(this , head_).cloned() , next).cloned() ) ;
field!(field!(this , head_).cloned() , next) .write( (link ).clone() ) ;
if ! ( ( field!(link , next).cloned() ).is_null() ) { let __rhs = (link ).clone() ;
elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( __rhs ) ;
} elem!(field!(this , buckets_).cloned() , bucket ) .write( field!(this , head_).cloned() ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_int__true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_int_ > , ) { let this = this.as_pointer(); let mut code : usize =   { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) ,  (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast().read()  , ) }   ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_int_ > =   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__find_91_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( found ).is_null() {   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
  { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut bucket : usize =   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
{   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) }   ;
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
  { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) , ) }   ;
link = (next ).clone() ;
} field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast();   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , field!(other, bucket_count_).read() , ) }   ;
let mut last : Ptr< std___cpp2rust_hash_link > = field!(this , head_).cloned() ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(other, head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_int_ > =   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__new_77_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) , value) ) , ) }   ;
;
;
field!(node , code) .write( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) , code).read() ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize =   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { elem!(field!(this , buckets_).cloned() , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = field!(link , next).cloned() ;
} } field!(this , size_) .write( field!(other, size_).read() ) ;
field!(this , max_load_factor_) .write( field!(other, max_load_factor_).read() ) ;
field!(this , next_resize_) .write( field!(other, next_resize_).read() ) ;
} fn __new_77_const_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_hash_node_int_ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<i32 >, ) -> Ptr< std___cpp2rust_hash_node_int_ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_int ( this: LvalueRef<Const<Self>> , args: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_hash_node_int_ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __find_91_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_int_ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { return Ptr::<std___cpp2rust_hash_node_int_>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }    } == { bucket  }  ) { let mut node : Ptr< std___cpp2rust_hash_node_int_ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) ;
;
;
if (  { field!(node , code).read()  } == { code  }  ) && (   { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { return node ;
} link = field!(link , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_node_int_>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , hash_) .write( field!(other, hash_).read() ) ;
field!(this , equal_) .write( field!(other, equal_).read() ) ;
  { __cpp2rust_copy_allocator_29 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_23 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_26 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
thread_local!(
    static small_32: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
thread_local!(
    static primes_33: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
impl std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { { temporary!(__tmp_7: Value<std_hash_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_8: Value<std_equal_to_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_9: Value<CxxAllocator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(<std_hash_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(<std_equal_to_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_9 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ , }
impl std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ { pub  fn constructor_1(this: Ptr<Self>, ) { { temporary!(__tmp_10: Value<std_hash_std_basic_string_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_11: Value<std_equal_to_std_basic_string_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_12: Value<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_10 = Rc::new(RefCell::new(<std_hash_std_basic_string_char__ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_11 = Rc::new(RefCell::new(<std_equal_to_std_basic_string_char__ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_12 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct __gnu_pbds_null_type {}
thread_local!(
    pub static __is_set_39: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct __gnu_pbds_detail___entry_int____gnu_pbds_null_type_ {}
impl __gnu_pbds_detail___entry_int____gnu_pbds_null_type_ {
    pub fn __key(value: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
thread_local!(
    pub static __is_set_40: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct __gnu_pbds_detail___entry_std_basic_string_char___int_ {}
impl __gnu_pbds_detail___entry_std_basic_string_char___int_ {
    pub fn __key(
        value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>,
    ) -> LvalueRef<Const<Vec<i8>>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
    pub fn __mapped(value: LvalueRef<(Value<Vec<i8>>, Value<i32>)>) -> LvalueRef<i32> {
        let value = value.as_pointer();
        return LvalueRef::bind((*value.upgrade().deref()).1.as_pointer());
    }
    pub fn __make(__return: Ptr<(Value<Vec<i8>>, Value<i32>)>, key: LvalueRef<Const<Vec<i8>>>) {
        let key = key.const_cast();
        __return.write((
            Rc::new(RefCell::new({ (*key.upgrade().deref()).clone() })),
            Rc::new(RefCell::new(0_i32)),
        ));
        return;
    }
}
thread_local!(
    pub static __is_set_41: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct __gnu_pbds_detail___entry_std_pair_int__int_____gnu_pbds_null_type_ {}
impl __gnu_pbds_detail___entry_std_pair_int__int_____gnu_pbds_null_type_ {
    pub fn __key(
        value: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
    ) -> LvalueRef<Const<(Value<i32>, Value<i32>)>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct __gnu_pbds_detail___entry_int__int_ {}
impl __gnu_pbds_detail___entry_int__int_ {
    pub fn __mapped(value: LvalueRef<(Value<i32>, Value<i32>)>) -> LvalueRef<i32> {
        let value = value.as_pointer();
        return LvalueRef::bind((*value.upgrade().deref()).1.as_pointer());
    }
    pub fn __make(__return: Ptr<(Value<i32>, Value<i32>)>, key: LvalueRef<Const<i32>>) {
        let key = key.const_cast();
        __return.write((
            Rc::new(RefCell::new(key.read())),
            Rc::new(RefCell::new(0_i32)),
        ));
        return;
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ , }
impl std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        {
            temporary!(__tmp_13: Value<std_hash_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_14: Value<std_equal_to_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_15: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(<std_hash_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_14 = Rc::new(RefCell::new(<std_equal_to_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_15 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__ { #[offset(0)] #[byte_size(56)] table_ : std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ , }
impl __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_1(field_ptr!(this, table_)) ;
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return {
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::size ( LvalueRef::bind(field_ptr!(field_ptr!(this , table_) , __base) ) , )
        };
    }
    pub fn begin_9(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
        let this = this.as_pointer();
        return {
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::begin_21 ( LvalueRef::bind(field_ptr!(field_ptr!(this , table_) , __base) ) , )
        };
    }
    pub fn end_11(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
        let this = this.as_pointer();
        return {
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::end_24 ( LvalueRef::bind(field_ptr!(field_ptr!(this , table_) , __base) ) , )
        };
    }
    pub fn find_13(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<i32>>,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
        let this = this.as_pointer();
        let key = key.const_cast();
        return {
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::find_60 ( LvalueRef::bind(field_ptr!(field_ptr!(this , table_) , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        };
    }
    pub fn operator_index(this: LvalueRef<Self>, key: LvalueRef<Const<i32>>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let key = key.const_cast();
        return LvalueRef::bind({
            temporary!(__tmp_18: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_17: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_16: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (  { __gnu_pbds_detail___entry_int__int_::__mapped ( LvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_16 = Rc::new(RefCell::new(( *( *temporary!(__tmp_17,   { let __object = field_ptr!(field_ptr!(this , table_) , __base) ; temporary!(__tmp_18,   { __gnu_pbds_detail___entry_int__int_::__make ( __tmp_18.as_pointer() , LvalueRef ::bind ( (key ).clone() ) , ) }   ); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::insert_42 ( LvalueRef::bind(__object) , __tmp_17.as_pointer() , RvalueRef ::bind ( __tmp_18.as_pointer() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone())))) , ) }   ).as_pointer() ) , ) }   ).as_pointer()
        });
    }
    pub fn erase(this: LvalueRef<Self>, key: LvalueRef<Const<i32>>) -> bool {
        let this = this.as_pointer();
        let key = key.const_cast();
        return ({
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::erase_53 ( LvalueRef::bind(field_ptr!(field_ptr!(this , table_) , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        }) != 0_usize;
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<__gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_3(field_ptr!(this, table_), LvalueRef::bind(field_ptr!(_a0 , table_) )) ;
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<__gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__>,
    ) {
        let _a0 = _a0.as_pointer();
        std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_4(field_ptr!(this, table_), RvalueRef::bind(field_ptr!(_a0 , table_) )) ;
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct __gnu_pbds_detail___hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char___ { #[offset(0)] #[byte_size(56)] table_ : std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ , }
impl __gnu_pbds_detail___hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char___ { pub  fn constructor_1(this: Ptr<Self>, ) { std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___::constructor_1(field_ptr!(this, table_)) ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::size ( LvalueRef::bind(field_ptr!(field_ptr!(this , table_) , __base) ) , ) }   ;
} pub fn operator_index ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.const_cast(); return LvalueRef ::bind ( { temporary!(__tmp_21: Value<(Value<Vec<i8>>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_20: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_19: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(  { __gnu_pbds_detail___entry_std_basic_string_char___int_::__mapped ( LvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_19 = Rc::new(RefCell::new(( *( *temporary!(__tmp_20,   { let __object = field_ptr!(field_ptr!(this , table_) , __base) ; temporary!(__tmp_21,   { __gnu_pbds_detail___entry_std_basic_string_char___int_::__make ( __tmp_21.as_pointer() , LvalueRef ::bind ( (key ).clone() ) , ) }   ); std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::insert_42 ( LvalueRef::bind(__object) , __tmp_20.as_pointer() , RvalueRef ::bind ( __tmp_21.as_pointer() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone())))) , ) }   ).as_pointer() ) , ) }   ).as_pointer() } ) ;
} pub  fn constructor_5(this: Ptr<Self>, _a0: LvalueRef<Const<__gnu_pbds_detail___hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char___ >>, ) { let _a0 = _a0.const_cast(); std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___::constructor_3(field_ptr!(this, table_), LvalueRef::bind(field_ptr!(_a0 , table_) )) ;
} pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<__gnu_pbds_detail___hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char___ >, ) { let _a0 = _a0.as_pointer(); std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___::constructor_4(field_ptr!(this, table_), RvalueRef::bind(field_ptr!(_a0 , table_) )) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct __gnu_pbds_detail___hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int__
{
    #[offset(0)]
    #[byte_size(56)]
    table_: std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__,
}
impl __gnu_pbds_detail___hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__::constructor_1(
            field_ptr!(this, table_),
        );
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return {
            std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::size ( LvalueRef::bind(field_ptr!(field_ptr!(this , table_) , __base) ) , )
        };
    }
    pub fn insert(
        this: LvalueRef<Self>,
        __return: Ptr<(Value<std___cpp2rust_hash_iterator_int__true_>, Value<bool>)>,
        value: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_pointer();
        let value = value.const_cast();
        {
            std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::insert_41 ( LvalueRef::bind(field_ptr!(field_ptr!(this , table_) , __base) ) , __return.clone() , LvalueRef ::bind ( (value ).clone() ) , )
        };
        return;
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<__gnu_pbds_detail___hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int__ >>,
    ) {
        let _a0 = _a0.const_cast();
        std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__::constructor_3(
            field_ptr!(this, table_),
            LvalueRef::bind(field_ptr!(_a0, table_)),
        );
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<__gnu_pbds_detail___hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int__ >,
    ) {
        let _a0 = _a0.as_pointer();
        std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__::constructor_4(
            field_ptr!(this, table_),
            RvalueRef::bind(field_ptr!(_a0, table_)),
        );
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct __gnu_pbds_gp_hash_table_int__int__std_hash_int___std_equal_to_int_____gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_linear_probe_fn_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__
{
    #[offset(0)]
    #[byte_size(56)]
    pub __base: __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__,
}
impl __gnu_pbds_gp_hash_table_int__int__std_hash_int___std_equal_to_int_____gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_linear_probe_fn_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__ { pub  fn constructor_1(this: Ptr<Self>, ) { __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__::constructor_1(field_ptr!(this, __base)) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<__gnu_pbds_gp_hash_table_int__int__std_hash_int___std_equal_to_int_____gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_linear_probe_fn_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__ >>, ) { let _a0 = _a0.const_cast(); __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__::constructor_5(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<__gnu_pbds_gp_hash_table_int__int__std_hash_int___std_equal_to_int_____gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_linear_probe_fn_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__ >, ) { let _a0 = _a0.as_pointer(); __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__::constructor_6(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct __gnu_pbds_gp_hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int_____gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_linear_probe_fn_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__
{
    #[offset(0)]
    #[byte_size(56)]
    pub __base:
        __gnu_pbds_detail___hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int__,
}
impl __gnu_pbds_gp_hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int_____gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_linear_probe_fn_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__ { pub  fn constructor_1(this: Ptr<Self>, ) { __gnu_pbds_detail___hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int__::constructor_1(field_ptr!(this, __base)) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<__gnu_pbds_gp_hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int_____gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_linear_probe_fn_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__ >>, ) { let _a0 = _a0.const_cast(); __gnu_pbds_detail___hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int__::constructor_5(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<__gnu_pbds_gp_hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int_____gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_linear_probe_fn_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__ >, ) { let _a0 = _a0.as_pointer(); __gnu_pbds_detail___hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int__::constructor_6(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct __gnu_pbds_cc_hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char______gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__ { #[offset(0)] #[byte_size(56)] pub __base : __gnu_pbds_detail___hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char___ , }
impl __gnu_pbds_cc_hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char______gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__ { pub  fn constructor_1(this: Ptr<Self>, ) { __gnu_pbds_detail___hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char___::constructor_1(field_ptr!(this, __base)) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<__gnu_pbds_cc_hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char______gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__ >>, ) { let _a0 = _a0.const_cast(); __gnu_pbds_detail___hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char___::constructor_5(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<__gnu_pbds_cc_hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char______gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__ >, ) { let _a0 = _a0.as_pointer(); __gnu_pbds_detail___hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char___::constructor_6(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct __gnu_pbds_detail___tree_node_base {
    #[offset(0)]
    #[byte_size(8)]
    pub left: Ptr<__gnu_pbds_detail___tree_node_base>,
    #[offset(8)]
    #[byte_size(8)]
    pub right: Ptr<__gnu_pbds_detail___tree_node_base>,
    #[offset(16)]
    #[byte_size(8)]
    pub parent: Ptr<__gnu_pbds_detail___tree_node_base>,
    #[offset(24)]
    pub size: usize,
    #[offset(32)]
    pub height: i32,
}
impl __gnu_pbds_detail___tree_node_base {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for __gnu_pbds_detail___tree_node_base {
    fn default() -> Self {
        {
            __gnu_pbds_detail___tree_node_base {
                left: Ptr::<__gnu_pbds_detail___tree_node_base>::null(),
                right: Ptr::<__gnu_pbds_detail___tree_node_base>::null(),
                parent: Ptr::<__gnu_pbds_detail___tree_node_base>::null(),
                size: 1_usize,
                height: 1,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct __gnu_pbds_detail___tree_node_int_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: __gnu_pbds_detail___tree_node_base,
    #[offset(36)]
    pub value: i32,
}
impl __gnu_pbds_detail___tree_node_int_ {
    pub fn constructor_1(this: Ptr<Self>, value: LvalueRef<Const<i32>>) {
        let value = value.const_cast();
        field!(this, __base).write(<__gnu_pbds_detail___tree_node_base>::default());
        field!(this, value).write(value.read());
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(80)]
pub struct __gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: __gnu_pbds_detail___tree_node_base,
    #[offset(40)]
    #[byte_size(40)]
    pub value: (Value<Vec<i8>>, Value<i32>),
}
impl __gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__ {
    pub fn constructor_1(this: Ptr<Self>, value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>) {
        let value = value.const_cast();
        field!(this, __base).write(<__gnu_pbds_detail___tree_node_base>::default());
        Constructor::construct(
            field_ptr!(this, value),
            (((value).clone()).bind_lvalue_const(),),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<__gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        move_keyed_pair(
            field_ptr!(this, value),
            (field_ptr!(_a0, value)).bind_rvalue(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, Memberwise, CopyAssignable,
)]
#[memberwise(move_assign)]
#[byte_size(48)]
pub struct __gnu_pbds_detail___tree_node_std_pair_int__int__ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: __gnu_pbds_detail___tree_node_base,
    #[offset(36)]
    #[byte_size(8)]
    pub value: (Value<i32>, Value<i32>),
}
impl __gnu_pbds_detail___tree_node_std_pair_int__int__ {
    pub fn constructor_1(this: Ptr<Self>, value: LvalueRef<Const<(Value<i32>, Value<i32>)>>) {
        let value = value.const_cast();
        field!(this, __base).write(<__gnu_pbds_detail___tree_node_base>::default());
        Constructor::construct(
            field_ptr!(this, value),
            (((value).clone()).bind_lvalue_const(),),
        );
    }
}
pub fn __size_of_43(mut node: Ptr<__gnu_pbds_detail___tree_node_base>) -> usize {
    return if !(node).is_null() {
        field!(node, size).read()
    } else {
        0_usize
    };
}
pub fn __height_of_44(mut node: Ptr<__gnu_pbds_detail___tree_node_base>) -> i32 {
    return if !(node).is_null() {
        field!(node, height).read()
    } else {
        0
    };
}
pub fn __next_45(
    mut node: Ptr<__gnu_pbds_detail___tree_node_base>,
) -> Ptr<__gnu_pbds_detail___tree_node_base> {
    if !(field!(node, right).cloned()).is_null() {
        node = field!(node, right).cloned();
        'loop_: while !(field!(node, left).cloned()).is_null() {
            node = field!(node, left).cloned();
        }
        return node;
    }
    'loop_: while { (node).clone() } == { field!(field!(node, parent).cloned(), right).cloned() } {
        node = field!(node, parent).cloned();
    }
    return field!(node, parent).cloned();
}
pub fn __previous_46(
    mut node: Ptr<__gnu_pbds_detail___tree_node_base>,
) -> Ptr<__gnu_pbds_detail___tree_node_base> {
    if !(field!(node, left).cloned()).is_null() {
        node = field!(node, left).cloned();
        'loop_: while !(field!(node, right).cloned()).is_null() {
            node = field!(node, right).cloned();
        }
        return node;
    }
    'loop_: while { (node).clone() } == { field!(field!(node, parent).cloned(), left).cloned() } {
        node = field!(node, parent).cloned();
    }
    return field!(node, parent).cloned();
}
pub fn __update_47(mut node: Ptr<__gnu_pbds_detail___tree_node_base>) {
    let mut left: i32 = { __height_of_44(field!(node, left).cloned()) };
    let mut right: i32 = { __height_of_44(field!(node, right).cloned()) };
    field!(node, height).write((if left < right { right } else { left }) + 1);
    let __rhs = (({ __size_of_43(field!(node, left).cloned()) })
        .wrapping_add({ __size_of_43(field!(node, right).cloned()) }))
    .wrapping_add(1_usize);
    field!(node, size).write(__rhs);
}
pub fn __replace_48(
    mut node: Ptr<__gnu_pbds_detail___tree_node_base>,
    mut other: Ptr<__gnu_pbds_detail___tree_node_base>,
) {
    let mut parent: Ptr<__gnu_pbds_detail___tree_node_base> = field!(node, parent).cloned();
    if { field!(parent, left).cloned() } == { (node).clone() } {
        field!(parent, left).write((other).clone());
    } else {
        field!(parent, right).write((other).clone());
    }
    if !(other).is_null() {
        field!(other, parent).write((parent).clone());
    }
}
pub fn __rotate_left_49(
    mut node: Ptr<__gnu_pbds_detail___tree_node_base>,
) -> Ptr<__gnu_pbds_detail___tree_node_base> {
    let mut top: Ptr<__gnu_pbds_detail___tree_node_base> = field!(node, right).cloned();
    {
        __replace_48((node).clone(), (top).clone())
    };
    field!(node, right).write(field!(top, left).cloned());
    if !(field!(node, right).cloned()).is_null() {
        field!(field!(node, right).cloned(), parent).write((node).clone());
    }
    field!(top, left).write((node).clone());
    field!(node, parent).write((top).clone());
    {
        __update_47((node).clone())
    };
    {
        __update_47((top).clone())
    };
    return top;
}
pub fn __rotate_right_50(
    mut node: Ptr<__gnu_pbds_detail___tree_node_base>,
) -> Ptr<__gnu_pbds_detail___tree_node_base> {
    let mut top: Ptr<__gnu_pbds_detail___tree_node_base> = field!(node, left).cloned();
    {
        __replace_48((node).clone(), (top).clone())
    };
    field!(node, left).write(field!(top, right).cloned());
    if !(field!(node, left).cloned()).is_null() {
        field!(field!(node, left).cloned(), parent).write((node).clone());
    }
    field!(top, right).write((node).clone());
    field!(node, parent).write((top).clone());
    {
        __update_47((node).clone())
    };
    {
        __update_47((top).clone())
    };
    return top;
}
pub fn __rebalance_51(
    mut node: Ptr<__gnu_pbds_detail___tree_node_base>,
    mut header: Ptr<__gnu_pbds_detail___tree_node_base>,
) {
    'loop_: while { (node).clone() } != { (header).clone() } {
        'for_body: {
            {
                __update_47((node).clone())
            };
            let mut balance: i32 = { { __height_of_44(field!(node, left).cloned()) } } - {
                { __height_of_44(field!(node, right).cloned()) }
            };
            if balance > 1 {
                if { { __height_of_44(field!(field!(node, left).cloned(), left).cloned()) } } < {
                    { __height_of_44(field!(field!(node, left).cloned(), right).cloned()) }
                } {
                    {
                        __rotate_left_49(field!(node, left).cloned())
                    };
                }
                node = { __rotate_right_50((node).clone()) };
            } else if balance < -1_i32 {
                if { { __height_of_44(field!(field!(node, right).cloned(), right).cloned()) } } < {
                    { __height_of_44(field!(field!(node, right).cloned(), left).cloned()) }
                } {
                    {
                        __rotate_right_50(field!(node, right).cloned())
                    };
                }
                node = { __rotate_left_49((node).clone()) };
            }
        }
        node = field!(node, parent).cloned();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct __gnu_pbds_detail___tree_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    node_: Ptr<__gnu_pbds_detail___tree_node_base>,
}
impl __gnu_pbds_detail___tree_iterator_int__true_ {
    pub fn constructor_2(this: Ptr<Self>, mut node: Ptr<__gnu_pbds_detail___tree_node_base>) {
        field!(this, node_).write((node).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, node_).cloned())
                .map_non_null(|__p| __p.derived_ptr::<__gnu_pbds_detail___tree_node_int_>(
                    offset_of_field!(__gnu_pbds_detail___tree_node_int_, __base)
                )),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<__gnu_pbds_detail___tree_iterator_int__true_> {
        let this = this.as_pointer();
        let __rhs = { __next_45(field!(this, node_).cloned()) };
        field!(this, node_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> __gnu_pbds_detail___tree_iterator_int__true_ {
        let this = this.as_pointer();
        let mut old: __gnu_pbds_detail___tree_iterator_int__true_ =
            (*this.upgrade().deref()).clone();
        __gnu_pbds_detail___tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(
            (this).clone(),
        ));
        return old;
    }
    pub fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<__gnu_pbds_detail___tree_iterator_int__true_> {
        let this = this.as_pointer();
        let __rhs = { __previous_46(field!(this, node_).cloned()) };
        field!(this, node_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn __node(this: LvalueRef<Const<Self>>) -> Ptr<__gnu_pbds_detail___tree_node_base> {
        let this = this.const_cast();
        return field!(this, node_).cloned();
    }
}
impl IteratorTraits for __gnu_pbds_detail___tree_iterator_int__true_ {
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
pub struct __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    node_: Ptr<__gnu_pbds_detail___tree_node_base>,
}
impl __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut node: Ptr<__gnu_pbds_detail___tree_node_base>) {
        field!(this, node_).write((node).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((field!(this , node_).cloned() ).map_non_null(|__p| __p.derived_ptr::<__gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(__gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__, __base))) , value) ) ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_,
    > {
        let this = this.as_pointer();
        let __rhs = { __next_45(field!(this, node_).cloned()) };
        field!(this, node_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn __node(this: LvalueRef<Const<Self>>) -> Ptr<__gnu_pbds_detail___tree_node_base> {
        let this = this.const_cast();
        return field!(this, node_).cloned();
    }
}
impl IteratorTraits
    for __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_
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
pub struct __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    node_: Ptr<__gnu_pbds_detail___tree_node_base>,
}
impl __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    pub fn constructor_2(this: Ptr<Self>, mut node: Ptr<__gnu_pbds_detail___tree_node_base>) {
        field!(this, node_).write((node).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Vec<i8>>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((field!(this , node_).cloned() ).map_non_null(|__p| __p.derived_ptr::<__gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(__gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__, __base))) , value) ) ;
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<Vec<i8>>, Value<i32>)> {
        let this = this.const_cast();
        return   field_ptr!((field!(this , node_).cloned() ).map_non_null(|__p| __p.derived_ptr::<__gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(__gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__, __base))) , value)   ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_,
    > {
        let this = this.as_pointer();
        let __rhs = { __next_45(field!(this, node_).cloned()) };
        field!(this, node_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn __node(this: LvalueRef<Const<Self>>) -> Ptr<__gnu_pbds_detail___tree_node_base> {
        let this = this.const_cast();
        return field!(this, node_).cloned();
    }
}
impl IteratorTraits
    for __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type DifferenceType = isize;
    type ValueType = (Value<Vec<i8>>, Value<i32>);
    type Pointer = Ptr<(Value<Vec<i8>>, Value<i32>)>;
    type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct __gnu_pbds_detail___tree_iterator_std_pair_int__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    node_: Ptr<__gnu_pbds_detail___tree_node_base>,
}
impl __gnu_pbds_detail___tree_iterator_std_pair_int__int___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut node: Ptr<__gnu_pbds_detail___tree_node_base>) {
        field!(this, node_).write((node).clone());
    }
}
impl IteratorTraits for __gnu_pbds_detail___tree_iterator_std_pair_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_52(
    a: LvalueRef<Const<__gnu_pbds_detail___tree_iterator_int__true_>>,
    b: LvalueRef<Const<__gnu_pbds_detail___tree_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        { __gnu_pbds_detail___tree_iterator_int__true_::__node(LvalueRef::bind((a).clone())) }
    } == {
        { __gnu_pbds_detail___tree_iterator_int__true_::__node(LvalueRef::bind((b).clone())) }
    };
}
pub fn operator_eq_53(
    a: LvalueRef<
        Const<
            __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_,
        >,
    >,
    b: LvalueRef<
        Const<
            __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_,
        >,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        {
            __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_::__node ( LvalueRef::bind((a ).clone()) , )
        }
    } == {
        {
            __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_::__node ( LvalueRef::bind((b ).clone()) , )
        }
    };
}
pub fn operator_ne_1(
    a: LvalueRef<Const<__gnu_pbds_detail___tree_iterator_int__true_>>,
    b: LvalueRef<Const<__gnu_pbds_detail___tree_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        { __gnu_pbds_detail___tree_iterator_int__true_::__node(LvalueRef::bind((a).clone())) }
    } != {
        { __gnu_pbds_detail___tree_iterator_int__true_::__node(LvalueRef::bind((b).clone())) }
    };
}
pub fn operator_ne_54(
    a: LvalueRef<
        Const<
            __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_,
        >,
    >,
    b: LvalueRef<
        Const<
            __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_,
        >,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        {
            __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_::__node ( LvalueRef::bind((a ).clone()) , )
        }
    } != {
        {
            __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_::__node ( LvalueRef::bind((b ).clone()) , )
        }
    };
}
pub fn operator_ne_55(
    a: LvalueRef<
        Const<__gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_>,
    >,
    b: LvalueRef<
        Const<__gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        {
            __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_::__node ( LvalueRef::bind((a ).clone()) , )
        }
    } != {
        {
            __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_::__node ( LvalueRef::bind((b ).clone()) , )
        }
    };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
#[byte_size(16)]
pub struct __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<__gnu_pbds_detail___tree_node_base>,
    #[offset(8)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return   { __size_of_43 ( field!(field!(this , header_).cloned() , left).cloned() , ) }   ;
} pub fn begin_15 ( this: LvalueRef<Self> , ) -> __gnu_pbds_detail___tree_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<__gnu_pbds_detail___tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); __gnu_pbds_detail___tree_iterator_int__true_::constructor_2(__v.as_pointer(),   { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::first ( LvalueRef::bind(this.clone()) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_17 ( this: LvalueRef<Self> , ) -> __gnu_pbds_detail___tree_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<__gnu_pbds_detail___tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); __gnu_pbds_detail___tree_iterator_int__true_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn rbegin_19 ( this: LvalueRef<Self> , ) -> std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__ { let this = this.as_pointer(); return { let __v: Value<std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__::constructor_2(__v.as_pointer(),   { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::end_17 ( LvalueRef::bind(this.clone()) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn rend_21 ( this: LvalueRef<Self> , ) -> std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__ { let this = this.as_pointer(); return { let __v: Value<std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__::constructor_2(__v.as_pointer(),   { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::begin_15 ( LvalueRef::bind(this.clone()) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_25 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> __gnu_pbds_detail___tree_iterator_int__true_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<__gnu_pbds_detail___tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); __gnu_pbds_detail___tree_iterator_int__true_::constructor_2(__v.as_pointer(),   { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::lower ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn upper_bound_27 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> __gnu_pbds_detail___tree_iterator_int__true_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<__gnu_pbds_detail___tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); __gnu_pbds_detail___tree_iterator_int__true_::constructor_2(__v.as_pointer(),   { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::upper ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn find_by_order_29 ( this: LvalueRef<Self> , mut order : usize , ) -> __gnu_pbds_detail___tree_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<__gnu_pbds_detail___tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); __gnu_pbds_detail___tree_iterator_int__true_::constructor_2(__v.as_pointer(),   { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::nth ( LvalueRef::bind(this.clone()) , order , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn order_of_key ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); let mut order : usize = 0_usize ;
;
;
let mut node : Ptr< __gnu_pbds_detail___tree_node_base > = field!(field!(this , header_).cloned() , left).cloned() ;
;
;
'loop_: while ! ( node ).is_null() { if   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( (node ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { order = { ( order ) . wrapping_add ( (   { __size_of_43 ( field!(node , left).cloned() , ) }   ) . wrapping_add ( 1_usize ) )  } ;
node = field!(node , right).cloned() ;
} else { node = field!(node , left).cloned() ;
} } return order ;
} pub fn insert ( this: LvalueRef<Self> , __return: Ptr< (Value<__gnu_pbds_detail___tree_iterator_int__true_>, Value<bool>) > , value: LvalueRef<Const<i32 >>, ) { let this = this.as_pointer(); let value = value.const_cast(); let key : Ptr< i32 > = (  { __gnu_pbds_detail___entry_int____gnu_pbds_null_type_::__key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ;
;
;
let mut parent : Ptr< __gnu_pbds_detail___tree_node_base > = field!(this , header_).cloned() ;
;
;
let mut node : Ptr< __gnu_pbds_detail___tree_node_base > = field!(field!(this , header_).cloned() , left).cloned() ;
;
;
let mut is_left : bool = true ;
;
;
'loop_: while ! ( node ).is_null() { parent = (node ).clone() ;
if   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( (node ).clone() , ) }   ).const_cast() ) , ) }   { node = field!(node , left).cloned() ;
is_left = true ;
} else if   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( (node ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { node = field!(node , right).cloned() ;
is_left = false ;
} else { __return .write ( (Rc::new(RefCell::new( { let __v: Value<__gnu_pbds_detail___tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); __gnu_pbds_detail___tree_iterator_int__true_::constructor_2(__v.as_pointer(), (node ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } let mut added : Ptr< __gnu_pbds_detail___tree_node_int_ > = { let __p = Ptr::alloc(<__gnu_pbds_detail___tree_node_int_  as ZeroInitialization>::zero_init()); __gnu_pbds_detail___tree_node_int_::constructor_1(__p.clone(), LvalueRef::bind((value ).clone() )) ;
__p } ;
;
;
field!(field!(added , __base), parent) .write( (parent ).clone() ) ;
if is_left { field!(parent , left) .write( (added ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
} else { field!(parent , right) .write( (added ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
} ( { __rebalance_51 ( (added ).map_non_null(|__p| field_ptr!(__p, __base)) , field!(this , header_).cloned() , ) } ) ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<__gnu_pbds_detail___tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); __gnu_pbds_detail___tree_iterator_int__true_::constructor_2(__v.as_pointer(), (added ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} pub fn erase_34 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> bool { let this = this.as_pointer(); let key = key.const_cast(); let mut node : Ptr< __gnu_pbds_detail___tree_node_base > =   { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::find_node ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
if  { (node ).clone() } == { field!(this , header_).cloned()  }  { return false ;
} ( { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::remove ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
return true ;
} pub fn erase_35 ( this: LvalueRef<Self> , it : __gnu_pbds_detail___tree_iterator_int__true_ , ) -> __gnu_pbds_detail___tree_iterator_int__true_ { let this = this.as_pointer(); let it : Value<__gnu_pbds_detail___tree_iterator_int__true_ >  = Rc::new(RefCell::new(it)) ;
let mut next : Ptr< __gnu_pbds_detail___tree_node_base > =   { __next_45 (   { __gnu_pbds_detail___tree_iterator_int__true_::__node ( LvalueRef::bind(it .as_pointer() ) , ) }   , ) }   ;
;
;
  { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::remove ( LvalueRef::bind(this.clone()) ,   { __gnu_pbds_detail___tree_iterator_int__true_::__node ( LvalueRef::bind(it .as_pointer() ) , ) }   , ) }   ;
return { let __v: Value<__gnu_pbds_detail___tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); __gnu_pbds_detail___tree_iterator_int__true_::constructor_2(__v.as_pointer(), (next ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , left).cloned() , ) }   ;
field!(field!(this , header_).cloned() , left) .write( Ptr::<__gnu_pbds_detail___tree_node_base>::null() ) ;
} pub fn join ( this: LvalueRef<Self> , other: LvalueRef<__gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ >, ) { let this = this.as_pointer(); let other = other.as_pointer();   { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::copy_from_range_9_class___gnu_pbds_detail___tree_iterator_int__true_ ( LvalueRef::bind(this.clone()) ,   { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::begin_15 ( LvalueRef::bind((other ).clone()) , ) }   ,   { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::end_17 ( LvalueRef::bind((other ).clone()) , ) }   , ) }   ;
  { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::clear ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn split ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, other: LvalueRef<__gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ >, ) { let this = this.as_pointer(); let key = key.const_cast(); let other = other.as_pointer();   { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::clear ( LvalueRef::bind((other ).clone()) , ) }   ;
{ let it : Value<__gnu_pbds_detail___tree_iterator_int__true_ > = Rc::new(RefCell::new(  { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::upper_bound_27 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_22: Value<__gnu_pbds_detail___tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_22 = Rc::new(RefCell::new(  { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::end_17 ( LvalueRef::bind(this.clone()) , ) }   ))); operator_ne_1 ( LvalueRef ::bind ( it .as_pointer() ) , LvalueRef ::bind ( __tmp_22.as_pointer() ) , ) }   } { 'for_body: { { let __v: Value<(Value<__gnu_pbds_detail___tree_iterator_int__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::insert ( LvalueRef::bind((other ).clone()) , __v.as_pointer() , LvalueRef ::bind ( (  { __gnu_pbds_detail___tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(it .as_pointer() ) , ) }   ).const_cast() ) , ) }   ;
} ;
} MoveAssignable::move_assign((it .as_pointer() ).bind_lvalue(), ((Rc::new(RefCell::new(  { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::erase_35 ( LvalueRef::bind(this.clone()) , { ( *it.borrow()  ).clone()  } , ) }   ))).as_pointer()).bind_rvalue()).as_pointer() ;
} } } fn key_of ( mut node : Ptr< __gnu_pbds_detail___tree_node_base > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (  { __gnu_pbds_detail___entry_int____gnu_pbds_null_type_::__key ( LvalueRef ::bind ( field_ptr!((node ).map_non_null(|__p| __p.derived_ptr::<__gnu_pbds_detail___tree_node_int_>(offset_of_field!(__gnu_pbds_detail___tree_node_int_, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn first ( this: LvalueRef<Const<Self>> , ) -> Ptr< __gnu_pbds_detail___tree_node_base > { let this = this.const_cast(); let mut node : Ptr< __gnu_pbds_detail___tree_node_base > = field!(this , header_).cloned() ;
;
;
'loop_: while ! ( field!(node , left).cloned() ).is_null() { node = field!(node , left).cloned() ;
} return node ;
} fn lower ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< __gnu_pbds_detail___tree_node_base > { let this = this.const_cast(); let key = key.const_cast(); let mut result : Ptr< __gnu_pbds_detail___tree_node_base > = field!(this , header_).cloned() ;
;
;
{ let mut node : Ptr< __gnu_pbds_detail___tree_node_base > = field!(field!(this , header_).cloned() , left).cloned() ;
;
;
'loop_: while ! ( node ).is_null() { if   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( (node ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { node = field!(node , right).cloned() ;
} else { result = (node ).clone() ;
node = field!(node , left).cloned() ;
} ;
} } return result ;
} fn upper ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< __gnu_pbds_detail___tree_node_base > { let this = this.const_cast(); let key = key.const_cast(); let mut result : Ptr< __gnu_pbds_detail___tree_node_base > = field!(this , header_).cloned() ;
;
;
{ let mut node : Ptr< __gnu_pbds_detail___tree_node_base > = field!(field!(this , header_).cloned() , left).cloned() ;
;
;
'loop_: while ! ( node ).is_null() { if   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( (node ).clone() , ) }   ).const_cast() ) , ) }   { result = (node ).clone() ;
node = field!(node , left).cloned() ;
} else { node = field!(node , right).cloned() ;
} ;
} } return result ;
} fn find_node ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< __gnu_pbds_detail___tree_node_base > { let this = this.const_cast(); let key = key.const_cast(); let mut node : Ptr< __gnu_pbds_detail___tree_node_base > =   { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::lower ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
return if (  { (node ).clone() } != { field!(this , header_).cloned()  }  ) && (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( (node ).clone() , ) }   ).const_cast() ) , ) }   ) { field!(this , header_).cloned() } else { (node ).clone() } ;
} fn nth ( this: LvalueRef<Const<Self>> , mut order : usize , ) -> Ptr< __gnu_pbds_detail___tree_node_base > { let this = this.const_cast(); let mut node : Ptr< __gnu_pbds_detail___tree_node_base > = field!(field!(this , header_).cloned() , left).cloned() ;
;
;
'loop_: while ! ( node ).is_null() { let mut left : usize =   { __size_of_43 ( field!(node , left).cloned() , ) }   ;
;
;
if   order == left   { return node ;
} if   order < left   { node = field!(node , left).cloned() ;
} else { order = { ( order ) . wrapping_sub ( ( left ) . wrapping_add ( 1_usize ) )  } ;
node = field!(node , right).cloned() ;
} } return field!(this , header_).cloned() ;
} fn remove ( this: LvalueRef<Self> , mut node : Ptr< __gnu_pbds_detail___tree_node_base > , ) { let this = this.as_pointer(); let mut changed : Ptr< __gnu_pbds_detail___tree_node_base > = field!(node , parent).cloned() ;
;
;
if ! ( ! ( field!(node , left).cloned() ).is_null() ) {   { __replace_48 ( (node ).clone() , field!(node , right).cloned() , ) }   ;
} else if ! ( ! ( field!(node , right).cloned() ).is_null() ) {   { __replace_48 ( (node ).clone() , field!(node , left).cloned() , ) }   ;
} else { let mut next : Ptr< __gnu_pbds_detail___tree_node_base > =   { __next_45 ( (node ).clone() , ) }   ;
;
;
changed = if  { field!(next , parent).cloned()  } == { (node ).clone() }  { (next ).clone() } else { field!(next , parent).cloned() } ;
  { __replace_48 ( (next ).clone() , field!(next , right).cloned() , ) }   ;
field!(next , left) .write( field!(node , left).cloned() ) ;
field!(field!(next , left).cloned() , parent) .write( (next ).clone() ) ;
field!(next , right) .write( field!(node , right).cloned() ) ;
if ! ( field!(next , right).cloned() ).is_null() { field!(field!(next , right).cloned() , parent) .write( (next ).clone() ) ;
} ( { __replace_48 ( (node ).clone() , (next ).clone() , ) } ) ;
} ( { __rebalance_51 ( (changed ).clone() , field!(this , header_).cloned() , ) } ) ;
(node ).map_non_null(|__p| __p.derived_ptr::<__gnu_pbds_detail___tree_node_int_>(offset_of_field!(__gnu_pbds_detail___tree_node_int_, __base))) .delete() ;
} fn destroy ( this: LvalueRef<Self> , mut node : Ptr< __gnu_pbds_detail___tree_node_base > , ) { let this = this.as_pointer(); if ! ( node ).is_null() {   { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::destroy ( LvalueRef::bind(this.clone()) , field!(node , left).cloned() , ) }   ;
  { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::destroy ( LvalueRef::bind(this.clone()) , field!(node , right).cloned() , ) }   ;
(node ).map_non_null(|__p| __p.derived_ptr::<__gnu_pbds_detail___tree_node_int_>(offset_of_field!(__gnu_pbds_detail___tree_node_int_, __base))) .delete() ;
} } pub fn copy_from_range_9_class___gnu_pbds_detail___tree_iterator_int__true_ ( this: LvalueRef<Self> , first : __gnu_pbds_detail___tree_iterator_int__true_ , last : __gnu_pbds_detail___tree_iterator_int__true_ , ) { let this = this.as_pointer(); let first : Value<__gnu_pbds_detail___tree_iterator_int__true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<__gnu_pbds_detail___tree_iterator_int__true_ >  = Rc::new(RefCell::new(last)) ;
'loop_: while   { operator_ne_1 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) }   { 'for_body: { { let __v: Value<(Value<__gnu_pbds_detail___tree_iterator_int__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::insert ( LvalueRef::bind(this.clone()) , __v.as_pointer() , LvalueRef ::bind ( (  { __gnu_pbds_detail___tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) }   ).const_cast() ) , ) }   ;
} ;
} __gnu_pbds_detail___tree_iterator_int__true_ :: operator_inc_6 ( LvalueRef::bind(first .as_pointer() ) , ) ;
} } }
impl Destructible for __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , header_).cloned() .delete() ;
} }
impl Default for __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { fn default() -> Self { { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { header_ : Ptr::alloc( <__gnu_pbds_detail___tree_node_base >::default() ) , compare_ : <std_less_int_ >::default() , } } } }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
#[byte_size(16)]
pub struct __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<__gnu_pbds_detail___tree_node_base>,
    #[offset(8)]
    #[byte_size(1)]
    compare_: std_greater_std_basic_string_char__,
}
impl __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_5(this: Ptr<Self>, other: LvalueRef<Const<__gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <__gnu_pbds_detail___tree_node_base >::default() ) ); field!(this, compare_).write(field!(other, compare_).read() );   { __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::copy_from_range_9_class___gnu_pbds_detail___tree_iterator_struct_std_pair_const_class_std_basic_string_char___int___true_ ( LvalueRef::bind(this.clone()) ,   { __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::begin_16 ( LvalueRef::bind((other ).clone()) , ) }   ,   { __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::end_18 ( LvalueRef::bind((other ).clone()) , ) }   , ) }   ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<__gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap((field_ptr!(this , compare_) ).bind_lvalue(), (field_ptr!(other , compare_) ).bind_lvalue()) ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return   { __size_of_43 ( field!(field!(this , header_).cloned() , left).cloned() , ) }   ;
} pub fn begin_15 ( this: LvalueRef<Self> , ) -> __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); return { let __v: Value<__gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(),   { __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::first ( LvalueRef::bind(this.clone()) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn begin_16 ( this: LvalueRef<Const<Self>> , ) -> __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_ { let this = this.const_cast(); return { let __v: Value<__gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_2(__v.as_pointer(),   { __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::first ( LvalueRef::bind(this.clone()) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_17 ( this: LvalueRef<Self> , ) -> __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); return { let __v: Value<__gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_18 ( this: LvalueRef<Const<Self>> , ) -> __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_ { let this = this.const_cast(); return { let __v: Value<__gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn find_23 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<__gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(),   { __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::find_node ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn order_of_key ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); let mut order : usize = 0_usize ;
;
;
let mut node : Ptr< __gnu_pbds_detail___tree_node_base > = field!(field!(this , header_).cloned() , left).cloned() ;
;
;
'loop_: while ! ( node ).is_null() { if   { std_greater_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( (node ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { order = { ( order ) . wrapping_add ( (   { __size_of_43 ( field!(node , left).cloned() , ) }   ) . wrapping_add ( 1_usize ) )  } ;
node = field!(node , right).cloned() ;
} else { node = field!(node , left).cloned() ;
} } return order ;
} pub fn insert ( this: LvalueRef<Self> , __return: Ptr< (Value<__gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > , value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) { let this = this.as_pointer(); let value = value.const_cast(); let key : Ptr< Vec<i8> > = (  { __gnu_pbds_detail___entry_std_basic_string_char___int_::__key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ;
;
;
let mut parent : Ptr< __gnu_pbds_detail___tree_node_base > = field!(this , header_).cloned() ;
;
;
let mut node : Ptr< __gnu_pbds_detail___tree_node_base > = field!(field!(this , header_).cloned() , left).cloned() ;
;
;
let mut is_left : bool = true ;
;
;
'loop_: while ! ( node ).is_null() { parent = (node ).clone() ;
if   { std_greater_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( (node ).clone() , ) }   ).const_cast() ) , ) }   { node = field!(node , left).cloned() ;
is_left = true ;
} else if   { std_greater_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( (node ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { node = field!(node , right).cloned() ;
is_left = false ;
} else { __return .write ( (Rc::new(RefCell::new( { let __v: Value<__gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), (node ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } let mut added : Ptr< __gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__ > = { let __p = Ptr::alloc(<__gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__  as ZeroInitialization>::zero_init()); __gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__::constructor_1(__p.clone(), LvalueRef::bind((value ).clone() )) ;
__p } ;
;
;
field!(field!(added , __base), parent) .write( (parent ).clone() ) ;
if is_left { field!(parent , left) .write( (added ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
} else { field!(parent , right) .write( (added ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
} ( { __rebalance_51 ( (added ).map_non_null(|__p| field_ptr!(__p, __base)) , field!(this , header_).cloned() , ) } ) ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<__gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), (added ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} pub fn operator_index ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.const_cast(); return LvalueRef ::bind ( { temporary!(__tmp_25: Value<(Value<Vec<i8>>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_24: Value<(Value<__gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_23: Value<__gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(  { __gnu_pbds_detail___entry_std_basic_string_char___int_::__mapped ( LvalueRef ::bind ( (  { __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_23 = Rc::new(RefCell::new(( *( *temporary!(__tmp_24,   { let __object = this.clone(); temporary!(__tmp_25,   { __gnu_pbds_detail___entry_std_basic_string_char___int_::__make ( __tmp_25.as_pointer() , LvalueRef ::bind ( (key ).clone() ) , ) }   ); __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::insert ( LvalueRef::bind(__object) , __tmp_24.as_pointer() , LvalueRef ::bind ( __tmp_25.as_pointer() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone())))) , ) }   ).as_pointer() ) , ) }   ).as_pointer() } ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , left).cloned() , ) }   ;
field!(field!(this , header_).cloned() , left) .write( Ptr::<__gnu_pbds_detail___tree_node_base>::null() ) ;
} fn key_of ( mut node : Ptr< __gnu_pbds_detail___tree_node_base > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (  { __gnu_pbds_detail___entry_std_basic_string_char___int_::__key ( LvalueRef ::bind ( field_ptr!((node ).map_non_null(|__p| __p.derived_ptr::<__gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(__gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn first ( this: LvalueRef<Const<Self>> , ) -> Ptr< __gnu_pbds_detail___tree_node_base > { let this = this.const_cast(); let mut node : Ptr< __gnu_pbds_detail___tree_node_base > = field!(this , header_).cloned() ;
;
;
'loop_: while ! ( field!(node , left).cloned() ).is_null() { node = field!(node , left).cloned() ;
} return node ;
} fn lower ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< __gnu_pbds_detail___tree_node_base > { let this = this.const_cast(); let key = key.const_cast(); let mut result : Ptr< __gnu_pbds_detail___tree_node_base > = field!(this , header_).cloned() ;
;
;
{ let mut node : Ptr< __gnu_pbds_detail___tree_node_base > = field!(field!(this , header_).cloned() , left).cloned() ;
;
;
'loop_: while ! ( node ).is_null() { if   { std_greater_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( (node ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { node = field!(node , right).cloned() ;
} else { result = (node ).clone() ;
node = field!(node , left).cloned() ;
} ;
} } return result ;
} fn find_node ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< __gnu_pbds_detail___tree_node_base > { let this = this.const_cast(); let key = key.const_cast(); let mut node : Ptr< __gnu_pbds_detail___tree_node_base > =   { __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::lower ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
return if (  { (node ).clone() } != { field!(this , header_).cloned()  }  ) && (   { std_greater_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( (node ).clone() , ) }   ).const_cast() ) , ) }   ) { field!(this , header_).cloned() } else { (node ).clone() } ;
} fn destroy ( this: LvalueRef<Self> , mut node : Ptr< __gnu_pbds_detail___tree_node_base > , ) { let this = this.as_pointer(); if ! ( node ).is_null() {   { __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::destroy ( LvalueRef::bind(this.clone()) , field!(node , left).cloned() , ) }   ;
  { __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::destroy ( LvalueRef::bind(this.clone()) , field!(node , right).cloned() , ) }   ;
{ let __p = (node ).map_non_null(|__p| __p.derived_ptr::<__gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(__gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__, __base))) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} } pub fn copy_from_range_9_class___gnu_pbds_detail___tree_iterator_struct_std_pair_const_class_std_basic_string_char___int___true_ ( this: LvalueRef<Self> , first : __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_ , last : __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_ , ) { let this = this.as_pointer(); let first : Value<__gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<__gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_ >  = Rc::new(RefCell::new(last)) ;
'loop_: while   { operator_ne_55 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) }   { 'for_body: { { let __v: Value<(Value<__gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::insert ( LvalueRef::bind(this.clone()) , __v.as_pointer() , LvalueRef ::bind ( (  { __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) }   ).const_cast() ) , ) }   ;
} ;
} __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_ :: operator_inc_6 ( LvalueRef::bind(first .as_pointer() ) , ) ;
} } }
impl Destructible for __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , header_).cloned() .delete() ;
} }
impl Default for __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { fn default() -> Self { { __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { header_ : Ptr::alloc( <__gnu_pbds_detail___tree_node_base >::default() ) , compare_ : <std_greater_std_basic_string_char__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
#[byte_size(16)]
pub struct __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<__gnu_pbds_detail___tree_node_base>,
    #[offset(8)]
    #[byte_size(1)]
    compare_: std_less_std_pair_int__int__,
}
impl __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn order_of_key ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); let mut order : usize = 0_usize ;
;
;
let mut node : Ptr< __gnu_pbds_detail___tree_node_base > = field!(field!(this , header_).cloned() , left).cloned() ;
;
;
'loop_: while ! ( node ).is_null() { if   { std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( (node ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { order = { ( order ) . wrapping_add ( (   { __size_of_43 ( field!(node , left).cloned() , ) }   ) . wrapping_add ( 1_usize ) )  } ;
node = field!(node , right).cloned() ;
} else { node = field!(node , left).cloned() ;
} } return order ;
} pub fn insert ( this: LvalueRef<Self> , __return: Ptr< (Value<__gnu_pbds_detail___tree_iterator_std_pair_int__int___true_>, Value<bool>) > , value: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) { let this = this.as_pointer(); let value = value.const_cast(); let key : Ptr< (Value<i32>, Value<i32>) > = (  { __gnu_pbds_detail___entry_std_pair_int__int_____gnu_pbds_null_type_::__key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ;
;
;
let mut parent : Ptr< __gnu_pbds_detail___tree_node_base > = field!(this , header_).cloned() ;
;
;
let mut node : Ptr< __gnu_pbds_detail___tree_node_base > = field!(field!(this , header_).cloned() , left).cloned() ;
;
;
let mut is_left : bool = true ;
;
;
'loop_: while ! ( node ).is_null() { parent = (node ).clone() ;
if   { std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( (node ).clone() , ) }   ).const_cast() ) , ) }   { node = field!(node , left).cloned() ;
is_left = true ;
} else if   { std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( (node ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { node = field!(node , right).cloned() ;
is_left = false ;
} else { __return .write ( (Rc::new(RefCell::new( { let __v: Value<__gnu_pbds_detail___tree_iterator_std_pair_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); __gnu_pbds_detail___tree_iterator_std_pair_int__int___true_::constructor_2(__v.as_pointer(), (node ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } let mut added : Ptr< __gnu_pbds_detail___tree_node_std_pair_int__int__ > = { let __p = Ptr::alloc(<__gnu_pbds_detail___tree_node_std_pair_int__int__  as ZeroInitialization>::zero_init()); __gnu_pbds_detail___tree_node_std_pair_int__int__::constructor_1(__p.clone(), LvalueRef::bind((value ).clone() )) ;
__p } ;
;
;
field!(field!(added , __base), parent) .write( (parent ).clone() ) ;
if is_left { field!(parent , left) .write( (added ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
} else { field!(parent , right) .write( (added ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
} ( { __rebalance_51 ( (added ).map_non_null(|__p| field_ptr!(__p, __base)) , field!(this , header_).cloned() , ) } ) ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<__gnu_pbds_detail___tree_iterator_std_pair_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); __gnu_pbds_detail___tree_iterator_std_pair_int__int___true_::constructor_2(__v.as_pointer(), (added ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , left).cloned() , ) }   ;
field!(field!(this , header_).cloned() , left) .write( Ptr::<__gnu_pbds_detail___tree_node_base>::null() ) ;
} fn key_of ( mut node : Ptr< __gnu_pbds_detail___tree_node_base > , ) -> LvalueRef<Const<(Value<i32>, Value<i32>) >> { return LvalueRef ::bind ( (  { __gnu_pbds_detail___entry_std_pair_int__int_____gnu_pbds_null_type_::__key ( LvalueRef ::bind ( field_ptr!((node ).map_non_null(|__p| __p.derived_ptr::<__gnu_pbds_detail___tree_node_std_pair_int__int__>(offset_of_field!(__gnu_pbds_detail___tree_node_std_pair_int__int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn destroy ( this: LvalueRef<Self> , mut node : Ptr< __gnu_pbds_detail___tree_node_base > , ) { let this = this.as_pointer(); if ! ( node ).is_null() {   { __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::destroy ( LvalueRef::bind(this.clone()) , field!(node , left).cloned() , ) }   ;
  { __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::destroy ( LvalueRef::bind(this.clone()) , field!(node , right).cloned() , ) }   ;
(node ).map_non_null(|__p| __p.derived_ptr::<__gnu_pbds_detail___tree_node_std_pair_int__int__>(offset_of_field!(__gnu_pbds_detail___tree_node_std_pair_int__int__, __base))) .delete() ;
} } }
impl Destructible for __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , header_).cloned() .delete() ;
} }
impl Default for __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { fn default() -> Self { { __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { header_ : Ptr::alloc( <__gnu_pbds_detail___tree_node_base >::default() ) , compare_ : <std_less_std_pair_int__int__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct __gnu_pbds_detail___heap_node_int_ {
    #[offset(0)]
    pub value: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub child: Ptr<__gnu_pbds_detail___heap_node_int_>,
    #[offset(16)]
    #[byte_size(8)]
    pub sibling: Ptr<__gnu_pbds_detail___heap_node_int_>,
    #[offset(24)]
    #[byte_size(8)]
    pub previous: Ptr<__gnu_pbds_detail___heap_node_int_>,
}
impl __gnu_pbds_detail___heap_node_int_ {
    pub fn constructor_1(this: Ptr<Self>, value: LvalueRef<Const<i32>>) {
        let value = value.const_cast();
        field!(this, value).write(value.read());
        field!(this, child).write(Ptr::<__gnu_pbds_detail___heap_node_int_>::null());
        field!(this, sibling).write(Ptr::<__gnu_pbds_detail___heap_node_int_>::null());
        field!(this, previous).write(Ptr::<__gnu_pbds_detail___heap_node_int_>::null());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, Memberwise, CopyAssignable,
)]
#[memberwise(move_assign)]
#[byte_size(40)]
pub struct __gnu_pbds_detail___heap_node_std_pair_long__int__ {
    #[offset(0)]
    #[byte_size(16)]
    pub value: (Value<i64>, Value<i32>),
    #[offset(16)]
    #[byte_size(8)]
    pub child: Ptr<__gnu_pbds_detail___heap_node_std_pair_long__int__>,
    #[offset(24)]
    #[byte_size(8)]
    pub sibling: Ptr<__gnu_pbds_detail___heap_node_std_pair_long__int__>,
    #[offset(32)]
    #[byte_size(8)]
    pub previous: Ptr<__gnu_pbds_detail___heap_node_std_pair_long__int__>,
}
impl __gnu_pbds_detail___heap_node_std_pair_long__int__ {
    pub fn constructor_1(this: Ptr<Self>, value: LvalueRef<Const<(Value<i64>, Value<i32>)>>) {
        let value = value.const_cast();
        Constructor::construct(
            field_ptr!(this, value),
            (((value).clone()).bind_lvalue_const(),),
        );
        field!(this, child)
            .write(Ptr::<__gnu_pbds_detail___heap_node_std_pair_long__int__>::null());
        field!(this, sibling)
            .write(Ptr::<__gnu_pbds_detail___heap_node_std_pair_long__int__>::null());
        field!(this, previous)
            .write(Ptr::<__gnu_pbds_detail___heap_node_std_pair_long__int__>::null());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct __gnu_pbds_detail___heap_iterator_int_ {
    #[offset(0)]
    #[byte_size(8)]
    node_: Ptr<__gnu_pbds_detail___heap_node_int_>,
}
impl __gnu_pbds_detail___heap_iterator_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut node: Ptr<__gnu_pbds_detail___heap_node_int_>) {
        field!(this, node_).write((node).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(field!(this, node_).cloned(), value));
    }
    pub fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<__gnu_pbds_detail___heap_iterator_int_> {
        let this = this.as_pointer();
        if !(field!(field!(this, node_).cloned(), child).cloned()).is_null() {
            field!(this, node_).write(field!(field!(this, node_).cloned(), child).cloned());
            return LvalueRef::bind((this).clone());
        }
        'loop_: while !(!(field!(field!(this, node_).cloned(), sibling).cloned()).is_null()) {
            'loop_: while (!(field!(field!(this, node_).cloned(), previous).cloned()).is_null())
                && ({
                    field!(
                        field!(field!(this, node_).cloned(), previous).cloned(),
                        child
                    )
                    .cloned()
                } != { field!(this, node_).cloned() })
            {
                field!(this, node_).write(field!(field!(this, node_).cloned(), previous).cloned());
            }
            field!(this, node_).write(field!(field!(this, node_).cloned(), previous).cloned());
            if !(!(field!(this, node_).cloned()).is_null()) {
                return LvalueRef::bind((this).clone());
            }
        }
        field!(this, node_).write(field!(field!(this, node_).cloned(), sibling).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<__gnu_pbds_detail___heap_iterator_int_>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return { field!(this, node_).cloned() } != { field!(other, node_).cloned() };
    }
    pub fn __node(this: LvalueRef<Const<Self>>) -> Ptr<__gnu_pbds_detail___heap_node_int_> {
        let this = this.const_cast();
        return field!(this, node_).cloned();
    }
}
impl IteratorTraits for __gnu_pbds_detail___heap_iterator_int_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for __gnu_pbds_detail___heap_iterator_int_ {
    fn default() -> Self {
        {
            __gnu_pbds_detail___heap_iterator_int_ {
                node_: Ptr::<__gnu_pbds_detail___heap_node_int_>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct __gnu_pbds_detail___heap_iterator_std_pair_long__int__ {
    #[offset(0)]
    #[byte_size(8)]
    node_: Ptr<__gnu_pbds_detail___heap_node_std_pair_long__int__>,
}
impl __gnu_pbds_detail___heap_iterator_std_pair_long__int__ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut node: Ptr<__gnu_pbds_detail___heap_node_std_pair_long__int__>,
    ) {
        field!(this, node_).write((node).clone());
    }
}
impl IteratorTraits for __gnu_pbds_detail___heap_iterator_std_pair_long__int__ {
    type DifferenceType = isize;
    type ValueType = (Value<i64>, Value<i32>);
    type Pointer = Ptr<(Value<i64>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i64>, Value<i32>)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
#[byte_size(24)]
pub struct __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__
{
    #[offset(0)]
    #[byte_size(8)]
    root_: Ptr<__gnu_pbds_detail___heap_node_int_>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl
    __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__
{
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, size_).read() == 0_usize;
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> __gnu_pbds_detail___heap_iterator_int_ {
        let this = this.const_cast();
        return {
            let __v: Value<__gnu_pbds_detail___heap_iterator_int_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            __gnu_pbds_detail___heap_iterator_int_::constructor_2(
                __v.as_pointer(),
                field!(this, root_).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> __gnu_pbds_detail___heap_iterator_int_ {
        let this = this.const_cast();
        return <__gnu_pbds_detail___heap_iterator_int_>::default();
    }
    pub fn top(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(field!(this, root_).cloned(), value));
    }
    pub fn push(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> __gnu_pbds_detail___heap_iterator_int_ {
        let this = this.as_pointer();
        let value = value.const_cast();
        let mut node: Ptr<__gnu_pbds_detail___heap_node_int_> = {
            let __p =
                Ptr::alloc(<__gnu_pbds_detail___heap_node_int_ as ZeroInitialization>::zero_init());
            __gnu_pbds_detail___heap_node_int_::constructor_1(
                __p.clone(),
                LvalueRef::bind((value).clone()),
            );
            __p
        };
        let __rhs = {
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::merge ( LvalueRef::bind(this.clone()) , field!(this , root_).cloned() , (node ).clone() , )
        };
        field!(this, root_).write(__rhs);
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return {
            let __v: Value<__gnu_pbds_detail___heap_iterator_int_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            __gnu_pbds_detail___heap_iterator_int_::constructor_2(__v.as_pointer(), (node).clone());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn pop(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut old: Ptr<__gnu_pbds_detail___heap_node_int_> = field!(this, root_).cloned();
        let __rhs = {
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::merge_siblings ( LvalueRef::bind(this.clone()) , field!(old , child).cloned() , )
        };
        field!(this, root_).write(__rhs);
        old.delete();
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
    }
    pub fn modify(
        this: LvalueRef<Self>,
        it: __gnu_pbds_detail___heap_iterator_int_,
        value: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_pointer();
        let value = value.const_cast();
        let it: Value<__gnu_pbds_detail___heap_iterator_int_> = Rc::new(RefCell::new(it));
        let mut node: Ptr<__gnu_pbds_detail___heap_node_int_> =
            { __gnu_pbds_detail___heap_iterator_int_::__node(LvalueRef::bind(it.as_pointer())) };
        {
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::take_out ( LvalueRef::bind(this.clone()) , (node ).clone() , )
        };
        field!(node, value).write(value.read());
        let __rhs = {
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::merge ( LvalueRef::bind(this.clone()) , field!(this , root_).cloned() , (node ).clone() , )
        };
        field!(this, root_).write(__rhs);
    }
    pub fn erase(this: LvalueRef<Self>, it: __gnu_pbds_detail___heap_iterator_int_) {
        let this = this.as_pointer();
        let it: Value<__gnu_pbds_detail___heap_iterator_int_> = Rc::new(RefCell::new(it));
        {
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::take_out ( LvalueRef::bind(this.clone()) ,   { __gnu_pbds_detail___heap_iterator_int_::__node ( LvalueRef::bind(it .as_pointer() ) , ) }   , )
        };
        ({ __gnu_pbds_detail___heap_iterator_int_::__node(LvalueRef::bind(it.as_pointer())) })
            .delete();
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
    }
    pub fn join(
        this: LvalueRef<Self>,
        other: LvalueRef<__gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__ >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let __rhs = {
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::merge ( LvalueRef::bind(this.clone()) , field!(this , root_).cloned() , field!(other, root_).cloned() , )
        };
        field!(this, root_).write(__rhs);
        field!(this, size_)
            .write({ (field!(this, size_).read()).wrapping_add(field!(other, size_).read()) });
        field!(other, root_).write(Ptr::<__gnu_pbds_detail___heap_node_int_>::null());
        field!(other, size_).write(0_usize);
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while !({
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::empty ( LvalueRef::bind(this.clone()) , )
        }) {
            {
                __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::pop ( LvalueRef::bind(this.clone()) , )
            };
        }
    }
    fn merge(
        this: LvalueRef<Self>,
        mut a: Ptr<__gnu_pbds_detail___heap_node_int_>,
        mut b: Ptr<__gnu_pbds_detail___heap_node_int_>,
    ) -> Ptr<__gnu_pbds_detail___heap_node_int_> {
        let this = this.as_pointer();
        if (!(!(a).is_null())) || (!(!(b).is_null())) {
            return if !(a).is_null() {
                (a).clone()
            } else {
                (b).clone()
            };
        }
        if {
            std_less_int_::operator_call(
                LvalueRef::bind(field_ptr!(this, compare_)),
                LvalueRef::bind(field_ptr!(a, value)),
                LvalueRef::bind(field_ptr!(b, value)),
            )
        } {
            swap(&mut a, &mut b);
        }
        field!(b, sibling).write(field!(a, child).cloned());
        if !(field!(b, sibling).cloned()).is_null() {
            field!(field!(b, sibling).cloned(), previous).write((b).clone());
        }
        field!(b, previous).write((a).clone());
        field!(a, child).write((b).clone());
        return a;
    }
    fn merge_siblings(
        this: LvalueRef<Self>,
        mut first: Ptr<__gnu_pbds_detail___heap_node_int_>,
    ) -> Ptr<__gnu_pbds_detail___heap_node_int_> {
        let this = this.as_pointer();
        let mut pairs: Ptr<__gnu_pbds_detail___heap_node_int_> =
            Ptr::<__gnu_pbds_detail___heap_node_int_>::null();
        'loop_: while !(first).is_null() {
            let mut a: Ptr<__gnu_pbds_detail___heap_node_int_> = (first).clone();
            let mut b: Ptr<__gnu_pbds_detail___heap_node_int_> = field!(a, sibling).cloned();
            first = if !(b).is_null() {
                field!(b, sibling).cloned()
            } else {
                Ptr::<__gnu_pbds_detail___heap_node_int_>::null()
            };
            let __rhs = {
                field!(a, previous).write(Ptr::<__gnu_pbds_detail___heap_node_int_>::null());
                field!(a, previous).cloned()
            };
            field!(a, sibling).write(__rhs);
            if !(b).is_null() {
                let __rhs = {
                    field!(b, previous).write(Ptr::<__gnu_pbds_detail___heap_node_int_>::null());
                    field!(b, previous).cloned()
                };
                field!(b, sibling).write(__rhs);
            }
            let mut merged: Ptr<__gnu_pbds_detail___heap_node_int_> = {
                __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::merge ( LvalueRef::bind(this.clone()) , (a ).clone() , (b ).clone() , )
            };
            field!(merged, sibling).write((pairs).clone());
            pairs = (merged).clone();
        }
        let mut result: Ptr<__gnu_pbds_detail___heap_node_int_> =
            Ptr::<__gnu_pbds_detail___heap_node_int_>::null();
        'loop_: while !(pairs).is_null() {
            let mut next: Ptr<__gnu_pbds_detail___heap_node_int_> = field!(pairs, sibling).cloned();
            field!(pairs, sibling).write(Ptr::<__gnu_pbds_detail___heap_node_int_>::null());
            result = {
                __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::merge ( LvalueRef::bind(this.clone()) , (result ).clone() , (pairs ).clone() , )
            };
            pairs = (next).clone();
        }
        return result;
    }
    fn take_out(this: LvalueRef<Self>, mut node: Ptr<__gnu_pbds_detail___heap_node_int_>) {
        let this = this.as_pointer();
        let mut children: Ptr<__gnu_pbds_detail___heap_node_int_> = {
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::merge_siblings ( LvalueRef::bind(this.clone()) , field!(node , child).cloned() , )
        };
        field!(node, child).write(Ptr::<__gnu_pbds_detail___heap_node_int_>::null());
        if { (node).clone() } == { field!(this, root_).cloned() } {
            field!(this, root_).write((children).clone());
            return;
        }
        if { field!(field!(node, previous).cloned(), child).cloned() } == { (node).clone() } {
            field!(field!(node, previous).cloned(), child).write(field!(node, sibling).cloned());
        } else {
            field!(field!(node, previous).cloned(), sibling).write(field!(node, sibling).cloned());
        }
        if !(field!(node, sibling).cloned()).is_null() {
            field!(field!(node, sibling).cloned(), previous).write(field!(node, previous).cloned());
        }
        let __rhs = {
            field!(node, previous).write(Ptr::<__gnu_pbds_detail___heap_node_int_>::null());
            field!(node, previous).cloned()
        };
        field!(node, sibling).write(__rhs);
        let __rhs = {
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::merge ( LvalueRef::bind(this.clone()) , field!(this , root_).cloned() , (children ).clone() , )
        };
        field!(this, root_).write(__rhs);
    }
}
impl Destructible for __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::clear ( LvalueRef::bind(this.clone()) , ) }   ;
} }
impl Default for __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__ { fn default() -> Self { { __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__ { root_ : Ptr::<__gnu_pbds_detail___heap_node_int_>::null() , size_ : 0_usize , compare_ : <std_less_int_ >::default() , } } } }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
#[byte_size(24)]
pub struct __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__
{
    #[offset(0)]
    #[byte_size(8)]
    root_: Ptr<__gnu_pbds_detail___heap_node_std_pair_long__int__>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_greater_std_pair_long__int__,
}
impl __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return   field!(this , size_).read() == 0_usize   ;
} pub fn top ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<(Value<i64>, Value<i32>) >> { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!(field!(this , root_).cloned() , value) ) ;
} pub fn push ( this: LvalueRef<Self> , value: LvalueRef<Const<(Value<i64>, Value<i32>) >>, ) -> __gnu_pbds_detail___heap_iterator_std_pair_long__int__ { let this = this.as_pointer(); let value = value.const_cast(); let mut node : Ptr< __gnu_pbds_detail___heap_node_std_pair_long__int__ > = { let __p = Ptr::alloc(<__gnu_pbds_detail___heap_node_std_pair_long__int__  as ZeroInitialization>::zero_init()); __gnu_pbds_detail___heap_node_std_pair_long__int__::constructor_1(__p.clone(), LvalueRef::bind((value ).clone() )) ;
__p } ;
;
;
let __rhs =   { __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__::merge ( LvalueRef::bind(this.clone()) , field!(this , root_).cloned() , (node ).clone() , ) }   ;
field!(this , root_) .write( __rhs ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<__gnu_pbds_detail___heap_iterator_std_pair_long__int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); __gnu_pbds_detail___heap_iterator_std_pair_long__int__::constructor_2(__v.as_pointer(), (node ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn pop ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut old : Ptr< __gnu_pbds_detail___heap_node_std_pair_long__int__ > = field!(this , root_).cloned() ;
;
;
let __rhs =   { __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__::merge_siblings ( LvalueRef::bind(this.clone()) , field!(old , child).cloned() , ) }   ;
field!(this , root_) .write( __rhs ) ;
old .delete() ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); 'loop_: while ! (   { __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__::empty ( LvalueRef::bind(this.clone()) , ) }   ) {   { __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__::pop ( LvalueRef::bind(this.clone()) , ) }   ;
} } fn merge ( this: LvalueRef<Self> , mut a : Ptr< __gnu_pbds_detail___heap_node_std_pair_long__int__ > , mut b : Ptr< __gnu_pbds_detail___heap_node_std_pair_long__int__ > , ) -> Ptr< __gnu_pbds_detail___heap_node_std_pair_long__int__ > { let this = this.as_pointer(); if ( ! ( ! ( a ).is_null() ) ) || ( ! ( ! ( b ).is_null() ) ) { return if ! ( a ).is_null() { (a ).clone() } else { (b ).clone() } ;
} if   { std_greater_std_pair_long__int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( field_ptr!(a , value) ) , LvalueRef ::bind ( field_ptr!(b , value) ) , ) }   { swap( &mut a  ,  &mut b  ) ;
} field!(b , sibling) .write( field!(a , child).cloned() ) ;
if ! ( field!(b , sibling).cloned() ).is_null() { field!(field!(b , sibling).cloned() , previous) .write( (b ).clone() ) ;
} field!(b , previous) .write( (a ).clone() ) ;
field!(a , child) .write( (b ).clone() ) ;
return a ;
} fn merge_siblings ( this: LvalueRef<Self> , mut first : Ptr< __gnu_pbds_detail___heap_node_std_pair_long__int__ > , ) -> Ptr< __gnu_pbds_detail___heap_node_std_pair_long__int__ > { let this = this.as_pointer(); let mut pairs : Ptr< __gnu_pbds_detail___heap_node_std_pair_long__int__ > = Ptr::<__gnu_pbds_detail___heap_node_std_pair_long__int__>::null() ;
;
;
'loop_: while ! ( first ).is_null() { let mut a : Ptr< __gnu_pbds_detail___heap_node_std_pair_long__int__ > = (first ).clone() ;
;
;
let mut b : Ptr< __gnu_pbds_detail___heap_node_std_pair_long__int__ > = field!(a , sibling).cloned() ;
;
;
first = if ! ( b ).is_null() { field!(b , sibling).cloned() } else { Ptr::<__gnu_pbds_detail___heap_node_std_pair_long__int__>::null() } ;
let __rhs = { field!(a , previous) .write( Ptr::<__gnu_pbds_detail___heap_node_std_pair_long__int__>::null() ) ;
field!(a , previous).cloned() } ;
field!(a , sibling) .write( __rhs ) ;
if ! ( b ).is_null() { let __rhs = { field!(b , previous) .write( Ptr::<__gnu_pbds_detail___heap_node_std_pair_long__int__>::null() ) ;
field!(b , previous).cloned() } ;
field!(b , sibling) .write( __rhs ) ;
} let mut merged : Ptr< __gnu_pbds_detail___heap_node_std_pair_long__int__ > =   { __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__::merge ( LvalueRef::bind(this.clone()) , (a ).clone() , (b ).clone() , ) }   ;
;
;
field!(merged , sibling) .write( (pairs ).clone() ) ;
pairs = (merged ).clone() ;
} let mut result : Ptr< __gnu_pbds_detail___heap_node_std_pair_long__int__ > = Ptr::<__gnu_pbds_detail___heap_node_std_pair_long__int__>::null() ;
;
;
'loop_: while ! ( pairs ).is_null() { let mut next : Ptr< __gnu_pbds_detail___heap_node_std_pair_long__int__ > = field!(pairs , sibling).cloned() ;
;
;
field!(pairs , sibling) .write( Ptr::<__gnu_pbds_detail___heap_node_std_pair_long__int__>::null() ) ;
result =   { __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__::merge ( LvalueRef::bind(this.clone()) , (result ).clone() , (pairs ).clone() , ) }   ;
pairs = (next ).clone() ;
} return result ;
} }
impl Destructible for __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__::clear ( LvalueRef::bind(this.clone()) , ) }   ;
} }
impl Default for __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__ { fn default() -> Self { { __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__ { root_ : Ptr::<__gnu_pbds_detail___heap_node_std_pair_long__int__>::null() , size_ : 0_usize , compare_ : <std_greater_std_pair_long__int__ >::default() , } } } }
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
        field!(this, value).write(args.read());
    }
}
impl std___cpp2rust_tree_node_int_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write(args.read());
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
pub fn __cpp2rust_tree_next_56(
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
pub fn __cpp2rust_tree_previous_57(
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
pub fn __cpp2rust_tree_replace_58(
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
pub fn __cpp2rust_tree_rotate_left_59(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
    field!(link, right).write(field!(up, left).cloned());
    if !((field!(up, left).cloned()).is_null()) {
        field!(field!(up, left).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_58((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_60(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, left).cloned();
    field!(link, left).write(field!(up, right).cloned());
    if !((field!(up, right).cloned()).is_null()) {
        field!(field!(up, right).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_58((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_61(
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
                    __cpp2rust_tree_rotate_left_59((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_right_60((header).clone(), (grandparent).clone())
            };
        } else {
            if { (link).clone() } == { field!(parent, left).cloned() } {
                {
                    __cpp2rust_tree_rotate_right_60((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_left_59((header).clone(), (grandparent).clone())
            };
        }
    }
    field!(field!(header, parent).cloned(), red).write(false);
}
pub fn __cpp2rust_tree_is_black_62(mut link: Ptr<std___cpp2rust_tree_link>) -> bool {
    return ((link).is_null()) || (!(field!(link, red).read()));
}
pub fn __cpp2rust_tree_erase_63(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    if { (link).clone() } == { field!(header, left).cloned() } {
        let __rhs = if { field!(header, left).cloned() } == { field!(header, right).cloned() } {
            (header).clone()
        } else {
            { __cpp2rust_tree_next_56((link).clone()) }
        };
        field!(header, left).write(__rhs);
        if { field!(header, left).cloned() } == { (header).clone() } {
            field!(header, right).write((header).clone());
        }
    } else if { (link).clone() } == { field!(header, right).cloned() } {
        let __rhs = { __cpp2rust_tree_previous_57((link).clone()) };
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
            __cpp2rust_tree_replace_58((header).clone(), (link).clone(), (child).clone())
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
                __cpp2rust_tree_replace_58((header).clone(), (next).clone(), (child).clone())
            };
            field!(next, right).write(field!(link, right).cloned());
            field!(field!(next, right).cloned(), parent).write((next).clone());
        }
        ({ __cpp2rust_tree_replace_58((header).clone(), (link).clone(), (next).clone()) });
        field!(next, left).write(field!(link, left).cloned());
        field!(field!(next, left).cloned(), parent).write((next).clone());
        field!(next, red).write(field!(link, red).read());
    }
    if !(was_black) {
        return;
    }
    'loop_: while ({ (child).clone() } != { field!(header, parent).cloned() })
        && ({ __cpp2rust_tree_is_black_62((child).clone()) })
    {
        if { (child).clone() } == { field!(parent, left).cloned() } {
            let mut sibling: Ptr<std___cpp2rust_tree_link> = field!(parent, right).cloned();
            if field!(sibling, red).read() {
                field!(sibling, red).write(false);
                field!(parent, red).write(true);
                {
                    __cpp2rust_tree_rotate_left_59((header).clone(), (parent).clone())
                };
                sibling = field!(parent, right).cloned();
            }
            if ({ __cpp2rust_tree_is_black_62(field!(sibling, left).cloned()) })
                && ({ __cpp2rust_tree_is_black_62(field!(sibling, right).cloned()) })
            {
                field!(sibling, red).write(true);
                child = (parent).clone();
                parent = field!(parent, parent).cloned();
                continue 'loop_;
            }
            if { __cpp2rust_tree_is_black_62(field!(sibling, right).cloned()) } {
                field!(field!(sibling, left).cloned(), red).write(false);
                field!(sibling, red).write(true);
                {
                    __cpp2rust_tree_rotate_right_60((header).clone(), (sibling).clone())
                };
                sibling = field!(parent, right).cloned();
            }
            field!(sibling, red).write(field!(parent, red).read());
            field!(parent, red).write(false);
            field!(field!(sibling, right).cloned(), red).write(false);
            {
                __cpp2rust_tree_rotate_left_59((header).clone(), (parent).clone())
            };
        } else {
            let mut sibling: Ptr<std___cpp2rust_tree_link> = field!(parent, left).cloned();
            if field!(sibling, red).read() {
                field!(sibling, red).write(false);
                field!(parent, red).write(true);
                {
                    __cpp2rust_tree_rotate_right_60((header).clone(), (parent).clone())
                };
                sibling = field!(parent, left).cloned();
            }
            if ({ __cpp2rust_tree_is_black_62(field!(sibling, left).cloned()) })
                && ({ __cpp2rust_tree_is_black_62(field!(sibling, right).cloned()) })
            {
                field!(sibling, red).write(true);
                child = (parent).clone();
                parent = field!(parent, parent).cloned();
                continue 'loop_;
            }
            if { __cpp2rust_tree_is_black_62(field!(sibling, left).cloned()) } {
                field!(field!(sibling, right).cloned(), red).write(false);
                field!(sibling, red).write(true);
                {
                    __cpp2rust_tree_rotate_left_59((header).clone(), (sibling).clone())
                };
                sibling = field!(parent, left).cloned();
            }
            field!(sibling, red).write(field!(parent, red).read());
            field!(parent, red).write(false);
            field!(field!(sibling, left).cloned(), red).write(false);
            {
                __cpp2rust_tree_rotate_right_60((header).clone(), (parent).clone())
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
            (field!(this, __link_).cloned()).map_non_null(|__p| __p
                .derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(
                    std___cpp2rust_tree_node_int_,
                    __base
                ))),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_int__true_> {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_56(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_int__true_ = (*this.upgrade().deref()).clone();
        let __rhs = { __cpp2rust_tree_next_56(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
    pub fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_int__true_> {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_previous_57(field!(this, __link_).cloned()) };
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
pub fn operator_eq_64(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_ne_65(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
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
impl std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_17 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn rbegin_24 ( this: LvalueRef<Self> , ) -> std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ { let this = this.as_pointer(); return { let __v: Value<std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return   field!(this , size_).read() == 0_usize   ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn insert_37 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > , value: LvalueRef<Const<i32 >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() ,   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_77_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn erase_47 ( this: LvalueRef<Self> , mut position : std___cpp2rust_tree_iterator_int__true_ , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let mut next : Ptr< std___cpp2rust_tree_link > =   { __cpp2rust_tree_next_56 ( (position . __link_ ).clone() , ) }   ;
;
;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__detach ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , ) }   , ) }   ;
return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), (next ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_48 ( this: LvalueRef<Self> , first : std___cpp2rust_tree_iterator_int__true_ , last : std___cpp2rust_tree_iterator_int__true_ , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let first : Value<std___cpp2rust_tree_iterator_int__true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_tree_iterator_int__true_ >  = Rc::new(RefCell::new(last)) ;
if { temporary!(__tmp_26: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_27: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(   { temporary!(__tmp_26 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(this.clone()) , ) }   ))); operator_eq_64 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( __tmp_26.as_pointer() ) , ) }   ) && (   { temporary!(__tmp_27 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))); operator_eq_64 ( LvalueRef ::bind ( last .as_pointer() ) , LvalueRef ::bind ( __tmp_27.as_pointer() ) , ) }   ) } {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
return   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ;
} 'loop_: while   { operator_ne_65 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) }   { MoveAssignable::move_assign((first .as_pointer() ).bind_lvalue(), ((Rc::new(RefCell::new(  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::erase_47 ( LvalueRef::bind(this.clone()) , { ( *first.borrow()  ).clone()  } , ) }   ))).as_pointer()).bind_rvalue()).as_pointer() ;
} return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), { (*last.borrow()) . __link_ .clone() } ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_49 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = this.as_pointer(); let key = key.const_cast(); object!(range,  (Value<std___cpp2rust_tree_iterator_int__true_>, Value<std___cpp2rust_tree_iterator_int__true_>)  , |range| ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::equal_range_64 ( LvalueRef::bind(this.clone()) , range.clone() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ); ;
;
let mut old_size : usize = field!(this , size_).read() ;
;
;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::erase_48 ( LvalueRef::bind(this.clone()) , { ( *( *range.borrow()  ).0.borrow()  ).clone()  } , { ( *( *range.borrow()  ).1.borrow()  ).clone()  } , ) }   ;
return ( old_size ) . wrapping_sub ( field!(this , size_).read() ) ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__lower_bound_81_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn upper_bound_62 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__upper_bound_82_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn equal_range_64 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_int__true_>, Value<std___cpp2rust_tree_iterator_int__true_>) > , key: LvalueRef<Const<i32 >>, ) { let this = this.as_pointer(); let key = key.const_cast(); __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new(   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::upper_bound_62 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }    ))) ) ;
return ;
;
} pub fn __detach ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_node_int_ > { let this = this.as_pointer();   { __cpp2rust_tree_erase_63 ( field!(this , header_).cloned() , (link ).clone() , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) { let this = this.const_cast();   { __cpp2rust_delete_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_20 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_28: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_28 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_65 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_28.as_pointer() ) , ) }   } { 'for_body: {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_hint ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ,   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_77_int ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} std___cpp2rust_tree_iterator_int__true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , value) ) , ) }   ).const_cast() ) ;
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
left =   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_57 ( (parent ).clone() , ) }   ;
} return if   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_61 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_int__true_ =   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_int__true_ , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); { return { temporary!(__tmp_29: Value<(Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_29,   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_29.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_77_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} fn __new_77_const_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_node_int_ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_int ( this: LvalueRef<Const<Self>> , args: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_int_ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} fn __upper_bound_82_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_29 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_23 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_26 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_set_int__std_less_int___std_allocator_int__ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ , }
impl std_set_int__std_less_int___std_allocator_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_1(field_ptr!(this, __base)) ;
    }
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
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let t : Value<__gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ > = Rc::new(RefCell::new(<__gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ >::default() )) ;
    let _dtor_t = DestroyGuard::new(&t);
    object!(
        s,
        std_set_int__std_less_int___std_allocator_int__::constructor_1()
    );
    let x: Value<u32> = Rc::new(RefCell::new(12345_u32));
    let rnd: Value<FnPtr<fn() -> u32>> = Rc::new(RefCell::new(lambda!(
        {
            let x: Ptr<u32> = x.as_pointer();
        },
        || -> u32 {
            return {
                x.write(((x.read()).wrapping_mul(1103515245_u32)).wrapping_add(12345_u32));
                ((x.read()) >> 16).wrapping_rem(500_u32)
            };
        }
    )));
    let mut same: bool = true;
    {
        let mut i: i32 = 0;
        'loop_: while i < 5000 {
            'for_body: {
                let v: Value<i32> = Rc::new(RefCell::new(({ (*rnd.borrow()).call() }) as i32));
                if ({ (*rnd.borrow()).call() }).wrapping_rem(3_u32) != 0 {
                    {
                        temporary!(__tmp_30: Value<(Value<__gnu_pbds_detail___tree_iterator_int__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_31: Value<(Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        same = {
                            ( ( same as i32 ) & ( (   ( (  *( *temporary!(__tmp_30,   { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::insert ( LvalueRef::bind(t .as_pointer() ) , __tmp_30.as_pointer() , LvalueRef ::bind ( v .as_pointer() ) , ) }   ) .upgrade().deref()  ).1.borrow()  ) as i32 ) == ( (  *( *temporary!(__tmp_31,   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_37 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , __tmp_31.as_pointer() , LvalueRef ::bind ( v .as_pointer() ) , ) }   ) .upgrade().deref()  ).1.borrow()  ) as i32 )   ) as i32 ) ) != 0
                        }
                    };
                } else {
                    same = {
                        ((same as i32)
                            & (((({
                                __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::erase_34 ( LvalueRef::bind(t .as_pointer() ) , LvalueRef ::bind ( v .as_pointer() ) , )
                            }) as i32)
                                == ((({
                                    std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::erase_49 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , LvalueRef ::bind ( v .as_pointer() ) , )
                                }) != 0_usize) as i32)) as i32))
                            != 0
                    };
                }
                same = {
                    ((same as i32)
                        & (((({
                            __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::size ( LvalueRef::bind(t .as_pointer() ) , )
                        }) == ({
                            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::size ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , )
                        })) && (({
                            __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::order_of_key ( LvalueRef::bind(t .as_pointer() ) , LvalueRef ::bind ( v .as_pointer() ) , )
                        }) == (({
                            distance_66(
                                {
                                    std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , )
                                },
                                {
                                    std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , LvalueRef ::bind ( v .as_pointer() ) , )
                                },
                            )
                        }) as usize))) as i32))
                        != 0
                };
                if !({
                    std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::empty ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , )
                }) {
                    let mut k : usize = (   ( { (*rnd.borrow()) .call ( ) } ) as usize   ) . wrapping_rem (   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::size ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , ) }   ) ;
                    {
                        temporary!(__tmp_32: Value<__gnu_pbds_detail___tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_33: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        same = {
                            ( ( same as i32 ) & ( (   ((  { __gnu_pbds_detail___tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_32 = Rc::new(RefCell::new(  { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::find_by_order_29 ( LvalueRef::bind(t .as_pointer() ) , k , ) }   )))) , ) }   ).const_cast().read()) == ((  { std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_33 = Rc::new(RefCell::new(  { next_67 (   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , ) }   ,   k as isize   , ) }   )))) , ) }   ).const_cast().read())   ) as i32 ) ) != 0
                        }
                    };
                }
                let lb: Value<__gnu_pbds_detail___tree_iterator_int__true_> = Rc::new(
                    RefCell::new({
                        __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::lower_bound_25 ( LvalueRef::bind(t .as_pointer() ) , LvalueRef ::bind ( v .as_pointer() ) , )
                    }),
                );
                let sl: Value<std___cpp2rust_tree_iterator_int__true_> = Rc::new(RefCell::new({
                    std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , LvalueRef ::bind ( v .as_pointer() ) , )
                }));
                {
                    temporary!(__tmp_34: Value<__gnu_pbds_detail___tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_35: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_36: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    same = {
                        ((same as i32)
                            & ((((({
                                temporary!(
                                    __tmp_34 = Rc::new(RefCell::new({
                                        __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::end_17 ( LvalueRef::bind(t .as_pointer() ) , )
                                    }))
                                );
                                operator_eq_52(
                                    LvalueRef::bind(lb.as_pointer()),
                                    LvalueRef::bind(__tmp_34.as_pointer()),
                                )
                            }) as i32)
                                == (({
                                    temporary!(
                                        __tmp_35 = Rc::new(RefCell::new({
                                            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , )
                                        }))
                                    );
                                    operator_eq_64(
                                        LvalueRef::bind(sl.as_pointer()),
                                        LvalueRef::bind(__tmp_35.as_pointer()),
                                    )
                                }) as i32))
                                && (({
                                    temporary!(
                                        __tmp_36 = Rc::new(RefCell::new({
                                            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , )
                                        }))
                                    );
                                    operator_eq_64(
                                        LvalueRef::bind(sl.as_pointer()),
                                        LvalueRef::bind(__tmp_36.as_pointer()),
                                    )
                                }) || ((({
                                    __gnu_pbds_detail___tree_iterator_int__true_::operator_deref(
                                        LvalueRef::bind(lb.as_pointer()),
                                    )
                                })
                                .const_cast()
                                .read())
                                    == (({
                                        std___cpp2rust_tree_iterator_int__true_::operator_deref(
                                            LvalueRef::bind(sl.as_pointer()),
                                        )
                                    })
                                    .const_cast()
                                    .read())))) as i32))
                            != 0
                    }
                };
            }
            i.prefix_inc();
        }
    }
    let si: Value<std___cpp2rust_tree_iterator_int__true_> = Rc::new(RefCell::new({
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , )
    }));
    {
        let __begin1: Value<__gnu_pbds_detail___tree_iterator_int__true_> = Rc::new(RefCell::new(
            {
                __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::begin_15 ( LvalueRef::bind(t .as_pointer() ) , )
            },
        ));
        let __end1: Value<__gnu_pbds_detail___tree_iterator_int__true_> = Rc::new(RefCell::new({
            __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::end_17 ( LvalueRef::bind(t .as_pointer() ) , )
        }));
        'loop_: while {
            operator_ne_1(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        } {
            'for_body: {
                let mut v: i32 = ({
                    __gnu_pbds_detail___tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                        __begin1.as_pointer(),
                    ))
                })
                .const_cast()
                .read();
                {
                    temporary!(__tmp_37: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    same = {
                        ( ( same as i32 ) & ( (   v == ((  { std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_37 = Rc::new(RefCell::new(  { std___cpp2rust_tree_iterator_int__true_ :: operator_post_inc_7 ( LvalueRef::bind(si .as_pointer() ) , 0 , ) }   )))) , ) }   ).const_cast().read())   ) as i32 ) ) != 0
                    }
                };
            }
            __gnu_pbds_detail___tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                __begin1.as_pointer(),
            ));
        }
    }
    let ri: Value<std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__> = Rc::new(
        RefCell::new({
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::rbegin_24 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , )
        }),
    );
    {
        let it: Value<std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__> = Rc::new(
            RefCell::new({
                __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::rbegin_19 ( LvalueRef::bind(t .as_pointer() ) , )
            }),
        );
        'loop_: while {
            temporary!(__tmp_38: Value<std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_38 = Rc::new(RefCell::new({
                        __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::rend_21 ( LvalueRef::bind(t .as_pointer() ) , )
                    }))
                );
                operator_ne_0(
                    LvalueRef::bind(it.as_pointer()),
                    LvalueRef::bind(__tmp_38.as_pointer()),
                )
            }
        } {
            'for_body: {
                {
                    temporary!(__tmp_39: Value<std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    same = {
                        ( ( same as i32 ) & ( (   ((  { std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__ :: operator_deref ( LvalueRef::bind(it .as_pointer() ) , ) }   ).const_cast().read()) == ((  { std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_39 = Rc::new(RefCell::new(  { std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ :: operator_post_inc_9 ( LvalueRef::bind(ri .as_pointer() ) , 0 , ) }   )))) , ) }   ).const_cast().read())   ) as i32 ) ) != 0
                    }
                };
            }
            std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__::operator_inc_8(
                LvalueRef::bind(it.as_pointer()),
            );
        }
    }
    {
        temporary!(__tmp_40: Value<__gnu_pbds_detail___tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_41: Value<__gnu_pbds_detail___tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %zu %d\n",
            same as i32,
            {
                __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::size ( LvalueRef::bind(t .as_pointer() ) , )
            },
            ({
                temporary!(
                    __tmp_40 = Rc::new(RefCell::new({
                        __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::find_by_order_29 ( LvalueRef::bind(t .as_pointer() ) ,   { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::size ( LvalueRef::bind(t .as_pointer() ) , ) }   , )
                    }))
                );
                temporary!(
                    __tmp_41 = Rc::new(RefCell::new({
                        __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::end_17 ( LvalueRef::bind(t .as_pointer() ) , )
                    }))
                );
                operator_eq_52(
                    LvalueRef::bind(__tmp_40.as_pointer()),
                    LvalueRef::bind(__tmp_41.as_pointer()),
                )
            }) as i32
        )
    };
    let m : Value<__gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ > = Rc::new(RefCell::new(<__gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ >::default() )) ;
    let _dtor_m = DestroyGuard::new(&m);
    {
        temporary!(__tmp_42: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (  { temporary!(__tmp_42 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ :: operator_index ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( __tmp_42.as_pointer() ) , ) }   ).as_pointer() .write( 1 )
    };
    {
        temporary!(__tmp_43: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            (  { temporary!(__tmp_43 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"b" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ :: operator_index ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( __tmp_43.as_pointer() ) , ) }   ).as_pointer().with_mut(|__v| *__v = *__v + 2 )
        }
    };
    {
        temporary!(__tmp_44: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_44 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"c")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ :: operator_index ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( __tmp_44.as_pointer() ) , )
        }
    };
    {
        temporary!(__tmp_45: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (  { temporary!(__tmp_45 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"b" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ :: operator_index ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( __tmp_45.as_pointer() ) , ) }   ).as_pointer() .with_mut(|__v| __v. postfix_inc ())
    };
    {
        let __begin1: Value<
            __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_,
        > = Rc::new(RefCell::new({
            __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::begin_15 ( LvalueRef::bind(m .as_pointer() ) , )
        }));
        let __end1: Value<
            __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_,
        > = Rc::new(RefCell::new({
            __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::end_17 ( LvalueRef::bind(m .as_pointer() ) , )
        }));
        'loop_: while {
            operator_ne_54(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        } {
            'for_body: {
                let p : Ptr< (Value<Vec<i8>>, Value<i32>) > = (  { __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) }   ).as_pointer() ;
                printf!(
                    b"%s=%d ",
                    { (*p.upgrade().deref()).0.decay() },
                    *(*p.upgrade().deref()).1.borrow()
                );
            }
            __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_inc_6 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    {
        temporary!(__tmp_46: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_48: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_47: Value<__gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_49: Value<__gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%zu %d\n",
            {
                temporary!(
                    __tmp_46 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::order_of_key ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( __tmp_46.as_pointer() ) , )
            },
            ({
                temporary!(
                    __tmp_47 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_48 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"zz")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        );
                        __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::find_23 ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( __tmp_48.as_pointer() ) , )
                    }))
                );
                temporary!(
                    __tmp_49 = Rc::new(RefCell::new({
                        __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::end_17 ( LvalueRef::bind(m .as_pointer() ) , )
                    }))
                );
                operator_eq_53(
                    LvalueRef::bind(__tmp_47.as_pointer()),
                    LvalueRef::bind(__tmp_49.as_pointer()),
                )
            }) as i32
        )
    };
    object!(copy, __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::constructor_5(LvalueRef::bind(m .as_pointer() )));
    {
        temporary!(__tmp_50: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (  { temporary!(__tmp_50 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"d" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ :: operator_index ( LvalueRef::bind(copy .as_pointer() ) , LvalueRef ::bind ( __tmp_50.as_pointer() ) , ) }   ).as_pointer() .write( 4 )
    };
    {
        __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::swap ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( copy .as_pointer() ) , )
    };
    {
        temporary!(__tmp_51: Value<__gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%zu %zu %s\n" ,   { __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::size ( LvalueRef::bind(m .as_pointer() ) , ) }   ,   { __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::size ( LvalueRef::bind(copy .as_pointer() ) , ) }   ,  (  * ( { __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_51 = Rc::new(RefCell::new(  { __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::begin_15 ( LvalueRef::bind(m .as_pointer() ) , ) }   )))) , ) } ) .upgrade().deref()   ).0 .decay()   )
    };
    let ms : Value<__gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ > = Rc::new(RefCell::new(<__gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ >::default() )) ;
    let _dtor_ms = DestroyGuard::new(&ms);
    {
        temporary!(__tmp_52: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<__gnu_pbds_detail___tree_iterator_std_pair_int__int___true_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(
                    __tmp_52 = Rc::new(RefCell::new((
                        Rc::new(RefCell::new(3)),
                        Rc::new(RefCell::new(0))
                    )))
                );
                __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::insert ( LvalueRef::bind(ms .as_pointer() ) , __v.as_pointer() , LvalueRef ::bind ( __tmp_52.as_pointer() ) , )
            };
        }
    };
    {
        temporary!(__tmp_53: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<__gnu_pbds_detail___tree_iterator_std_pair_int__int___true_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(
                    __tmp_53 = Rc::new(RefCell::new((
                        Rc::new(RefCell::new(3)),
                        Rc::new(RefCell::new(1))
                    )))
                );
                __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::insert ( LvalueRef::bind(ms .as_pointer() ) , __v.as_pointer() , LvalueRef ::bind ( __tmp_53.as_pointer() ) , )
            };
        }
    };
    {
        temporary!(__tmp_54: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<__gnu_pbds_detail___tree_iterator_std_pair_int__int___true_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(
                    __tmp_54 = Rc::new(RefCell::new((
                        Rc::new(RefCell::new(1)),
                        Rc::new(RefCell::new(2))
                    )))
                );
                __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::insert ( LvalueRef::bind(ms .as_pointer() ) , __v.as_pointer() , LvalueRef ::bind ( __tmp_54.as_pointer() ) , )
            };
        }
    };
    {
        temporary!(__tmp_55: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(b"%zu\n", {
            temporary!(
                __tmp_55 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new(3)),
                    Rc::new(RefCell::new(1))
                )))
            );
            __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::order_of_key ( LvalueRef::bind(ms .as_pointer() ) , LvalueRef ::bind ( __tmp_55.as_pointer() ) , )
        })
    };
    let lo : Value<__gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ > = Rc::new(RefCell::new(<__gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ >::default() )) ;
    let _dtor_lo = DestroyGuard::new(&lo);
    let hi : Value<__gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ > = Rc::new(RefCell::new(<__gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ >::default() )) ;
    let _dtor_hi = DestroyGuard::new(&hi);
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while (*i.borrow()) < 10 {
            'for_body: {
                {
                    let __v: Value<(
                        Value<__gnu_pbds_detail___tree_iterator_int__true_>,
                        Value<bool>,
                    )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::insert ( LvalueRef::bind(lo .as_pointer() ) , __v.as_pointer() , LvalueRef ::bind ( i .as_pointer() ) , )
                    };
                };
            }
            (*i.borrow_mut()).prefix_inc();
        }
    }
    {
        temporary!(__tmp_56: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_56 = Rc::new(RefCell::new(6)));
            __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::split ( LvalueRef::bind(lo .as_pointer() ) , LvalueRef ::bind ( __tmp_56.as_pointer() ) , LvalueRef ::bind ( hi .as_pointer() ) , )
        }
    };
    {
        temporary!(__tmp_57: Value<__gnu_pbds_detail___tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%zu %zu %d\n" ,   { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::size ( LvalueRef::bind(lo .as_pointer() ) , ) }   ,   { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::size ( LvalueRef::bind(hi .as_pointer() ) , ) }   ,  (  { __gnu_pbds_detail___tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_57 = Rc::new(RefCell::new(  { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::begin_15 ( LvalueRef::bind(hi .as_pointer() ) , ) }   )))) , ) }   ).const_cast().read()  )
    };
    {
        __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::join ( LvalueRef::bind(lo .as_pointer() ) , LvalueRef ::bind ( hi .as_pointer() ) , )
    };
    printf!(
        b"%zu %zu\n",
        {
            __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::size ( LvalueRef::bind(lo .as_pointer() ) , )
        },
        {
            __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::size ( LvalueRef::bind(hi .as_pointer() ) , )
        }
    );
    let q : Value<__gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__ > = Rc::new(RefCell::new(<__gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__ >::default() )) ;
    let _dtor_q = DestroyGuard::new(&q);
    let r : Value<__gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__ > = Rc::new(RefCell::new(<__gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__ >::default() )) ;
    let _dtor_r = DestroyGuard::new(&r);
    let mut it: __gnu_pbds_detail___heap_iterator_int_ = {
        temporary!(__tmp_58: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_58 = Rc::new(RefCell::new(5)));
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::push ( LvalueRef::bind(q .as_pointer() ) , LvalueRef ::bind ( __tmp_58.as_pointer() ) , )
        }
    };
    {
        temporary!(__tmp_59: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_59 = Rc::new(RefCell::new(9)));
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::push ( LvalueRef::bind(q .as_pointer() ) , LvalueRef ::bind ( __tmp_59.as_pointer() ) , )
        }
    };
    {
        temporary!(__tmp_60: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_60 = Rc::new(RefCell::new(7)));
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::push ( LvalueRef::bind(q .as_pointer() ) , LvalueRef ::bind ( __tmp_60.as_pointer() ) , )
        }
    };
    {
        temporary!(__tmp_61: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_61 = Rc::new(RefCell::new(20)));
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::push ( LvalueRef::bind(r .as_pointer() ) , LvalueRef ::bind ( __tmp_61.as_pointer() ) , )
        }
    };
    {
        temporary!(__tmp_62: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_62 = Rc::new(RefCell::new(30)));
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::modify ( LvalueRef::bind(q .as_pointer() ) , (it ).clone() , LvalueRef ::bind ( __tmp_62.as_pointer() ) , )
        }
    };
    printf!( b"%d\n" ,  (  { __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::top ( LvalueRef::bind(q .as_pointer() ) , ) }   ).const_cast().read()  );
    {
        __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::erase ( LvalueRef::bind(q .as_pointer() ) , (it ).clone() , )
    };
    {
        __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::join ( LvalueRef::bind(q .as_pointer() ) , LvalueRef ::bind ( r .as_pointer() ) , )
    };
    let mut sum: i32 = 0;
    {
        let __begin1: Value<__gnu_pbds_detail___heap_iterator_int_> = Rc::new(RefCell::new({
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::begin ( LvalueRef::bind(q .as_pointer() ) , )
        }));
        let __end1: Value<__gnu_pbds_detail___heap_iterator_int_> = Rc::new(RefCell::new({
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::end ( LvalueRef::bind(q .as_pointer() ) , )
        }));
        'loop_: while {
            __gnu_pbds_detail___heap_iterator_int_::operator_ne(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        } {
            'for_body: {
                let mut v: i32 = ({
                    __gnu_pbds_detail___heap_iterator_int_::operator_deref(LvalueRef::bind(
                        __begin1.as_pointer(),
                    ))
                })
                .const_cast()
                .read();
                sum += v;
            }
            __gnu_pbds_detail___heap_iterator_int_::operator_inc_5(LvalueRef::bind(
                __begin1.as_pointer(),
            ));
        }
    }
    printf!(
        b"%zu %zu %d ",
        {
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::size ( LvalueRef::bind(q .as_pointer() ) , )
        },
        {
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::size ( LvalueRef::bind(r .as_pointer() ) , )
        },
        sum
    );
    'loop_: while !({
        __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::empty ( LvalueRef::bind(q .as_pointer() ) , )
    }) {
        printf!( b"%d " ,  (  { __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::top ( LvalueRef::bind(q .as_pointer() ) , ) }   ).const_cast().read()  );
        {
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::pop ( LvalueRef::bind(q .as_pointer() ) , )
        };
    }
    printf!(b"\n");
    let h : Value<__gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__ > = Rc::new(RefCell::new(<__gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__ >::default() )) ;
    let _dtor_h = DestroyGuard::new(&h);
    {
        let mut i: i32 = 0;
        'loop_: while i < 300 {
            'for_body: {
                {
                    temporary!(__tmp_63: Value<(Value<i64>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __object = h.as_pointer();
                        temporary!(
                            __tmp_63 = Rc::new(RefCell::new((
                                Rc::new(RefCell::new(({ (*rnd.borrow()).call() }) as i64)),
                                Rc::new(RefCell::new(i))
                            )))
                        );
                        __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__::push ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_63.as_pointer() ) , )
                    }
                };
            }
            i.prefix_inc();
        }
    }
    let mut last: i64 = -1_i32 as i64;
    let mut ok: bool = true;
    'loop_: while !({
        __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__::empty ( LvalueRef::bind(h .as_pointer() ) , )
    }) {
        ok = {
            ( ( ok as i32 ) & ( (   (*( *(  { __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__::top ( LvalueRef::bind(h .as_pointer() ) , ) }   ).const_cast().upgrade().deref()  ).0.borrow()) >= last   ) as i32 ) ) != 0
        };
        last =  *( *(  { __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__::top ( LvalueRef::bind(h .as_pointer() ) , ) }   ).const_cast().upgrade().deref()  ).0.borrow()  ;
        {
            __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__::pop ( LvalueRef::bind(h .as_pointer() ) , )
        };
    }
    printf!(b"%d\n", ok as i32);
    object!(g, __gnu_pbds_gp_hash_table_int__int__std_hash_int___std_equal_to_int_____gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_linear_probe_fn_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__::constructor_1());
    object!(c, __gnu_pbds_cc_hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char______gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__::constructor_1());
    {
        let mut i: i32 = 0;
        'loop_: while i < 100 {
            'for_body: {
                {
                    temporary!(__tmp_64: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    let __rhs = i;
                    {
                        (  { temporary!(__tmp_64 = Rc::new(RefCell::new(  i % 17   ))); __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__ :: operator_index ( LvalueRef::bind(field_ptr!(g .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_64.as_pointer() ) , ) }   ).as_pointer().with_mut(|__v| *__v = *__v + __rhs)
                    }
                };
            }
            i.prefix_inc();
        }
    }
    {
        temporary!(__tmp_65: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (  { temporary!(__tmp_65 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"x" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); __gnu_pbds_detail___hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char___ :: operator_index ( LvalueRef::bind(field_ptr!(c .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_65.as_pointer() ) , ) }   ).as_pointer() .write( 3 )
    };
    {
        temporary!(__tmp_66: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_68: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_67: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_69: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_70: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%zu %d %d %d %zu\n" ,   { __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__::size ( LvalueRef::bind(field_ptr!(g .as_pointer() , __base) ) , ) }   ,  (  { temporary!(__tmp_66 = Rc::new(RefCell::new(3 ))); __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__ :: operator_index ( LvalueRef::bind(field_ptr!(g .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_66.as_pointer() ) , ) }   ).as_pointer().read()  ,   ( { temporary!(__tmp_67 = Rc::new(RefCell::new(  { temporary!(__tmp_68 = Rc::new(RefCell::new(99 ))); __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__::find_13 ( LvalueRef::bind(field_ptr!(g .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_68.as_pointer() ) , ) }   ))); temporary!(__tmp_69 = Rc::new(RefCell::new(  { __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__::end_11 ( LvalueRef::bind(field_ptr!(g .as_pointer() , __base) ) , ) }   ))); operator_eq_34 ( LvalueRef ::bind ( __tmp_67.as_pointer() ) , LvalueRef ::bind ( __tmp_69.as_pointer() ) , ) } ) as i32   ,  (  { temporary!(__tmp_70 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"x" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); __gnu_pbds_detail___hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char___ :: operator_index ( LvalueRef::bind(field_ptr!(c .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_70.as_pointer() ) , ) }   ).as_pointer().read()  ,   { __gnu_pbds_detail___hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char___::size ( LvalueRef::bind(field_ptr!(c .as_pointer() , __base) ) , ) }   )
    };
    {
        temporary!(__tmp_71: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_71 = Rc::new(RefCell::new(3)));
            __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__::erase(
                LvalueRef::bind(field_ptr!(g.as_pointer(), __base)),
                LvalueRef::bind(__tmp_71.as_pointer()),
            )
        }
    };
    let mut tot: i32 = 0;
    {
        let __begin1: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> =
            Rc::new(RefCell::new({
                __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__::begin_9(
                    LvalueRef::bind(field_ptr!(g.as_pointer(), __base)),
                )
            }));
        let __end1: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> =
            Rc::new(RefCell::new({
                __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__::end_11(
                    LvalueRef::bind(field_ptr!(g.as_pointer(), __base)),
                )
            }));
        'loop_: while {
            operator_ne_35(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        } {
            'for_body: {
                let p: Ptr<(Value<i32>, Value<i32>)> = ({
                    std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::operator_deref(
                        LvalueRef::bind(__begin1.as_pointer()),
                    )
                })
                .as_pointer();
                tot += *(*p.upgrade().deref()).1.borrow();
            }
            std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::operator_inc_6(
                LvalueRef::bind(__begin1.as_pointer()),
            );
        }
    }
    printf!(b"%d\n", tot);
    object!(hs, __gnu_pbds_gp_hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int_____gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_linear_probe_fn_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__::constructor_1());
    {
        temporary!(__tmp_72: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(Value<std___cpp2rust_hash_iterator_int__true_>, Value<bool>)> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_72 = Rc::new(RefCell::new(4)));
                __gnu_pbds_detail___hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int__::insert ( LvalueRef::bind(field_ptr!(hs .as_pointer() , __base) ) , __v.as_pointer() , LvalueRef ::bind ( __tmp_72.as_pointer() ) , )
            };
        }
    };
    {
        temporary!(__tmp_73: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(Value<std___cpp2rust_hash_iterator_int__true_>, Value<bool>)> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_73 = Rc::new(RefCell::new(4)));
                __gnu_pbds_detail___hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int__::insert ( LvalueRef::bind(field_ptr!(hs .as_pointer() , __base) ) , __v.as_pointer() , LvalueRef ::bind ( __tmp_73.as_pointer() ) , )
            };
        }
    };
    printf!(b"%zu\n", {
        __gnu_pbds_detail___hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int__::size ( LvalueRef::bind(field_ptr!(hs .as_pointer() , __base) ) , )
    });
    0
}
pub fn advance_by_68(
    it: LvalueRef<std___cpp2rust_tree_iterator_int__true_>,
    mut n: i64,
    _a2: BidirectionalIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<BidirectionalIteratorTag> = Rc::new(RefCell::new(_a2));
    'loop_: while n > 0_i64 {
        'for_body: {
            std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind((it).clone()));
        }
        n.prefix_dec();
    }
    'loop_: while n < 0_i64 {
        'for_body: {
            std___cpp2rust_tree_iterator_int__true_::operator_dec_8(LvalueRef::bind((it).clone()));
        }
        n.prefix_inc();
    }
}
pub fn advance_69(it: LvalueRef<std___cpp2rust_tree_iterator_int__true_>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_68(LvalueRef::bind((it).clone()), n, BidirectionalIteratorTag)
    };
}
pub fn distance_between_70(
    first: std___cpp2rust_tree_iterator_int__true_,
    last: std___cpp2rust_tree_iterator_int__true_,
    _a2: InputIteratorTag,
) -> isize {
    let first: Value<std___cpp2rust_tree_iterator_int__true_> = Rc::new(RefCell::new(first));
    let last: Value<std___cpp2rust_tree_iterator_int__true_> = Rc::new(RefCell::new(last));
    let _a2: Value<InputIteratorTag> = Rc::new(RefCell::new(_a2));
    let mut n: isize = 0_isize;
    'loop_: while {
        operator_ne_65(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        'for_body: {
            n.prefix_inc();
        }
        std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(
            first.as_pointer(),
        ));
    }
    return n;
}
pub fn distance_66(
    mut first: std___cpp2rust_tree_iterator_int__true_,
    mut last: std___cpp2rust_tree_iterator_int__true_,
) -> isize {
    return { distance_between_70(first, last, InputIteratorTag) };
}
pub fn next_67(
    it: std___cpp2rust_tree_iterator_int__true_,
    mut n: isize,
) -> std___cpp2rust_tree_iterator_int__true_ {
    let it: Value<std___cpp2rust_tree_iterator_int__true_> = Rc::new(RefCell::new(it));
    {
        advance_69(LvalueRef::bind(it.as_pointer()), n as i64)
    };
    return (*it.borrow()).clone();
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
impl Swappable
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
{
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Vec<i8>>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std___cpp2rust_hash_iterator_int__true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_hash_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_
{
    type IndirectionResult = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(Value<i32>, Value<i32>)>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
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
impl Swappable for __gnu_pbds_detail___tree_iterator_int__true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for __gnu_pbds_detail___tree_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for __gnu_pbds_detail___tree_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for __gnu_pbds_detail___tree_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_greater_std_basic_string_char__ {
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
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_hash_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for __gnu_pbds_detail___tree_iterator_int__true_ {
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
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_hash_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for __gnu_pbds_detail___tree_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl CopyAssignable for __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("__gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::copy_assign is never defined") } }
impl CopyAssignable for __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("__gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__::copy_assign is never defined") } }
impl CopyAssignable for __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("__gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::copy_assign is never defined") } }
impl CopyAssignable for __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("__gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::copy_assign is never defined") } }
impl CopyAssignable for __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("__gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::copy_assign is never defined") } }
pub fn __cpp2rust_init_globals() {
    let _ = __is_set_39.with(|_| ());
    let _ = __is_set_40.with(|_| ());
    let _ = __is_set_41.with(|_| ());
}
