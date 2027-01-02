extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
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
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    pub fn constructor_2(this: Ptr<Self>, mut base: std___cpp2rust_list_iterator_int__false_) {
        field!(this, base_).write((base).clone());
    }
    pub fn base(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.const_cast();
        return field!(this, base_).cloned();
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        let position: Value<std___cpp2rust_list_iterator_int__false_> =
            Rc::new(RefCell::new(field!(this, base_).cloned()));
        std___cpp2rust_list_iterator_int__false_::operator_dec_8(LvalueRef::bind(
            position.as_pointer(),
        ));
        return LvalueRef::bind(
            ({
                std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                    position.as_pointer(),
                ))
            })
            .as_pointer(),
        );
    }
    pub fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_list_iterator_int__false__> {
        let this = this.as_pointer();
        std___cpp2rust_list_iterator_int__false_::operator_dec_8(LvalueRef::bind(field_ptr!(
            this, base_
        )));
        return LvalueRef::bind((this).clone());
    }
}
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
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_T__false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_T__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_T__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_T__false__ {
    type DifferenceType = isize;
    type ValueType = T;
    type Pointer = Ptr<T>;
    type Reference = LvalueRef<T>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_T__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_T__true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_T__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_T__true__ {
    type DifferenceType = isize;
    type ValueType = T;
    type Pointer = Ptr<T>;
    type Reference = LvalueRef<Const<T>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_std_basic_string_char___false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__
{
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = Ptr<Vec<i8>>;
    type Reference = LvalueRef<Vec<i8>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_std_basic_string_char___true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___true__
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
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false__ { type DifferenceType = isize ; type ValueType = std_unique_ptr_int__std_default_delete_int__ ; type Pointer = Ptr< std_unique_ptr_int__std_default_delete_int__ > ; type Reference = LvalueRef<std_unique_ptr_int__std_default_delete_int__ >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true__ { type DifferenceType = isize ; type ValueType = std_unique_ptr_int__std_default_delete_int__ ; type Pointer = Ptr< std_unique_ptr_int__std_default_delete_int__ > ; type Reference = LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_ne_1(
    a: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_list_iterator_int__false__>>,
    b: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_list_iterator_int__false__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_0: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_0 = Rc::new(RefCell::new({
                    std_reverse_iterator_std___cpp2rust_list_iterator_int__false__::base(
                        LvalueRef::bind((a).clone()),
                    )
                }))
            );
            temporary!(
                __tmp_1 = Rc::new(RefCell::new({
                    std_reverse_iterator_std___cpp2rust_list_iterator_int__false__::base(
                        LvalueRef::bind((b).clone()),
                    )
                }))
            );
            operator_ne_2(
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
pub struct std_greater_int_ {}
impl std_greater_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { a.read() } > { b.read() };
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
pub struct std_allocator_arg_t {}
pub fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_list_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_list_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_list_node_int_::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_list_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_list_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_list_node_int_::constructor_1_2(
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
) -> Ptr<std___cpp2rust_list_node_int_> {
    let allocator = allocator.const_cast();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_list_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_list_node_int_::construct_3(__p.clone());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<T>>>,
    args: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_list_node_T_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_list_node_T_ as ZeroInitialization>::zero_init());
            std___cpp2rust_list_node_T_::constructor_1_1(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<T>>>,
    args: RvalueRef<T>,
) -> Ptr<std___cpp2rust_list_node_T_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_list_node_T_ as ZeroInitialization>::zero_init());
            std___cpp2rust_list_node_T_::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<std___cpp2rust_list_node_std_basic_string_char__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_list_node_std_basic_string_char__ as ZeroInitialization>::zero_init(
                ),
            );
            std___cpp2rust_list_node_std_basic_string_char__::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>>,
    args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) -> Ptr<std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___  as ZeroInitialization>::zero_init());
            std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___::constructor_1_1(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_10(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: Ptr<std___cpp2rust_list_node_int_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_11(
    allocator: LvalueRef<Const<CxxAllocator<T>>>,
    mut object: Ptr<std___cpp2rust_list_node_T_>,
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
pub fn __cpp2rust_delete_12(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    mut object: Ptr<std___cpp2rust_list_node_std_basic_string_char__>,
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
pub fn __cpp2rust_delete_13(
    allocator: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>>,
    mut object: Ptr<std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___>,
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
pub fn __cpp2rust_copied_14(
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
pub fn __cpp2rust_same_allocator_15(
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
pub fn __cpp2rust_takes_memory_16(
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
pub fn __cpp2rust_move_allocator_17(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_equal_18(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    let i: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new({
        std_list_int__std_allocator_int__::begin_20(LvalueRef::bind((a).clone()))
    }));
    let j: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new({
        std_list_int__std_allocator_int__::begin_20(LvalueRef::bind((b).clone()))
    }));
    'loop_: while {
        temporary!(__tmp_2: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_2 = Rc::new(RefCell::new({
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind((a).clone()))
                }))
            );
            operator_ne_19(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_2.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_3 = Rc::new(RefCell::new({
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind((b).clone()))
                }))
            );
            operator_ne_19(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_3.as_pointer()),
            )
        })
    } {
        if !((({
            std___cpp2rust_list_iterator_int__true_::operator_deref(LvalueRef::bind(i.as_pointer()))
        })
        .const_cast()
        .read())
            == (({
                std___cpp2rust_list_iterator_int__true_::operator_deref(LvalueRef::bind(
                    j.as_pointer(),
                ))
            })
            .const_cast()
            .read()))
        {
            return false;
        }
        std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(i.as_pointer()));
        std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(j.as_pointer()));
    }
    return {
        temporary!(__tmp_4: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_4 = Rc::new(RefCell::new({
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind((a).clone()))
                }))
            );
            operator_eq_20(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_4.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_5 = Rc::new(RefCell::new({
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind((b).clone()))
                }))
            );
            operator_eq_20(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_5.as_pointer()),
            )
        })
    };
}
pub fn __cpp2rust_less_21(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    let i: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new({
        std_list_int__std_allocator_int__::begin_20(LvalueRef::bind((a).clone()))
    }));
    let j: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new({
        std_list_int__std_allocator_int__::begin_20(LvalueRef::bind((b).clone()))
    }));
    'loop_: while {
        temporary!(__tmp_6: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_6 = Rc::new(RefCell::new({
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind((a).clone()))
                }))
            );
            operator_ne_19(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_6.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_7 = Rc::new(RefCell::new({
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind((b).clone()))
                }))
            );
            operator_ne_19(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_7.as_pointer()),
            )
        })
    } {
        if (({
            std___cpp2rust_list_iterator_int__true_::operator_deref(LvalueRef::bind(i.as_pointer()))
        })
        .const_cast()
        .read())
            < (({
                std___cpp2rust_list_iterator_int__true_::operator_deref(LvalueRef::bind(
                    j.as_pointer(),
                ))
            })
            .const_cast()
            .read())
        {
            return true;
        }
        if (({
            std___cpp2rust_list_iterator_int__true_::operator_deref(LvalueRef::bind(j.as_pointer()))
        })
        .const_cast()
        .read())
            < (({
                std___cpp2rust_list_iterator_int__true_::operator_deref(LvalueRef::bind(
                    i.as_pointer(),
                ))
            })
            .const_cast()
            .read())
        {
            return false;
        }
        std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(i.as_pointer()));
        std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(j.as_pointer()));
    }
    return {
        temporary!(__tmp_8: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_8 = Rc::new(RefCell::new({
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind((a).clone()))
                }))
            );
            operator_eq_20(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_8.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_9 = Rc::new(RefCell::new({
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind((b).clone()))
                }))
            );
            operator_ne_19(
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
impl std___cpp2rust_list_node_int_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<i32>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        field!(this, value).write(args.read());
    }
}
impl std___cpp2rust_list_node_int_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        field!(this, value).write(args.read());
    }
}
impl std___cpp2rust_list_node_int_ {
    pub fn construct_3(this: Ptr<Self>) {
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        field!(this, value).write(0_i32);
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
impl std___cpp2rust_list_node_T_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        T::constructor_1(field_ptr!(this, value), args.read());
    }
}
impl std___cpp2rust_list_node_T_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<T>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        T::constructor_3(field_ptr!(this, value), RvalueRef::bind((args).clone()));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(24)]
pub struct std___cpp2rust_list_node_T_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_list_link,
    #[offset(16)]
    #[byte_size(4)]
    pub value: T,
}
impl std___cpp2rust_list_node_T_ {
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_list_node_T_>>) {
        let _a0 = _a0.const_cast();
        field!(this, __base).write(field!(_a0, __base).cloned());
        T::constructor_2(
            field_ptr!(this, value),
            LvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_list_node_T_>) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        T::constructor_3(
            field_ptr!(this, value),
            RvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
}
impl std___cpp2rust_list_node_std_basic_string_char__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<Vec<i8>>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        field!(this, value).write((*args.upgrade().deref()).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std___cpp2rust_list_node_std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_list_link,
    #[offset(16)]
    #[byte_size(32)]
    pub value: Vec<i8>,
}
impl std___cpp2rust_list_node_std_basic_string_char__ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_list_node_std_basic_string_char__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        field!(this, value)
            .write(field!(_a0, value).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
impl std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            field_ptr!(this, value),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_list_link,
    #[offset(16)]
    #[byte_size(8)]
    pub value: std_unique_ptr_int__std_default_delete_int__,
}
impl std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            field_ptr!(this, value),
            RvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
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
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_list_iterator_int__false_ = (*this.upgrade().deref()).clone();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
    pub fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), previous).cloned());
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
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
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
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_list_iterator_int__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_list_iterator_int__true_ = (*this.upgrade().deref()).clone();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__true_ {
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
pub struct std___cpp2rust_list_iterator_T__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_T__false_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_T__false_ {
    type DifferenceType = isize;
    type ValueType = T;
    type Pointer = Ptr<T>;
    type Reference = LvalueRef<T>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_T__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_T__true_ {}
impl IteratorTraits for std___cpp2rust_list_iterator_T__true_ {
    type DifferenceType = isize;
    type ValueType = T;
    type Pointer = Ptr<T>;
    type Reference = LvalueRef<Const<T>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Vec<i8>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            field_ref!(
                (field!(this, __link_).cloned()).map_non_null(|__p| {
                    __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__>(
                        offset_of_field!(std___cpp2rust_list_node_std_basic_string_char__, __base),
                    )
                }),
                value
            )
            .as_pointer(),
        );
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_std_basic_string_char___false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = Ptr<Vec<i8>>;
    type Reference = LvalueRef<Vec<i8>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_std_basic_string_char___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___false_>>,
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
pub struct std___cpp2rust_list_iterator_std_basic_string_char___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_std_basic_string_char___true_ {
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_std_basic_string_char___true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char___true_ {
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
pub struct std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
}
impl IteratorTraits
    for std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_
{
    type DifferenceType = isize;
    type ValueType = std_unique_ptr_int__std_default_delete_int__;
    type Pointer = Ptr<std_unique_ptr_int__std_default_delete_int__>;
    type Reference = LvalueRef<std_unique_ptr_int__std_default_delete_int__>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ {}
impl IteratorTraits
    for std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_
{
    type DifferenceType = isize;
    type ValueType = std_unique_ptr_int__std_default_delete_int__;
    type Pointer = Ptr<std_unique_ptr_int__std_default_delete_int__>;
    type Reference = LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_20(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_eq_23(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_eq_24(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_ne_2(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_25(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_19(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_26(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___true_>>,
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
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<i32>>>) {
        let allocator = allocator.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(Default::default());
        {
            std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone()))
        };
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        mut count: usize,
        value: LvalueRef<Const<i32>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let value = value.const_cast();
        let allocator = allocator.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(Default::default());
        {
            std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone()))
        };
        {
            temporary!(__tmp_10: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_int__std_allocator_int__::insert_51(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_10 = Rc::new(RefCell::new({
                                    std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                        this.clone(),
                                    ))
                                }))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    count,
                    LvalueRef::bind((value).clone()),
                )
            }
        };
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        values: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let values = values.as_pointer();
        let allocator = allocator.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(Default::default());
        {
            std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone()))
        };
        {
            temporary!(__tmp_11: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_int__std_allocator_int__::insert_52_const_int_ptr_0(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_11 = Rc::new(RefCell::new({
                                    std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                        this.clone(),
                                    ))
                                }))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    { (*values.upgrade().deref()).begin() },
                    { (*values.upgrade().deref()).end() },
                )
            }
        };
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    ) {
        let other = other.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        {
            __cpp2rust_copied_14(
                field_ptr!(this, allocator_),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        };
        {
            std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone()))
        };
        {
            temporary!(__tmp_12: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_int__std_allocator_int__::insert_52_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_int__true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_12 = Rc::new(RefCell::new(  { std_list_int__std_allocator_int__::end_22 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std_list_int__std_allocator_int__::begin_20 ( LvalueRef::bind((other ).clone()) , ) }   ,   { std_list_int__std_allocator_int__::end_23 ( LvalueRef::bind((other ).clone()) , ) }   , )
            }
        };
    }
    pub fn assign_17(this: LvalueRef<Self>, values: ParameterObject<CxxInitializerList<i32>>) {
        let values = values.as_pointer();
        let this = this.as_pointer();
        {
            std_list_int__std_allocator_int__::assign_15_const_int_ptr_0(
                LvalueRef::bind(this.clone()),
                { (*values.upgrade().deref()).begin() },
                { (*values.upgrade().deref()).end() },
            )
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
    pub fn begin_20(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_int__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__true_::constructor_2(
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
    pub fn end_23(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_int__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__true_::constructor_2(
                __v.as_pointer(),
                field!(this, end_).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn rbegin_25(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
        let this = this.as_pointer();
        return {
            let __v: Value<std_reverse_iterator_std___cpp2rust_list_iterator_int__false__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_std___cpp2rust_list_iterator_int__false__::constructor_2(
                __v.as_pointer(),
                { std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this.clone())) },
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn rend_28(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
        let this = this.as_pointer();
        return {
            let __v: Value<std_reverse_iterator_std___cpp2rust_list_iterator_int__false__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_std___cpp2rust_list_iterator_int__false__::constructor_2(
                __v.as_pointer(),
                { std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(this.clone())) },
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, size_).read() == 0_usize;
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn resize_34(this: LvalueRef<Self>, mut count: usize) {
        let this = this.as_pointer();
        'loop_: while field!(this, size_).read() > count {
            {
                std_list_int__std_allocator_int__::pop_back(LvalueRef::bind(this.clone()))
            };
        }
        'loop_: while field!(this, size_).read() < count {
            {
                std_list_int__std_allocator_int__::emplace_back_46(LvalueRef::bind(this.clone()))
            };
        }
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
    pub fn back_38(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(
            (field!(field!(this, end_).cloned(), previous).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                    std___cpp2rust_list_node_int_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn push_front_41(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        {
            std_list_int__std_allocator_int__::__link(
                LvalueRef::bind(this.clone()),
                field!(field!(this, end_).cloned(), next).cloned(),
                ({
                    std_list_int__std_allocator_int__::__new_75_int(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind((value).clone()),
                    )
                })
                .map_non_null(|__p| field_ptr!(__p, __base)),
            )
        };
    }
    pub fn push_back_45(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        {
            std_list_int__std_allocator_int__::__link(
                LvalueRef::bind(this.clone()),
                field!(this, end_).cloned(),
                ({
                    std_list_int__std_allocator_int__::__new_75_int(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind((value).clone()),
                    )
                })
                .map_non_null(|__p| field_ptr!(__p, __base)),
            )
        };
    }
    pub fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_list_int__std_allocator_int__::__delete(LvalueRef::bind(this.clone()), {
                std_list_int__std_allocator_int__::__unlink(
                    LvalueRef::bind(this.clone()),
                    field!(field!(this, end_).cloned(), previous).cloned(),
                )
            })
        };
    }
    pub fn insert_50(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        value: RvalueRef<i32>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let value = value.as_pointer();
        return {
            std_list_int__std_allocator_int__::__link(
                LvalueRef::bind(this.clone()),
                (position.__link_).clone(),
                ({
                    std_list_int__std_allocator_int__::__new_75_int(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind((value).clone()),
                    )
                })
                .map_non_null(|__p| field_ptr!(__p, __base)),
            )
        };
    }
    pub fn insert_51(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        mut count: usize,
        value: LvalueRef<Const<i32>>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let value = value.const_cast();
        let mut before: Ptr<std___cpp2rust_list_link> = field!(position.__link_, previous).cloned();
        'loop_: while count > 0_usize {
            'for_body: {
                {
                    std_list_int__std_allocator_int__::__link(
                        LvalueRef::bind(this.clone()),
                        (position.__link_).clone(),
                        ({
                            std_list_int__std_allocator_int__::__new_75_const_int_ref(
                                LvalueRef::bind(this.clone()),
                                LvalueRef::bind((value).clone()),
                            )
                        })
                        .map_non_null(|__p| field_ptr!(__p, __base)),
                    )
                };
            }
            count.prefix_dec();
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                field!(before, next).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn erase_54(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let mut next: Ptr<std___cpp2rust_list_link> = field!(position.__link_, next).cloned();
        {
            std_list_int__std_allocator_int__::__delete(LvalueRef::bind(this.clone()), {
                std_list_int__std_allocator_int__::__unlink(
                    LvalueRef::bind(this.clone()),
                    (position.__link_).clone(),
                )
            })
        };
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                (next).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn erase_55(
        this: LvalueRef<Self>,
        first: std___cpp2rust_list_iterator_int__true_,
        last: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(last));
        'loop_: while {
            operator_ne_19(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            {
                temporary!(__tmp_14: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_13: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                MoveAssignable::move_assign(
                    (first.as_pointer()).bind_lvalue(),
                    (temporary!(
                        __tmp_13,
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __tmp_13.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_14 = Rc::new(RefCell::new({
                                    std_list_int__std_allocator_int__::erase_54(
                                        LvalueRef::bind(this.clone()),
                                        { (*first.borrow()).clone() },
                                    )
                                }))
                            ))
                        )
                    ))
                    .bind_rvalue(),
                )
                .as_pointer()
            };
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(__v.as_pointer(), {
                (*last.borrow()).__link_.clone()
            });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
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
                temporary!(__tmp_15: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_16: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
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
                                    __tmp_15 = Rc::new(RefCell::new({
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
                                    __tmp_16 = Rc::new(RefCell::new({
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
            operator_eq_20(
                LvalueRef::bind(position.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            return;
        }
        'loop_: while {
            operator_ne_19(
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
    pub fn remove(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) {
        let this = this.as_pointer();
        let value = value.const_cast();
        object!(
            removed,
            std_list_int__std_allocator_int__::constructor_2(LvalueRef::bind(field_ptr!(
                this, allocator_
            )))
        );
        let position: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new({
            std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(this.clone()))
        }));
        'loop_: while {
            temporary!(__tmp_17: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_17 = Rc::new(RefCell::new({
                        std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this.clone()))
                    }))
                );
                operator_ne_2(
                    LvalueRef::bind(position.as_pointer()),
                    LvalueRef::bind(__tmp_17.as_pointer()),
                )
            }
        } {
            let current: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new((*position.borrow()).clone()));
            std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                position.as_pointer(),
            ));
            if {
                ({
                    std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                        current.as_pointer(),
                    ))
                })
                .as_pointer()
                .read()
            } == { value.read() }
            {
                {
                    temporary!(__tmp_18: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        std_list_int__std_allocator_int__::splice_60(
                            LvalueRef::bind(removed.as_pointer()),
                            {
                                let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                    __v.as_pointer(),
                                    LvalueRef::bind(temporary!(
                                        __tmp_18 = Rc::new(RefCell::new({
                                            std_list_int__std_allocator_int__::end_22(
                                                LvalueRef::bind(removed.as_pointer()),
                                            )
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
                                    LvalueRef::bind(current.as_pointer()),
                                );
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            },
                        )
                    }
                };
            }
        }
        &({ std_list_int__std_allocator_int__::size(LvalueRef::bind(removed.as_pointer())) });
        return;
    }
    pub fn unique(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_list_int__std_allocator_int__::unique_67_struct_std_equal_to_int_(
                LvalueRef::bind(this.clone()),
                <std_equal_to_int_>::default(),
            )
        };
        return;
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
    pub fn reverse(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut link: Ptr<std___cpp2rust_list_link> = field!(this, end_).cloned();
        let mut __do_while = true;
        'loop_: while __do_while || ({ (link).clone() } != { field!(this, end_).cloned() }) {
            __do_while = false;
            let mut next: Ptr<std___cpp2rust_list_link> = field!(link, next).cloned();
            field!(link, next).write(field!(link, previous).cloned());
            field!(link, previous).write((next).clone());
            link = (next).clone();
        }
    }
    fn __delete(this: LvalueRef<Self>, mut node: Ptr<std___cpp2rust_list_node_int_>) {
        let this = this.as_pointer();
        {
            __cpp2rust_delete_10(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (node).clone(),
            )
        };
    }
    fn __take(this: LvalueRef<Self>, other: LvalueRef<std_list_int__std_allocator_int__>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if {
            __cpp2rust_same_allocator_15(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        } {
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
            let position: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new({
                    std_list_int__std_allocator_int__::begin_19(LvalueRef::bind((other).clone()))
                }));
            'loop_: while {
                temporary!(__tmp_19: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_19 = Rc::new(RefCell::new({
                            std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                (other).clone(),
                            ))
                        }))
                    );
                    operator_ne_2(
                        LvalueRef::bind(position.as_pointer()),
                        LvalueRef::bind(__tmp_19.as_pointer()),
                    )
                }
            } {
                'for_body: {
                    {
                        std_list_int__std_allocator_int__::push_back_45(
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
                    };
                }
                std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                    position.as_pointer(),
                ));
            }
        }
        ({ std_list_int__std_allocator_int__::clear(LvalueRef::bind((other).clone())) });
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
    pub fn assign_15_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
    ) {
        let this = this.as_pointer();
        let position: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new({
            std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(this.clone()))
        }));
        'loop_: while {
            temporary!(__tmp_20: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_20 = Rc::new(RefCell::new({
                        std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this.clone()))
                    }))
                );
                operator_ne_2(
                    LvalueRef::bind(position.as_pointer()),
                    LvalueRef::bind(__tmp_20.as_pointer()),
                )
            }) && ({ (first).clone() } != { (last).clone() })
        } {
            ({
                std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                    position.as_pointer(),
                ))
            })
            .as_pointer()
            .write(first.read());
            std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                position.as_pointer(),
            ));
            first.prefix_inc();
        }
        if { (first).clone() } == { (last).clone() } {
            {
                temporary!(__tmp_21: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    std_list_int__std_allocator_int__::erase_55(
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
                        {
                            let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                __v.as_pointer(),
                                LvalueRef::bind(temporary!(
                                    __tmp_21 = Rc::new(RefCell::new({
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
        } else {
            {
                temporary!(__tmp_22: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    std_list_int__std_allocator_int__::insert_52_const_int_ptr_0(
                        LvalueRef::bind(this.clone()),
                        {
                            let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                __v.as_pointer(),
                                LvalueRef::bind(temporary!(
                                    __tmp_22 = Rc::new(RefCell::new({
                                        std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                            this.clone(),
                                        ))
                                    }))
                                )),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                        (first).clone(),
                        (last).clone(),
                    )
                }
            };
        }
    }
    pub fn emplace_back_46(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        {
            std_list_int__std_allocator_int__::__link(
                LvalueRef::bind(this.clone()),
                field!(this, end_).cloned(),
                ({ std_list_int__std_allocator_int__::__new_75(LvalueRef::bind(this.clone())) })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
            )
        };
        return LvalueRef::bind(
            ({ std_list_int__std_allocator_int__::back_38(LvalueRef::bind(this.clone())) })
                .as_pointer(),
        );
    }
    pub fn insert_52_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let mut before: Ptr<std___cpp2rust_list_link> = field!(position.__link_, previous).cloned();
        'loop_: while { (first).clone() } != { (last).clone() } {
            {
                std_list_int__std_allocator_int__::__link(
                    LvalueRef::bind(this.clone()),
                    (position.__link_).clone(),
                    ({
                        std_list_int__std_allocator_int__::__new_75_const_int_ref(
                            LvalueRef::bind(this.clone()),
                            LvalueRef::bind((first).clone()),
                        )
                    })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
                )
            };
            first.prefix_inc();
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                field!(before, next).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn insert_52_class_std___cpp2rust_list_iterator_int__true__0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        first: std___cpp2rust_list_iterator_int__true_,
        last: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(last));
        let mut before: Ptr<std___cpp2rust_list_link> = field!(position.__link_, previous).cloned();
        'loop_: while {
            operator_ne_19(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            {
                std_list_int__std_allocator_int__::__link(
                    LvalueRef::bind(this.clone()),
                    (position.__link_).clone(),
                    ({
                        std_list_int__std_allocator_int__::__new_75_const_int_ref(
                            LvalueRef::bind(this.clone()),
                            LvalueRef::bind(
                                ({
                                    std___cpp2rust_list_iterator_int__true_::operator_deref(
                                        LvalueRef::bind(first.as_pointer()),
                                    )
                                })
                                .const_cast(),
                            ),
                        )
                    })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
                )
            };
            std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                field!(before, next).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn unique_67_struct_std_equal_to_int_(this: LvalueRef<Self>, pred: std_equal_to_int_) {
        let this = this.as_pointer();
        let pred: Value<std_equal_to_int_> = Rc::new(RefCell::new(pred));
        object!(
            removed,
            std_list_int__std_allocator_int__::constructor_2(LvalueRef::bind(field_ptr!(
                this, allocator_
            )))
        );
        if field!(this, size_).read() != 0_usize {
            let kept: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new({
                std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(this.clone()))
            }));
            let position: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new((*kept.borrow()).clone()));
            std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                position.as_pointer(),
            ));
            'loop_: while {
                temporary!(__tmp_23: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_23 = Rc::new(RefCell::new({
                            std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this.clone()))
                        }))
                    );
                    operator_ne_2(
                        LvalueRef::bind(position.as_pointer()),
                        LvalueRef::bind(__tmp_23.as_pointer()),
                    )
                }
            } {
                let current: Value<std___cpp2rust_list_iterator_int__false_> =
                    Rc::new(RefCell::new((*position.borrow()).clone()));
                std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                    position.as_pointer(),
                ));
                if {
                    std_equal_to_int_::operator_call(
                        LvalueRef::bind(pred.as_pointer()),
                        LvalueRef::bind(
                            ({
                                std___cpp2rust_list_iterator_int__false_::operator_deref(
                                    LvalueRef::bind(kept.as_pointer()),
                                )
                            })
                            .as_pointer(),
                        ),
                        LvalueRef::bind(
                            ({
                                std___cpp2rust_list_iterator_int__false_::operator_deref(
                                    LvalueRef::bind(current.as_pointer()),
                                )
                            })
                            .as_pointer(),
                        ),
                    )
                } {
                    {
                        temporary!(__tmp_24: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            std_list_int__std_allocator_int__::splice_60(
                                LvalueRef::bind(removed.as_pointer()),
                                {
                                    let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                        __v.as_pointer(),
                                        LvalueRef::bind(temporary!(
                                            __tmp_24 = Rc::new(RefCell::new({
                                                std_list_int__std_allocator_int__::end_22(
                                                    LvalueRef::bind(removed.as_pointer()),
                                                )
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
                                        LvalueRef::bind(current.as_pointer()),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                },
                            )
                        }
                    };
                } else {
                    CopyAssignable::copy_assign(
                        (kept.as_pointer()).bind_lvalue(),
                        (current.as_pointer()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
            }
        }
        &({ std_list_int__std_allocator_int__::size(LvalueRef::bind(removed.as_pointer())) });
        return;
    }
    pub fn merge_70_struct_std_greater_int_(
        this: LvalueRef<Self>,
        other: LvalueRef<std_list_int__std_allocator_int__>,
        compare: std_greater_int_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let compare: Value<std_greater_int_> = Rc::new(RefCell::new(compare));
        if this == (other) {
            return;
        }
        let position: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new({
            std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(this.clone()))
        }));
        'loop_: while {
            temporary!(__tmp_25: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_25 = Rc::new(RefCell::new({
                        std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this.clone()))
                    }))
                );
                operator_ne_2(
                    LvalueRef::bind(position.as_pointer()),
                    LvalueRef::bind(__tmp_25.as_pointer()),
                )
            }) && (!({
                std_list_int__std_allocator_int__::empty(LvalueRef::bind((other).clone()))
            }))
        } {
            if {
                std_greater_int_::operator_call(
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
                    temporary!(__tmp_26: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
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
                                        __tmp_26 = Rc::new(RefCell::new({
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
            temporary!(__tmp_27: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_int__std_allocator_int__::splice_58(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_27 = Rc::new(RefCell::new({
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
            temporary!(__tmp_28: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_28 = Rc::new(RefCell::new({
                        std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this.clone()))
                    }))
                );
                operator_ne_2(
                    LvalueRef::bind(position.as_pointer()),
                    LvalueRef::bind(__tmp_28.as_pointer()),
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
                    temporary!(__tmp_29: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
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
                                        __tmp_29 = Rc::new(RefCell::new({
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
            temporary!(__tmp_30: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_int__std_allocator_int__::splice_58(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_30 = Rc::new(RefCell::new({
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
    pub fn merge_70_class__lambda_at_std_list_cpp_45_10_(
        this: LvalueRef<Self>,
        other: LvalueRef<std_list_int__std_allocator_int__>,
        compare: FnPtr<fn(i32, i32) -> bool>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let compare: Value<FnPtr<fn(i32, i32) -> bool>> = Rc::new(RefCell::new(compare));
        if this == (other) {
            return;
        }
        let position: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new({
            std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(this.clone()))
        }));
        'loop_: while {
            temporary!(__tmp_31: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_31 = Rc::new(RefCell::new({
                        std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this.clone()))
                    }))
                );
                operator_ne_2(
                    LvalueRef::bind(position.as_pointer()),
                    LvalueRef::bind(__tmp_31.as_pointer()),
                )
            }) && (!({
                std_list_int__std_allocator_int__::empty(LvalueRef::bind((other).clone()))
            }))
        } {
            if {
                (*compare.borrow()).call(
                    ({
                        std_list_int__std_allocator_int__::front_36(LvalueRef::bind(
                            (other).clone(),
                        ))
                    })
                    .as_pointer()
                    .read(),
                    ({
                        std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                            position.as_pointer(),
                        ))
                    })
                    .as_pointer()
                    .read(),
                )
            } {
                {
                    temporary!(__tmp_32: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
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
                                        __tmp_32 = Rc::new(RefCell::new({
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
            temporary!(__tmp_33: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_int__std_allocator_int__::splice_58(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_33 = Rc::new(RefCell::new({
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
    pub fn sort_73_class__lambda_at_std_list_cpp_45_10_(
        this: LvalueRef<Self>,
        compare: FnPtr<fn(i32, i32) -> bool>,
    ) {
        let this = this.as_pointer();
        let compare: Value<FnPtr<fn(i32, i32) -> bool>> = Rc::new(RefCell::new(compare));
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
            temporary!(__tmp_34: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_35: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_int__std_allocator_int__::splice_62(
                    LvalueRef::bind(half.as_pointer()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_34 = Rc::new(RefCell::new({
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
                                __tmp_35 = Rc::new(RefCell::new({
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
        let rest: Value<Rest_27> = Rc::new(RefCell::new(Rest_27 {
            self_: (this).clone(),
            half: half.as_pointer(),
        }));
        let _dtor_rest = DestroyGuard::new(&rest);
        {
            std_list_int__std_allocator_int__::sort_73_class__lambda_at_std_list_cpp_45_10_(
                LvalueRef::bind(this.clone()),
                { (*compare.borrow()).copy_from() },
            )
        };
        {
            std_list_int__std_allocator_int__::sort_73_class__lambda_at_std_list_cpp_45_10_(
                LvalueRef::bind(half.as_pointer()),
                { (*compare.borrow()).copy_from() },
            )
        };
        {
            std_list_int__std_allocator_int__::merge_70_class__lambda_at_std_list_cpp_45_10_(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(half.as_pointer()),
                { (*compare.borrow()).copy_from() },
            )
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
            temporary!(__tmp_37: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_38: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_int__std_allocator_int__::splice_62(
                    LvalueRef::bind(half.as_pointer()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_37 = Rc::new(RefCell::new({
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
                                __tmp_38 = Rc::new(RefCell::new({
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
        let rest: Value<Rest_28> = Rc::new(RefCell::new(Rest_28 {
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
    fn __new_75_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> Ptr<std___cpp2rust_list_node_int_> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return {
            __cpp2rust_new_node_3(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    fn __new_75_int(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> Ptr<std___cpp2rust_list_node_int_> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return {
            __cpp2rust_new_node_4(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        };
    }
    fn __new_75(this: LvalueRef<Self>) -> Ptr<std___cpp2rust_list_node_int_> {
        let this = this.as_pointer();
        return { __cpp2rust_new_node_5(LvalueRef::bind(field_ptr!(this, allocator_))) };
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
impl MoveAssignable for std_list_int__std_allocator_int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_list_int__std_allocator_int__>,
    ) -> LvalueRef<std_list_int__std_allocator_int__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            {
                std_list_int__std_allocator_int__::clear(LvalueRef::bind(this.clone()))
            };
            if {
                __cpp2rust_takes_memory_16(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    __cpp2rust_move_allocator_17(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                };
                swap(
                    (field_ptr!(this, end_)).bind_lvalue(),
                    (field_ptr!(other, end_)).bind_lvalue(),
                );
                swap(
                    ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                    ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                );
            } else {
                {
                    std_list_int__std_allocator_int__::__take(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_list_T__std_allocator_T__ {
    #[offset(0)]
    #[byte_size(8)]
    end_: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    allocator_: CxxAllocator<T>,
}
impl std_list_T__std_allocator_T__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(CxxAllocator::zero_init());
        {
            std_list_T__std_allocator_T__::__reset(LvalueRef::bind(this.clone()))
        };
    }
    pub fn back_38(this: LvalueRef<Self>) -> LvalueRef<T> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(
            (field!(field!(this, end_).cloned(), previous).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_list_node_T_>(offset_of_field!(
                    std___cpp2rust_list_node_T_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn push_front_41(this: LvalueRef<Self>, value: RvalueRef<T>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        {
            std_list_T__std_allocator_T__::__link(
                LvalueRef::bind(this.clone()),
                field!(field!(this, end_).cloned(), next).cloned(),
                ({
                    std_list_T__std_allocator_T__::__new_75_struct_T(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind((value).clone()),
                    )
                })
                .map_non_null(|__p| field_ptr!(__p, __base)),
            )
        };
    }
    pub fn push_back_45(this: LvalueRef<Self>, value: RvalueRef<T>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        {
            std_list_T__std_allocator_T__::__link(
                LvalueRef::bind(this.clone()),
                field!(this, end_).cloned(),
                ({
                    std_list_T__std_allocator_T__::__new_75_struct_T(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind((value).clone()),
                    )
                })
                .map_non_null(|__p| field_ptr!(__p, __base)),
            )
        };
    }
    pub fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_list_T__std_allocator_T__::__delete(LvalueRef::bind(this.clone()), {
                std_list_T__std_allocator_T__::__unlink(
                    LvalueRef::bind(this.clone()),
                    field!(field!(this, end_).cloned(), previous).cloned(),
                )
            })
        };
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut link: Ptr<std___cpp2rust_list_link> =
            field!(field!(this, end_).cloned(), next).cloned();
        'loop_: while { (link).clone() } != { field!(this, end_).cloned() } {
            let mut next: Ptr<std___cpp2rust_list_link> = field!(link, next).cloned();
            {
                std_list_T__std_allocator_T__::__delete(
                    LvalueRef::bind(this.clone()),
                    (link).map_non_null(|__p| {
                        __p.derived_ptr::<std___cpp2rust_list_node_T_>(offset_of_field!(
                            std___cpp2rust_list_node_T_,
                            __base
                        ))
                    }),
                )
            };
            link = (next).clone();
        }
        ({ std_list_T__std_allocator_T__::__reset(LvalueRef::bind(this.clone())) });
    }
    fn __delete(this: LvalueRef<Self>, mut node: Ptr<std___cpp2rust_list_node_T_>) {
        let this = this.as_pointer();
        {
            __cpp2rust_delete_11(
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
    ) -> std___cpp2rust_list_iterator_T__false_ {
        let this = this.as_pointer();
        field!(link, next).write((next).clone());
        field!(link, previous).write(field!(next, previous).cloned());
        field!(field!(next, previous).cloned(), next).write((link).clone());
        field!(next, previous).write((link).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return {
            let __v: Value<std___cpp2rust_list_iterator_T__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_T__false_::constructor_2(__v.as_pointer(), (link).clone());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __unlink(
        this: LvalueRef<Self>,
        mut link: Ptr<std___cpp2rust_list_link>,
    ) -> Ptr<std___cpp2rust_list_node_T_> {
        let this = this.as_pointer();
        field!(field!(link, previous).cloned(), next).write(field!(link, next).cloned());
        field!(field!(link, next).cloned(), previous).write(field!(link, previous).cloned());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
        return (link).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_list_node_T_>(offset_of_field!(
                std___cpp2rust_list_node_T_,
                __base
            ))
        });
    }
    pub fn emplace_back_46_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> LvalueRef<T> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            std_list_T__std_allocator_T__::__link(
                LvalueRef::bind(this.clone()),
                field!(this, end_).cloned(),
                ({
                    std_list_T__std_allocator_T__::__new_75_int(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind((args).clone()),
                    )
                })
                .map_non_null(|__p| field_ptr!(__p, __base)),
            )
        };
        return LvalueRef::bind(
            ({ std_list_T__std_allocator_T__::back_38(LvalueRef::bind(this.clone())) })
                .as_pointer(),
        );
    }
    fn __new_75_int(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> Ptr<std___cpp2rust_list_node_T_> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return {
            __cpp2rust_new_node_6(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        };
    }
    fn __new_75_struct_T(
        this: LvalueRef<Self>,
        args: RvalueRef<T>,
    ) -> Ptr<std___cpp2rust_list_node_T_> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return {
            __cpp2rust_new_node_7(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        };
    }
}
impl Destructible for std_list_T__std_allocator_T__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_list_T__std_allocator_T__::clear(LvalueRef::bind(this.clone()))
        };
        field!(this, end_).cloned().delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    #[offset(0)]
    #[byte_size(8)]
    end_: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    allocator_: CxxAllocator<Vec<i8>>,
}
impl std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>) {
        let allocator = allocator.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(Default::default());
        {
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__reset(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        values: ParameterObject<CxxInitializerList<Vec<i8>>>,
        allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    ) {
        let values = values.as_pointer();
        let allocator = allocator.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(Default::default());
        {
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__reset(
                LvalueRef::bind(this.clone()),
            )
        };
        {
            temporary!(__tmp_40: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::insert_52_const_class_std_basic_string_char__ptr_0 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_40 = Rc::new(RefCell::new(  { std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , )
            }
        };
    }
    pub fn begin_19(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                __v.as_pointer(),
                field!(field!(this, end_).cloned(), next).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_22(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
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
    pub fn front_36(this: LvalueRef<Self>) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            field_ref!(
                (field!(field!(this, end_).cloned(), next).cloned()).map_non_null(|__p| {
                    __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__>(
                        offset_of_field!(std___cpp2rust_list_node_std_basic_string_char__, __base),
                    )
                }),
                value
            )
            .as_pointer(),
        );
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut link: Ptr<std___cpp2rust_list_link> =
            field!(field!(this, end_).cloned(), next).cloned();
        'loop_: while { (link).clone() } != { field!(this, end_).cloned() } {
            let mut next: Ptr<std___cpp2rust_list_link> = field!(link, next).cloned();
            {
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__delete(
                    LvalueRef::bind(this.clone()),
                    (link).map_non_null(|__p| {
                        __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__>(
                            offset_of_field!(
                                std___cpp2rust_list_node_std_basic_string_char__,
                                __base
                            ),
                        )
                    }),
                )
            };
            link = (next).clone();
        }
        ({
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__reset(
                LvalueRef::bind(this.clone()),
            )
        });
    }
    pub fn splice_58(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_std_basic_string_char___true_,
        other: LvalueRef<std_list_std_basic_string_char___std_allocator_std_basic_string_char___>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            {
                temporary!(__tmp_41: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_42: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    std_list_std_basic_string_char___std_allocator_std_basic_string_char___::splice_62 ( LvalueRef::bind(this.clone()) , (position ).clone() , LvalueRef ::bind ( (other ).clone() ) , { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_41 = Rc::new(RefCell::new(  { std_list_std_basic_string_char___std_allocator_std_basic_string_char___::begin_19 ( LvalueRef::bind((other ).clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_42 = Rc::new(RefCell::new(  { std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind((other ).clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , )
                }
            };
        }
    }
    pub fn splice_60(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_std_basic_string_char___true_,
        other: LvalueRef<std_list_std_basic_string_char___std_allocator_std_basic_string_char___>,
        mut element: std___cpp2rust_list_iterator_std_basic_string_char___true_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({ (position.__link_).clone() } != { (element.__link_).clone() })
            && ({ (position.__link_).clone() } != { field!(element.__link_, next).cloned() })
        {
            {
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__link ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , (  { std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__unlink ( LvalueRef::bind((other ).clone()) , (element . __link_ ).clone() , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) , )
            };
        }
    }
    pub fn splice_62(
        this: LvalueRef<Self>,
        position: std___cpp2rust_list_iterator_std_basic_string_char___true_,
        other: LvalueRef<std_list_std_basic_string_char___std_allocator_std_basic_string_char___>,
        first: std___cpp2rust_list_iterator_std_basic_string_char___true_,
        last: std___cpp2rust_list_iterator_std_basic_string_char___true_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let position: Value<std___cpp2rust_list_iterator_std_basic_string_char___true_> =
            Rc::new(RefCell::new(position));
        let first: Value<std___cpp2rust_list_iterator_std_basic_string_char___true_> =
            Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_list_iterator_std_basic_string_char___true_> =
            Rc::new(RefCell::new(last));
        if {
            operator_eq_23(
                LvalueRef::bind(position.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            return;
        }
        'loop_: while {
            operator_ne_26(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            let mut link: Ptr<std___cpp2rust_list_link> = { (*first.borrow()).__link_.clone() };
            std___cpp2rust_list_iterator_std_basic_string_char___true_::operator_inc_6(
                LvalueRef::bind(first.as_pointer()),
            );
            {
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__link ( LvalueRef::bind(this.clone()) , { (*position.borrow()) . __link_ .clone() } , (  { std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__unlink ( LvalueRef::bind((other ).clone()) , (link ).clone() , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) , )
            };
        }
    }
    pub fn sort(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::sort_73_struct_std_less_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , <std_less_std_basic_string_char__ >::default() , )
        };
    }
    fn __delete(
        this: LvalueRef<Self>,
        mut node: Ptr<std___cpp2rust_list_node_std_basic_string_char__>,
    ) {
        let this = this.as_pointer();
        {
            __cpp2rust_delete_12(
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
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_pointer();
        field!(link, next).write((next).clone());
        field!(link, previous).write(field!(next, previous).cloned());
        field!(field!(next, previous).cloned(), next).write((link).clone());
        field!(next, previous).write((link).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return {
            let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                __v.as_pointer(),
                (link).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __unlink(
        this: LvalueRef<Self>,
        mut link: Ptr<std___cpp2rust_list_link>,
    ) -> Ptr<std___cpp2rust_list_node_std_basic_string_char__> {
        let this = this.as_pointer();
        field!(field!(link, previous).cloned(), next).write(field!(link, next).cloned());
        field!(field!(link, next).cloned(), previous).write(field!(link, previous).cloned());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
        return (link).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__>(offset_of_field!(
                std___cpp2rust_list_node_std_basic_string_char__,
                __base
            ))
        });
    }
    pub fn insert_52_const_class_std_basic_string_char__ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_std_basic_string_char___true_,
        mut first: Ptr<Vec<i8>>,
        mut last: Ptr<Vec<i8>>,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_pointer();
        let mut before: Ptr<std___cpp2rust_list_link> = field!(position.__link_, previous).cloned();
        'loop_: while { (first).clone() } != { (last).clone() } {
            {
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__link ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , (  { std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__new_75_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) , )
            };
            first.prefix_inc();
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                __v.as_pointer(),
                field!(before, next).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn merge_70_struct_std_less_class_std_basic_string_char___(
        this: LvalueRef<Self>,
        other: LvalueRef<std_list_std_basic_string_char___std_allocator_std_basic_string_char___>,
        compare: std_less_std_basic_string_char__,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let compare: Value<std_less_std_basic_string_char__> = Rc::new(RefCell::new(compare));
        if this == (other) {
            return;
        }
        let position: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_> =
            Rc::new(RefCell::new({
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::begin_19(
                    LvalueRef::bind(this.clone()),
                )
            }));
        'loop_: while {
            temporary!(__tmp_43: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_43 = Rc::new(RefCell::new({
                        std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind(this.clone()) , )
                    }))
                );
                operator_ne_25(
                    LvalueRef::bind(position.as_pointer()),
                    LvalueRef::bind(__tmp_43.as_pointer()),
                )
            }) && (!({
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::empty(
                    LvalueRef::bind((other).clone()),
                )
            }))
        } {
            if {
                std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(compare .as_pointer() ) , LvalueRef ::bind ( (  { std_list_std_basic_string_char___std_allocator_std_basic_string_char___::front_36 ( LvalueRef::bind((other ).clone()) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std___cpp2rust_list_iterator_std_basic_string_char___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , )
            } {
                {
                    temporary!(__tmp_44: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        std_list_std_basic_string_char___std_allocator_std_basic_string_char___::splice_60 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(position .as_pointer() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (other ).clone() ) , { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_44 = Rc::new(RefCell::new(  { std_list_std_basic_string_char___std_allocator_std_basic_string_char___::begin_19 ( LvalueRef::bind((other ).clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , )
                    }
                };
            } else {
                std___cpp2rust_list_iterator_std_basic_string_char___false_::operator_inc_6(
                    LvalueRef::bind(position.as_pointer()),
                );
            }
        }
        {
            temporary!(__tmp_45: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::splice_58(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_std_basic_string_char___true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_45 = Rc::new(RefCell::new({
                                    std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind(this.clone()) , )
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
    pub fn sort_73_struct_std_less_class_std_basic_string_char___(
        this: LvalueRef<Self>,
        mut compare: std_less_std_basic_string_char__,
    ) {
        let this = this.as_pointer();
        if field!(this, size_).read() < 2_usize {
            return;
        }
        object!(
            half,
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::constructor_2(
                LvalueRef::bind(field_ptr!(this, allocator_))
            )
        );
        let middle: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_> =
            Rc::new(RefCell::new({
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::begin_19(
                    LvalueRef::bind(this.clone()),
                )
            }));
        {
            let mut i: usize = (field!(this, size_).read()).wrapping_div(2_usize);
            'loop_: while i > 0_usize {
                'for_body: {
                    std___cpp2rust_list_iterator_std_basic_string_char___false_::operator_inc_6(
                        LvalueRef::bind(middle.as_pointer()),
                    );
                }
                i.prefix_dec();
            }
        }
        {
            temporary!(__tmp_46: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_47: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::splice_62(
                    LvalueRef::bind(half.as_pointer()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_std_basic_string_char___true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_46 = Rc::new(RefCell::new({
                                    std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind(half .as_pointer() ) , )
                                }))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    LvalueRef::bind((this).clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_std_basic_string_char___true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(middle.as_pointer()),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    {
                        let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_std_basic_string_char___true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_47 = Rc::new(RefCell::new({
                                    std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind(this.clone()) , )
                                }))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                )
            }
        };
        let rest: Value<Rest_29> = Rc::new(RefCell::new(Rest_29 {
            self_: (this).clone(),
            half: half.as_pointer(),
        }));
        let _dtor_rest = DestroyGuard::new(&rest);
        {
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::sort_73_struct_std_less_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , compare , )
        };
        {
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::sort_73_struct_std_less_class_std_basic_string_char___ ( LvalueRef::bind(half .as_pointer() ) , compare , )
        };
        {
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::merge_70_struct_std_less_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( half .as_pointer() ) , compare , )
        };
    }
    fn __new_75_const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Vec<i8>>>,
    ) -> Ptr<std___cpp2rust_list_node_std_basic_string_char__> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return {
            __cpp2rust_new_node_8(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        };
    }
}
impl Destructible for std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::clear(
                LvalueRef::bind(this.clone()),
            )
        };
        field!(this, end_).cloned().delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____
{
    #[offset(0)]
    #[byte_size(8)]
    end_: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    allocator_: CxxAllocator<std_unique_ptr_int__std_default_delete_int__>,
}
impl std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, end_).write(Ptr::alloc( <std___cpp2rust_list_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn back_38 ( this: LvalueRef<Self> , ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__ > { let this = this.as_pointer(); return LvalueRef ::bind ( field_ptr!((field!(field!(this , end_).cloned() , previous).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___>(offset_of_field!(std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___, __base))) , value) ) ;
} pub fn push_back_45 ( this: LvalueRef<Self> , value: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) { let this = this.as_pointer(); let value = value.as_pointer();   { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__link ( LvalueRef::bind(this.clone()) , field!(this , end_).cloned() , (  { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__new_75_class_std_unique_ptr_int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_list_link > = field!(field!(this , end_).cloned() , next).cloned() ;
;
;
'loop_: while  { (link ).clone() } != { field!(this , end_).cloned()  }  { let mut next : Ptr< std___cpp2rust_list_link > = field!(link , next).cloned() ;
;
;
  { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___>(offset_of_field!(std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___, __base))) , ) }   ;
link = (next ).clone() ;
} ( { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} fn __delete ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___ > , ) { let this = this.as_pointer();   { __cpp2rust_delete_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , end_).cloned() , next) .write( field!(this , end_).cloned() ) ;
field!(field!(this , end_).cloned() , previous) .write( field!(this , end_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __link ( this: LvalueRef<Self> , mut next : Ptr< std___cpp2rust_list_link > , mut link : Ptr< std___cpp2rust_list_link > , ) -> std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ { let this = this.as_pointer(); field!(link , next) .write( (next ).clone() ) ;
field!(link , previous) .write( field!(next , previous).cloned() ) ;
field!(field!(next , previous).cloned() , next) .write( (link ).clone() ) ;
field!(next , previous) .write( (link ).clone() ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_::constructor_2(__v.as_pointer(), (link ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __new_75_class_std_unique_ptr_int_ ( this: LvalueRef<Self> , args: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) -> Ptr< std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___ > { let this = this.as_pointer(); let args = args.as_pointer(); return   { __cpp2rust_new_node_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} }
impl Destructible for std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , end_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
pub fn operator_eq_30(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ { std_list_int__std_allocator_int__::size(LvalueRef::bind((a).clone())) } } == {
        { std_list_int__std_allocator_int__::size(LvalueRef::bind((b).clone())) }
    }) && ({
        __cpp2rust_equal_18(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn operator_lt_31(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { __cpp2rust_less_21(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, TriviallyDefaultConstructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct Rest_27 {
    #[offset(0)]
    #[byte_size(8)]
    pub self_: Ptr<std_list_int__std_allocator_int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub half: Ptr<std_list_int__std_allocator_int__>,
}
impl Destructible for Rest_27 {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_36: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_int__std_allocator_int__::splice_58(
                    LvalueRef::bind((field!(this, self_).cloned()).clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_36 = Rc::new(RefCell::new({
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
#[derive(
    Clone, CppRecord, VaArg, TriviallyDefaultConstructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct Rest_28 {
    #[offset(0)]
    #[byte_size(8)]
    pub self_: Ptr<std_list_int__std_allocator_int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub half: Ptr<std_list_int__std_allocator_int__>,
}
impl Destructible for Rest_28 {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_39: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_int__std_allocator_int__::splice_58(
                    LvalueRef::bind((field!(this, self_).cloned()).clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_39 = Rc::new(RefCell::new({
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
#[derive(
    Clone, CppRecord, VaArg, TriviallyDefaultConstructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct Rest_29 {
    #[offset(0)]
    #[byte_size(8)]
    pub self_: Ptr<std_list_std_basic_string_char___std_allocator_std_basic_string_char___>,
    #[offset(8)]
    #[byte_size(8)]
    pub half: Ptr<std_list_std_basic_string_char___std_allocator_std_basic_string_char___>,
}
impl Destructible for Rest_29 {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_48: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::splice_58(
                    LvalueRef::bind((field!(this, self_).cloned()).clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_std_basic_string_char___true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_48 = Rc::new(RefCell::new({
                                    std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind((field!(this , self_).cloned() ).clone()) , )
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
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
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
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__assign_8_int_ptr_struct_std_default_delete_int__1 ( LvalueRef::bind(field_ptr!(this , data_) ) ,   { std_unique_ptr_int__std_default_delete_int__::release ( LvalueRef::bind((other ).clone()) , ) }   , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        };
        return LvalueRef::bind((this).clone());
    }
}
pub fn make_unique_32(
    __return: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return.clone(),
        Ptr::alloc(args.read()),
    );
    return;
}
pub fn pr_33(l: LvalueRef<Const<std_list_int__std_allocator_int__>>) {
    let l = l.const_cast();
    {
        let __begin0: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new({
            std_list_int__std_allocator_int__::begin_20(LvalueRef::bind((l).clone()))
        }));
        let __end0: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new({
            std_list_int__std_allocator_int__::end_23(LvalueRef::bind((l).clone()))
        }));
        'loop_: while {
            operator_ne_19(
                LvalueRef::bind(__begin0.as_pointer()),
                LvalueRef::bind(__end0.as_pointer()),
            )
        } {
            'for_body: {
                let x: Ptr<i32> = ({
                    std___cpp2rust_list_iterator_int__true_::operator_deref(LvalueRef::bind(
                        __begin0.as_pointer(),
                    ))
                })
                .const_cast();
                printf!(b"%d ", x.read());
            }
            std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                __begin0.as_pointer(),
            ));
        }
    }
    printf!(b"(%zu)\n", {
        std_list_int__std_allocator_int__::size(LvalueRef::bind((l).clone()))
    });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(4)]
pub struct T {
    #[offset(0)]
    pub v: i32,
}
impl T {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
        printf!(b"+%d ", v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<T>>) {
        let o = o.const_cast();
        field!(this, v).write(field!(o, v).read());
        printf!(b"c%d ", field!(this, v).read());
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<T>) {
        let o = o.as_pointer();
        field!(this, v).write(field!(o, v).read());
        field!(o, v).write(-1_i32);
        printf!(b"m%d ", field!(this, v).read());
    }
}
impl Destructible for T {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"-%d ", field!(this, v).read());
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(l, std_list_int__std_allocator_int__, |l| {
        temporary!(__tmp_50: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_49: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_51: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_list_int__std_allocator_int__::constructor_6(
            l.clone(),
            ParameterObject::bind(temporary!(
                __tmp_49 = Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(__tmp_50 = Rc::new(RefCell::new(Box::<[_]>::from([5, 3, 9, 3,]))))
                        .decay(),
                    4
                )))
            )),
            LvalueRef::bind(temporary!(
                __tmp_51 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
            )),
        )
    });
    {
        temporary!(__tmp_52: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_52 = Rc::new(RefCell::new(1)));
            std_list_int__std_allocator_int__::push_front_41(
                LvalueRef::bind(l.as_pointer()),
                RvalueRef::bind(__tmp_52.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_53: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_53 = Rc::new(RefCell::new(7)));
            std_list_int__std_allocator_int__::push_back_45(
                LvalueRef::bind(l.as_pointer()),
                RvalueRef::bind(__tmp_53.as_pointer()),
            )
        }
    };
    {
        pr_33(LvalueRef::bind(l.as_pointer()))
    };
    {
        std_list_int__std_allocator_int__::sort(LvalueRef::bind(l.as_pointer()))
    };
    {
        pr_33(LvalueRef::bind(l.as_pointer()))
    };
    {
        std_list_int__std_allocator_int__::reverse(LvalueRef::bind(l.as_pointer()))
    };
    {
        pr_33(LvalueRef::bind(l.as_pointer()))
    };
    {
        temporary!(__tmp_54: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_54 = Rc::new(RefCell::new(3)));
            std_list_int__std_allocator_int__::remove(
                LvalueRef::bind(l.as_pointer()),
                LvalueRef::bind(__tmp_54.as_pointer()),
            )
        }
    };
    {
        pr_33(LvalueRef::bind(l.as_pointer()))
    };
    object!(it, std___cpp2rust_list_iterator_int__false_, |it| {
        temporary!(__tmp_55: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_56: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_57: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_57 = Rc::new(RefCell::new(7)));
            {
                let __it = (temporary!(
                    __tmp_55 = Rc::new(RefCell::new({
                        std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(l.as_pointer()))
                    }))
                ))
                .bind_parameter_object();
                let __last = (temporary!(
                    __tmp_56 = Rc::new(RefCell::new({
                        std_list_int__std_allocator_int__::end_22(LvalueRef::bind(l.as_pointer()))
                    }))
                ))
                .bind_parameter_object();
                let __value = <i32>::reference_from((__tmp_57.as_pointer()).bind_lvalue_const());
                while NotEqualComparable::is_not_equal(
                    __it.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                    __value.clone(),
                ) {
                    PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                }
                Constructor::construct(it.clone(), (__it.as_pointer().bind_rvalue(),));
            }
        }
    });
    {
        temporary!(__tmp_58: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = l.as_pointer();
            temporary!(__tmp_58 = Rc::new(RefCell::new(100)));
            std_list_int__std_allocator_int__::insert_50(
                LvalueRef::bind(__object),
                {
                    let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        __v.as_pointer(),
                        LvalueRef::bind(it.as_pointer()),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_58.as_pointer()),
            )
        }
    };
    MoveAssignable::move_assign(
        (it.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new({
            std_list_int__std_allocator_int__::erase_54(LvalueRef::bind(l.as_pointer()), {
                let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(it.as_pointer()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        })))
        .as_pointer())
        .bind_rvalue(),
    )
    .as_pointer();
    printf!(
        b"%d\n",
        ({
            std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                it.as_pointer(),
            ))
        })
        .as_pointer()
        .read()
    );
    {
        pr_33(LvalueRef::bind(l.as_pointer()))
    };
    object!(m, std_list_int__std_allocator_int__, |m| {
        temporary!(__tmp_59: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_60: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_list_int__std_allocator_int__::constructor_4(
            m.clone(),
            3_usize,
            LvalueRef::bind(temporary!(__tmp_59 = Rc::new(RefCell::new(4)))),
            LvalueRef::bind(temporary!(
                __tmp_60 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
            )),
        )
    });
    {
        temporary!(__tmp_61: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            std_list_int__std_allocator_int__::splice_58(
                LvalueRef::bind(l.as_pointer()),
                {
                    let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        __v.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_61 = Rc::new(RefCell::new({
                                next_34(
                                    {
                                        std_list_int__std_allocator_int__::begin_19(
                                            LvalueRef::bind(l.as_pointer()),
                                        )
                                    },
                                    1_isize,
                                )
                            }))
                        )),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                LvalueRef::bind(m.as_pointer()),
            )
        }
    };
    {
        pr_33(LvalueRef::bind(l.as_pointer()))
    };
    {
        pr_33(LvalueRef::bind(m.as_pointer()))
    };
    {
        std_list_int__std_allocator_int__::unique(LvalueRef::bind(l.as_pointer()))
    };
    {
        pr_33(LvalueRef::bind(l.as_pointer()))
    };
    {
        temporary!(__tmp_63: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_62: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_62 = Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(__tmp_63 = Rc::new(RefCell::new(Box::<[_]>::from([2, 1,])))).decay(),
                    2
                )))
            );
            std_list_int__std_allocator_int__::assign_17(
                LvalueRef::bind(m.as_pointer()),
                ParameterObject::bind(__tmp_62.as_pointer()),
            )
        }
    };
    {
        std_list_int__std_allocator_int__::sort_73_class__lambda_at_std_list_cpp_45_10_(
            LvalueRef::bind(l.as_pointer()),
            FnPtr::<fn(i32, i32) -> bool>::new(|mut a: i32, mut b: i32| -> bool {
                {
                    return a > b;
                }
            }),
        )
    };
    {
        std_list_int__std_allocator_int__::merge_70_struct_std_greater_int_(
            LvalueRef::bind(m.as_pointer()),
            LvalueRef::bind(l.as_pointer()),
            <std_greater_int_>::default(),
        )
    };
    {
        pr_33(LvalueRef::bind(m.as_pointer()))
    };
    object!(
        n,
        std_list_int__std_allocator_int__::constructor_7(LvalueRef::bind(m.as_pointer()))
    );
    {
        std_list_int__std_allocator_int__::resize_34(LvalueRef::bind(n.as_pointer()), 2_usize)
    };
    printf!(
        b"%d%d %d %d\n",
        ({
            operator_eq_30(
                LvalueRef::bind(n.as_pointer()),
                LvalueRef::bind(m.as_pointer()),
            )
        }) as i32,
        ({
            operator_lt_31(
                LvalueRef::bind(n.as_pointer()),
                LvalueRef::bind(m.as_pointer()),
            )
        }) as i32,
        ({ std_list_int__std_allocator_int__::front_36(LvalueRef::bind(n.as_pointer()),) })
            .as_pointer()
            .read(),
        ({ std_list_int__std_allocator_int__::back_38(LvalueRef::bind(n.as_pointer()),) })
            .as_pointer()
            .read()
    );
    {
        let i: Value<std_reverse_iterator_std___cpp2rust_list_iterator_int__false__> =
            Rc::new(RefCell::new({
                std_list_int__std_allocator_int__::rbegin_25(LvalueRef::bind(m.as_pointer()))
            }));
        'loop_: while {
            temporary!(__tmp_64: Value<std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_64 = Rc::new(RefCell::new({
                        std_list_int__std_allocator_int__::rend_28(LvalueRef::bind(m.as_pointer()))
                    }))
                );
                operator_ne_1(
                    LvalueRef::bind(i.as_pointer()),
                    LvalueRef::bind(__tmp_64.as_pointer()),
                )
            }
        } {
            'for_body: {
                printf!( b"%d " ,  (  { std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ :: operator_deref ( LvalueRef::bind(i .as_pointer() ) , ) }   ).as_pointer().read()  );
            }
            std_reverse_iterator_std___cpp2rust_list_iterator_int__false__::operator_inc_8(
                LvalueRef::bind(i.as_pointer()),
            );
        }
    }
    printf!(b"\n");
    {
        object!(t, std_list_T__std_allocator_T__::constructor_1());
        {
            temporary!(__tmp_65: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_65 = Rc::new(RefCell::new(1)));
                std_list_T__std_allocator_T__::emplace_back_46_int(
                    LvalueRef::bind(t.as_pointer()),
                    RvalueRef::bind(__tmp_65.as_pointer()),
                )
            }
        };
        {
            temporary!(__tmp_66: Value<T > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = t.as_pointer();
                temporary!(__tmp_66, T::constructor_1(__tmp_66.as_pointer(), 2));
                std_list_T__std_allocator_T__::push_back_45(
                    LvalueRef::bind(__object),
                    RvalueRef::bind(__tmp_66.as_pointer()),
                )
            }
        };
        {
            temporary!(__tmp_67: Value<T > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = t.as_pointer();
                temporary!(__tmp_67, T::constructor_1(__tmp_67.as_pointer(), 3));
                std_list_T__std_allocator_T__::push_front_41(
                    LvalueRef::bind(__object),
                    RvalueRef::bind(__tmp_67.as_pointer()),
                )
            }
        };
        {
            std_list_T__std_allocator_T__::pop_back(LvalueRef::bind(t.as_pointer()))
        };
        printf!(b"\n");
    }
    printf!(b"\n");
    object!(
        s,
        std_list_std_basic_string_char___std_allocator_std_basic_string_char___,
        |s| {
            temporary!(__tmp_69: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_68: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_70: Value<CxxAllocator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::constructor_6(
                s.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_68 = Rc::new(RefCell::new(CxxInitializerList::new(
                        temporary!(
                            __tmp_69 = Rc::new(RefCell::new(Box::<[_]>::from([
                                {
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                },
                                {
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                },
                            ])))
                        )
                        .decay(),
                        2
                    )))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_70 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
                )),
            )
        }
    );
    {
        std_list_std_basic_string_char___std_allocator_std_basic_string_char___::sort(
            LvalueRef::bind(s.as_pointer()),
        )
    };
    {
        let __begin1: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_> =
            Rc::new(RefCell::new({
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::begin_19(
                    LvalueRef::bind(s.as_pointer()),
                )
            }));
        let __end1: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_> =
            Rc::new(RefCell::new({
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22(
                    LvalueRef::bind(s.as_pointer()),
                )
            }));
        'loop_: while {
            operator_ne_25(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        } {
            'for_body: {
                let x: Ptr<Vec<i8>> = ({
                    std___cpp2rust_list_iterator_std_basic_string_char___false_::operator_deref(
                        LvalueRef::bind(__begin1.as_pointer()),
                    )
                })
                .as_pointer();
                printf!(b"%s ", x.decay());
            }
            std___cpp2rust_list_iterator_std_basic_string_char___false_::operator_inc_6(
                LvalueRef::bind(__begin1.as_pointer()),
            );
        }
    }
    object!(u, std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::constructor_1());
    {
        temporary!(__tmp_72: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_71: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = u.as_pointer();
            temporary!(__tmp_71, {
                temporary!(__tmp_72 = Rc::new(RefCell::new(5)));
                make_unique_32(
                    __tmp_71.as_pointer(),
                    RvalueRef::bind(__tmp_72.as_pointer()),
                )
            });
            std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::push_back_45 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_71.as_pointer() ) , )
        }
    };
    printf!( b"%d %d\n" ,  (  { std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind((  { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::back_38 ( LvalueRef::bind(u .as_pointer() ) , ) }   ).as_pointer() ) , ) }   ).as_pointer().read()  ,   ( { distance_35 (   { std_list_std_basic_string_char___std_allocator_std_basic_string_char___::begin_19 ( LvalueRef::bind(s .as_pointer() ) , ) }   ,   { std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind(s .as_pointer() ) , ) }   , ) } ) as i32   );
    assign!(n = RvalueRef(m));
    {
        pr_33(LvalueRef::bind(n.as_pointer()))
    };
    {
        pr_33(LvalueRef::bind(m.as_pointer()))
    };
    return 0;
}
pub fn advance_by_36(
    it: LvalueRef<std___cpp2rust_list_iterator_int__false_>,
    mut n: i64,
    _a2: BidirectionalIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<BidirectionalIteratorTag> = Rc::new(RefCell::new(_a2));
    'loop_: while n > 0_i64 {
        'for_body: {
            std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind((it).clone()));
        }
        n.prefix_dec();
    }
    'loop_: while n < 0_i64 {
        'for_body: {
            std___cpp2rust_list_iterator_int__false_::operator_dec_8(LvalueRef::bind((it).clone()));
        }
        n.prefix_inc();
    }
}
pub fn advance_37(it: LvalueRef<std___cpp2rust_list_iterator_int__false_>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_36(LvalueRef::bind((it).clone()), n, BidirectionalIteratorTag)
    };
}
pub fn distance_between_38(
    first: std___cpp2rust_list_iterator_std_basic_string_char___false_,
    last: std___cpp2rust_list_iterator_std_basic_string_char___false_,
    _a2: InputIteratorTag,
) -> isize {
    let first: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_> =
        Rc::new(RefCell::new(first));
    let last: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_> =
        Rc::new(RefCell::new(last));
    let _a2: Value<InputIteratorTag> = Rc::new(RefCell::new(_a2));
    let mut n: isize = 0_isize;
    'loop_: while {
        operator_ne_25(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        'for_body: {
            n.prefix_inc();
        }
        std___cpp2rust_list_iterator_std_basic_string_char___false_::operator_inc_6(
            LvalueRef::bind(first.as_pointer()),
        );
    }
    return n;
}
pub fn distance_35(
    mut first: std___cpp2rust_list_iterator_std_basic_string_char___false_,
    mut last: std___cpp2rust_list_iterator_std_basic_string_char___false_,
) -> isize {
    return { distance_between_38(first, last, InputIteratorTag) };
}
pub fn next_34(
    it: std___cpp2rust_list_iterator_int__false_,
    mut n: isize,
) -> std___cpp2rust_list_iterator_int__false_ {
    let it: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new(it));
    {
        advance_37(LvalueRef::bind(it.as_pointer()), n as i64)
    };
    return (*it.borrow()).clone();
}
impl Swappable for std___cpp2rust_list_iterator_int__true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_list_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std___cpp2rust_list_iterator_int__false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_list_iterator_int__false_ {
    type IndirectionResult = LvalueRef<i32>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_int__false_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_int__false_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_list_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_list_iterator_int__false_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_list_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_list_iterator_int__false_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_list_iterator_int__false_
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write({ operator_eq_24(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_list_iterator_int__false_
{
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write({ operator_ne_2(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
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
impl CopyAssignable for std_list_T__std_allocator_T__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_list_T__std_allocator_T__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_list_T__std_allocator_T__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_list_T__std_allocator_T__::move_assign is never defined")
    }
}
impl CopyAssignable for std_list_int__std_allocator_int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_list_int__std_allocator_int__::copy_assign is never defined")
    }
}
impl CopyAssignable for std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_list_std_basic_string_char___std_allocator_std_basic_string_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_list_std_basic_string_char___std_allocator_std_basic_string_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::copy_assign is never defined") } }
impl MoveAssignable for std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::move_assign is never defined") } }
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
}
