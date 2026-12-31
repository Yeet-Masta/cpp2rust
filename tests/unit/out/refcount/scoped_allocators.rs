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
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_vector_int__Arena_int____false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_vector_int__Arena_int____false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_vector_int__Arena_int____false__
{
    type DifferenceType = isize;
    type ValueType = CxxVector<i32, Arena_int_>;
    type Pointer = Ptr<CxxVector<i32, Arena_int_>>;
    type Reference = LvalueRef<CxxVector<i32, Arena_int_>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_vector_int__Arena_int____true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_std_vector_int__Arena_int____true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_vector_int__Arena_int____true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_vector_int__Arena_int____true__
{
    type DifferenceType = isize;
    type ValueType = CxxVector<i32, Arena_int_>;
    type Pointer = Ptr<CxxVector<i32, Arena_int_>>;
    type Reference = LvalueRef<Const<CxxVector<i32, Arena_int_>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false__ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<CxxVector<i32, Arena_int_>>) ; type Pointer = Ptr< (Value<i32>, Value<CxxVector<i32, Arena_int_>>) > ; type Reference = LvalueRef<(Value<i32>, Value<CxxVector<i32, Arena_int_>>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____true__ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<CxxVector<i32, Arena_int_>>) ; type Pointer = Ptr< (Value<i32>, Value<CxxVector<i32, Arena_int_>>) > ; type Reference = LvalueRef<Const<(Value<i32>, Value<CxxVector<i32, Arena_int_>>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
libcc2rs::shared_static!(
    pub static allocator_arg_0: Value<std_allocator_arg_t> =
        Rc::new(RefCell::new(<std_allocator_arg_t>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_passes_allocator_std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___
{}
impl std___cpp2rust_passes_allocator_std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ { pub fn get ( allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ >>, ) -> LvalueRef<Const<std_scoped_allocator_adaptor_Arena_int__ >> { let allocator = allocator.const_cast(); return LvalueRef ::bind ( (( { std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__::inner_allocator_7 ( LvalueRef::bind((allocator ).clone()) , ) } ) ).const_cast() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_passes_allocator_std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______
{}
impl std___cpp2rust_passes_allocator_std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ { pub fn get ( allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>, ) -> LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >> { let allocator = allocator.const_cast(); return LvalueRef ::bind ( (( { std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::inner_allocator_7 ( LvalueRef::bind((allocator ).clone()) , ) } ) ).const_cast() ) ;
} }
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
pub struct std___cpp2rust_using_allocator_std_vector_int__Arena_int___ {}
impl std___cpp2rust_using_allocator_std_vector_int__Arena_int___ {
    pub fn make_1_class_std_scoped_allocator_adaptor_struct_Arena_class_std_vector_int__struct_Arena_int________int_int(
        __return: Ptr<CxxVector<i32, Arena_int_>>,
        allocator: LvalueRef<
            Const<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____>,
        >,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let allocator = allocator.const_cast();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        {
            {
                {
                    temporary!(__tmp_0: Value<Arena_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    CxxVector::construct(
                        (__return.clone()),
                        (
                            ((args_1.read()) as usize),
                            ((args_2).clone()).bind_lvalue_const(),
                            (temporary!(
                                __tmp_0,
                                Arena_int_::constructor_2_1(
                                    __tmp_0.as_pointer(),
                                    LvalueRef::bind(field_ptr!(allocator, __base))
                                )
                            ))
                            .bind_lvalue_const(),
                        ),
                    )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn make_1_class_std_scoped_allocator_adaptor_struct_Arena_class_std_vector_int__struct_Arena_int________class_std_vector_int__struct_Arena_int___(
        __return: Ptr<CxxVector<i32, Arena_int_>>,
        allocator: LvalueRef<
            Const<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____>,
        >,
        args: RvalueRef<CxxVector<i32, Arena_int_>>,
    ) {
        let allocator = allocator.const_cast();
        let args = args.as_pointer();
        {
            {
                {
                    temporary!(__tmp_1: Value<Arena_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    CxxVector::construct(
                        (__return.clone()),
                        (
                            ((args).clone()).bind_rvalue(),
                            (temporary!(
                                __tmp_1,
                                Arena_int_::constructor_2_1(
                                    __tmp_1.as_pointer(),
                                    LvalueRef::bind(field_ptr!(allocator, __base))
                                )
                            ))
                            .bind_lvalue_const(),
                        ),
                    )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn make_1_class_std_scoped_allocator_adaptor_struct_Arena_int___(
        __return: Ptr<CxxVector<i32, Arena_int_>>,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_int__>>,
    ) {
        let allocator = allocator.const_cast();
        {
            {
                CxxVector::construct(
                    (__return.clone()),
                    ((field_ptr!(allocator, __base)).bind_lvalue_const(),),
                );
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn make_1_class_std_scoped_allocator_adaptor_struct_Arena_int____const_class_std_vector_int__struct_Arena_int____ref(
        __return: Ptr<CxxVector<i32, Arena_int_>>,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_int__>>,
        args: LvalueRef<Const<CxxVector<i32, Arena_int_>>>,
    ) {
        let allocator = allocator.const_cast();
        let args = args.const_cast();
        {
            {
                CxxVector::construct(
                    (__return.clone()),
                    (
                        ((args).clone()).bind_lvalue_const(),
                        (field_ptr!(allocator, __base)).bind_lvalue_const(),
                    ),
                );
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int_________(
        __return: Ptr<CxxVector<i32, Arena_int_>>,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
    ) {
        let allocator = allocator.const_cast();
        {
            {
                {
                    temporary!(__tmp_2: Value<Arena_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    CxxVector::construct(
                        (__return.clone()),
                        ((temporary!(
                            __tmp_2,
                            Arena_int_::constructor_2_2(
                                __tmp_2.as_pointer(),
                                LvalueRef::bind(field_ptr!(allocator, __base))
                            )
                        ))
                        .bind_lvalue_const(),),
                    )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________class_std_vector_int__struct_Arena_int___(
        __return: Ptr<CxxVector<i32, Arena_int_>>,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        args: RvalueRef<CxxVector<i32, Arena_int_>>,
    ) {
        let allocator = allocator.const_cast();
        let args = args.as_pointer();
        {
            {
                {
                    temporary!(__tmp_3: Value<Arena_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    CxxVector::construct(
                        (__return.clone()),
                        (
                            ((args).clone()).bind_rvalue(),
                            (temporary!(
                                __tmp_3,
                                Arena_int_::constructor_2_2(
                                    __tmp_3.as_pointer(),
                                    LvalueRef::bind(field_ptr!(allocator, __base))
                                )
                            ))
                            .bind_lvalue_const(),
                        ),
                    )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_class_std_vector_int__struct_Arena_int____ref(
        __return: Ptr<CxxVector<i32, Arena_int_>>,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        args: LvalueRef<Const<CxxVector<i32, Arena_int_>>>,
    ) {
        let allocator = allocator.const_cast();
        let args = args.const_cast();
        {
            {
                {
                    temporary!(__tmp_4: Value<Arena_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    CxxVector::construct(
                        (__return.clone()),
                        (
                            ((args).clone()).bind_lvalue_const(),
                            (temporary!(
                                __tmp_4,
                                Arena_int_::constructor_2_2(
                                    __tmp_4.as_pointer(),
                                    LvalueRef::bind(field_ptr!(allocator, __base))
                                )
                            ))
                            .bind_lvalue_const(),
                        ),
                    )
                };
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
pub struct std___cpp2rust_using_allocator_std_pair_const_int__std_vector_int__Arena_int____ {}
impl std___cpp2rust_using_allocator_std_pair_const_int__std_vector_int__Arena_int____ {
    pub fn make_2_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_int_ref_const_class_std_vector_int__struct_Arena_int____ref(
        __return: Ptr<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)>,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        first: LvalueRef<Const<i32>>,
        second: LvalueRef<Const<CxxVector<i32, Arena_int_>>>,
    ) {
        let allocator = allocator.const_cast();
        let first = first.const_cast();
        let second = second.const_cast();
        {
            ((__return.clone()).with(|__p| __p.0.as_pointer())).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_int_ref ( LvalueRef ::bind ( (allocator ).clone() ) , LvalueRef ::bind ( (first ).clone() ) , ) } ) ) ;
            ({
                std___cpp2rust_using_allocator_std_vector_int__Arena_int___::make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_class_std_vector_int__struct_Arena_int____ref ( (__return.clone()).with(|__p| __p.1.as_pointer()) , LvalueRef ::bind ( (allocator ).clone() ) , LvalueRef ::bind ( (second ).clone() ) , )
            });
        };
        return;
    }
    pub fn make_2_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_int_class_std_vector_int__struct_Arena_int___(
        __return: Ptr<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)>,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        first: RvalueRef<Const<i32>>,
        second: RvalueRef<CxxVector<i32, Arena_int_>>,
    ) {
        let allocator = allocator.const_cast();
        let first = first.const_cast();
        let second = second.as_pointer();
        {
            ((__return.clone()).with(|__p| __p.0.as_pointer())).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_int ( LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (first ).clone() ) , ) } ) ) ;
            ({
                std___cpp2rust_using_allocator_std_vector_int__Arena_int___::make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________class_std_vector_int__struct_Arena_int___ ( (__return.clone()).with(|__p| __p.1.as_pointer()) , LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (second ).clone() ) , )
            });
        };
        return;
    }
    pub fn make_3_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_int_class_std_vector_int__struct_Arena_int___(
        __return: Ptr<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)>,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        value: LvalueRef<Const<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)>>,
    ) {
        let allocator = allocator.const_cast();
        let value = value.const_cast();
        ({
            std___cpp2rust_using_allocator_std_pair_const_int__std_vector_int__Arena_int____::make_2_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_int_ref_const_class_std_vector_int__struct_Arena_int____ref ( __return.clone() , LvalueRef ::bind ( (allocator ).clone() ) , LvalueRef ::bind ( { ((*value.upgrade().deref()) ).0 .as_pointer()  } ) , LvalueRef ::bind ( { ((*value.upgrade().deref()) ).1 .as_pointer()  } ) , )
        });
        return;
    }
    pub fn make_5_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_int_class_std_vector_int__struct_Arena_int___(
        __return: Ptr<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)>,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        value: RvalueRef<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)>,
    ) {
        let allocator = allocator.const_cast();
        let value = value.as_pointer();
        ({
            std___cpp2rust_using_allocator_std_pair_const_int__std_vector_int__Arena_int____::make_2_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_int_class_std_vector_int__struct_Arena_int___ ( __return.clone() , LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( { ((*value.upgrade().deref()) ).0 .as_pointer()  } ) , RvalueRef ::bind ( { ((*value.upgrade().deref()) ).1 .as_pointer()  } ) , )
        });
        return;
    }
    pub fn make_6_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________int(
        __return: Ptr<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)>,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        mut _a1: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
    ) {
        let allocator = allocator.const_cast();
        let key = key.as_pointer();
        {
            ((__return.clone()).with(|__p| __p.0.as_pointer())).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________int ( LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
            ({
                std___cpp2rust_using_allocator_std_vector_int__Arena_int___::make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int_________ ( (__return.clone()).with(|__p| __p.1.as_pointer()) , LvalueRef ::bind ( (allocator ).clone() ) , )
            });
        };
        return;
    }
    pub fn make_6_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________int_class_std_vector_int__struct_Arena_int___(
        __return: Ptr<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)>,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        mut _a1: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
        args: RvalueRef<CxxVector<i32, Arena_int_>>,
    ) {
        let allocator = allocator.const_cast();
        let key = key.as_pointer();
        let args = args.as_pointer();
        {
            ((__return.clone()).with(|__p| __p.0.as_pointer())).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________int ( LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
            ({
                std___cpp2rust_using_allocator_std_vector_int__Arena_int___::make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________class_std_vector_int__struct_Arena_int___ ( (__return.clone()).with(|__p| __p.1.as_pointer()) , LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , )
            });
        };
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_using_allocator_int_ {}
impl std___cpp2rust_using_allocator_int_ {
    pub fn make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________int(
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        args: RvalueRef<i32>,
    ) -> i32 {
        let allocator = allocator.const_cast();
        let args = args.as_pointer();
        {
            return (args.read());
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn make_1_class_std_scoped_allocator_adaptor_class_std_allocator_int____int(
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_std_allocator_int__>>,
        args: RvalueRef<i32>,
    ) -> i32 {
        let allocator = allocator.const_cast();
        let args = args.as_pointer();
        {
            return (args.read());
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_int_ref(
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        args: LvalueRef<Const<i32>>,
    ) -> i32 {
        let allocator = allocator.const_cast();
        let args = args.const_cast();
        {
            return (args.read());
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_int(
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        args: RvalueRef<Const<i32>>,
    ) -> i32 {
        let allocator = allocator.const_cast();
        let args = args.const_cast();
        {
            return (args.read());
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_allocation_std___cpp2rust_list_node_std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ { #[offset(0)] #[byte_size(12)] pub allocator : std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ , #[offset(16)] #[byte_size(8)] pub object : Ptr< std___cpp2rust_list_node_std_vector_int__Arena_int___ > , }
impl std___cpp2rust_allocation_std___cpp2rust_list_node_std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ { pub  fn constructor_1(this: Ptr<Self>, other: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ >>, ) { let other = other.const_cast(); std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__::constructor_4_1(field_ptr!(this, allocator), LvalueRef::bind((other ).clone() )) ;
field!(this, object).write(( { allocator_traits_allocate_1 ( LvalueRef ::bind ( field_ptr!(this , allocator) ) , 1_usize , ) } ) ); } pub fn release ( this: LvalueRef<Self> , ) -> Ptr< std___cpp2rust_list_node_std_vector_int__Arena_int___ > { let this = this.as_pointer(); let mut released : Ptr< std___cpp2rust_list_node_std_vector_int__Arena_int___ > = this .with(|__s| __s . object .clone()) ;
;
;
field!(this , object) .write( Ptr::<std___cpp2rust_list_node_std_vector_int__Arena_int___>::null() ) ;
return released ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_allocation_std___cpp2rust_list_node_std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ >>, ) { let _a0 = _a0.const_cast(); std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__::constructor_3(field_ptr!(this, allocator), LvalueRef::bind(field_ptr!(_a0 , allocator) )) ;
field!(this, object).write(_a0.with(|__s| __s . object .clone()) ); } }
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_list_node_std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . object .clone()) ).is_null() ) { ( { allocator_traits_deallocate_2 ( LvalueRef ::bind ( field_ptr!(this , allocator) ) , this .with(|__s| __s . object .clone()) , 1_usize , ) } ) ;
} } }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ { #[offset(0)] #[byte_size(8)] pub allocator : std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ , #[offset(8)] #[byte_size(8)] pub object : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ > , }
impl std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ { pub  fn constructor_1(this: Ptr<Self>, other: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>, ) { let other = other.const_cast(); std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______::constructor_4_1(field_ptr!(this, allocator), LvalueRef::bind((other ).clone() )) ;
field!(this, object).write(( { allocator_traits_allocate_3 ( LvalueRef ::bind ( field_ptr!(this , allocator) ) , 1_usize , ) } ) ); } pub fn release ( this: LvalueRef<Self> , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ > { let this = this.as_pointer(); let mut released : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ > = this .with(|__s| __s . object .clone()) ;
;
;
field!(this , object) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____>::null() ) ;
return released ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ >>, ) { let _a0 = _a0.const_cast(); std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______::constructor_3(field_ptr!(this, allocator), LvalueRef::bind(field_ptr!(_a0 , allocator) )) ;
field!(this, object).write(_a0.with(|__s| __s . object .clone()) ); } }
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . object .clone()) ).is_null() ) { ( { allocator_traits_deallocate_4 ( LvalueRef ::bind ( field_ptr!(this , allocator) ) , this .with(|__s| __s . object .clone()) , 1_usize , ) } ) ;
} } }
pub fn __cpp2rust_new_node_5(
    allocator: LvalueRef<
        Const<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__>,
    >,
) -> Ptr<std___cpp2rust_list_node_std_vector_int__Arena_int___> {
    let allocator = allocator.const_cast();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_list_node_std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                let __p = (({ (*allocation.borrow()).object.clone() }).to_any())
                    .reinterpret_cast::<std___cpp2rust_list_node_std_vector_int__Arena_int___>(
                );
                std___cpp2rust_list_node_std_vector_int__Arena_int___::constructor_2_1(__p.clone(), allocator_arg_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((( { std___cpp2rust_passes_allocator_std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::get ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ).const_cast() )) ;
                __p
            };
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_list_node_std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_6(
    allocator: LvalueRef<
        Const<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__>,
    >,
    args: LvalueRef<Const<CxxVector<i32, Arena_int_>>>,
) -> Ptr<std___cpp2rust_list_node_std_vector_int__Arena_int___> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_list_node_std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                let __p = (({ (*allocation.borrow()).object.clone() }).to_any())
                    .reinterpret_cast::<std___cpp2rust_list_node_std_vector_int__Arena_int___>(
                );
                std___cpp2rust_list_node_std_vector_int__Arena_int___::constructor_2_2(__p.clone(), allocator_arg_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((( { std___cpp2rust_passes_allocator_std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::get ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ).const_cast() ), LvalueRef::bind((args ).clone() )) ;
                __p
            };
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_list_node_std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_7(
    allocator: LvalueRef<
        Const<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    >,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                let __p = (({ (*allocation.borrow()) . object .clone() } ).to_any() ).reinterpret_cast::<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ >();
                std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____::constructor_3_1(__p.clone(), allocator_arg_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((( { std___cpp2rust_passes_allocator_std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::get ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ).const_cast() ), RvalueRef::bind((args_1 ).clone() ), RvalueRef::bind((args_2 ).clone() )) ;
                __p
            };
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_8(
    allocator: LvalueRef<
        Const<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    >,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<CxxVector<i32, Arena_int_>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                let __p = (({ (*allocation.borrow()) . object .clone() } ).to_any() ).reinterpret_cast::<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ >();
                std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____::constructor_3_2(__p.clone(), allocator_arg_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((( { std___cpp2rust_passes_allocator_std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::get ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ).const_cast() ), RvalueRef::bind((args_1 ).clone() ), RvalueRef::bind((args_2 ).clone() ), RvalueRef::bind((args_3 ).clone() )) ;
                __p
            };
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_9(
    allocator: LvalueRef<
        Const<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    >,
    args: LvalueRef<Const<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                let __p = (({ (*allocation.borrow()) . object .clone() } ).to_any() ).reinterpret_cast::<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ >();
                std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____::constructor_3_3(__p.clone(), allocator_arg_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((( { std___cpp2rust_passes_allocator_std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::get ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ).const_cast() ), LvalueRef::bind((args ).clone() )) ;
                __p
            };
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_10(
    allocator: LvalueRef<
        Const<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    >,
    args: RvalueRef<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                let __p = (({ (*allocation.borrow()) . object .clone() } ).to_any() ).reinterpret_cast::<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ >();
                std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____::constructor_3_4(__p.clone(), allocator_arg_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((( { std___cpp2rust_passes_allocator_std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::get ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ).const_cast() ), RvalueRef::bind((args ).clone() )) ;
                __p
            };
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_11(
    allocator: LvalueRef<
        Const<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__>,
    >,
    mut object: Ptr<std___cpp2rust_list_node_std_vector_int__Arena_int___>,
) {
    let allocator = allocator.const_cast();
    {
        if !((object).is_null()) {
            object!(rebound, std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__::constructor_4_1(LvalueRef::bind((allocator ).clone() )));
            ({
                allocator_traits_destroy_12(LvalueRef::bind(rebound.as_pointer()), (object).clone())
            });
            ({
                allocator_traits_deallocate_2(
                    LvalueRef::bind(rebound.as_pointer()),
                    (object).clone(),
                    1_usize,
                )
            });
        }
    }
}
pub fn __cpp2rust_delete_13(
    allocator: LvalueRef<
        Const<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    >,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____>,
) {
    let allocator = allocator.const_cast();
    {
        if !((object).is_null()) {
            object!(rebound, std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______::constructor_4_1(LvalueRef::bind((allocator ).clone() )));
            ({
                allocator_traits_destroy_14(LvalueRef::bind(rebound.as_pointer()), (object).clone())
            });
            ({
                allocator_traits_deallocate_4(
                    LvalueRef::bind(rebound.as_pointer()),
                    (object).clone(),
                    1_usize,
                )
            });
        }
    }
}
pub fn __cpp2rust_copied_15(
    __return: Ptr<
        std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
    >,
    allocator: LvalueRef<
        Const<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    >,
) {
    let allocator = allocator.const_cast();
    {
        <std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____  as AllocatorTraits>::select_on_container_copy_construction((__return.clone()), ((allocator ).clone()).bind_lvalue_const()) ;
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_16(
    a: LvalueRef<
        Const<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    >,
    b: LvalueRef<
        Const<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({ operator_eq_17(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_18(
    a: LvalueRef<
        Const<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    >,
    b: LvalueRef<
        Const<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({
            __cpp2rust_same_allocator_16(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_19(
    allocator: LvalueRef<
        std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
    >,
    other: LvalueRef<
        std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
    >,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_20(
    allocator: LvalueRef<
        std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
    >,
    other: LvalueRef<
        Const<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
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
pub struct std___cpp2rust_key_of_map_int__std_vector_int__Arena_int___ {}
impl std___cpp2rust_key_of_map_int__std_vector_int__Arena_int___ {
    pub fn key(
        value: LvalueRef<Const<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)>>,
    ) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_:
        Ptr<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____>::null() ) ;
field!(other, __allocator_) .write( Ptr::<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_13 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} this .with(|__s| __s . __allocator_ .clone()) .delete() ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____>::null() , __allocator_ : Ptr::<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ >::default() , } } } }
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
impl std___cpp2rust_list_node_std_vector_int__Arena_int___ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_int__>>,
    ) {
        let allocator = allocator.const_cast();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        ({
            std___cpp2rust_using_allocator_std_vector_int__Arena_int___::make_1_class_std_scoped_allocator_adaptor_struct_Arena_int___ ( field_ptr!(this, value) , LvalueRef ::bind ( (allocator ).clone() ) , )
        });
    }
}
impl std___cpp2rust_list_node_std_vector_int__Arena_int___ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_int__>>,
        args: LvalueRef<Const<CxxVector<i32, Arena_int_>>>,
    ) {
        let allocator = allocator.const_cast();
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        ({
            std___cpp2rust_using_allocator_std_vector_int__Arena_int___::make_1_class_std_scoped_allocator_adaptor_struct_Arena_int____const_class_std_vector_int__struct_Arena_int____ref ( field_ptr!(this, value) , LvalueRef ::bind ( (allocator ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std___cpp2rust_list_node_std_vector_int__Arena_int___ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_list_link,
    #[offset(16)]
    #[byte_size(32)]
    pub value: CxxVector<i32, Arena_int_>,
}
impl Upcast<std___cpp2rust_list_link> for std___cpp2rust_list_node_std_vector_int__Arena_int___ {
    fn upcast(
        __p: Ptr<std___cpp2rust_list_node_std_vector_int__Arena_int___>,
    ) -> Ptr<std___cpp2rust_list_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_list_node_std_vector_int__Arena_int___> for std___cpp2rust_list_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_list_link>,
    ) -> Ptr<std___cpp2rust_list_node_std_vector_int__Arena_int___> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_list_node_std_vector_int__Arena_int___>(
                offset_of_field!(
                    std___cpp2rust_list_node_std_vector_int__Arena_int___,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_list_node_std_vector_int__Arena_int___ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_list_node_std_vector_int__Arena_int___>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        CxxVector::construct(
            (field_ptr!(this, value)),
            ((field_ptr!(_a0, value)).bind_rvalue(),),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<CxxVector<i32, Arena_int_>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_list_node_std_vector_int__Arena_int___>(
                    offset_of_field!(
                        std___cpp2rust_list_node_std_vector_int__Arena_int___,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_ {
    type DifferenceType = isize;
    type ValueType = CxxVector<i32, Arena_int_>;
    type Pointer = Ptr<CxxVector<i32, Arena_int_>>;
    type Reference = LvalueRef<CxxVector<i32, Arena_int_>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_std_vector_int__Arena_int____true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_std_vector_int__Arena_int____true_ {}
impl IteratorTraits for std___cpp2rust_list_iterator_std_vector_int__Arena_int____true_ {
    type DifferenceType = isize;
    type ValueType = CxxVector<i32, Arena_int_>;
    type Pointer = Ptr<CxxVector<i32, Arena_int_>>;
    type Reference = LvalueRef<Const<CxxVector<i32, Arena_int_>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_ne_21(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___
{
    #[offset(0)]
    #[byte_size(8)]
    end_: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(12)]
    allocator_: std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__,
}
impl std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ { pub  fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ >>, ) { let allocator = allocator.const_cast(); field!(this, end_).write(Ptr::alloc( <std___cpp2rust_list_link >::default() ) ); field!(this, size_).write(0_usize ); std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__::constructor_3(field_ptr!(this, allocator_), LvalueRef::bind((allocator ).clone() )) ;
( { std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn get_allocator ( this: LvalueRef<Const<Self>> , __return: Ptr< std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ > , ) { let this = this.const_cast(); std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__::constructor_3(__return.clone(), LvalueRef::bind(field_ptr!(this , allocator_) )) ;
return ;
;
} pub fn begin_19 ( this: LvalueRef<Self> , ) -> std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . end_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_22 ( this: LvalueRef<Self> , ) -> std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . end_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn back_38 ( this: LvalueRef<Self> , ) -> LvalueRef<CxxVector<i32, Arena_int_> > { let this = this.as_pointer(); return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . end_ .clone()) .with(|__s| __s . previous .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_vector_int__Arena_int___>(offset_of_field!(std___cpp2rust_list_node_std_vector_int__Arena_int___, __base))) , value) ) ;
} pub fn push_front_40 ( this: LvalueRef<Self> , value: LvalueRef<Const<CxxVector<i32, Arena_int_> >>, ) { let this = this.as_pointer(); let value = value.const_cast(); ( { std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::__link ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . end_ .clone()) .with(|__s| __s . next .clone()) , (( { std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::__new_75_const_class_std_vector_int__struct_Arena_int____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_list_link > = this .with(|__s| __s . end_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ({ (link ).clone() } != { this .with(|__s| __s . end_ .clone())  }) { let mut next : Ptr< std___cpp2rust_list_link > = link .with(|__s| __s . next .clone()) ;
;
;
( { std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_vector_int__Arena_int___>(offset_of_field!(std___cpp2rust_list_node_std_vector_int__Arena_int___, __base))) , ) } ) ;
link = (next ).clone() ;
} ( { std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} fn __delete ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_list_node_std_vector_int__Arena_int___ > , ) { let this = this.as_pointer(); ( { __cpp2rust_delete_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . end_ .clone()) , next) .write( this .with(|__s| __s . end_ .clone()) ) ;
field!(this .with(|__s| __s . end_ .clone()) , previous) .write( this .with(|__s| __s . end_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __link ( this: LvalueRef<Self> , mut next : Ptr< std___cpp2rust_list_link > , mut link : Ptr< std___cpp2rust_list_link > , ) -> std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_ { let this = this.as_pointer(); field!(link , next) .write( (next ).clone() ) ;
field!(link , previous) .write( next .with(|__s| __s . previous .clone()) ) ;
field!(next .with(|__s| __s . previous .clone()) , next) .write( (link ).clone() ) ;
field!(next , previous) .write( (link ).clone() ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_::constructor_2(__v.as_pointer(), (link ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn emplace_back_46 ( this: LvalueRef<Self> , ) -> LvalueRef<CxxVector<i32, Arena_int_> > { let this = this.as_pointer(); ( { std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::__link ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . end_ .clone()) , (( { std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::__new_75 ( LvalueRef::bind(this.clone()) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
return LvalueRef ::bind ( (( { std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::back_38 ( LvalueRef::bind(this.clone()) , ) } ) ).as_pointer() ) ;
} fn __new_75 ( this: LvalueRef<Self> , ) -> Ptr< std___cpp2rust_list_node_std_vector_int__Arena_int___ > { let this = this.as_pointer(); return ( { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , ) } ) ;
} fn __new_75_const_class_std_vector_int__struct_Arena_int____ref ( this: LvalueRef<Self> , args: LvalueRef<Const<CxxVector<i32, Arena_int_> >>, ) -> Ptr< std___cpp2rust_list_node_std_vector_int__Arena_int___ > { let this = this.as_pointer(); let args = args.const_cast(); return ( { __cpp2rust_new_node_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} }
impl Destructible for std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . end_ .clone()) .delete() ;
} }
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
impl std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        args_2: RvalueRef<std___cpp2rust_mapped>,
        args_3: RvalueRef<i32>,
    ) {
        let allocator = allocator.const_cast();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        ({
            std___cpp2rust_using_allocator_std_pair_const_int__std_vector_int__Arena_int____::make_6_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________int ( field_ptr!(this, value) , LvalueRef ::bind ( (allocator ).clone() ) , { (*args_2.upgrade().deref())  } , RvalueRef ::bind ( (args_3 ).clone() ) , )
        });
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ {
    pub fn constructor_3_2(
        this: Ptr<Self>,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        args_2: RvalueRef<std___cpp2rust_mapped>,
        args_3: RvalueRef<i32>,
        args_4: RvalueRef<CxxVector<i32, Arena_int_>>,
    ) {
        let allocator = allocator.const_cast();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        let args_4 = args_4.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        ({
            std___cpp2rust_using_allocator_std_pair_const_int__std_vector_int__Arena_int____::make_6_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________int_class_std_vector_int__struct_Arena_int___ ( field_ptr!(this, value) , LvalueRef ::bind ( (allocator ).clone() ) , { (*args_2.upgrade().deref())  } , RvalueRef ::bind ( (args_3 ).clone() ) , RvalueRef ::bind ( (args_4 ).clone() ) , )
        });
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ {
    pub fn constructor_3_3(
        this: Ptr<Self>,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        args: LvalueRef<Const<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)>>,
    ) {
        let allocator = allocator.const_cast();
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        ({
            std___cpp2rust_using_allocator_std_pair_const_int__std_vector_int__Arena_int____::make_3_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_int_class_std_vector_int__struct_Arena_int___ ( field_ptr!(this, value) , LvalueRef ::bind ( (allocator ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , )
        });
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ {
    pub fn constructor_3_4(
        this: Ptr<Self>,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        args: RvalueRef<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)>,
    ) {
        let allocator = allocator.const_cast();
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        ({
            std___cpp2rust_using_allocator_std_pair_const_int__std_vector_int__Arena_int____::make_5_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_int_class_std_vector_int__struct_Arena_int___ ( field_ptr!(this, value) , LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(72)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(40)]
    pub value: (Value<i32>, Value<CxxVector<i32, Arena_int_>>),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____>
    for std___cpp2rust_tree_link
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____, __base)))
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        Constructor::construct(
            (field_ptr!(this, value)),
            ((field_ptr!(_a0, value)).bind_rvalue(),),
        );
    }
}
pub fn __cpp2rust_tree_next_22(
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
pub fn __cpp2rust_tree_previous_23(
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
pub fn __cpp2rust_tree_replace_24(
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
pub fn __cpp2rust_tree_rotate_left_25(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_24((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_26(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_24((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_27(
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
                ({ __cpp2rust_tree_rotate_left_25((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_26((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_26((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_25((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____, __base))) , value) ) ;
    }
    pub fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)> {
        let this = this.const_cast();
        return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____, __base))) , value) ) ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_,
    > {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_22(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ {
        let this = this.as_pointer();
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ = (( * this .upgrade().deref() ) ).clone() ;
        let __rhs = ({ __cpp2rust_tree_next_22(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<CxxVector<i32, Arena_int_>>);
    type Pointer = Ptr<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)>;
    type Reference = LvalueRef<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_
{
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ >>,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____true_
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<CxxVector<i32, Arena_int_>>);
    type Pointer = Ptr<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_ne_28(
    a: LvalueRef<
        Const<
            std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_,
        >,
    >,
    b: LvalueRef<
        Const<
            std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_,
        >,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_int_,
    #[offset(20)]
    #[byte_size(8)]
    allocator_:
        std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
}
impl std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ { pub  fn constructor_3(this: Ptr<Self>, allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>, ) { let allocator = allocator.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::constructor_3(field_ptr!(this, allocator_), LvalueRef::bind((allocator ).clone() )) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_15 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::constructor_2_1(field_ptr!(this, allocator_), LvalueRef::bind(field_ptr!(other , allocator_) )) ;
let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_16 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_5: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_5 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_28 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_5.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_6: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__new_75_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int_____ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_vector_int__Arena_int___::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____, __base))) , value) ) , ) } ) ).const_cast() ) ;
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
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_23 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_vector_int__Arena_int___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_27 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_vector_int__Arena_int___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ = ( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_vector_int__Arena_int___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ { let this = this.as_pointer(); { return { temporary!(__tmp_7: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_7, ( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_7.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__new_75_const_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int______ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_int_class_std_vector_int__struct_Arena_int___ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2: RvalueRef<CxxVector<i32, Arena_int_> >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer(); return ( { __cpp2rust_new_node_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int______ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<CxxVector<i32, Arena_int_>>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int_____ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<CxxVector<i32, Arena_int_>>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_20 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_18 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_19 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______value_compare
{
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______value_compare { }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ { #[offset(0)] #[byte_size(32)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_> for std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ {  fn upcast(__p: Ptr< std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______> for std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ > ) -> Ptr< std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______>(offset_of_field!(std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______, __base))) } }
impl std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ { pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<i32 >, ) -> LvalueRef<CxxVector<i32, Arena_int_> > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_9: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_8: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(((*((*temporary!(__tmp_9, ( { std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_9.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_7(this: Ptr<Self>, __a0: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>, ) { let __a0 = __a0.const_cast(); std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::constructor_3(field_ptr!(this, __base), LvalueRef::bind((__a0 ).clone() )) ;
} pub fn emplace_7_int_class_std_vector_int__struct_Arena_int____0 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_>, Value<bool>) > , key: RvalueRef<i32 >, value: RvalueRef<CxxVector<i32, Arena_int_> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let value = value.as_pointer(); ( { std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::__try_emplace_12_int_class_std_vector_int__struct_Arena_int___ ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (value ).clone() ) , ) } ) ;
return ;
;
} pub fn try_emplace_9 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_>, Value<bool>) > , key: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); ( { std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::__try_emplace_12_int ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_int ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_>, Value<bool>) > , key: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_10: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_10 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__new_75_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_10.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} fn __try_emplace_12_int_class_std_vector_int__struct_Arena_int___ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_>, Value<bool>) > , key: RvalueRef<i32 >, args: RvalueRef<CxxVector<i32, Arena_int_> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let args = args.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_11: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_11 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__new_75_struct_std___cpp2rust_mapped_int_class_std_vector_int__struct_Arena_int___ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_11.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} }
impl std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____ {
    pub fn constructor_2_1(this: Ptr<Self>, outer: RvalueRef<Arena_std_vector_int__Arena_int___>) {
        let outer = outer.as_pointer();
        field!(this, __base).write((*outer.upgrade().deref()));
        field!(this, inner_)
            .write(<std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int____>::default());
    }
}
impl std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        outer: RvalueRef<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____>,
    ) {
        let outer = outer.as_pointer();
        field!(this, __base).write({ (*outer.upgrade().deref()).__base });
        field!(this, inner_)
            .write(<std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int____>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____rebind_std_vector_int__Arena_int___
{}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: Arena_std_vector_int__Arena_int___,
    #[offset(4)]
    #[byte_size(1)]
    inner_: std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int____,
}
impl Upcast<Arena_std_vector_int__Arena_int___>
    for std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____
{
    fn upcast(
        __p: Ptr<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____>,
    ) -> Ptr<Arena_std_vector_int__Arena_int___> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____>
    for Arena_std_vector_int__Arena_int___
{
    fn downcast(
        __p: Ptr<Arena_std_vector_int__Arena_int___>,
    ) -> Ptr<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____>(
                offset_of_field!(
                    std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____,
                    __base
                ),
            )
        })
    }
}
impl std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____ {
    pub fn constructor_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____>>,
    ) {
        let other = other.const_cast();
        field!(this, __base).write(
            (*({
                std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____::outer_allocator_9(
                    LvalueRef::bind((other).clone()),
                )
            })
            .const_cast()
            .upgrade()
            .deref()),
        );
        field!(this, inner_).write(other.with(|__s| __s.inner_));
    }
    pub fn inner_allocator_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int____::get_3(
                    LvalueRef::bind(field_ptr!(this, inner_)),
                    LvalueRef::bind((this).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn outer_allocator_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<Arena_std_vector_int__Arena_int___> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(this, __base));
    }
    pub fn outer_allocator_9(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<Arena_std_vector_int__Arena_int___>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, __base));
    }
    pub fn allocate(this: LvalueRef<Self>, mut count: usize) -> Ptr<CxxVector<i32, Arena_int_>> {
        let this = this.as_pointer();
        return ({
            allocator_traits_allocate_29 ( LvalueRef ::bind ( (( { std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____::outer_allocator_8 ( LvalueRef::bind(this.clone()) , ) } ) ).as_pointer() ) , count , )
        });
    }
    pub fn deallocate(
        this: LvalueRef<Self>,
        mut memory: Ptr<CxxVector<i32, Arena_int_>>,
        mut count: usize,
    ) {
        let this = this.as_pointer();
        ({
            allocator_traits_deallocate_30 ( LvalueRef ::bind ( (( { std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____::outer_allocator_8 ( LvalueRef::bind(this.clone()) , ) } ) ).as_pointer() ) , (memory ).clone() , count , )
        });
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return <Arena_std_vector_int__Arena_int___ as AllocatorTraits>::max_size(
            (({
                std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____::outer_allocator_9(
                    LvalueRef::bind(this.clone()),
                )
            })
            .const_cast())
            .bind_lvalue_const(),
        );
    }
    pub fn select_on_container_copy_construction(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____>,
    ) {
        let this = this.const_cast();
        {
            temporary!(__tmp_12: Value<Arena_std_vector_int__Arena_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____::constructor_5(__return.clone(), LvalueRef::bind(temporary!(__tmp_12, <Arena_std_vector_int__Arena_int___  as AllocatorTraits>::select_on_container_copy_construction((__tmp_12.as_pointer()), ((( { std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____::outer_allocator_9 ( LvalueRef::bind(this.clone()) , ) } ) ).const_cast() ).bind_lvalue_const()) ) ), LvalueRef::bind((this ).clone() ))
        };
        return;
    }
    fn constructor_5(
        this: Ptr<Self>,
        outer: LvalueRef<Const<Arena_std_vector_int__Arena_int___>>,
        other: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____>>,
    ) {
        let outer = outer.const_cast();
        let other = other.const_cast();
        field!(this, __base).write(outer.read());
        field!(this, inner_).write(other.with(|__s| __s.inner_));
    }
    pub fn construct_13_class_std_vector_int__struct_Arena_int____int_int(
        this: LvalueRef<Self>,
        mut object: Ptr<CxxVector<i32, Arena_int_>>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        {
            let __p = ((object).to_any()).reinterpret_cast::<CxxVector<i32, Arena_int_>>();
            ({
                std___cpp2rust_using_allocator_std_vector_int__Arena_int___::make_1_class_std_scoped_allocator_adaptor_struct_Arena_class_std_vector_int__struct_Arena_int________int_int ( __p.clone() , LvalueRef ::bind ( (( { std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____::inner_allocator_6 ( LvalueRef::bind(this.clone()) , ) } ) ).as_pointer() ) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , )
            });
            __p
        };
    }
    pub fn construct_13_class_std_vector_int__struct_Arena_int____class_std_vector_int__struct_Arena_int___(
        this: LvalueRef<Self>,
        mut object: Ptr<CxxVector<i32, Arena_int_>>,
        args: RvalueRef<CxxVector<i32, Arena_int_>>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            let __p = ((object).to_any()).reinterpret_cast::<CxxVector<i32, Arena_int_>>();
            ({
                std___cpp2rust_using_allocator_std_vector_int__Arena_int___::make_1_class_std_scoped_allocator_adaptor_struct_Arena_class_std_vector_int__struct_Arena_int________class_std_vector_int__struct_Arena_int___ ( __p.clone() , LvalueRef ::bind ( (( { std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____::inner_allocator_6 ( LvalueRef::bind(this.clone()) , ) } ) ).as_pointer() ) , RvalueRef ::bind ( (args ).clone() ) , )
            });
            __p
        };
    }
    pub fn destroy_14_class_std_vector_int__struct_Arena_int___(
        this: LvalueRef<Self>,
        mut object: Ptr<CxxVector<i32, Arena_int_>>,
    ) {
        let this = this.as_pointer();
        Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
    }
}
impl std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        outer: RvalueRef<Arena_std_vector_int__Arena_int___>,
        inner: LvalueRef<Const<Arena_int_>>,
    ) {
        let outer = outer.as_pointer();
        let inner = inner.const_cast();
        field!(this, __base).write((*outer.upgrade().deref()));
        std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int_____Arena_int__::constructor_2(
            field_ptr!(this, inner_),
            LvalueRef::bind((inner).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___rebind_std___cpp2rust_list_node_std_vector_int__Arena_int____
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___rebind_std_vector_int__Arena_int___
{}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(12)]
pub struct std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: Arena_std_vector_int__Arena_int___,
    #[offset(4)]
    #[byte_size(8)]
    inner_: std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int_____Arena_int__,
}
impl Upcast<Arena_std_vector_int__Arena_int___>
    for std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__
{
    fn upcast(
        __p: Ptr<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__>,
    ) -> Ptr<Arena_std_vector_int__Arena_int___> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__>
    for Arena_std_vector_int__Arena_int___
{
    fn downcast(
        __p: Ptr<Arena_std_vector_int__Arena_int___>,
    ) -> Ptr<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__>(offset_of_field!(std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__, __base)))
    }
}
impl std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__>,
        >,
    ) {
        let other = other.const_cast();
        field!(this, __base).write((*(( { std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__::outer_allocator_9 ( LvalueRef::bind((other ).clone()) , ) } ) ).const_cast().upgrade().deref()) );
        std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int_____Arena_int__::constructor_5(
            field_ptr!(this, inner_),
            LvalueRef::bind(field_ptr!(other, inner_)),
        );
    }
    pub fn inner_allocator_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_scoped_allocator_adaptor_Arena_int__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int_____Arena_int__::get_4(
                    LvalueRef::bind(field_ptr!(this, inner_)),
                    LvalueRef::bind((this).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn inner_allocator_7(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_scoped_allocator_adaptor_Arena_int__>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({
                std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int_____Arena_int__::get_5(
                    LvalueRef::bind(field_ptr!(this, inner_)),
                    LvalueRef::bind((this).clone()),
                )
            })
            .const_cast(),
        );
    }
    pub fn outer_allocator_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<Arena_std_vector_int__Arena_int___> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(this, __base));
    }
    pub fn outer_allocator_9(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<Arena_std_vector_int__Arena_int___>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, __base));
    }
}
impl std_scoped_allocator_adaptor_Arena_int__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        outer: RvalueRef<std_scoped_allocator_adaptor_Arena_int__>,
    ) {
        let outer = outer.as_pointer();
        field!(this, __base).write({ (*outer.upgrade().deref()).__base });
        field!(this, inner_).write(<std___cpp2rust_scoped_inner_Arena_int__>::default());
    }
}
impl std_scoped_allocator_adaptor_Arena_int__ {
    pub fn constructor_2_2(this: Ptr<Self>, outer: LvalueRef<Const<Arena_int_>>) {
        let outer = outer.const_cast();
        field!(this, __base).write((*outer.upgrade().deref()));
        field!(this, inner_).write(<std___cpp2rust_scoped_inner_Arena_int__>::default());
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std_scoped_allocator_adaptor_Arena_int__ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: Arena_int_,
    #[offset(4)]
    #[byte_size(1)]
    inner_: std___cpp2rust_scoped_inner_Arena_int__,
}
impl Upcast<Arena_int_> for std_scoped_allocator_adaptor_Arena_int__ {
    fn upcast(__p: Ptr<std_scoped_allocator_adaptor_Arena_int__>) -> Ptr<Arena_int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_scoped_allocator_adaptor_Arena_int__> for Arena_int_ {
    fn downcast(__p: Ptr<Arena_int_>) -> Ptr<std_scoped_allocator_adaptor_Arena_int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_scoped_allocator_adaptor_Arena_int__>(offset_of_field!(
                std_scoped_allocator_adaptor_Arena_int__,
                __base
            ))
        })
    }
}
impl std_scoped_allocator_adaptor_Arena_int__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_int__>>,
    ) {
        let other = other.const_cast();
        field!(this, __base).write(
            (*({
                std_scoped_allocator_adaptor_Arena_int__::outer_allocator_9(LvalueRef::bind(
                    (other).clone(),
                ))
            })
            .const_cast()
            .upgrade()
            .deref()),
        );
        field!(this, inner_).write(other.with(|__s| __s.inner_));
    }
    pub fn outer_allocator_8(this: LvalueRef<Self>) -> LvalueRef<Arena_int_> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(this, __base));
    }
    pub fn outer_allocator_9(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Arena_int_>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, __base));
    }
}
impl std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        outer: RvalueRef<Arena_std_pair_const_int__std_vector_int__Arena_int____>,
    ) {
        let outer = outer.as_pointer();
        field!(this, __base).write((*outer.upgrade().deref()));
        field!(this, inner_).write(<std___cpp2rust_scoped_inner_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >::default() );
    }
}
impl std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        outer: LvalueRef<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    ) {
        let outer = outer.as_pointer();
        field!(this, __base).write({ (*outer.upgrade().deref()).__base });
        field!(this, inner_).write(<std___cpp2rust_scoped_inner_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >::default() );
    }
}
impl std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ {
    pub fn constructor_2_3(
        this: Ptr<Self>,
        outer: RvalueRef<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    ) {
        let outer = outer.as_pointer();
        field!(this, __base).write({ (*outer.upgrade().deref()).__base });
        field!(this, inner_).write(<std___cpp2rust_scoped_inner_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >::default() );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______rebind_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______rebind_std_pair_const_int__std_vector_int__Arena_int____
{}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: Arena_std_pair_const_int__std_vector_int__Arena_int____,
    #[offset(4)]
    #[byte_size(1)]
    inner_: std___cpp2rust_scoped_inner_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
}
impl Upcast<Arena_std_pair_const_int__std_vector_int__Arena_int____>
    for std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____
{
    fn upcast(
        __p: Ptr<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    ) -> Ptr<Arena_std_pair_const_int__std_vector_int__Arena_int____> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____>
    for Arena_std_pair_const_int__std_vector_int__Arena_int____
{
    fn downcast(
        __p: Ptr<Arena_std_pair_const_int__std_vector_int__Arena_int____>,
    ) -> Ptr<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____>(offset_of_field!(std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____, __base)))
    }
}
impl std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ {
    pub fn constructor_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
    ) {
        let other = other.const_cast();
        field!(this, __base).write((*(( { std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::outer_allocator_9 ( LvalueRef::bind((other ).clone()) , ) } ) ).const_cast().upgrade().deref()) );
        field!(this, inner_).write(other.with(|__s| __s.inner_));
    }
    pub fn inner_allocator_7(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<
        Const<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    > {
        let this = this.const_cast();
        return LvalueRef ::bind ( (( { std___cpp2rust_scoped_inner_Arena_std_pair_const_int__std_vector_int__Arena_int_____::get_4 ( LvalueRef::bind(field_ptr!(this , inner_) ) , LvalueRef ::bind ( (this ).clone() ) , ) } ) ).const_cast() ) ;
    }
    pub fn outer_allocator_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<Arena_std_pair_const_int__std_vector_int__Arena_int____> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(this, __base));
    }
    pub fn outer_allocator_9(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<Arena_std_pair_const_int__std_vector_int__Arena_int____>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, __base));
    }
    pub fn allocate(
        this: LvalueRef<Self>,
        mut count: usize,
    ) -> Ptr<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)> {
        let this = this.as_pointer();
        return ({
            allocator_traits_allocate_31 ( LvalueRef ::bind ( (( { std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::outer_allocator_8 ( LvalueRef::bind(this.clone()) , ) } ) ).as_pointer() ) , count , )
        });
    }
    pub fn deallocate(
        this: LvalueRef<Self>,
        mut memory: Ptr<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)>,
        mut count: usize,
    ) {
        let this = this.as_pointer();
        ({
            allocator_traits_deallocate_32 ( LvalueRef ::bind ( (( { std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::outer_allocator_8 ( LvalueRef::bind(this.clone()) , ) } ) ).as_pointer() ) , (memory ).clone() , count , )
        });
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return <Arena_std_pair_const_int__std_vector_int__Arena_int____  as AllocatorTraits>::max_size(((( { std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::outer_allocator_9 ( LvalueRef::bind(this.clone()) , ) } ) ).const_cast() ).bind_lvalue_const()) ;
    }
    pub fn select_on_container_copy_construction(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    ) {
        let this = this.const_cast();
        {
            temporary!(__tmp_13: Value<Arena_std_pair_const_int__std_vector_int__Arena_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::constructor_5(__return.clone(), LvalueRef::bind(temporary!(__tmp_13, <Arena_std_pair_const_int__std_vector_int__Arena_int____  as AllocatorTraits>::select_on_container_copy_construction((__tmp_13.as_pointer()), ((( { std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::outer_allocator_9 ( LvalueRef::bind(this.clone()) , ) } ) ).const_cast() ).bind_lvalue_const()) ) ), LvalueRef::bind((this ).clone() ))
        };
        return;
    }
    fn constructor_5(
        this: Ptr<Self>,
        outer: LvalueRef<Const<Arena_std_pair_const_int__std_vector_int__Arena_int____>>,
        other: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
    ) {
        let outer = outer.const_cast();
        let other = other.const_cast();
        field!(this, __base).write(outer.read());
        field!(this, inner_).write(other.with(|__s| __s.inner_));
    }
}
impl std_scoped_allocator_adaptor_std_allocator_int__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        outer: RvalueRef<std_scoped_allocator_adaptor_std_allocator_int__>,
    ) {
        let outer = outer.as_pointer();
        field!(this, __base).write(Default::default());
        field!(this, inner_).write(<std___cpp2rust_scoped_inner_std_allocator_int__>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_scoped_allocator_adaptor_std_allocator_int___rebind_int_ {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct std_scoped_allocator_adaptor_std_allocator_int__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: CxxAllocator<i32>,
    #[offset(0)]
    #[byte_size(1)]
    inner_: std___cpp2rust_scoped_inner_std_allocator_int__,
}
impl std_scoped_allocator_adaptor_std_allocator_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __base).write(CxxAllocator::zero_init());
        field!(this, inner_).write(<std___cpp2rust_scoped_inner_std_allocator_int__>::default());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_scoped_allocator_adaptor_std_allocator_int__>>,
    ) {
        let other = other.const_cast();
        field!(this, __base).write(
            match (({
                std_scoped_allocator_adaptor_std_allocator_int__::outer_allocator_9(
                    LvalueRef::bind((other).clone()),
                )
            })
            .const_cast(),)
            {
                (__tmp_14,) => Default::default(),
            },
        );
        field!(this, inner_).write(other.with(|__s| __s.inner_));
    }
    pub fn inner_allocator_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_scoped_allocator_adaptor_std_allocator_int__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std___cpp2rust_scoped_inner_std_allocator_int__::get_3(
                    LvalueRef::bind(field_ptr!(this, inner_)),
                    LvalueRef::bind((this).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn outer_allocator_8(this: LvalueRef<Self>) -> LvalueRef<CxxAllocator<i32>> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(this, __base));
    }
    pub fn outer_allocator_9(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<CxxAllocator<i32>>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, __base));
    }
    pub fn allocate(this: LvalueRef<Self>, mut count: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        return ({
            allocator_traits_allocate_33(
                LvalueRef::bind(
                    ({
                        std_scoped_allocator_adaptor_std_allocator_int__::outer_allocator_8(
                            LvalueRef::bind(this.clone()),
                        )
                    })
                    .as_pointer(),
                ),
                count,
            )
        });
    }
    pub fn deallocate(this: LvalueRef<Self>, mut memory: Ptr<i32>, mut count: usize) {
        let this = this.as_pointer();
        ({
            allocator_traits_deallocate_34(
                LvalueRef::bind(
                    ({
                        std_scoped_allocator_adaptor_std_allocator_int__::outer_allocator_8(
                            LvalueRef::bind(this.clone()),
                        )
                    })
                    .as_pointer(),
                ),
                (memory).clone(),
                count,
            )
        });
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return <CxxAllocator<i32> as AllocatorTraits>::max_size(
            (({
                std_scoped_allocator_adaptor_std_allocator_int__::outer_allocator_9(
                    LvalueRef::bind(this.clone()),
                )
            })
            .const_cast())
            .bind_lvalue_const(),
        );
    }
    pub fn select_on_container_copy_construction(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_scoped_allocator_adaptor_std_allocator_int__>,
    ) {
        let this = this.const_cast();
        {
            temporary!(__tmp_15: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_scoped_allocator_adaptor_std_allocator_int__::constructor_5(
                __return.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_15,
                    <CxxAllocator<i32> as AllocatorTraits>::select_on_container_copy_construction(
                        (__tmp_15.as_pointer()),
                        (({
                            std_scoped_allocator_adaptor_std_allocator_int__::outer_allocator_9(
                                LvalueRef::bind(this.clone()),
                            )
                        })
                        .const_cast())
                        .bind_lvalue_const()
                    )
                )),
                LvalueRef::bind((this).clone()),
            )
        };
        return;
    }
    fn constructor_5(
        this: Ptr<Self>,
        outer: LvalueRef<Const<CxxAllocator<i32>>>,
        other: LvalueRef<Const<std_scoped_allocator_adaptor_std_allocator_int__>>,
    ) {
        let outer = outer.const_cast();
        let other = other.const_cast();
        field!(this, __base).write(Default::default());
        field!(this, inner_).write(other.with(|__s| __s.inner_));
    }
    pub fn construct_13_int_int(this: LvalueRef<Self>, mut object: Ptr<i32>, args: RvalueRef<i32>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            let __p = ((object).to_any()).reinterpret_cast::<i32>();
            (__p.clone()).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_scoped_allocator_adaptor_class_std_allocator_int____int ( LvalueRef ::bind ( (( { std_scoped_allocator_adaptor_std_allocator_int__::inner_allocator_6 ( LvalueRef::bind(this.clone()) , ) } ) ).as_pointer() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ) ;
            __p
        };
    }
    pub fn destroy_14_int(this: LvalueRef<Self>, mut object: Ptr<i32>) {
        let this = this.as_pointer();
    }
}
impl std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ { pub  fn constructor_4_1(this: Ptr<Self>, other: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ >>, ) { let other = other.const_cast(); Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____::constructor_2_1(field_ptr!(this, __base), LvalueRef::bind((( { std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__::outer_allocator_9 ( LvalueRef::bind((other ).clone()) , ) } ) ).const_cast() )) ;
std___cpp2rust_scoped_inner_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__::constructor_3_1(field_ptr!(this, inner_), LvalueRef::bind(field_ptr!(other , inner_) )) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(12)]
pub struct std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ { #[offset(0)] #[byte_size(4)] pub __base : Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____ , #[offset(4)] #[byte_size(8)] inner_ : std___cpp2rust_scoped_inner_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ , }
impl Upcast<Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____> for std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ {  fn upcast(__p: Ptr< std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ > ) -> Ptr< Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__> for Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____ {  fn downcast(__p: Ptr< Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____ > ) -> Ptr< std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__>(offset_of_field!(std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__, __base))) } }
impl std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ { pub  fn constructor_3(this: Ptr<Self>, other: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ >>, ) { let other = other.const_cast(); field!(this, __base).write((*(( { std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__::outer_allocator_9 ( LvalueRef::bind((other ).clone()) , ) } ) ).const_cast().upgrade().deref()) ); std___cpp2rust_scoped_inner_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__::constructor_5(field_ptr!(this, inner_), LvalueRef::bind(field_ptr!(other , inner_) )) ;
} pub fn outer_allocator_8 ( this: LvalueRef<Self> , ) -> LvalueRef<Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____ > { let this = this.as_pointer(); return LvalueRef ::bind ( field_ptr!(this , __base) ) ;
} pub fn outer_allocator_9 ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____ >> { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!(this , __base) ) ;
} pub fn allocate ( this: LvalueRef<Self> , mut count : usize , ) -> Ptr< std___cpp2rust_list_node_std_vector_int__Arena_int___ > { let this = this.as_pointer(); return ( { allocator_traits_allocate_35 ( LvalueRef ::bind ( (( { std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__::outer_allocator_8 ( LvalueRef::bind(this.clone()) , ) } ) ).as_pointer() ) , count , ) } ) ;
} pub fn deallocate ( this: LvalueRef<Self> , mut memory : Ptr< std___cpp2rust_list_node_std_vector_int__Arena_int___ > , mut count : usize , ) { let this = this.as_pointer(); ( { allocator_traits_deallocate_36 ( LvalueRef ::bind ( (( { std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__::outer_allocator_8 ( LvalueRef::bind(this.clone()) , ) } ) ).as_pointer() ) , (memory ).clone() , count , ) } ) ;
} pub fn destroy_14_struct_std___cpp2rust_list_node_class_std_vector_int__struct_Arena_int_____ ( this: LvalueRef<Self> , mut object : Ptr< std___cpp2rust_list_node_std_vector_int__Arena_int___ > , ) { let this = this.as_pointer(); Destructible::destroy(ReferenceBinding::bind_lvalue((object ).clone())) ;
} }
impl std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ { pub  fn constructor_4_1(this: Ptr<Self>, other: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>, ) { let other = other.const_cast(); Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____::constructor_2_1(field_ptr!(this, __base), LvalueRef::bind((( { std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::outer_allocator_9 ( LvalueRef::bind((other ).clone()) , ) } ) ).const_cast() )) ;
std___cpp2rust_scoped_inner_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______::constructor_2_1(field_ptr!(this, inner_), LvalueRef::bind(field_ptr!(other , inner_) )) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ { #[offset(0)] #[byte_size(4)] pub __base : Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____ , #[offset(4)] #[byte_size(1)] inner_ : std___cpp2rust_scoped_inner_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ , }
impl Upcast<Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____> for std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ {  fn upcast(__p: Ptr< std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ > ) -> Ptr< Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______> for Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____ {  fn downcast(__p: Ptr< Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____ > ) -> Ptr< std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______>(offset_of_field!(std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______, __base))) } }
impl std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ { pub  fn constructor_3(this: Ptr<Self>, other: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ >>, ) { let other = other.const_cast(); field!(this, __base).write((*(( { std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______::outer_allocator_9 ( LvalueRef::bind((other ).clone()) , ) } ) ).const_cast().upgrade().deref()) ); field!(this, inner_).write(other.with(|__s| __s . inner_ ) ); } pub fn outer_allocator_8 ( this: LvalueRef<Self> , ) -> LvalueRef<Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____ > { let this = this.as_pointer(); return LvalueRef ::bind ( field_ptr!(this , __base) ) ;
} pub fn outer_allocator_9 ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____ >> { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!(this , __base) ) ;
} pub fn allocate ( this: LvalueRef<Self> , mut count : usize , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ > { let this = this.as_pointer(); return ( { allocator_traits_allocate_37 ( LvalueRef ::bind ( (( { std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______::outer_allocator_8 ( LvalueRef::bind(this.clone()) , ) } ) ).as_pointer() ) , count , ) } ) ;
} pub fn deallocate ( this: LvalueRef<Self> , mut memory : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ > , mut count : usize , ) { let this = this.as_pointer(); ( { allocator_traits_deallocate_38 ( LvalueRef ::bind ( (( { std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______::outer_allocator_8 ( LvalueRef::bind(this.clone()) , ) } ) ).as_pointer() ) , (memory ).clone() , count , ) } ) ;
} pub fn destroy_14_struct_std___cpp2rust_tree_node_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int_______ ( this: LvalueRef<Self> , mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ > , ) { let this = this.as_pointer(); Destructible::destroy(ReferenceBinding::bind_lvalue((object ).clone())) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int____ {}
impl std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int____ {
    pub fn get_3(
        this: LvalueRef<Self>,
        self_: LvalueRef<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____>,
    ) -> LvalueRef<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____> {
        let this = this.as_pointer();
        let self_ = self_.as_pointer();
        return LvalueRef::bind((self_).clone());
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int_____Arena_int__ {
    #[offset(0)]
    #[byte_size(8)]
    pub inner_: std_scoped_allocator_adaptor_Arena_int__,
}
impl std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int_____Arena_int__ {
    pub fn constructor_2(this: Ptr<Self>, inner: LvalueRef<Const<Arena_int_>>) {
        let inner = inner.const_cast();
        std_scoped_allocator_adaptor_Arena_int__::constructor_2_2(
            field_ptr!(this, inner_),
            LvalueRef::bind((inner).clone()),
        );
    }
    pub fn get_4(
        this: LvalueRef<Self>,
        _a0: LvalueRef<
            std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__,
        >,
    ) -> LvalueRef<std_scoped_allocator_adaptor_Arena_int__> {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        return LvalueRef::bind(field_ptr!(this, inner_));
    }
    pub fn get_5(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<
            Const<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__>,
        >,
    ) -> LvalueRef<Const<std_scoped_allocator_adaptor_Arena_int__>> {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return LvalueRef::bind(field_ptr!(this, inner_));
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int_____Arena_int__>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std_scoped_allocator_adaptor_Arena_int__::constructor_3(
            field_ptr!(this, inner_),
            LvalueRef::bind(field_ptr!(_a0, inner_)),
        );
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int_____Arena_int__>,
    ) {
        let _a0 = _a0.as_pointer();
        std_scoped_allocator_adaptor_Arena_int__::constructor_2_1(
            field_ptr!(this, inner_),
            RvalueRef::bind(field_ptr!(_a0, inner_)),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_scoped_inner_Arena_int__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_scoped_inner_Arena_std_pair_const_int__std_vector_int__Arena_int_____ {}
impl std___cpp2rust_scoped_inner_Arena_std_pair_const_int__std_vector_int__Arena_int_____ {
    pub fn get_4(
        this: LvalueRef<Const<Self>>,
        self_: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
    ) -> LvalueRef<
        Const<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    > {
        let this = this.const_cast();
        let self_ = self_.const_cast();
        return LvalueRef::bind((self_).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_scoped_inner_std_allocator_int__ {}
impl std___cpp2rust_scoped_inner_std_allocator_int__ {
    pub fn get_3(
        this: LvalueRef<Self>,
        self_: LvalueRef<std_scoped_allocator_adaptor_std_allocator_int__>,
    ) -> LvalueRef<std_scoped_allocator_adaptor_std_allocator_int__> {
        let this = this.as_pointer();
        let self_ = self_.as_pointer();
        return LvalueRef::bind((self_).clone());
    }
}
impl std___cpp2rust_scoped_inner_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int_____Arena_int__ >>, ) { let other = other.const_cast(); std_scoped_allocator_adaptor_Arena_int__::constructor_3(field_ptr!(this, inner_), LvalueRef::bind(field_ptr!(other , inner_) )) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_scoped_inner_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__
{
    #[offset(0)]
    #[byte_size(8)]
    pub inner_: std_scoped_allocator_adaptor_Arena_int__,
}
impl std___cpp2rust_scoped_inner_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ { pub  fn constructor_5(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_scoped_inner_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ >>, ) { let _a0 = _a0.const_cast(); std_scoped_allocator_adaptor_Arena_int__::constructor_3(field_ptr!(this, inner_), LvalueRef::bind(field_ptr!(_a0 , inner_) )) ;
} pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_scoped_inner_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ >, ) { let _a0 = _a0.as_pointer(); std_scoped_allocator_adaptor_Arena_int__::constructor_2_1(field_ptr!(this, inner_), RvalueRef::bind(field_ptr!(_a0 , inner_) )) ;
} }
impl std___cpp2rust_scoped_inner_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ { pub  fn constructor_2_1(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_scoped_inner_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>, ) { let _a0 = _a0.const_cast(); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_scoped_inner_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______
{}
impl std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____ {}
impl std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____ {}
impl std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ {}
impl std_scoped_allocator_adaptor_Arena_int__ {}
impl std_scoped_allocator_adaptor_Arena_int__ {}
impl std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ {}
impl std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ {}
impl std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ {}
impl std_scoped_allocator_adaptor_std_allocator_int__ {}
impl std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ { }
impl std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ { }
pub fn operator_eq_17(
    a: LvalueRef<
        Const<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    >,
    b: LvalueRef<
        Const<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    if !({
        operator_eq_39 ( LvalueRef ::bind ( (( { std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::outer_allocator_9 ( LvalueRef::bind((a ).clone()) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::outer_allocator_9 ( LvalueRef::bind((b ).clone()) , ) } ) ).const_cast() ) , )
    }) {
        return false;
    }
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
impl Arena_int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<Arena_std_vector_int__Arena_int___>>,
    ) {
        let other = other.const_cast();
        field!(this, id).write(other.with(|__s| __s.id));
    }
}
impl Arena_int_ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<Arena_std_pair_const_int__std_vector_int__Arena_int____>>,
    ) {
        let other = other.const_cast();
        field!(this, id).write(other.with(|__s| __s.id));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Arena_int_ {
    #[offset(0)]
    pub id: i32,
}
impl Arena_int_ {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32) {
        field!(this, id).write(i);
    }
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        return {
            temporary!(__tmp_16: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<i32> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_16 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                (n),
            )
        };
    }
    pub fn deallocate(this: LvalueRef<Self>, mut p: Ptr<i32>, mut n: usize) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_17: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<i32> as Cpp17Allocator>::deallocate(
                (temporary!(__tmp_17 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                ((p).clone()),
                (n),
            )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Arena_std_vector_int__Arena_int___ {
    #[offset(0)]
    pub id: i32,
}
impl Arena_std_vector_int__Arena_int___ {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32) {
        field!(this, id).write(i);
    }
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<CxxVector<i32, Arena_int_>> {
        let this = this.as_pointer();
        return {
            temporary!(__tmp_18: Value<CxxAllocator<CxxVector<i32, Arena_int_>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<CxxVector<i32, Arena_int_>> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_18 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                (n),
            )
        };
    }
    pub fn deallocate(this: LvalueRef<Self>, mut p: Ptr<CxxVector<i32, Arena_int_>>, mut n: usize) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_19: Value<CxxAllocator<CxxVector<i32, Arena_int_>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<CxxVector<i32, Arena_int_>> as Cpp17Allocator>::deallocate(
                (temporary!(__tmp_19 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                ((p).clone()),
                (n),
            )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Arena_std_pair_const_int__std_vector_int__Arena_int____ {
    #[offset(0)]
    pub id: i32,
}
impl Arena_std_pair_const_int__std_vector_int__Arena_int____ {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32) {
        field!(this, id).write(i);
    }
    pub fn allocate(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> Ptr<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)> {
        let this = this.as_pointer();
        return {
            temporary!(__tmp_20: Value<CxxAllocator<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<(Value<i32>, Value<CxxVector<i32, Arena_int_>>) > as Cpp17Allocator>::allocate((temporary!(__tmp_20 = Rc::new(RefCell::new(CxxAllocator::zero_init() )))).bind_lvalue(), (n ))
        };
    }
    pub fn deallocate(
        this: LvalueRef<Self>,
        mut p: Ptr<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)>,
        mut n: usize,
    ) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_21: Value<CxxAllocator<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<(Value<i32>, Value<CxxVector<i32, Arena_int_>>) > as Cpp17Allocator>::deallocate((temporary!(__tmp_21 = Rc::new(RefCell::new(CxxAllocator::zero_init() )))).bind_lvalue(), ((p ).clone()), (n ))
        };
    }
}
impl Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<Arena_std_vector_int__Arena_int___>>,
    ) {
        let other = other.const_cast();
        field!(this, id).write(other.with(|__s| __s.id));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____ {
    #[offset(0)]
    pub id: i32,
}
impl Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____ {
    pub fn allocate(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> Ptr<std___cpp2rust_list_node_std_vector_int__Arena_int___> {
        let this = this.as_pointer();
        return {
            temporary!(__tmp_22: Value<CxxAllocator<std___cpp2rust_list_node_std_vector_int__Arena_int___> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<std___cpp2rust_list_node_std_vector_int__Arena_int___ > as Cpp17Allocator>::allocate((temporary!(__tmp_22 = Rc::new(RefCell::new(CxxAllocator::zero_init() )))).bind_lvalue(), (n ))
        };
    }
    pub fn deallocate(
        this: LvalueRef<Self>,
        mut p: Ptr<std___cpp2rust_list_node_std_vector_int__Arena_int___>,
        mut n: usize,
    ) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_23: Value<CxxAllocator<std___cpp2rust_list_node_std_vector_int__Arena_int___> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<std___cpp2rust_list_node_std_vector_int__Arena_int___ > as Cpp17Allocator>::deallocate((temporary!(__tmp_23 = Rc::new(RefCell::new(CxxAllocator::zero_init() )))).bind_lvalue(), ((p ).clone()), (n ))
        };
    }
}
impl Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<Arena_std_pair_const_int__std_vector_int__Arena_int____>>,
    ) {
        let other = other.const_cast();
        field!(this, id).write(other.with(|__s| __s.id));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____ {
    #[offset(0)]
    pub id: i32,
}
impl Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____ {
    pub fn allocate(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____> {
        let this = this.as_pointer();
        return {
            temporary!(__tmp_24: Value<CxxAllocator<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ > as Cpp17Allocator>::allocate((temporary!(__tmp_24 = Rc::new(RefCell::new(CxxAllocator::zero_init() )))).bind_lvalue(), (n ))
        };
    }
    pub fn deallocate(
        this: LvalueRef<Self>,
        mut p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____>,
        mut n: usize,
    ) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_25: Value<CxxAllocator<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ > as Cpp17Allocator>::deallocate((temporary!(__tmp_25 = Rc::new(RefCell::new(CxxAllocator::zero_init() )))).bind_lvalue(), ((p ).clone()), (n ))
        };
    }
}
pub fn operator_eq_40(a: LvalueRef<Const<Arena_int_>>, b: LvalueRef<Const<Arena_int_>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.id) } == { b.with(|__s| __s.id) });
}
pub fn operator_eq_39(
    a: LvalueRef<Const<Arena_std_pair_const_int__std_vector_int__Arena_int____>>,
    b: LvalueRef<Const<Arena_std_pair_const_int__std_vector_int__Arena_int____>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.id) } == { b.with(|__s| __s.id) });
}
pub fn operator_ne_41(a: LvalueRef<Const<Arena_int_>>, b: LvalueRef<Const<Arena_int_>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.id) } != { b.with(|__s| __s.id) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        mut rows,
        (
            CxxVector<
                CxxVector<i32, Arena_int_>,
                std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____,
            >
        ),
        |rows| {
            temporary!(__tmp_27: Value<Arena_std_vector_int__Arena_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_26: Value<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::construct((rows), ((temporary!(__tmp_26, std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____::constructor_2_1(__tmp_26.as_pointer(), RvalueRef::bind(temporary!(__tmp_27, Arena_std_vector_int__Arena_int___::constructor_1(__tmp_27.as_pointer(), 4 ) ) )) )).bind_lvalue_const(),))
        }
    );
    CxxVector::emplace_back(
        (&mut rows),
        (
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(3))).as_pointer()),
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(7))).as_pointer()),
        ),
    );
    {
        temporary!(__tmp_29: Value<Arena_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_28: Value<CxxVector<i32, Arena_int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            (&mut rows),
            (temporary!(
                __tmp_28,
                CxxVector::construct(
                    (__tmp_28.as_pointer()),
                    (
                        ((Rc::new(RefCell::new(CxxInitializerList::new(
                            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2,])))).decay()),
                            2
                        ))))
                        .as_pointer())
                        .bind_parameter_object(),
                        (temporary!(
                            __tmp_29,
                            Arena_int_::constructor_1(__tmp_29.as_pointer(), 9)
                        ))
                        .bind_lvalue_const()
                    )
                )
            ))
            .bind_rvalue(),
        )
    };
    {
        let __begin1: Value<RandomAccessIterator<CxxVector<i32, Arena_int_>>> =
            Rc::new(RefCell::new((rows).begin()));
        let __end1: Value<RandomAccessIterator<CxxVector<i32, Arena_int_>>> =
            Rc::new(RefCell::new((rows).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let row: Ptr<CxxVector<i32, Arena_int_>> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                temporary!(__tmp_33: Value<Arena_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    match (
                        {
                            match (
                                {
                                    {
                                        let mut __tmp_32 = {
                                            temporary!(
                                                __tmp_33,
                                                Constructor::construct(
                                                    (__tmp_33.as_pointer()),
                                                    ((*row.upgrade().deref()).get_allocator(),)
                                                )
                                            )
                                            .with(|__s| __s.id)
                                        };
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put((__tmp_32)));
                                    };
                                    {
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                                        libcc2rs::cout()
                                    }
                                },
                                { (((*row.upgrade().deref()).size()) as u64) },
                            ) {
                                (__tmp_31, mut __tmp_34) => {
                                    __tmp_31.with_mut(|__v: &mut Stream| __v.put((__tmp_34)));
                                }
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                                libcc2rs::cout()
                            }
                        },
                        { (({ (*row.upgrade().deref()).back() }).read()) },
                    ) {
                        (__tmp_30, mut __tmp_35) => {
                            __tmp_30.with_mut(|__v: &mut Stream| __v.put((__tmp_35)));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                    }
                }
            };
        }
    }
    object!(list, (std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ ), |list| { temporary!(__tmp_37: Value<Arena_std_vector_int__Arena_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_38: Value<Arena_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_36: Value<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::constructor_2(list.clone(), LvalueRef::bind(temporary!(__tmp_36, std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__::constructor_2_1(__tmp_36.as_pointer(), RvalueRef::bind(temporary!(__tmp_37, Arena_std_vector_int__Arena_int___::constructor_1(__tmp_37.as_pointer(), 1 ) ) ), LvalueRef::bind(temporary!(__tmp_38, Arena_int_::constructor_1(__tmp_38.as_pointer(), 2 ) ) )) ) ))  });
    ({
        std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::emplace_back_46 ( LvalueRef::bind(list .as_pointer() ) , )
    });
    CxxVector::push_back(((( { std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::back_38 ( LvalueRef::bind(list .as_pointer() ) , ) } ) ).as_pointer() ).bind_lvalue(), ((Rc::new(RefCell::new(5 ))).as_pointer()).bind_rvalue()) ;
    ({
        std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::push_front_40 ( LvalueRef::bind(list .as_pointer() ) , LvalueRef ::bind ( (( { std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::back_38 ( LvalueRef::bind(list .as_pointer() ) , ) } ) ).as_pointer() ) , )
    });
    {
        let __begin1: Value<std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_> =
            Rc::new(RefCell::new(
                ({
                    std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::begin_19 ( LvalueRef::bind(list .as_pointer() ) , )
                }),
            ));
        let __end1: Value<std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_> =
            Rc::new(RefCell::new(
                ({
                    std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::end_22 ( LvalueRef::bind(list .as_pointer() ) , )
                }),
            ));
        'loop_: while ({
            operator_ne_21(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let row : Ptr< CxxVector<i32, Arena_int_> > = (( { std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) } ) ).as_pointer() ;
                {
                    temporary!(__tmp_41: Value<Arena_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        match (
                            {
                                let mut __tmp_40 = {
                                    temporary!(
                                        __tmp_41,
                                        Constructor::construct(
                                            (__tmp_41.as_pointer()),
                                            ((*row.upgrade().deref()).get_allocator(),)
                                        )
                                    )
                                    .with(|__s| __s.id)
                                };
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_40)));
                                libcc2rs::cout()
                            },
                            { (({ (*row.upgrade().deref()).element((0_usize)) }).read()) },
                        ) {
                            (__tmp_39, mut __tmp_42) => {
                                __tmp_39.with_mut(|__v: &mut Stream| __v.put((__tmp_42)));
                            }
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                        }
                    }
                };
            }
            std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_::operator_inc_6(
                LvalueRef::bind(__begin1.as_pointer()),
            );
        }
    }
    {
        temporary!(__tmp_45: Value<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_47: Value<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_44 = {
                        (( { std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__::outer_allocator_8 ( LvalueRef::bind(temporary!(__tmp_45, ( { std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::get_allocator ( LvalueRef::bind(list .as_pointer() ) , __tmp_45.as_pointer() , ) } ) )) , ) } ) ).as_pointer().with(|__s| __s . id )
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_44)));
                    libcc2rs::cout()
                },
                {
                    (( { std_scoped_allocator_adaptor_Arena_int__::outer_allocator_8 ( LvalueRef::bind((( { std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__::inner_allocator_6 ( LvalueRef::bind(temporary!(__tmp_47, ( { std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::get_allocator ( LvalueRef::bind(list .as_pointer() ) , __tmp_47.as_pointer() , ) } ) )) , ) } ) ).as_pointer() ) , ) } ) ).as_pointer().with(|__s| __s . id )
                },
            ) {
                (__tmp_43, mut __tmp_46) => {
                    __tmp_43.with_mut(|__v: &mut Stream| __v.put((__tmp_46)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    object!(map, (std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ ), |map| { temporary!(__tmp_49: Value<Arena_std_pair_const_int__std_vector_int__Arena_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_48: Value<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::constructor_7(map.clone(), LvalueRef::bind(temporary!(__tmp_48, std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::constructor_2_2(__tmp_48.as_pointer(), RvalueRef::bind(temporary!(__tmp_49, Arena_std_pair_const_int__std_vector_int__Arena_int____::constructor_1(__tmp_49.as_pointer(), 6 ) ) )) ) ))  });
    {
        temporary!(__tmp_50: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(((( { temporary!(__tmp_50 = Rc::new(RefCell::new(3 ))); std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ :: operator_index_4 ( LvalueRef::bind(map .as_pointer() ) , RvalueRef ::bind ( __tmp_50.as_pointer() ) , ) } ) ).as_pointer() ).bind_lvalue(), ((Rc::new(RefCell::new(1 ))).as_pointer()).bind_rvalue())
    };
    {
        temporary!(__tmp_51: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_53: Value<Arena_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_52: Value<CxxVector<i32, Arena_int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_51 = Rc::new(RefCell::new(4)));
                temporary!(
                    __tmp_52,
                    CxxVector::construct(
                        (__tmp_52.as_pointer()),
                        (
                            (2_usize),
                            ((Rc::new(RefCell::new(8))).as_pointer()).bind_lvalue_const(),
                            (temporary!(
                                __tmp_53,
                                Arena_int_::constructor_1(__tmp_53.as_pointer(), 0)
                            ))
                            .bind_lvalue_const()
                        )
                    )
                );
                std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::emplace_7_int_class_std_vector_int__struct_Arena_int____0 ( LvalueRef::bind(map .as_pointer() ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_51.as_pointer() ) , RvalueRef ::bind ( __tmp_52.as_pointer() ) , )
            });
        }
    };
    {
        let __begin1: Value<
            std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_,
        > = Rc::new(RefCell::new(
            ({
                std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::begin_18 ( LvalueRef::bind(field_ptr!(map .as_pointer() , __base) ) , )
            }),
        ));
        let __end1: Value<
            std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_,
        > = Rc::new(RefCell::new(
            ({
                std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::end_21 ( LvalueRef::bind(field_ptr!(map .as_pointer() , __base) ) , )
            }),
        ));
        'loop_: while ({
            operator_ne_28(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let entry : Ptr< (Value<i32>, Value<CxxVector<i32, Arena_int_>>) > = (( { std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) } ) ).as_pointer() ;
                {
                    temporary!(__tmp_58: Value<Arena_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        match (
                            match (
                                {
                                    let mut __tmp_56 = { (*(*entry.upgrade().deref()).0.borrow()) };
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put((__tmp_56)));
                                    libcc2rs::cout()
                                },
                                {
                                    temporary!(
                                        __tmp_58,
                                        Constructor::construct(
                                            (__tmp_58.as_pointer()),
                                            ((*(*entry.upgrade().deref()).1.borrow())
                                                .get_allocator(),)
                                        )
                                    )
                                    .with(|__s| __s.id)
                                },
                            ) {
                                (__tmp_55, mut __tmp_57) => {
                                    __tmp_55.with_mut(|__v: &mut Stream| __v.put((__tmp_57)));
                                    (__tmp_55).clone()
                                }
                            },
                            { (((*(*entry.upgrade().deref()).1.borrow()).size()) as u64) },
                        ) {
                            (__tmp_54, mut __tmp_59) => {
                                __tmp_54.with_mut(|__v: &mut Stream| __v.put((__tmp_59)));
                            }
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                        }
                    }
                };
            }
            std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ :: operator_inc_6 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    object!(
        mut plain,
        (CxxVector<i32, std_scoped_allocator_adaptor_std_allocator_int__>),
        |plain| CxxVector::construct((plain), ())
    );
    CxxVector::push_back(
        (&mut plain),
        ((Rc::new(RefCell::new(3))).as_pointer()).bind_rvalue(),
    );
    {
        {
            let mut __tmp_60 = { ((plain).element((0_usize)).read()) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_60)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    0
}
pub fn allocator_traits_allocate_1(
    allocator: LvalueRef<std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ >,
    mut size: usize,
) -> Ptr<std___cpp2rust_list_node_std_vector_int__Arena_int___> {
    let allocator = allocator.as_pointer();
    return ({
        std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__::allocate ( LvalueRef::bind((allocator ).clone()) , size , )
    });
}
pub fn allocator_traits_allocate_3(
    allocator: LvalueRef<std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ >,
    mut size: usize,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____> {
    let allocator = allocator.as_pointer();
    return ({
        std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______::allocate ( LvalueRef::bind((allocator ).clone()) , size , )
    });
}
pub fn allocator_traits_allocate_29(
    allocator: LvalueRef<Arena_std_vector_int__Arena_int___>,
    mut size: usize,
) -> Ptr<CxxVector<i32, Arena_int_>> {
    let allocator = allocator.as_pointer();
    return ({
        Arena_std_vector_int__Arena_int___::allocate(LvalueRef::bind((allocator).clone()), size)
    });
}
pub fn allocator_traits_allocate_31(
    allocator: LvalueRef<Arena_std_pair_const_int__std_vector_int__Arena_int____>,
    mut size: usize,
) -> Ptr<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)> {
    let allocator = allocator.as_pointer();
    return ({
        Arena_std_pair_const_int__std_vector_int__Arena_int____::allocate(
            LvalueRef::bind((allocator).clone()),
            size,
        )
    });
}
pub fn allocator_traits_allocate_33(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut size: usize,
) -> Ptr<i32> {
    let allocator = allocator.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(
        ((allocator).clone()).bind_lvalue(),
        (size),
    );
}
pub fn allocator_traits_allocate_35(
    allocator: LvalueRef<Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____>,
    mut size: usize,
) -> Ptr<std___cpp2rust_list_node_std_vector_int__Arena_int___> {
    let allocator = allocator.as_pointer();
    return ({
        Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____::allocate(
            LvalueRef::bind((allocator).clone()),
            size,
        )
    });
}
pub fn allocator_traits_allocate_37(
    allocator: LvalueRef<
        Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____,
    >,
    mut size: usize,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____> {
    let allocator = allocator.as_pointer();
    return ({
        Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____::allocate(
            LvalueRef::bind((allocator).clone()),
            size,
        )
    });
}
pub fn allocator_traits_deallocate_2(
    allocator: LvalueRef<std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ >,
    mut pointer: Ptr<std___cpp2rust_list_node_std_vector_int__Arena_int___>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    ({
        std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__::deallocate ( LvalueRef::bind((allocator ).clone()) , (pointer ).clone() , size , )
    });
}
pub fn allocator_traits_deallocate_4(
    allocator: LvalueRef<std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ >,
    mut pointer: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    ({
        std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______::deallocate ( LvalueRef::bind((allocator ).clone()) , (pointer ).clone() , size , )
    });
}
pub fn allocator_traits_deallocate_30(
    allocator: LvalueRef<Arena_std_vector_int__Arena_int___>,
    mut pointer: Ptr<CxxVector<i32, Arena_int_>>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    ({
        Arena_std_vector_int__Arena_int___::deallocate(
            LvalueRef::bind((allocator).clone()),
            (pointer).clone(),
            size,
        )
    });
}
pub fn allocator_traits_deallocate_32(
    allocator: LvalueRef<Arena_std_pair_const_int__std_vector_int__Arena_int____>,
    mut pointer: Ptr<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    ({
        Arena_std_pair_const_int__std_vector_int__Arena_int____::deallocate(
            LvalueRef::bind((allocator).clone()),
            (pointer).clone(),
            size,
        )
    });
}
pub fn allocator_traits_deallocate_34(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut pointer: Ptr<i32>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    <CxxAllocator<i32> as Cpp17Allocator>::deallocate(
        ((allocator).clone()).bind_lvalue(),
        ((pointer).clone()),
        (size),
    );
}
pub fn allocator_traits_deallocate_36(
    allocator: LvalueRef<Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____>,
    mut pointer: Ptr<std___cpp2rust_list_node_std_vector_int__Arena_int___>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    ({
        Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____::deallocate(
            LvalueRef::bind((allocator).clone()),
            (pointer).clone(),
            size,
        )
    });
}
pub fn allocator_traits_deallocate_38(
    allocator: LvalueRef<
        Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____,
    >,
    mut pointer: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    ({
        Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____::deallocate ( LvalueRef::bind((allocator ).clone()) , (pointer ).clone() , size , )
    });
}
pub fn __allocator_destroy_42(
    mut _a0: i32,
    allocator: LvalueRef<std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ >,
    mut object: Ptr<std___cpp2rust_list_node_std_vector_int__Arena_int___>,
) {
    let allocator = allocator.as_pointer();
    ({
        std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__::destroy_14_struct_std___cpp2rust_list_node_class_std_vector_int__struct_Arena_int_____ ( LvalueRef::bind((allocator ).clone()) , (object ).clone() , )
    });
}
pub fn __allocator_destroy_43(
    mut _a0: i32,
    allocator: LvalueRef<std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ >,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____>,
) {
    let allocator = allocator.as_pointer();
    ({
        std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______::destroy_14_struct_std___cpp2rust_tree_node_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int_______ ( LvalueRef::bind((allocator ).clone()) , (object ).clone() , )
    });
}
pub fn allocator_traits_destroy_12(
    allocator: LvalueRef<std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ >,
    mut object: Ptr<std___cpp2rust_list_node_std_vector_int__Arena_int___>,
) {
    let allocator = allocator.as_pointer();
    ({ __allocator_destroy_42(0, LvalueRef::bind((allocator).clone()), (object).clone()) });
}
pub fn allocator_traits_destroy_14(
    allocator: LvalueRef<std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ >,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____>,
) {
    let allocator = allocator.as_pointer();
    ({ __allocator_destroy_43(0, LvalueRef::bind((allocator).clone()), (object).clone()) });
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Arena_int_ {
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            ({ operator_eq_40(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____,
        (RvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for CxxVector<i32, Arena_int_>
{
    fn emplace_construct(
        a: LvalueRef<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____>,
        p: Ptr<CxxVector<i32, Arena_int_>>,
        __args: (RvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____::construct_13_class_std_vector_int__struct_Arena_int____int_int ( LvalueRef::bind((a ).clone()) , (p ).clone() , RvalueRef ::bind ( (args_2 ).clone() ) , RvalueRef ::bind ( (args_3 ).clone() ) , )
        });
    }
}
impl Cpp17AllocatorDestroy<i32> for Arena_int_ {}
impl Cpp17Allocator for Arena_int_ {
    type ValueType = i32;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<i32> {
        let a = a.as_pointer();
        ({ Self::allocate(LvalueRef::bind((a).clone()), n) })
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<i32>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
}
impl Cpp17AllocatorConstruct<i32, (LvalueRef<Const<i32>>,)> for Arena_int_ {
    fn construct_at(__return: Ptr<i32>, a: LvalueRef<Self>, __args: (LvalueRef<Const<i32>>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.const_cast();
        __return.write((args.read()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Arena_int_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Cpp17Allocator
    for std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____
{
    type ValueType = (Value<i32>, Value<CxxVector<i32, Arena_int_>>);
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    fn allocate(
        a: LvalueRef<Self>,
        n: usize,
    ) -> Ptr<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)> {
        let a = a.as_pointer();
        ({ Self::allocate(LvalueRef::bind((a).clone()), n) })
    }
    fn deallocate(
        a: LvalueRef<Self>,
        p: Ptr<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)>,
        n: usize,
    ) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
    fn max_size(a: LvalueRef<Const<Self>>) -> usize {
        let a = a.const_cast();
        ({ Self::max_size(LvalueRef::bind((a).clone())) })
    }
    fn select_on_container_copy_construction(__return: Ptr<Self>, a: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        ({
            Self::select_on_container_copy_construction(
                LvalueRef::bind((a).clone()),
                __return.clone(),
            )
        });
    }
}
impl Cpp17AllocatorDestroy<CxxVector<i32, Arena_int_>>
    for std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____
{
    fn destroy(a: LvalueRef<Self>, p: Ptr<CxxVector<i32, Arena_int_>>) {
        let a = a.as_pointer();
        &({
            Self::destroy_14_class_std_vector_int__struct_Arena_int___(
                LvalueRef::bind((a).clone()),
                (p).clone(),
            )
        });
    }
}
impl Cpp17Allocator for std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____ {
    type ValueType = CxxVector<i32, Arena_int_>;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<CxxVector<i32, Arena_int_>> {
        let a = a.as_pointer();
        ({ Self::allocate(LvalueRef::bind((a).clone()), n) })
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<CxxVector<i32, Arena_int_>>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
    fn max_size(a: LvalueRef<Const<Self>>) -> usize {
        let a = a.const_cast();
        ({ Self::max_size(LvalueRef::bind((a).clone())) })
    }
    fn select_on_container_copy_construction(__return: Ptr<Self>, a: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        ({
            Self::select_on_container_copy_construction(
                LvalueRef::bind((a).clone()),
                __return.clone(),
            )
        });
    }
}
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_
{
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)>;
    fn indirection(
        a: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Arena_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Cpp17Allocator for Arena_std_vector_int__Arena_int___ {
    type ValueType = CxxVector<i32, Arena_int_>;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<CxxVector<i32, Arena_int_>> {
        let a = a.as_pointer();
        ({ Self::allocate(LvalueRef::bind((a).clone()), n) })
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<CxxVector<i32, Arena_int_>>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
}
impl Cpp17Allocator for Arena_std_pair_const_int__std_vector_int__Arena_int____ {
    type ValueType = (Value<i32>, Value<CxxVector<i32, Arena_int_>>);
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    fn allocate(
        a: LvalueRef<Self>,
        n: usize,
    ) -> Ptr<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)> {
        let a = a.as_pointer();
        ({ Self::allocate(LvalueRef::bind((a).clone()), n) })
    }
    fn deallocate(
        a: LvalueRef<Self>,
        p: Ptr<(Value<i32>, Value<CxxVector<i32, Arena_int_>>)>,
        n: usize,
    ) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____::constructor_3(
            __return.clone(),
            LvalueRef::bind((args).clone()),
        );
    }
}
impl Cpp17AllocatorConstruct<CxxVector<i32, Arena_int_>, (RvalueRef<CxxVector<i32, Arena_int_>>,)>
    for std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____
{
    fn construct(
        a: LvalueRef<Self>,
        p: Ptr<CxxVector<i32, Arena_int_>>,
        __args: (RvalueRef<CxxVector<i32, Arena_int_>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            Self::construct_13_class_std_vector_int__struct_Arena_int____class_std_vector_int__struct_Arena_int___ ( LvalueRef::bind((a ).clone()) , (p ).clone() , RvalueRef ::bind ( (args ).clone() ) , )
        });
    }
    fn construct_at(
        __return: Ptr<CxxVector<i32, Arena_int_>>,
        a: LvalueRef<Self>,
        __args: (RvalueRef<CxxVector<i32, Arena_int_>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        CxxVector::construct((__return.clone()), (((args).clone()).bind_rvalue(),));
    }
}
impl Cpp17AllocatorConstruct<i32, (RvalueRef<i32>,)> for Arena_int_ {
    fn construct_at(__return: Ptr<i32>, a: LvalueRef<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        __return.write((args.read()));
    }
}
impl Cpp17AllocatorDestroy<i32> for std_scoped_allocator_adaptor_std_allocator_int__ {
    fn destroy(a: LvalueRef<Self>, p: Ptr<i32>) {
        let a = a.as_pointer();
        &({ Self::destroy_14_int(LvalueRef::bind((a).clone()), (p).clone()) });
    }
}
impl Cpp17Allocator for std_scoped_allocator_adaptor_std_allocator_int__ {
    type ValueType = i32;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = TrueType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = TrueType;
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<i32> {
        let a = a.as_pointer();
        ({ Self::allocate(LvalueRef::bind((a).clone()), n) })
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<i32>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
    fn max_size(a: LvalueRef<Const<Self>>) -> usize {
        let a = a.const_cast();
        ({ Self::max_size(LvalueRef::bind((a).clone())) })
    }
    fn select_on_container_copy_construction(__return: Ptr<Self>, a: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        ({
            Self::select_on_container_copy_construction(
                LvalueRef::bind((a).clone()),
                __return.clone(),
            )
        });
    }
}
impl Constructor<()> for std_scoped_allocator_adaptor_std_allocator_int__ {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        std_scoped_allocator_adaptor_std_allocator_int__::constructor_1(__return.clone());
    }
}
impl Cpp17AllocatorConstruct<i32, (RvalueRef<i32>,)>
    for std_scoped_allocator_adaptor_std_allocator_int__
{
    fn construct(a: LvalueRef<Self>, p: Ptr<i32>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            Self::construct_13_int_int(
                LvalueRef::bind((a).clone()),
                (p).clone(),
                RvalueRef::bind((args).clone()),
            )
        });
    }
    fn construct_at(__return: Ptr<i32>, a: LvalueRef<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        __return.write((args.read()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::constructor_3(__return.clone(), LvalueRef::bind((args ).clone() )) ;
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Arena_std_vector_int__Arena_int___ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for Arena_std_pair_const_int__std_vector_int__Arena_int____
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____::constructor_2_2(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_scoped_allocator_adaptor_std_allocator_int__ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_scoped_allocator_adaptor_std_allocator_int__::constructor_3(
            __return.clone(),
            LvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::constructor_2_3(__return.clone(), RvalueRef::bind((args ).clone() )) ;
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Arena_std_vector_int__Arena_int___ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Arena_std_pair_const_int__std_vector_int__Arena_int____ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_scoped_allocator_adaptor_std_allocator_int__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_scoped_allocator_adaptor_std_allocator_int__::constructor_2_1(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::copy_assign is never defined") } }
impl MoveAssignable for std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::move_assign is never defined") } }
pub fn __cpp2rust_init_globals() {
    let _ = allocator_arg_0.with(|_| ());
}
