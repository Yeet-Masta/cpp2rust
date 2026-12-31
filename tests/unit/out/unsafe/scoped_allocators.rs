#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_vector_int__Arena_int____false__ {
    base_: std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_vector_int__Arena_int____false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_vector_int__Arena_int____false__
{
    type DifferenceType = isize;
    type ValueType = CxxVector<i32, Arena_int_>;
    type Pointer = *mut CxxVector<i32, Arena_int_>;
    type Reference = LvalueRef<CxxVector<i32, Arena_int_>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_vector_int__Arena_int____true__ {
    base_: std___cpp2rust_list_iterator_std_vector_int__Arena_int____true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_vector_int__Arena_int____true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_vector_int__Arena_int____true__
{
    type DifferenceType = isize;
    type ValueType = CxxVector<i32, Arena_int_>;
    type Pointer = *const CxxVector<i32, Arena_int_>;
    type Reference = LvalueRef<Const<CxxVector<i32, Arena_int_>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false__ { type DifferenceType = isize ; type ValueType = (i32, CxxVector<i32, Arena_int_>) ; type Pointer = *mut (i32, CxxVector<i32, Arena_int_>) ; type Reference = LvalueRef<(i32, CxxVector<i32, Arena_int_>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____true__ { type DifferenceType = isize ; type ValueType = (i32, CxxVector<i32, Arena_int_>) ; type Pointer = *const (i32, CxxVector<i32, Arena_int_>) ; type Reference = LvalueRef<Const<(i32, CxxVector<i32, Arena_int_>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_int_ {
    __empty: u8,
}
impl std_less_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_int_);
        let a = (a.as_ptr() as *const i32);
        let b = (b.as_ptr() as *const i32);
        return ((*a) < (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_piecewise_construct_t {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: u8,
}
pub static mut allocator_arg_0: libcc2rs::LazyStatic<std_allocator_arg_t> =
    libcc2rs::LazyStatic::new(|| unsafe { <std_allocator_arg_t>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_passes_allocator_std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___
{
    __empty: u8,
}
impl std___cpp2rust_passes_allocator_std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ { pub unsafe fn get ( allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ >>, ) -> LvalueRef<Const<std_scoped_allocator_adaptor_Arena_int__ >> { let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ ); return LvalueRef ::bind ( ((std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__::inner_allocator_7 ( LvalueRef::bind(&raw const ( * allocator ) ) , ) ).as_ptr() as *const std_scoped_allocator_adaptor_Arena_int__ ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_passes_allocator_std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______
{
    __empty: u8,
}
impl std___cpp2rust_passes_allocator_std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ { pub unsafe fn get ( allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>, ) -> LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >> { let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ ); return LvalueRef ::bind ( ((std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::inner_allocator_7 ( LvalueRef::bind(&raw const ( * allocator ) ) , ) ).as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_using_allocator_std_vector_int__Arena_int___ {
    __empty: u8,
}
impl std___cpp2rust_using_allocator_std_vector_int__Arena_int___ {
    pub unsafe fn make_1_class_std_scoped_allocator_adaptor_struct_Arena_class_std_vector_int__struct_Arena_int________int_int(
        __return: *mut CxxVector<i32, Arena_int_>,
        allocator: LvalueRef<
            Const<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____>,
        >,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let allocator = (allocator.as_ptr()
            as *const std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____);
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        {
            {
                {
                    temporary!(__tmp_0: Arena_int_ = ZeroInitialization::zero_init());
                    Constructor::construct(
                        (__return),
                        (
                            ((*args_1) as usize),
                            (args_2).bind_lvalue_const(),
                            (temporary!(
                                __tmp_0,
                                Arena_int_::constructor_2_1(
                                    &raw mut __tmp_0,
                                    LvalueRef::bind(&(*allocator).__base)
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
    pub unsafe fn make_1_class_std_scoped_allocator_adaptor_struct_Arena_class_std_vector_int__struct_Arena_int________class_std_vector_int__struct_Arena_int___(
        __return: *mut CxxVector<i32, Arena_int_>,
        allocator: LvalueRef<
            Const<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____>,
        >,
        args: RvalueRef<CxxVector<i32, Arena_int_>>,
    ) {
        let allocator = (allocator.as_ptr()
            as *const std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____);
        let args = (args.as_ptr() as *mut CxxVector<i32, Arena_int_>);
        {
            {
                {
                    temporary!(__tmp_1: Arena_int_ = ZeroInitialization::zero_init());
                    Constructor::construct(
                        (__return),
                        (
                            (args).bind_rvalue(),
                            (temporary!(
                                __tmp_1,
                                Arena_int_::constructor_2_1(
                                    &raw mut __tmp_1,
                                    LvalueRef::bind(&(*allocator).__base)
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
    pub unsafe fn make_1_class_std_scoped_allocator_adaptor_struct_Arena_int___(
        __return: *mut CxxVector<i32, Arena_int_>,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_int__>>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_int__);
        {
            {
                Constructor::construct((__return), ((&(*allocator).__base).bind_lvalue_const(),));
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn make_1_class_std_scoped_allocator_adaptor_struct_Arena_int____const_class_std_vector_int__struct_Arena_int____ref(
        __return: *mut CxxVector<i32, Arena_int_>,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_int__>>,
        args: LvalueRef<Const<CxxVector<i32, Arena_int_>>>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_int__);
        let args = (args.as_ptr() as *const CxxVector<i32, Arena_int_>);
        {
            {
                Constructor::construct(
                    (__return),
                    (
                        (args).bind_lvalue_const(),
                        (&(*allocator).__base).bind_lvalue_const(),
                    ),
                );
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int_________(
        __return: *mut CxxVector<i32, Arena_int_>,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        {
            {
                {
                    temporary!(__tmp_2: Arena_int_ = ZeroInitialization::zero_init());
                    Constructor::construct(
                        (__return),
                        ((temporary!(
                            __tmp_2,
                            Arena_int_::constructor_2_2(
                                &raw mut __tmp_2,
                                LvalueRef::bind(&(*allocator).__base)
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
    pub unsafe fn make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________class_std_vector_int__struct_Arena_int___(
        __return: *mut CxxVector<i32, Arena_int_>,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        args: RvalueRef<CxxVector<i32, Arena_int_>>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        let args = (args.as_ptr() as *mut CxxVector<i32, Arena_int_>);
        {
            {
                {
                    temporary!(__tmp_3: Arena_int_ = ZeroInitialization::zero_init());
                    Constructor::construct(
                        (__return),
                        (
                            (args).bind_rvalue(),
                            (temporary!(
                                __tmp_3,
                                Arena_int_::constructor_2_2(
                                    &raw mut __tmp_3,
                                    LvalueRef::bind(&(*allocator).__base)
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
    pub unsafe fn make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_class_std_vector_int__struct_Arena_int____ref(
        __return: *mut CxxVector<i32, Arena_int_>,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        args: LvalueRef<Const<CxxVector<i32, Arena_int_>>>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        let args = (args.as_ptr() as *const CxxVector<i32, Arena_int_>);
        {
            {
                {
                    temporary!(__tmp_4: Arena_int_ = ZeroInitialization::zero_init());
                    Constructor::construct(
                        (__return),
                        (
                            (args).bind_lvalue_const(),
                            (temporary!(
                                __tmp_4,
                                Arena_int_::constructor_2_2(
                                    &raw mut __tmp_4,
                                    LvalueRef::bind(&(*allocator).__base)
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_using_allocator_std_pair_const_int__std_vector_int__Arena_int____ {
    __empty: u8,
}
impl std___cpp2rust_using_allocator_std_pair_const_int__std_vector_int__Arena_int____ {
    pub unsafe fn make_2_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_int_ref_const_class_std_vector_int__struct_Arena_int____ref(
        __return: *mut (i32, CxxVector<i32, Arena_int_>),
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        first: LvalueRef<Const<i32>>,
        second: LvalueRef<Const<CxxVector<i32, Arena_int_>>>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        let first = (first.as_ptr() as *const i32);
        let second = (second.as_ptr() as *const CxxVector<i32, Arena_int_>);
        {
            (&raw mut (*__return).0).write(std___cpp2rust_using_allocator_int_::make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_int_ref ( LvalueRef ::bind ( allocator ) , LvalueRef ::bind ( first ) , ) ) ;
            std___cpp2rust_using_allocator_std_vector_int__Arena_int___::make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_class_std_vector_int__struct_Arena_int____ref ( &raw mut (*__return).1 , LvalueRef ::bind ( allocator ) , LvalueRef ::bind ( second ) , ) ;
        };
        return;
    }
    pub unsafe fn make_2_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_int_class_std_vector_int__struct_Arena_int___(
        __return: *mut (i32, CxxVector<i32, Arena_int_>),
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        first: RvalueRef<Const<i32>>,
        second: RvalueRef<CxxVector<i32, Arena_int_>>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        let first = (first.as_ptr() as *const i32);
        let second = (second.as_ptr() as *mut CxxVector<i32, Arena_int_>);
        {
            (&raw mut (*__return).0).write(std___cpp2rust_using_allocator_int_::make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_int ( LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( first ) , ) ) ;
            std___cpp2rust_using_allocator_std_vector_int__Arena_int___::make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________class_std_vector_int__struct_Arena_int___ ( &raw mut (*__return).1 , LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( second ) , ) ;
        };
        return;
    }
    pub unsafe fn make_3_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_int_class_std_vector_int__struct_Arena_int___(
        __return: *mut (i32, CxxVector<i32, Arena_int_>),
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        value: LvalueRef<Const<(i32, CxxVector<i32, Arena_int_>)>>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        let value = (value.as_ptr() as *const (i32, CxxVector<i32, Arena_int_>));
        ({
            let _first: *const i32 = &(*value).0;
            let _second: *const CxxVector<i32, Arena_int_> = &(*value).1;
            std___cpp2rust_using_allocator_std_pair_const_int__std_vector_int__Arena_int____::make_2_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_int_ref_const_class_std_vector_int__struct_Arena_int____ref ( __return , LvalueRef ::bind ( allocator ) , LvalueRef ::bind ( _first ) , LvalueRef ::bind ( _second ) , )
        });
        return;
    }
    pub unsafe fn make_5_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_int_class_std_vector_int__struct_Arena_int___(
        __return: *mut (i32, CxxVector<i32, Arena_int_>),
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        value: RvalueRef<(i32, CxxVector<i32, Arena_int_>)>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        let value = (value.as_ptr() as *mut (i32, CxxVector<i32, Arena_int_>));
        ({
            let _first: *const i32 = &(*value).0;
            let _second: *mut CxxVector<i32, Arena_int_> = &mut (*value).1;
            std___cpp2rust_using_allocator_std_pair_const_int__std_vector_int__Arena_int____::make_2_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_int_class_std_vector_int__struct_Arena_int___ ( __return , LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( _first ) , RvalueRef ::bind ( _second ) , )
        });
        return;
    }
    pub unsafe fn make_6_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________int(
        __return: *mut (i32, CxxVector<i32, Arena_int_>),
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        mut _a1: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        let key = (key.as_ptr() as *mut i32);
        {
            (&raw mut (*__return).0).write(std___cpp2rust_using_allocator_int_::make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________int ( LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( key ) , ) ) ;
            std___cpp2rust_using_allocator_std_vector_int__Arena_int___::make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int_________ ( &raw mut (*__return).1 , LvalueRef ::bind ( allocator ) , ) ;
        };
        return;
    }
    pub unsafe fn make_6_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________int_class_std_vector_int__struct_Arena_int___(
        __return: *mut (i32, CxxVector<i32, Arena_int_>),
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        mut _a1: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
        args: RvalueRef<CxxVector<i32, Arena_int_>>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        let key = (key.as_ptr() as *mut i32);
        let args = (args.as_ptr() as *mut CxxVector<i32, Arena_int_>);
        {
            (&raw mut (*__return).0).write(std___cpp2rust_using_allocator_int_::make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________int ( LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( key ) , ) ) ;
            std___cpp2rust_using_allocator_std_vector_int__Arena_int___::make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________class_std_vector_int__struct_Arena_int___ ( &raw mut (*__return).1 , LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( args ) , ) ;
        };
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_using_allocator_int_ {
    __empty: u8,
}
impl std___cpp2rust_using_allocator_int_ {
    pub unsafe fn make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________int(
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        args: RvalueRef<i32>,
    ) -> i32 {
        let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        let args = (args.as_ptr() as *mut i32);
        {
            return (*args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn make_1_class_std_scoped_allocator_adaptor_class_std_allocator_int____int(
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_std_allocator_int__>>,
        args: RvalueRef<i32>,
    ) -> i32 {
        let allocator =
            (allocator.as_ptr() as *const std_scoped_allocator_adaptor_std_allocator_int__);
        let args = (args.as_ptr() as *mut i32);
        {
            return (*args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_int_ref(
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        args: LvalueRef<Const<i32>>,
    ) -> i32 {
        let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        let args = (args.as_ptr() as *const i32);
        {
            return (*args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn make_1_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_int(
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        args: RvalueRef<Const<i32>>,
    ) -> i32 {
        let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        let args = (args.as_ptr() as *const i32);
        {
            return (*args);
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_allocation_std___cpp2rust_list_node_std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ { pub allocator : std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ , pub object : *mut std___cpp2rust_list_node_std_vector_int__Arena_int___ , }
impl std___cpp2rust_allocation_std___cpp2rust_list_node_std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ { pub unsafe fn constructor_1(this: *mut Self, other: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ >>, ) { let other = (other.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ ); std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__::constructor_4_1(&raw mut (*this).allocator, LvalueRef::bind(other )) ;
(&raw mut (*this).object).write(allocator_traits_allocate_1 ( LvalueRef ::bind ( & mut ( * this ) . allocator ) , 1_usize , ) ); } pub unsafe fn release ( this: LvalueRef<Self> , ) -> *mut std___cpp2rust_list_node_std_vector_int__Arena_int___ { let this = (this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_list_node_std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ ); let mut released : *mut std___cpp2rust_list_node_std_vector_int__Arena_int___ = ( * this ) . object ;
;
;
( * this ) . object = std::ptr::null_mut() ;
return released ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_allocation_std___cpp2rust_list_node_std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_allocation_std___cpp2rust_list_node_std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ ); std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__::constructor_3(&raw mut (*this).allocator, LvalueRef::bind(& ( * _a0 ) . allocator )) ;
(&raw mut (*this).object).write(( * _a0 ) . object ); } }
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_list_node_std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_list_node_std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ ); if ! ( ( ( * this ) . object ).is_null() ) { ( { let _allocator: *mut std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__  = & mut ( * this ) . allocator ; let _pointer: *mut std___cpp2rust_list_node_std_vector_int__Arena_int___  = ( * this ) . object ; allocator_traits_deallocate_2 ( LvalueRef ::bind ( _allocator ) , _pointer , 1_usize , ) } ) ;
} } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ { pub allocator : std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ , pub object : *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ , }
impl std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ { pub unsafe fn constructor_1(this: *mut Self, other: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>, ) { let other = (other.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ ); std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______::constructor_4_1(&raw mut (*this).allocator, LvalueRef::bind(other )) ;
(&raw mut (*this).object).write(allocator_traits_allocate_3 ( LvalueRef ::bind ( & mut ( * this ) . allocator ) , 1_usize , ) ); } pub unsafe fn release ( this: LvalueRef<Self> , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ { let this = (this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ ); let mut released : *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ = ( * this ) . object ;
;
;
( * this ) . object = std::ptr::null_mut() ;
return released ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ ); std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______::constructor_3(&raw mut (*this).allocator, LvalueRef::bind(& ( * _a0 ) . allocator )) ;
(&raw mut (*this).object).write(( * _a0 ) . object ); } }
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ ); if ! ( ( ( * this ) . object ).is_null() ) { ( { let _allocator: *mut std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______  = & mut ( * this ) . allocator ; let _pointer: *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____  = ( * this ) . object ; allocator_traits_deallocate_4 ( LvalueRef ::bind ( _allocator ) , _pointer , 1_usize , ) } ) ;
} } }
pub unsafe fn __cpp2rust_new_node_5(
    allocator: LvalueRef<
        Const<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__>,
    >,
) -> *mut std___cpp2rust_list_node_std_vector_int__Arena_int___ {
    let allocator = (allocator.as_ptr()
        as *const std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__);
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_list_node_std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let __p: *mut std___cpp2rust_list_node_std_vector_int__Arena_int___ =
                    (allocation.object as *mut ::libc::c_void).cast();
                std___cpp2rust_list_node_std_vector_int__Arena_int___::constructor_2_1(__p, (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_0)) , LvalueRef::bind(((std___cpp2rust_passes_allocator_std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::get ( LvalueRef ::bind ( allocator ) , ) ).as_ptr() as *const std_scoped_allocator_adaptor_Arena_int__ ) )) ;
                __p
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_list_node_std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_6(
    allocator: LvalueRef<
        Const<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__>,
    >,
    args: LvalueRef<Const<CxxVector<i32, Arena_int_>>>,
) -> *mut std___cpp2rust_list_node_std_vector_int__Arena_int___ {
    let allocator = (allocator.as_ptr()
        as *const std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__);
    let args = (args.as_ptr() as *const CxxVector<i32, Arena_int_>);
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_list_node_std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let __p: *mut std___cpp2rust_list_node_std_vector_int__Arena_int___ =
                    (allocation.object as *mut ::libc::c_void).cast();
                std___cpp2rust_list_node_std_vector_int__Arena_int___::constructor_2_2(__p, (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_0)) , LvalueRef::bind(((std___cpp2rust_passes_allocator_std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::get ( LvalueRef ::bind ( allocator ) , ) ).as_ptr() as *const std_scoped_allocator_adaptor_Arena_int__ ) ), LvalueRef::bind(args )) ;
                __p
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_list_node_std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_7(
    allocator: LvalueRef<
        Const<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    >,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ {
    let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____  = (( allocation . object as *mut ::libc::c_void ) ).cast();
                std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____::constructor_3_1(__p, (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_0)) , LvalueRef::bind(((std___cpp2rust_passes_allocator_std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::get ( LvalueRef ::bind ( allocator ) , ) ).as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ ) ), RvalueRef::bind(args_1 ), RvalueRef::bind(args_2 )) ;
                __p
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_8(
    allocator: LvalueRef<
        Const<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    >,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<CxxVector<i32, Arena_int_>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ {
    let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut i32);
    let args_3 = (args_3.as_ptr() as *mut CxxVector<i32, Arena_int_>);
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____  = (( allocation . object as *mut ::libc::c_void ) ).cast();
                std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____::constructor_3_2(__p, (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_0)) , LvalueRef::bind(((std___cpp2rust_passes_allocator_std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::get ( LvalueRef ::bind ( allocator ) , ) ).as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ ) ), RvalueRef::bind(args_1 ), RvalueRef::bind(args_2 ), RvalueRef::bind(args_3 )) ;
                __p
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_9(
    allocator: LvalueRef<
        Const<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    >,
    args: LvalueRef<Const<(i32, CxxVector<i32, Arena_int_>)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ {
    let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
    let args = (args.as_ptr() as *const (i32, CxxVector<i32, Arena_int_>));
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____  = (( allocation . object as *mut ::libc::c_void ) ).cast();
                std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____::constructor_3_3(__p, (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_0)) , LvalueRef::bind(((std___cpp2rust_passes_allocator_std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::get ( LvalueRef ::bind ( allocator ) , ) ).as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ ) ), LvalueRef::bind(args )) ;
                __p
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_10(
    allocator: LvalueRef<
        Const<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    >,
    args: RvalueRef<(i32, CxxVector<i32, Arena_int_>)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ {
    let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
    let args = (args.as_ptr() as *mut (i32, CxxVector<i32, Arena_int_>));
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____  = (( allocation . object as *mut ::libc::c_void ) ).cast();
                std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____::constructor_3_4(__p, (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_0)) , LvalueRef::bind(((std___cpp2rust_passes_allocator_std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::get ( LvalueRef ::bind ( allocator ) , ) ).as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ ) ), RvalueRef::bind(args )) ;
                __p
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_11(
    allocator: LvalueRef<
        Const<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__>,
    >,
    mut object: *mut std___cpp2rust_list_node_std_vector_int__Arena_int___,
) {
    let allocator = (allocator.as_ptr()
        as *const std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__);
    {
        if !((object).is_null()) {
            object!(rebound, std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__::constructor_4_1(LvalueRef::bind(allocator )));
            allocator_traits_destroy_12(LvalueRef::bind(&mut rebound), object);
            allocator_traits_deallocate_2(LvalueRef::bind(&mut rebound), object, 1_usize);
        }
    }
}
pub unsafe fn __cpp2rust_delete_13(
    allocator: LvalueRef<
        Const<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    >,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____,
) {
    let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
    {
        if !((object).is_null()) {
            object!(rebound, std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______::constructor_4_1(LvalueRef::bind(allocator )));
            allocator_traits_destroy_14(LvalueRef::bind(&mut rebound), object);
            allocator_traits_deallocate_4(LvalueRef::bind(&mut rebound), object, 1_usize);
        }
    }
}
pub unsafe fn __cpp2rust_copied_15(
    __return: *mut std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
    allocator: LvalueRef<
        Const<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    >,
) {
    let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
    {
        <std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____  as AllocatorTraits>::select_on_container_copy_construction((__return), (allocator ).bind_lvalue_const()) ;
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_16(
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
    let a = (a.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
    let b = (b.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
    {
        return ({
            let _a: *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____  = a ;
            operator_eq_17(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_18(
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
    let a = (a.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
    let b = (b.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
    {
        return __cpp2rust_same_allocator_16(LvalueRef::bind(a), LvalueRef::bind(b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_19(
    allocator: LvalueRef<
        std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
    >,
    other: LvalueRef<
        std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
    >,
) {
    let allocator = (allocator.as_ptr() as *mut std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
    let other = (other.as_ptr() as *mut std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_20(
    allocator: LvalueRef<
        std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
    >,
    other: LvalueRef<
        Const<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    >,
) {
    let allocator = (allocator.as_ptr() as *mut std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
    let other = (other.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__std_vector_int__Arena_int___ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__std_vector_int__Arena_int___ {
    pub unsafe fn key(
        value: LvalueRef<Const<(i32, CxxVector<i32, Arena_int_>)>>,
    ) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, CxxVector<i32, Arena_int_>));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____,
    pub __allocator_:
        *mut std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____  = ( * this ) . __node_ ; __cpp2rust_delete_13 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______std_pair_const_int__std_vector_int__Arena_int_____std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_link {
    pub next: *mut std___cpp2rust_list_link,
    pub previous: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_list_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_list_link {
                next: std::ptr::null_mut(),
                previous: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_list_node_std_vector_int__Arena_int___ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_int__>>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_int__);
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        std___cpp2rust_using_allocator_std_vector_int__Arena_int___::make_1_class_std_scoped_allocator_adaptor_struct_Arena_int___ ( &raw mut (*this).value , LvalueRef ::bind ( allocator ) , ) ;
    }
}
impl std___cpp2rust_list_node_std_vector_int__Arena_int___ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_int__>>,
        args: LvalueRef<Const<CxxVector<i32, Arena_int_>>>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_int__);
        let args = (args.as_ptr() as *const CxxVector<i32, Arena_int_>);
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        std___cpp2rust_using_allocator_std_vector_int__Arena_int___::make_1_class_std_scoped_allocator_adaptor_struct_Arena_int____const_class_std_vector_int__struct_Arena_int____ref ( &raw mut (*this).value , LvalueRef ::bind ( allocator ) , LvalueRef ::bind ( args ) , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_list_node_std_vector_int__Arena_int___ {
    pub __base: std___cpp2rust_list_link,
    pub value: CxxVector<i32, Arena_int_>,
}
impl Upcast<std___cpp2rust_list_link> for std___cpp2rust_list_node_std_vector_int__Arena_int___ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_list_node_std_vector_int__Arena_int___,
    ) -> *mut std___cpp2rust_list_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_list_link)
    }
}
impl Downcast<std___cpp2rust_list_node_std_vector_int__Arena_int___> for std___cpp2rust_list_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_list_link,
    ) -> *mut std___cpp2rust_list_node_std_vector_int__Arena_int___ {
        (derived_ptr!(
            __p,
            std___cpp2rust_list_node_std_vector_int__Arena_int___,
            __base
        ) as *mut std___cpp2rust_list_node_std_vector_int__Arena_int___)
    }
}
impl std___cpp2rust_list_node_std_vector_int__Arena_int___ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_list_node_std_vector_int__Arena_int___>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_list_node_std_vector_int__Arena_int___);
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            (&raw mut (*this).value),
            ((&mut (*_a0).value).bind_rvalue(),),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<CxxVector<i32, Arena_int_>> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_list_node_std_vector_int__Arena_int___,
                __base
            ) as *mut std___cpp2rust_list_node_std_vector_int__Arena_int___))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_> {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_);
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_ {
    type DifferenceType = isize;
    type ValueType = CxxVector<i32, Arena_int_>;
    type Pointer = *mut CxxVector<i32, Arena_int_>;
    type Reference = LvalueRef<CxxVector<i32, Arena_int_>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_std_vector_int__Arena_int____true_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_std_vector_int__Arena_int____true_ {}
impl IteratorTraits for std___cpp2rust_list_iterator_std_vector_int__Arena_int____true_ {
    type DifferenceType = isize;
    type ValueType = CxxVector<i32, Arena_int_>;
    type Pointer = *const CxxVector<i32, Arena_int_>;
    type Reference = LvalueRef<Const<CxxVector<i32, Arena_int_>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_ne_21(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_);
    let b = (b.as_ptr() as *const std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_);
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___
{
    end_: *mut std___cpp2rust_list_link,
    size_: usize,
    allocator_: std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__,
}
impl std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ { pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ >>, ) { let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ ); (&raw mut (*this).end_).write((Box::leak(Box::<std___cpp2rust_list_link >::new(<std___cpp2rust_list_link >::default() )) as *mut std___cpp2rust_list_link ) ); (&raw mut (*this).size_).write(0_usize ); std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__::constructor_3(&raw mut (*this).allocator_, LvalueRef::bind(allocator )) ;
std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn get_allocator ( this: LvalueRef<Const<Self>> , __return: *mut std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ , ) { let this = (this.as_ptr() as *const std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ ); std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__::constructor_3(__return, LvalueRef::bind(& ( * this ) . allocator_ )) ;
return ;
;
} pub unsafe fn begin_19 ( this: LvalueRef<Self> , ) -> std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_ { let this = (this.as_ptr() as *mut std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ ); return { let mut __v: std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_::constructor_2(&raw mut __v, ( * ( * this ) . end_ ) . next ) ;
__v } ;
} pub unsafe fn end_22 ( this: LvalueRef<Self> , ) -> std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_ { let this = (this.as_ptr() as *mut std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ ); return { let mut __v: std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_::constructor_2(&raw mut __v, ( * this ) . end_ ) ;
__v } ;
} pub unsafe fn back_38 ( this: LvalueRef<Self> , ) -> LvalueRef<CxxVector<i32, Arena_int_> > { let this = (this.as_ptr() as *mut std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * ( * this ) . end_ ) . previous , std___cpp2rust_list_node_std_vector_int__Arena_int___, __base) as *mut std___cpp2rust_list_node_std_vector_int__Arena_int___ ) ) . value ) ;
} pub unsafe fn push_front_40 ( this: LvalueRef<Self> , value: LvalueRef<Const<CxxVector<i32, Arena_int_> >>, ) { let this = (this.as_ptr() as *mut std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ ); let value = (value.as_ptr() as *const CxxVector<i32, Arena_int_> ); ( { let _next: *mut std___cpp2rust_list_link  = ( * ( * this ) . end_ ) . next ; let _link: *mut std___cpp2rust_list_link  = (base_ptr!(std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::__new_75_const_class_std_vector_int__struct_Arena_int____ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( value ) , ) , __base) as *mut std___cpp2rust_list_link ) ; std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::__link ( LvalueRef::bind(this ) , _next , _link , ) } ) ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ ); let mut link : *mut std___cpp2rust_list_link = ( * ( * this ) . end_ ) . next ;
;
;
'loop_: while ( ( link ) != ( ( * this ) . end_ ) ) { let mut next : *mut std___cpp2rust_list_link = ( * link ) . next ;
;
;
std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::__delete ( LvalueRef::bind(this ) , (derived_ptr!(link , std___cpp2rust_list_node_std_vector_int__Arena_int___, __base) as *mut std___cpp2rust_list_node_std_vector_int__Arena_int___ ) , ) ;
link = next ;
} std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::__reset ( LvalueRef::bind(this ) , ) ;
} unsafe fn __delete ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_list_node_std_vector_int__Arena_int___ , ) { let this = (this.as_ptr() as *mut std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ ); __cpp2rust_delete_11 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ ); ( * ( * this ) . end_ ) . next = ( * this ) . end_ ;
( * ( * this ) . end_ ) . previous = ( * this ) . end_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __link ( this: LvalueRef<Self> , mut next : *mut std___cpp2rust_list_link , mut link : *mut std___cpp2rust_list_link , ) -> std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_ { let this = (this.as_ptr() as *mut std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ ); ( * link ) . next = next ;
( * link ) . previous = ( * next ) . previous ;
( * ( * next ) . previous ) . next = link ;
( * next ) . previous = link ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_::constructor_2(&raw mut __v, link ) ;
__v } ;
} pub unsafe fn emplace_back_46 ( this: LvalueRef<Self> , ) -> LvalueRef<CxxVector<i32, Arena_int_> > { let this = (this.as_ptr() as *mut std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ ); ( { let _next: *mut std___cpp2rust_list_link  = ( * this ) . end_ ; let _link: *mut std___cpp2rust_list_link  = (base_ptr!(std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::__new_75 ( LvalueRef::bind(this ) , ) , __base) as *mut std___cpp2rust_list_link ) ; std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::__link ( LvalueRef::bind(this ) , _next , _link , ) } ) ;
return LvalueRef ::bind ( ((std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::back_38 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut CxxVector<i32, Arena_int_> ) ) ;
} unsafe fn __new_75 ( this: LvalueRef<Self> , ) -> *mut std___cpp2rust_list_node_std_vector_int__Arena_int___ { let this = (this.as_ptr() as *mut std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ ); return __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , ) ;
} unsafe fn __new_75_const_class_std_vector_int__struct_Arena_int____ref ( this: LvalueRef<Self> , args: LvalueRef<Const<CxxVector<i32, Arena_int_> >>, ) -> *mut std___cpp2rust_list_node_std_vector_int__Arena_int___ { let this = (this.as_ptr() as *mut std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ ); let args = (args.as_ptr() as *const CxxVector<i32, Arena_int_> ); return __cpp2rust_new_node_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} }
impl Destructible for std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ ); std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::clear ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . end_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_link {
    pub parent: *mut std___cpp2rust_tree_link,
    pub left: *mut std___cpp2rust_tree_link,
    pub right: *mut std___cpp2rust_tree_link,
    pub red: bool,
}
impl std___cpp2rust_tree_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tree_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_link {
                parent: std::ptr::null_mut(),
                left: std::ptr::null_mut(),
                right: std::ptr::null_mut(),
                red: true,
            }
        }
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        args_2: RvalueRef<std___cpp2rust_mapped>,
        args_3: RvalueRef<i32>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        let args_2 = (args_2.as_ptr() as *mut std___cpp2rust_mapped);
        let args_3 = (args_3.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        std___cpp2rust_using_allocator_std_pair_const_int__std_vector_int__Arena_int____::make_6_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________int ( &raw mut (*this).value , LvalueRef ::bind ( allocator ) , ( * args_2 ) , RvalueRef ::bind ( args_3 ) , ) ;
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ {
    pub unsafe fn constructor_3_2(
        this: *mut Self,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        args_2: RvalueRef<std___cpp2rust_mapped>,
        args_3: RvalueRef<i32>,
        args_4: RvalueRef<CxxVector<i32, Arena_int_>>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        let args_2 = (args_2.as_ptr() as *mut std___cpp2rust_mapped);
        let args_3 = (args_3.as_ptr() as *mut i32);
        let args_4 = (args_4.as_ptr() as *mut CxxVector<i32, Arena_int_>);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        std___cpp2rust_using_allocator_std_pair_const_int__std_vector_int__Arena_int____::make_6_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________int_class_std_vector_int__struct_Arena_int___ ( &raw mut (*this).value , LvalueRef ::bind ( allocator ) , ( * args_2 ) , RvalueRef ::bind ( args_3 ) , RvalueRef ::bind ( args_4 ) , ) ;
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ {
    pub unsafe fn constructor_3_3(
        this: *mut Self,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        args: LvalueRef<Const<(i32, CxxVector<i32, Arena_int_>)>>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        let args = (args.as_ptr() as *const (i32, CxxVector<i32, Arena_int_>));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        std___cpp2rust_using_allocator_std_pair_const_int__std_vector_int__Arena_int____::make_3_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_int_class_std_vector_int__struct_Arena_int___ ( &raw mut (*this).value , LvalueRef ::bind ( allocator ) , LvalueRef ::bind ( args ) , ) ;
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ {
    pub unsafe fn constructor_3_4(
        this: *mut Self,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
        args: RvalueRef<(i32, CxxVector<i32, Arena_int_>)>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        let args = (args.as_ptr() as *mut (i32, CxxVector<i32, Arena_int_>));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        std___cpp2rust_using_allocator_std_pair_const_int__std_vector_int__Arena_int____::make_5_class_std_scoped_allocator_adaptor_struct_Arena_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int__________const_int_class_std_vector_int__struct_Arena_int___ ( &raw mut (*this).value , LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( args ) , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, CxxVector<i32, Arena_int_>),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____>
    for std___cpp2rust_tree_link
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____);
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            (&raw mut (*this).value),
            ((&mut (*_a0).value).bind_rvalue(),),
        );
    }
}
pub unsafe fn __cpp2rust_tree_next_22(
    mut link: *mut std___cpp2rust_tree_link,
) -> *mut std___cpp2rust_tree_link {
    if !(((*link).right).is_null()) {
        link = (*link).right;
        'loop_: while !(((*link).left).is_null()) {
            link = (*link).left;
        }
        return link;
    }
    let mut parent: *mut std___cpp2rust_tree_link = (*link).parent;
    'loop_: while ((link) == ((*parent).right)) {
        link = parent;
        parent = (*parent).parent;
    }
    return if (((*link).right) != (parent)) {
        parent
    } else {
        link
    };
}
pub unsafe fn __cpp2rust_tree_previous_23(
    mut link: *mut std___cpp2rust_tree_link,
) -> *mut std___cpp2rust_tree_link {
    if ((*link).red) && ((((*link).parent).is_null()) || (((*(*link).parent).parent) == (link))) {
        return (*link).right;
    }
    if !(((*link).left).is_null()) {
        link = (*link).left;
        'loop_: while !(((*link).right).is_null()) {
            link = (*link).right;
        }
        return link;
    }
    let mut parent: *mut std___cpp2rust_tree_link = (*link).parent;
    'loop_: while ((link) == ((*parent).left)) {
        link = parent;
        parent = (*parent).parent;
    }
    return parent;
}
pub unsafe fn __cpp2rust_tree_replace_24(
    mut header: *mut std___cpp2rust_tree_link,
    mut from: *mut std___cpp2rust_tree_link,
    mut to: *mut std___cpp2rust_tree_link,
) {
    let mut parent: *mut std___cpp2rust_tree_link = (*from).parent;
    if ((parent) == (header)) {
        (*header).parent = to;
    } else if ((from) == ((*parent).left)) {
        (*parent).left = to;
    } else {
        (*parent).right = to;
    }
    if !((to).is_null()) {
        (*to).parent = parent;
    }
}
pub unsafe fn __cpp2rust_tree_rotate_left_25(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_24(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_26(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_24(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_27(
    mut header: *mut std___cpp2rust_tree_link,
    mut parent: *mut std___cpp2rust_tree_link,
    mut left: bool,
    mut link: *mut std___cpp2rust_tree_link,
) {
    (*link).parent = parent;
    (*link).left = std::ptr::null_mut();
    (*link).right = std::ptr::null_mut();
    (*link).red = true;
    if ((parent) == (header)) {
        (*header).parent = link;
        (*header).left = link;
        (*header).right = link;
    } else if left {
        (*parent).left = link;
        if ((parent) == ((*header).left)) {
            (*header).left = link;
        }
    } else {
        (*parent).right = link;
        if ((parent) == ((*header).right)) {
            (*header).right = link;
        }
    }
    'loop_: while ((link) != ((*header).parent)) && ((*(*link).parent).red) {
        parent = (*link).parent;
        let mut grandparent: *mut std___cpp2rust_tree_link = (*parent).parent;
        let mut parent_left: bool = ((parent) == ((*grandparent).left));
        let mut uncle: *mut std___cpp2rust_tree_link = if parent_left {
            (*grandparent).right
        } else {
            (*grandparent).left
        };
        if (!((uncle).is_null())) && ((*uncle).red) {
            (*parent).red = false;
            (*uncle).red = false;
            (*grandparent).red = true;
            link = grandparent;
            continue 'loop_;
        }
        if parent_left {
            if ((link) == ((*parent).right)) {
                __cpp2rust_tree_rotate_left_25(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_26(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_26(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_25(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(i32, CxxVector<i32, Arena_int_>)> {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ );
        return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ ) ) . value ) ;
    }
    pub unsafe fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> *mut (i32, CxxVector<i32, Arena_int_>) {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ );
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____))
            .value as *mut (i32, CxxVector<i32, Arena_int_>));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_,
    > {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ );
        (*this).__link_ = __cpp2rust_tree_next_22((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ );
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ = ( * this ) ;
        (*this).__link_ = __cpp2rust_tree_next_22((*this).__link_);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_
{
    type DifferenceType = isize;
    type ValueType = (i32, CxxVector<i32, Arena_int_>);
    type Pointer = *mut (i32, CxxVector<i32, Arena_int_>);
    type Reference = LvalueRef<(i32, CxxVector<i32, Arena_int_>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_
{
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ >>,
    ) {
        let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ );
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____true_
{
    type DifferenceType = isize;
    type ValueType = (i32, CxxVector<i32, Arena_int_>);
    type Pointer = *const (i32, CxxVector<i32, Arena_int_>);
    type Reference = LvalueRef<Const<(i32, CxxVector<i32, Arena_int_>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_ne_28(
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
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ );
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_:
        std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
}
impl std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ { pub unsafe fn constructor_3(this: *mut Self, allocator: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>, ) { let allocator = (allocator.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::constructor_3(&raw mut (*this).allocator_, LvalueRef::bind(allocator )) ;
std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_15 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::constructor_2_1(&raw mut (*this).allocator_, LvalueRef::bind(& mut ( * other ) . allocator_ )) ;
( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); __cpp2rust_delete_13 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); if ( { let _a: *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____  = & ( * this ) . allocator_ ; let _b: *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_16 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_5: std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_  = & position ; temporary!(__tmp_5 = std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_28 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_5 ) , ) } ) } { 'for_body: { { temporary!(__tmp_6: std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_6 = std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____  = std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__new_75_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int_____ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, CxxVector<i32, Arena_int_>) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_vector_int__Arena_int___::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_23 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_vector_int__Arena_int___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_27 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_vector_int__Arena_int___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_vector_int__Arena_int___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); { return { temporary!(__tmp_7: (std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_7, std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_7 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__new_75_const_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int______ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut i32 ); return __cpp2rust_new_node_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_int_class_std_vector_int__struct_Arena_int___ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2: RvalueRef<CxxVector<i32, Arena_int_> >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut i32 ); let args_2 = (args_2.as_ptr() as *mut CxxVector<i32, Arena_int_> ); return __cpp2rust_new_node_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int______ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, CxxVector<i32, Arena_int_>) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); let args = (args.as_ptr() as *const (i32, CxxVector<i32, Arena_int_>) ); return __cpp2rust_new_node_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int_____ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, CxxVector<i32, Arena_int_>) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); let args = (args.as_ptr() as *mut (i32, CxxVector<i32, Arena_int_>) ); return __cpp2rust_new_node_10 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____  = & mut ( * this ) . allocator_ ; let _other: *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_20 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____  = & ( * this ) . allocator_ ; let _b: *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_18 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____  = & mut ( * this ) . allocator_ ; let _other: *mut std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_19 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______value_compare
{
    compare_: std_less_int_,
}
impl std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______value_compare { }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_> for std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ { unsafe fn upcast(__p: *mut std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ) } }
impl Downcast<std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______> for std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_ ) -> *mut std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______  { (derived_ptr!(__p, std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______, __base) as *mut std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ ) } }
impl std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ { pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<i32 >, ) -> LvalueRef<CxxVector<i32, Arena_int_> > { let this = (this.as_ptr() as *mut std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ ); let key = (key.as_ptr() as *mut i32 ); return LvalueRef ::bind ( { temporary!(__tmp_8: (std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_8, std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_8 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ ); std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ ); std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_7(this: *mut Self, __a0: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>, ) { let __a0 = (__a0.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ ); std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::constructor_3(&raw mut (*this).__base, LvalueRef::bind(__a0 )) ;
} pub unsafe fn emplace_7_int_class_std_vector_int__struct_Arena_int____0 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_, bool) , key: RvalueRef<i32 >, value: RvalueRef<CxxVector<i32, Arena_int_> >, ) { let this = (this.as_ptr() as *mut std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ ); let key = (key.as_ptr() as *mut i32 ); let value = (value.as_ptr() as *mut CxxVector<i32, Arena_int_> ); std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::__try_emplace_12_int_class_std_vector_int__struct_Arena_int___ ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , RvalueRef ::bind ( value ) , ) ;
return ;
;
} pub unsafe fn try_emplace_9 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_, bool) , key: RvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ ); let key = (key.as_ptr() as *mut i32 ); std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::__try_emplace_12_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_int ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_, bool) , key: RvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ ); let key = (key.as_ptr() as *mut i32 ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_9: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____  = ( { temporary!(__tmp_9 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__new_75_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_9 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} unsafe fn __try_emplace_12_int_class_std_vector_int__struct_Arena_int___ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_, bool) , key: RvalueRef<i32 >, args: RvalueRef<CxxVector<i32, Arena_int_> >, ) { let this = (this.as_ptr() as *mut std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ ); let key = (key.as_ptr() as *mut i32 ); let args = (args.as_ptr() as *mut CxxVector<i32, Arena_int_> ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_10: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____  = ( { temporary!(__tmp_10 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__new_75_struct_std___cpp2rust_mapped_int_class_std_vector_int__struct_Arena_int___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_10 ) , RvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} }
impl std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        outer: RvalueRef<Arena_std_vector_int__Arena_int___>,
    ) {
        let outer = (outer.as_ptr() as *mut Arena_std_vector_int__Arena_int___);
        (&raw mut (*this).__base).write((*outer));
        (&raw mut (*this).inner_)
            .write(<std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int____>::default());
    }
}
impl std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        outer: RvalueRef<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____>,
    ) {
        let outer = (outer.as_ptr()
            as *mut std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____);
        (&raw mut (*this).__base).write((*outer).__base);
        (&raw mut (*this).inner_)
            .write(<std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int____>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____rebind_std_vector_int__Arena_int___
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____ {
    pub __base: Arena_std_vector_int__Arena_int___,
    inner_: std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int____,
}
impl Upcast<Arena_std_vector_int__Arena_int___>
    for std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____
{
    unsafe fn upcast(
        __p: *mut std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____,
    ) -> *mut Arena_std_vector_int__Arena_int___ {
        (base_ptr!(__p, __base) as *mut Arena_std_vector_int__Arena_int___)
    }
}
impl Downcast<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____>
    for Arena_std_vector_int__Arena_int___
{
    unsafe fn downcast(
        __p: *mut Arena_std_vector_int__Arena_int___,
    ) -> *mut std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____ {
        (derived_ptr!(
            __p,
            std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____,
            __base
        ) as *mut std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____)
    }
}
impl std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____>>,
    ) {
        let other = (other.as_ptr()
            as *const std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____);
        (&raw mut (*this).__base).write(
            (*((std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____::outer_allocator_9(
                LvalueRef::bind(&raw const (*other)),
            ))
            .as_ptr() as *const Arena_std_vector_int__Arena_int___)),
        );
        (&raw mut (*this).inner_).write((*other).inner_);
    }
    pub unsafe fn inner_allocator_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____> {
        let this = (this.as_ptr()
            as *mut std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____);
        return LvalueRef::bind(
            (({
                let _self_: *mut std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____ =
                    &mut (*this);
                std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int____::get_3(
                    LvalueRef::bind(&raw mut (*this).inner_),
                    LvalueRef::bind(_self_),
                )
            })
            .as_ptr()
                as *mut std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____),
        );
    }
    pub unsafe fn outer_allocator_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<Arena_std_vector_int__Arena_int___> {
        let this = (this.as_ptr()
            as *mut std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____);
        return LvalueRef::bind(&mut (*this).__base);
    }
    pub unsafe fn outer_allocator_9(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<Arena_std_vector_int__Arena_int___>> {
        let this = (this.as_ptr()
            as *const std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____);
        return LvalueRef::bind(&(*this).__base);
    }
    pub unsafe fn allocate(
        this: LvalueRef<Self>,
        mut count: usize,
    ) -> *mut CxxVector<i32, Arena_int_> {
        let this = (this.as_ptr()
            as *mut std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____);
        return allocator_traits_allocate_29 ( LvalueRef ::bind ( ((std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____::outer_allocator_8 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut Arena_std_vector_int__Arena_int___ ) ) , count , ) ;
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut memory: *mut CxxVector<i32, Arena_int_>,
        mut count: usize,
    ) {
        let this = (this.as_ptr()
            as *mut std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____);
        allocator_traits_deallocate_30 ( LvalueRef ::bind ( ((std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____::outer_allocator_8 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut Arena_std_vector_int__Arena_int___ ) ) , memory , count , ) ;
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr()
            as *const std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____);
        return <Arena_std_vector_int__Arena_int___ as AllocatorTraits>::max_size(
            ((std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____::outer_allocator_9(
                LvalueRef::bind(this),
            ))
            .as_ptr() as *const Arena_std_vector_int__Arena_int___)
                .bind_lvalue_const(),
        );
    }
    pub unsafe fn select_on_container_copy_construction(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____,
    ) {
        let this = (this.as_ptr()
            as *const std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____);
        {
            temporary!(__tmp_11: Arena_std_vector_int__Arena_int___ = ZeroInitialization::zero_init());
            std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____::constructor_5(__return, LvalueRef::bind(temporary!(__tmp_11, <Arena_std_vector_int__Arena_int___  as AllocatorTraits>::select_on_container_copy_construction((&raw mut __tmp_11), (((std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____::outer_allocator_9 ( LvalueRef::bind(this ) , ) ).as_ptr() as *const Arena_std_vector_int__Arena_int___ ) ).bind_lvalue_const()) ) ), LvalueRef::bind(& ( * this ) ))
        };
        return;
    }
    unsafe fn constructor_5(
        this: *mut Self,
        outer: LvalueRef<Const<Arena_std_vector_int__Arena_int___>>,
        other: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____>>,
    ) {
        let outer = (outer.as_ptr() as *const Arena_std_vector_int__Arena_int___);
        let other = (other.as_ptr()
            as *const std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____);
        (&raw mut (*this).__base).write((*outer));
        (&raw mut (*this).inner_).write((*other).inner_);
    }
    pub unsafe fn construct_13_class_std_vector_int__struct_Arena_int____int_int(
        this: LvalueRef<Self>,
        mut object: *mut CxxVector<i32, Arena_int_>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____);
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        {
            let __p: *mut CxxVector<i32, Arena_int_> = (object as *mut ::libc::c_void).cast();
            ({
                let _args_1: *mut i32 = args_1;
                let _args_2: *mut i32 = args_2;
                std___cpp2rust_using_allocator_std_vector_int__Arena_int___::make_1_class_std_scoped_allocator_adaptor_struct_Arena_class_std_vector_int__struct_Arena_int________int_int ( __p , LvalueRef ::bind ( ((std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____::inner_allocator_6 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____ ) ) , RvalueRef ::bind ( _args_1 ) , RvalueRef ::bind ( _args_2 ) , )
            });
            __p
        };
    }
    pub unsafe fn construct_13_class_std_vector_int__struct_Arena_int____class_std_vector_int__struct_Arena_int___(
        this: LvalueRef<Self>,
        mut object: *mut CxxVector<i32, Arena_int_>,
        args: RvalueRef<CxxVector<i32, Arena_int_>>,
    ) {
        let this = (this.as_ptr()
            as *mut std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____);
        let args = (args.as_ptr() as *mut CxxVector<i32, Arena_int_>);
        {
            let __p: *mut CxxVector<i32, Arena_int_> = (object as *mut ::libc::c_void).cast();
            std___cpp2rust_using_allocator_std_vector_int__Arena_int___::make_1_class_std_scoped_allocator_adaptor_struct_Arena_class_std_vector_int__struct_Arena_int________class_std_vector_int__struct_Arena_int___ ( __p , LvalueRef ::bind ( ((std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____::inner_allocator_6 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____ ) ) , RvalueRef ::bind ( args ) , ) ;
            __p
        };
    }
    pub unsafe fn destroy_14_class_std_vector_int__struct_Arena_int___(
        this: LvalueRef<Self>,
        mut object: *mut CxxVector<i32, Arena_int_>,
    ) {
        let this = (this.as_ptr()
            as *mut std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____);
        Destructible::destroy(ReferenceBinding::bind_lvalue(object));
    }
}
impl std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        outer: RvalueRef<Arena_std_vector_int__Arena_int___>,
        inner: LvalueRef<Const<Arena_int_>>,
    ) {
        let outer = (outer.as_ptr() as *mut Arena_std_vector_int__Arena_int___);
        let inner = (inner.as_ptr() as *const Arena_int_);
        (&raw mut (*this).__base).write((*outer));
        std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int_____Arena_int__::constructor_2(
            &raw mut (*this).inner_,
            LvalueRef::bind(inner),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___rebind_std___cpp2rust_list_node_std_vector_int__Arena_int____
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___rebind_std_vector_int__Arena_int___
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ {
    pub __base: Arena_std_vector_int__Arena_int___,
    inner_: std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int_____Arena_int__,
}
impl Upcast<Arena_std_vector_int__Arena_int___>
    for std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__
{
    unsafe fn upcast(
        __p: *mut std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__,
    ) -> *mut Arena_std_vector_int__Arena_int___ {
        (base_ptr!(__p, __base) as *mut Arena_std_vector_int__Arena_int___)
    }
}
impl Downcast<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__>
    for Arena_std_vector_int__Arena_int___
{
    unsafe fn downcast(
        __p: *mut Arena_std_vector_int__Arena_int___,
    ) -> *mut std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ {
        (derived_ptr!(
            __p,
            std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__,
            __base
        )
            as *mut std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__)
    }
}
impl std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: LvalueRef<
            Const<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__>,
        >,
    ) {
        let other = (other.as_ptr()
            as *const std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__);
        (&raw mut (*this).__base).write(( * ((std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__::outer_allocator_9 ( LvalueRef::bind(&raw const ( * other ) ) , ) ).as_ptr() as *const Arena_std_vector_int__Arena_int___ ) ) );
        std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int_____Arena_int__::constructor_5(
            &raw mut (*this).inner_,
            LvalueRef::bind(&(*other).inner_),
        );
    }
    pub unsafe fn inner_allocator_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_scoped_allocator_adaptor_Arena_int__> {
        let this = (this.as_ptr()
            as *mut std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__);
        return LvalueRef ::bind ( ((( { let _arg0: *mut std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__  = & mut ( * this ) ; std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int_____Arena_int__::get_4 ( LvalueRef::bind(&raw mut ( * this ) . inner_ ) , LvalueRef ::bind ( _arg0 ) , ) } ) ).as_ptr() as *mut std_scoped_allocator_adaptor_Arena_int__ ) ) ;
    }
    pub unsafe fn inner_allocator_7(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_scoped_allocator_adaptor_Arena_int__>> {
        let this = (this.as_ptr()
            as *const std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__);
        return LvalueRef ::bind ( ((( { let _arg0: *const std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__  = & ( * this ) ; std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int_____Arena_int__::get_5 ( LvalueRef::bind(&raw const ( * this ) . inner_ ) , LvalueRef ::bind ( _arg0 ) , ) } ) ).as_ptr() as *const std_scoped_allocator_adaptor_Arena_int__ ) ) ;
    }
    pub unsafe fn outer_allocator_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<Arena_std_vector_int__Arena_int___> {
        let this = (this.as_ptr()
            as *mut std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__);
        return LvalueRef::bind(&mut (*this).__base);
    }
    pub unsafe fn outer_allocator_9(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<Arena_std_vector_int__Arena_int___>> {
        let this = (this.as_ptr()
            as *const std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__);
        return LvalueRef::bind(&(*this).__base);
    }
}
impl std_scoped_allocator_adaptor_Arena_int__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        outer: RvalueRef<std_scoped_allocator_adaptor_Arena_int__>,
    ) {
        let outer = (outer.as_ptr() as *mut std_scoped_allocator_adaptor_Arena_int__);
        (&raw mut (*this).__base).write((*outer).__base);
        (&raw mut (*this).inner_).write(<std___cpp2rust_scoped_inner_Arena_int__>::default());
    }
}
impl std_scoped_allocator_adaptor_Arena_int__ {
    pub unsafe fn constructor_2_2(this: *mut Self, outer: LvalueRef<Const<Arena_int_>>) {
        let outer = (outer.as_ptr() as *const Arena_int_);
        (&raw mut (*this).__base).write((*outer));
        (&raw mut (*this).inner_).write(<std___cpp2rust_scoped_inner_Arena_int__>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_scoped_allocator_adaptor_Arena_int__ {
    pub __base: Arena_int_,
    inner_: std___cpp2rust_scoped_inner_Arena_int__,
}
impl Upcast<Arena_int_> for std_scoped_allocator_adaptor_Arena_int__ {
    unsafe fn upcast(__p: *mut std_scoped_allocator_adaptor_Arena_int__) -> *mut Arena_int_ {
        (base_ptr!(__p, __base) as *mut Arena_int_)
    }
}
impl Downcast<std_scoped_allocator_adaptor_Arena_int__> for Arena_int_ {
    unsafe fn downcast(__p: *mut Arena_int_) -> *mut std_scoped_allocator_adaptor_Arena_int__ {
        (derived_ptr!(__p, std_scoped_allocator_adaptor_Arena_int__, __base)
            as *mut std_scoped_allocator_adaptor_Arena_int__)
    }
}
impl std_scoped_allocator_adaptor_Arena_int__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_int__>>,
    ) {
        let other = (other.as_ptr() as *const std_scoped_allocator_adaptor_Arena_int__);
        (&raw mut (*this).__base).write(
            (*((std_scoped_allocator_adaptor_Arena_int__::outer_allocator_9(LvalueRef::bind(
                &raw const (*other),
            )))
            .as_ptr() as *const Arena_int_)),
        );
        (&raw mut (*this).inner_).write((*other).inner_);
    }
    pub unsafe fn outer_allocator_8(this: LvalueRef<Self>) -> LvalueRef<Arena_int_> {
        let this = (this.as_ptr() as *mut std_scoped_allocator_adaptor_Arena_int__);
        return LvalueRef::bind(&mut (*this).__base);
    }
    pub unsafe fn outer_allocator_9(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Arena_int_>> {
        let this = (this.as_ptr() as *const std_scoped_allocator_adaptor_Arena_int__);
        return LvalueRef::bind(&(*this).__base);
    }
}
impl std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        outer: RvalueRef<Arena_std_pair_const_int__std_vector_int__Arena_int____>,
    ) {
        let outer =
            (outer.as_ptr() as *mut Arena_std_pair_const_int__std_vector_int__Arena_int____);
        (&raw mut (*this).__base).write((*outer));
        (&raw mut (*this).inner_).write(<std___cpp2rust_scoped_inner_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >::default() );
    }
}
impl std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        outer: LvalueRef<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    ) {
        let outer = (outer.as_ptr() as *mut std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        (&raw mut (*this).__base).write((*outer).__base);
        (&raw mut (*this).inner_).write(<std___cpp2rust_scoped_inner_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >::default() );
    }
}
impl std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ {
    pub unsafe fn constructor_2_3(
        this: *mut Self,
        outer: RvalueRef<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    ) {
        let outer = (outer.as_ptr() as *mut std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        (&raw mut (*this).__base).write((*outer).__base);
        (&raw mut (*this).inner_).write(<std___cpp2rust_scoped_inner_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >::default() );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______rebind_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______rebind_std_pair_const_int__std_vector_int__Arena_int____
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ {
    pub __base: Arena_std_pair_const_int__std_vector_int__Arena_int____,
    inner_: std___cpp2rust_scoped_inner_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
}
impl Upcast<Arena_std_pair_const_int__std_vector_int__Arena_int____>
    for std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____
{
    unsafe fn upcast(
        __p: *mut std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
    ) -> *mut Arena_std_pair_const_int__std_vector_int__Arena_int____ {
        (base_ptr!(__p, __base) as *mut Arena_std_pair_const_int__std_vector_int__Arena_int____)
    }
}
impl Downcast<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____>
    for Arena_std_pair_const_int__std_vector_int__Arena_int____
{
    unsafe fn downcast(
        __p: *mut Arena_std_pair_const_int__std_vector_int__Arena_int____,
    ) -> *mut std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____
    {
        (derived_ptr!(__p, std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____, __base) as *mut std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ )
    }
}
impl std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
    ) {
        let other = (other.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        (&raw mut (*this).__base).write(( * ((std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::outer_allocator_9 ( LvalueRef::bind(&raw const ( * other ) ) , ) ).as_ptr() as *const Arena_std_pair_const_int__std_vector_int__Arena_int____ ) ) );
        (&raw mut (*this).inner_).write((*other).inner_);
    }
    pub unsafe fn inner_allocator_7(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<
        Const<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    > {
        let this = (this.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        return LvalueRef ::bind ( ((( { let _self_: *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____  = & ( * this ) ; std___cpp2rust_scoped_inner_Arena_std_pair_const_int__std_vector_int__Arena_int_____::get_4 ( LvalueRef::bind(&raw const ( * this ) . inner_ ) , LvalueRef ::bind ( _self_ ) , ) } ) ).as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ ) ) ;
    }
    pub unsafe fn outer_allocator_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<Arena_std_pair_const_int__std_vector_int__Arena_int____> {
        let this = (this.as_ptr() as *mut std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        return LvalueRef::bind(&mut (*this).__base);
    }
    pub unsafe fn outer_allocator_9(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<Arena_std_pair_const_int__std_vector_int__Arena_int____>> {
        let this = (this.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        return LvalueRef::bind(&(*this).__base);
    }
    pub unsafe fn allocate(
        this: LvalueRef<Self>,
        mut count: usize,
    ) -> *mut (i32, CxxVector<i32, Arena_int_>) {
        let this = (this.as_ptr() as *mut std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        return allocator_traits_allocate_31 ( LvalueRef ::bind ( ((std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::outer_allocator_8 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut Arena_std_pair_const_int__std_vector_int__Arena_int____ ) ) , count , ) ;
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut memory: *mut (i32, CxxVector<i32, Arena_int_>),
        mut count: usize,
    ) {
        let this = (this.as_ptr() as *mut std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        allocator_traits_deallocate_32 ( LvalueRef ::bind ( ((std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::outer_allocator_8 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut Arena_std_pair_const_int__std_vector_int__Arena_int____ ) ) , memory , count , ) ;
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        return <Arena_std_pair_const_int__std_vector_int__Arena_int____  as AllocatorTraits>::max_size((((std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::outer_allocator_9 ( LvalueRef::bind(this ) , ) ).as_ptr() as *const Arena_std_pair_const_int__std_vector_int__Arena_int____ ) ).bind_lvalue_const()) ;
    }
    pub unsafe fn select_on_container_copy_construction(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
    ) {
        let this = (this.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        {
            temporary!(__tmp_12: Arena_std_pair_const_int__std_vector_int__Arena_int____ = ZeroInitialization::zero_init());
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::constructor_5(__return, LvalueRef::bind(temporary!(__tmp_12, <Arena_std_pair_const_int__std_vector_int__Arena_int____  as AllocatorTraits>::select_on_container_copy_construction((&raw mut __tmp_12), (((std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::outer_allocator_9 ( LvalueRef::bind(this ) , ) ).as_ptr() as *const Arena_std_pair_const_int__std_vector_int__Arena_int____ ) ).bind_lvalue_const()) ) ), LvalueRef::bind(& ( * this ) ))
        };
        return;
    }
    unsafe fn constructor_5(
        this: *mut Self,
        outer: LvalueRef<Const<Arena_std_pair_const_int__std_vector_int__Arena_int____>>,
        other: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
    ) {
        let outer =
            (outer.as_ptr() as *const Arena_std_pair_const_int__std_vector_int__Arena_int____);
        let other = (other.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        (&raw mut (*this).__base).write((*outer));
        (&raw mut (*this).inner_).write((*other).inner_);
    }
}
impl std_scoped_allocator_adaptor_std_allocator_int__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        outer: RvalueRef<std_scoped_allocator_adaptor_std_allocator_int__>,
    ) {
        let outer = (outer.as_ptr() as *mut std_scoped_allocator_adaptor_std_allocator_int__);
        (&raw mut (*this).__base).write(Default::default());
        (&raw mut (*this).inner_)
            .write(<std___cpp2rust_scoped_inner_std_allocator_int__>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_scoped_allocator_adaptor_std_allocator_int___rebind_int_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_scoped_allocator_adaptor_std_allocator_int__ {
    pub __base: CxxAllocator<i32>,
    inner_: std___cpp2rust_scoped_inner_std_allocator_int__,
}
impl std_scoped_allocator_adaptor_std_allocator_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__base).write(CxxAllocator::zero_init());
        (&raw mut (*this).inner_)
            .write(<std___cpp2rust_scoped_inner_std_allocator_int__>::default());
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: LvalueRef<Const<std_scoped_allocator_adaptor_std_allocator_int__>>,
    ) {
        let other = (other.as_ptr() as *const std_scoped_allocator_adaptor_std_allocator_int__);
        (&raw mut (*this).__base).write(
            match (
                (((std_scoped_allocator_adaptor_std_allocator_int__::outer_allocator_9(
                    LvalueRef::bind(&raw const (*other)),
                ))
                .as_ptr() as *const CxxAllocator<i32>)
                    as *const CxxAllocator<i32>),
            ) {
                (__tmp_13,) => Default::default(),
            },
        );
        (&raw mut (*this).inner_).write((*other).inner_);
    }
    pub unsafe fn inner_allocator_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_scoped_allocator_adaptor_std_allocator_int__> {
        let this = (this.as_ptr() as *mut std_scoped_allocator_adaptor_std_allocator_int__);
        return LvalueRef::bind(
            (({
                let _self_: *mut std_scoped_allocator_adaptor_std_allocator_int__ = &mut (*this);
                std___cpp2rust_scoped_inner_std_allocator_int__::get_3(
                    LvalueRef::bind(&raw mut (*this).inner_),
                    LvalueRef::bind(_self_),
                )
            })
            .as_ptr() as *mut std_scoped_allocator_adaptor_std_allocator_int__),
        );
    }
    pub unsafe fn outer_allocator_8(this: LvalueRef<Self>) -> LvalueRef<CxxAllocator<i32>> {
        let this = (this.as_ptr() as *mut std_scoped_allocator_adaptor_std_allocator_int__);
        return LvalueRef::bind(&mut (*this).__base);
    }
    pub unsafe fn outer_allocator_9(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<CxxAllocator<i32>>> {
        let this = (this.as_ptr() as *const std_scoped_allocator_adaptor_std_allocator_int__);
        return LvalueRef::bind(&(*this).__base);
    }
    pub unsafe fn allocate(this: LvalueRef<Self>, mut count: usize) -> *mut i32 {
        let this = (this.as_ptr() as *mut std_scoped_allocator_adaptor_std_allocator_int__);
        return allocator_traits_allocate_33(
            LvalueRef::bind(
                ((std_scoped_allocator_adaptor_std_allocator_int__::outer_allocator_8(
                    LvalueRef::bind(this),
                ))
                .as_ptr() as *mut CxxAllocator<i32>),
            ),
            count,
        );
    }
    pub unsafe fn deallocate(this: LvalueRef<Self>, mut memory: *mut i32, mut count: usize) {
        let this = (this.as_ptr() as *mut std_scoped_allocator_adaptor_std_allocator_int__);
        allocator_traits_deallocate_34(
            LvalueRef::bind(
                ((std_scoped_allocator_adaptor_std_allocator_int__::outer_allocator_8(
                    LvalueRef::bind(this),
                ))
                .as_ptr() as *mut CxxAllocator<i32>),
            ),
            memory,
            count,
        );
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_scoped_allocator_adaptor_std_allocator_int__);
        return <CxxAllocator<i32> as AllocatorTraits>::max_size(
            ((std_scoped_allocator_adaptor_std_allocator_int__::outer_allocator_9(LvalueRef::bind(
                this,
            )))
            .as_ptr() as *const CxxAllocator<i32>)
                .bind_lvalue_const(),
        );
    }
    pub unsafe fn select_on_container_copy_construction(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_scoped_allocator_adaptor_std_allocator_int__,
    ) {
        let this = (this.as_ptr() as *const std_scoped_allocator_adaptor_std_allocator_int__);
        {
            temporary!(__tmp_14: CxxAllocator<i32> = ZeroInitialization::zero_init());
            std_scoped_allocator_adaptor_std_allocator_int__::constructor_5(
                __return,
                LvalueRef::bind(temporary!(
                    __tmp_14,
                    <CxxAllocator<i32> as AllocatorTraits>::select_on_container_copy_construction(
                        (&raw mut __tmp_14),
                        ((std_scoped_allocator_adaptor_std_allocator_int__::outer_allocator_9(
                            LvalueRef::bind(this),
                        ))
                        .as_ptr() as *const CxxAllocator<i32>)
                            .bind_lvalue_const()
                    )
                )),
                LvalueRef::bind(&(*this)),
            )
        };
        return;
    }
    unsafe fn constructor_5(
        this: *mut Self,
        outer: LvalueRef<Const<CxxAllocator<i32>>>,
        other: LvalueRef<Const<std_scoped_allocator_adaptor_std_allocator_int__>>,
    ) {
        let outer = (outer.as_ptr() as *const CxxAllocator<i32>);
        let other = (other.as_ptr() as *const std_scoped_allocator_adaptor_std_allocator_int__);
        (&raw mut (*this).__base).write(Default::default());
        (&raw mut (*this).inner_).write((*other).inner_);
    }
    pub unsafe fn construct_13_int_int(
        this: LvalueRef<Self>,
        mut object: *mut i32,
        args: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr() as *mut std_scoped_allocator_adaptor_std_allocator_int__);
        let args = (args.as_ptr() as *mut i32);
        {
            let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
            (__p).write(std___cpp2rust_using_allocator_int_::make_1_class_std_scoped_allocator_adaptor_class_std_allocator_int____int ( LvalueRef ::bind ( ((std_scoped_allocator_adaptor_std_allocator_int__::inner_allocator_6 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut std_scoped_allocator_adaptor_std_allocator_int__ ) ) , RvalueRef ::bind ( args ) , ) ) ;
            __p
        };
    }
    pub unsafe fn destroy_14_int(this: LvalueRef<Self>, mut object: *mut i32) {
        let this = (this.as_ptr() as *mut std_scoped_allocator_adaptor_std_allocator_int__);
    }
}
impl std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ { pub unsafe fn constructor_4_1(this: *mut Self, other: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ >>, ) { let other = (other.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ ); Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____::constructor_2_1(&raw mut (*this).__base, LvalueRef::bind(((std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__::outer_allocator_9 ( LvalueRef::bind(&raw const ( * other ) ) , ) ).as_ptr() as *const Arena_std_vector_int__Arena_int___ ) )) ;
std___cpp2rust_scoped_inner_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__::constructor_3_1(&raw mut (*this).inner_, LvalueRef::bind(& ( * other ) . inner_ )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ { pub __base : Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____ , inner_ : std___cpp2rust_scoped_inner_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ , }
impl Upcast<Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____> for std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ { unsafe fn upcast(__p: *mut std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ ) -> *mut Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____  { (base_ptr!(__p, __base) as *mut Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____ ) } }
impl Downcast<std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__> for Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____ { unsafe fn downcast(__p: *mut Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____ ) -> *mut std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__  { (derived_ptr!(__p, std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__, __base) as *mut std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ ) } }
impl std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ { pub unsafe fn constructor_3(this: *mut Self, other: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ >>, ) { let other = (other.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ ); (&raw mut (*this).__base).write(( * ((std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__::outer_allocator_9 ( LvalueRef::bind(&raw const ( * other ) ) , ) ).as_ptr() as *const Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____ ) ) ); std___cpp2rust_scoped_inner_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__::constructor_5(&raw mut (*this).inner_, LvalueRef::bind(& ( * other ) . inner_ )) ;
} pub unsafe fn outer_allocator_8 ( this: LvalueRef<Self> , ) -> LvalueRef<Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____ > { let this = (this.as_ptr() as *mut std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ ); return LvalueRef ::bind ( & mut ( * this ) . __base ) ;
} pub unsafe fn outer_allocator_9 ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____ >> { let this = (this.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ ); return LvalueRef ::bind ( & ( * this ) . __base ) ;
} pub unsafe fn allocate ( this: LvalueRef<Self> , mut count : usize , ) -> *mut std___cpp2rust_list_node_std_vector_int__Arena_int___ { let this = (this.as_ptr() as *mut std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ ); return allocator_traits_allocate_35 ( LvalueRef ::bind ( ((std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__::outer_allocator_8 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____ ) ) , count , ) ;
} pub unsafe fn deallocate ( this: LvalueRef<Self> , mut memory : *mut std___cpp2rust_list_node_std_vector_int__Arena_int___ , mut count : usize , ) { let this = (this.as_ptr() as *mut std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ ); allocator_traits_deallocate_36 ( LvalueRef ::bind ( ((std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__::outer_allocator_8 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____ ) ) , memory , count , ) ;
} pub unsafe fn destroy_14_struct_std___cpp2rust_list_node_class_std_vector_int__struct_Arena_int_____ ( this: LvalueRef<Self> , mut object : *mut std___cpp2rust_list_node_std_vector_int__Arena_int___ , ) { let this = (this.as_ptr() as *mut std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ ); Destructible::destroy(ReferenceBinding::bind_lvalue(object )) ;
} }
impl std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ { pub unsafe fn constructor_4_1(this: *mut Self, other: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>, ) { let other = (other.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ ); Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____::constructor_2_1(&raw mut (*this).__base, LvalueRef::bind(((std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::outer_allocator_9 ( LvalueRef::bind(&raw const ( * other ) ) , ) ).as_ptr() as *const Arena_std_pair_const_int__std_vector_int__Arena_int____ ) )) ;
std___cpp2rust_scoped_inner_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______::constructor_2_1(&raw mut (*this).inner_, LvalueRef::bind(& ( * other ) . inner_ )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ { pub __base : Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____ , inner_ : std___cpp2rust_scoped_inner_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ , }
impl Upcast<Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____> for std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ { unsafe fn upcast(__p: *mut std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ ) -> *mut Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____  { (base_ptr!(__p, __base) as *mut Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____ ) } }
impl Downcast<std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______> for Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____ { unsafe fn downcast(__p: *mut Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____ ) -> *mut std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______  { (derived_ptr!(__p, std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______, __base) as *mut std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ ) } }
impl std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ { pub unsafe fn constructor_3(this: *mut Self, other: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ >>, ) { let other = (other.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ ); (&raw mut (*this).__base).write(( * ((std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______::outer_allocator_9 ( LvalueRef::bind(&raw const ( * other ) ) , ) ).as_ptr() as *const Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____ ) ) ); (&raw mut (*this).inner_).write(( * other ) . inner_ ); } pub unsafe fn outer_allocator_8 ( this: LvalueRef<Self> , ) -> LvalueRef<Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____ > { let this = (this.as_ptr() as *mut std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ ); return LvalueRef ::bind ( & mut ( * this ) . __base ) ;
} pub unsafe fn outer_allocator_9 ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____ >> { let this = (this.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ ); return LvalueRef ::bind ( & ( * this ) . __base ) ;
} pub unsafe fn allocate ( this: LvalueRef<Self> , mut count : usize , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ { let this = (this.as_ptr() as *mut std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ ); return allocator_traits_allocate_37 ( LvalueRef ::bind ( ((std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______::outer_allocator_8 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____ ) ) , count , ) ;
} pub unsafe fn deallocate ( this: LvalueRef<Self> , mut memory : *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ , mut count : usize , ) { let this = (this.as_ptr() as *mut std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ ); allocator_traits_deallocate_38 ( LvalueRef ::bind ( ((std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______::outer_allocator_8 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____ ) ) , memory , count , ) ;
} pub unsafe fn destroy_14_struct_std___cpp2rust_tree_node_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int_______ ( this: LvalueRef<Self> , mut object : *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ , ) { let this = (this.as_ptr() as *mut std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ ); Destructible::destroy(ReferenceBinding::bind_lvalue(object )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int____ {
    __empty: u8,
}
impl std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int____ {
    pub unsafe fn get_3(
        this: LvalueRef<Self>,
        self_: LvalueRef<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____>,
    ) -> LvalueRef<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int____);
        let self_ = (self_.as_ptr()
            as *mut std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____);
        return LvalueRef::bind(self_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int_____Arena_int__ {
    pub inner_: std_scoped_allocator_adaptor_Arena_int__,
}
impl std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int_____Arena_int__ {
    pub unsafe fn constructor_2(this: *mut Self, inner: LvalueRef<Const<Arena_int_>>) {
        let inner = (inner.as_ptr() as *const Arena_int_);
        std_scoped_allocator_adaptor_Arena_int__::constructor_2_2(
            &raw mut (*this).inner_,
            LvalueRef::bind(inner),
        );
    }
    pub unsafe fn get_4(
        this: LvalueRef<Self>,
        _a0: LvalueRef<
            std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__,
        >,
    ) -> LvalueRef<std_scoped_allocator_adaptor_Arena_int__> {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int_____Arena_int__);
        let _a0 = (_a0.as_ptr()
            as *mut std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__);
        return LvalueRef::bind(&mut (*this).inner_);
    }
    pub unsafe fn get_5(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<
            Const<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__>,
        >,
    ) -> LvalueRef<Const<std_scoped_allocator_adaptor_Arena_int__>> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int_____Arena_int__);
        let _a0 = (_a0.as_ptr()
            as *const std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__);
        return LvalueRef::bind(&(*this).inner_);
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int_____Arena_int__>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int_____Arena_int__);
        std_scoped_allocator_adaptor_Arena_int__::constructor_3(
            &raw mut (*this).inner_,
            LvalueRef::bind(&(*_a0).inner_),
        );
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int_____Arena_int__>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int_____Arena_int__);
        std_scoped_allocator_adaptor_Arena_int__::constructor_2_1(
            &raw mut (*this).inner_,
            RvalueRef::bind(&mut (*_a0).inner_),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_scoped_inner_Arena_int__ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_scoped_inner_Arena_std_pair_const_int__std_vector_int__Arena_int_____ {
    __empty: u8,
}
impl std___cpp2rust_scoped_inner_Arena_std_pair_const_int__std_vector_int__Arena_int_____ {
    pub unsafe fn get_4(
        this: LvalueRef<Const<Self>>,
        self_: LvalueRef<Const<std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>,
    ) -> LvalueRef<
        Const<
            std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____,
        >,
    > {
        let this = (this.as_ptr() as *const std___cpp2rust_scoped_inner_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        let self_ = (self_.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
        return LvalueRef::bind(self_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_scoped_inner_std_allocator_int__ {
    __empty: u8,
}
impl std___cpp2rust_scoped_inner_std_allocator_int__ {
    pub unsafe fn get_3(
        this: LvalueRef<Self>,
        self_: LvalueRef<std_scoped_allocator_adaptor_std_allocator_int__>,
    ) -> LvalueRef<std_scoped_allocator_adaptor_std_allocator_int__> {
        let this = (this.as_ptr() as *mut std___cpp2rust_scoped_inner_std_allocator_int__);
        let self_ = (self_.as_ptr() as *mut std_scoped_allocator_adaptor_std_allocator_int__);
        return LvalueRef::bind(self_);
    }
}
impl std___cpp2rust_scoped_inner_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int_____Arena_int__ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_scoped_inner_Arena_std_vector_int__Arena_int_____Arena_int__ ); std_scoped_allocator_adaptor_Arena_int__::constructor_3(&raw mut (*this).inner_, LvalueRef::bind(& ( * other ) . inner_ )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_scoped_inner_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__
{
    pub inner_: std_scoped_allocator_adaptor_Arena_int__,
}
impl std___cpp2rust_scoped_inner_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ { pub unsafe fn constructor_5(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_scoped_inner_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_scoped_inner_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ ); std_scoped_allocator_adaptor_Arena_int__::constructor_3(&raw mut (*this).inner_, LvalueRef::bind(& ( * _a0 ) . inner_ )) ;
} pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std___cpp2rust_scoped_inner_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_scoped_inner_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ ); std_scoped_allocator_adaptor_Arena_int__::constructor_2_1(&raw mut (*this).inner_, RvalueRef::bind(& mut ( * _a0 ) . inner_ )) ;
} }
impl std___cpp2rust_scoped_inner_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ { pub unsafe fn constructor_2_1(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_scoped_inner_Arena_std_pair_const_int__std_vector_int__Arena_int_____ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_scoped_inner_Arena_std_pair_const_int__std_vector_int__Arena_int_____ ); (&raw mut (*this).__empty).write(0); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_scoped_inner_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______
{
    __empty: u8,
}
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
pub unsafe fn operator_eq_17(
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
    let a = (a.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
    let b = (b.as_ptr() as *const std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ );
    if !({
        let _a: *const Arena_std_pair_const_int__std_vector_int__Arena_int____  = ((std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::outer_allocator_9 ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *const Arena_std_pair_const_int__std_vector_int__Arena_int____ ) ;
        let _b: *const Arena_std_pair_const_int__std_vector_int__Arena_int____  = ((std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::outer_allocator_9 ( LvalueRef::bind(&raw const ( * b ) ) , ) ).as_ptr() as *const Arena_std_pair_const_int__std_vector_int__Arena_int____ ) ;
        operator_eq_39(LvalueRef::bind(_a), LvalueRef::bind(_b))
    }) {
        return false;
    }
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
impl Arena_int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        other: LvalueRef<Const<Arena_std_vector_int__Arena_int___>>,
    ) {
        let other = (other.as_ptr() as *const Arena_std_vector_int__Arena_int___);
        (&raw mut (*this).id).write((*other).id);
    }
}
impl Arena_int_ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        other: LvalueRef<Const<Arena_std_pair_const_int__std_vector_int__Arena_int____>>,
    ) {
        let other =
            (other.as_ptr() as *const Arena_std_pair_const_int__std_vector_int__Arena_int____);
        (&raw mut (*this).id).write((*other).id);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Arena_int_ {
    pub id: i32,
}
impl Arena_int_ {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32) {
        (&raw mut (*this).id).write(i);
    }
    pub unsafe fn allocate(this: LvalueRef<Self>, mut n: usize) -> *mut i32 {
        let this = (this.as_ptr() as *mut Arena_int_);
        return {
            temporary!(__tmp_15: CxxAllocator<i32> = ZeroInitialization::zero_init());
            <CxxAllocator<i32> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_15 = CxxAllocator::zero_init())).bind_lvalue(),
                (n),
            )
        };
    }
    pub unsafe fn deallocate(this: LvalueRef<Self>, mut p: *mut i32, mut n: usize) {
        let this = (this.as_ptr() as *mut Arena_int_);
        {
            temporary!(__tmp_16: CxxAllocator<i32> = ZeroInitialization::zero_init());
            <CxxAllocator<i32> as Cpp17Allocator>::deallocate(
                (temporary!(__tmp_16 = CxxAllocator::zero_init())).bind_lvalue(),
                (p),
                (n),
            )
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Arena_std_vector_int__Arena_int___ {
    pub id: i32,
}
impl Arena_std_vector_int__Arena_int___ {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32) {
        (&raw mut (*this).id).write(i);
    }
    pub unsafe fn allocate(this: LvalueRef<Self>, mut n: usize) -> *mut CxxVector<i32, Arena_int_> {
        let this = (this.as_ptr() as *mut Arena_std_vector_int__Arena_int___);
        return {
            temporary!(__tmp_17: CxxAllocator<CxxVector<i32, Arena_int_>> = ZeroInitialization::zero_init());
            <CxxAllocator<CxxVector<i32, Arena_int_>> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_17 = CxxAllocator::zero_init())).bind_lvalue(),
                (n),
            )
        };
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut p: *mut CxxVector<i32, Arena_int_>,
        mut n: usize,
    ) {
        let this = (this.as_ptr() as *mut Arena_std_vector_int__Arena_int___);
        {
            temporary!(__tmp_18: CxxAllocator<CxxVector<i32, Arena_int_>> = ZeroInitialization::zero_init());
            <CxxAllocator<CxxVector<i32, Arena_int_>> as Cpp17Allocator>::deallocate(
                (temporary!(__tmp_18 = CxxAllocator::zero_init())).bind_lvalue(),
                (p),
                (n),
            )
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Arena_std_pair_const_int__std_vector_int__Arena_int____ {
    pub id: i32,
}
impl Arena_std_pair_const_int__std_vector_int__Arena_int____ {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32) {
        (&raw mut (*this).id).write(i);
    }
    pub unsafe fn allocate(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> *mut (i32, CxxVector<i32, Arena_int_>) {
        let this = (this.as_ptr() as *mut Arena_std_pair_const_int__std_vector_int__Arena_int____);
        return {
            temporary!(__tmp_19: CxxAllocator<(i32, CxxVector<i32, Arena_int_>)> = ZeroInitialization::zero_init());
            <CxxAllocator<(i32, CxxVector<i32, Arena_int_>)> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_19 = CxxAllocator::zero_init())).bind_lvalue(),
                (n),
            )
        };
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut p: *mut (i32, CxxVector<i32, Arena_int_>),
        mut n: usize,
    ) {
        let this = (this.as_ptr() as *mut Arena_std_pair_const_int__std_vector_int__Arena_int____);
        {
            temporary!(__tmp_20: CxxAllocator<(i32, CxxVector<i32, Arena_int_>)> = ZeroInitialization::zero_init());
            <CxxAllocator<(i32, CxxVector<i32, Arena_int_>)> as Cpp17Allocator>::deallocate(
                (temporary!(__tmp_20 = CxxAllocator::zero_init())).bind_lvalue(),
                (p),
                (n),
            )
        };
    }
}
impl Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        other: LvalueRef<Const<Arena_std_vector_int__Arena_int___>>,
    ) {
        let other = (other.as_ptr() as *const Arena_std_vector_int__Arena_int___);
        (&raw mut (*this).id).write((*other).id);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____ {
    pub id: i32,
}
impl Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____ {
    pub unsafe fn allocate(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> *mut std___cpp2rust_list_node_std_vector_int__Arena_int___ {
        let this =
            (this.as_ptr() as *mut Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____);
        return {
            temporary!(__tmp_21: CxxAllocator<std___cpp2rust_list_node_std_vector_int__Arena_int___> = ZeroInitialization::zero_init());
            <CxxAllocator<std___cpp2rust_list_node_std_vector_int__Arena_int___ > as Cpp17Allocator>::allocate((temporary!(__tmp_21 = CxxAllocator::zero_init() )).bind_lvalue(), (n ))
        };
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut p: *mut std___cpp2rust_list_node_std_vector_int__Arena_int___,
        mut n: usize,
    ) {
        let this =
            (this.as_ptr() as *mut Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____);
        {
            temporary!(__tmp_22: CxxAllocator<std___cpp2rust_list_node_std_vector_int__Arena_int___> = ZeroInitialization::zero_init());
            <CxxAllocator<std___cpp2rust_list_node_std_vector_int__Arena_int___ > as Cpp17Allocator>::deallocate((temporary!(__tmp_22 = CxxAllocator::zero_init() )).bind_lvalue(), (p ), (n ))
        };
    }
}
impl Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        other: LvalueRef<Const<Arena_std_pair_const_int__std_vector_int__Arena_int____>>,
    ) {
        let other =
            (other.as_ptr() as *const Arena_std_pair_const_int__std_vector_int__Arena_int____);
        (&raw mut (*this).id).write((*other).id);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____ {
    pub id: i32,
}
impl Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____ {
    pub unsafe fn allocate(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ {
        let this = (this.as_ptr() as *mut Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____ );
        return {
            temporary!(__tmp_23: CxxAllocator<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____> = ZeroInitialization::zero_init());
            <CxxAllocator<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ > as Cpp17Allocator>::allocate((temporary!(__tmp_23 = CxxAllocator::zero_init() )).bind_lvalue(), (n ))
        };
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____,
        mut n: usize,
    ) {
        let this = (this.as_ptr() as *mut Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____ );
        {
            temporary!(__tmp_24: CxxAllocator<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____> = ZeroInitialization::zero_init());
            <CxxAllocator<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ > as Cpp17Allocator>::deallocate((temporary!(__tmp_24 = CxxAllocator::zero_init() )).bind_lvalue(), (p ), (n ))
        };
    }
}
pub unsafe fn operator_eq_40(
    a: LvalueRef<Const<Arena_int_>>,
    b: LvalueRef<Const<Arena_int_>>,
) -> bool {
    let a = (a.as_ptr() as *const Arena_int_);
    let b = (b.as_ptr() as *const Arena_int_);
    return (((*a).id) == ((*b).id));
}
pub unsafe fn operator_eq_39(
    a: LvalueRef<Const<Arena_std_pair_const_int__std_vector_int__Arena_int____>>,
    b: LvalueRef<Const<Arena_std_pair_const_int__std_vector_int__Arena_int____>>,
) -> bool {
    let a = (a.as_ptr() as *const Arena_std_pair_const_int__std_vector_int__Arena_int____);
    let b = (b.as_ptr() as *const Arena_std_pair_const_int__std_vector_int__Arena_int____);
    return (((*a).id) == ((*b).id));
}
pub unsafe fn operator_ne_41(
    a: LvalueRef<Const<Arena_int_>>,
    b: LvalueRef<Const<Arena_int_>>,
) -> bool {
    let a = (a.as_ptr() as *const Arena_int_);
    let b = (b.as_ptr() as *const Arena_int_);
    return (((*a).id) != ((*b).id));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(
        rows,
        (
            CxxVector<
                CxxVector<i32, Arena_int_>,
                std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____,
            >
        ),
        |rows| {
            temporary!(__tmp_26: Arena_std_vector_int__Arena_int___ = ZeroInitialization::zero_init());
            temporary!(__tmp_25: std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____ = ZeroInitialization::zero_init());
            Constructor::construct((rows), ((temporary!(__tmp_25, std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____::constructor_2_1(&raw mut __tmp_25, RvalueRef::bind(temporary!(__tmp_26, Arena_std_vector_int__Arena_int___::constructor_1(&raw mut __tmp_26, 4 ) ) )) )).bind_lvalue_const(),))
        }
    );
    &mut *CxxVector::emplace_back(
        (&mut rows).bind_lvalue(),
        (
            <RvalueRef<i32>>::bind(&mut (3)),
            <RvalueRef<i32>>::bind(&mut (7)),
        ),
    );
    {
        temporary!(__tmp_28: Arena_int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_27: CxxVector<i32, Arena_int_> = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut rows).bind_lvalue(),
            (temporary!(
                __tmp_27,
                Constructor::construct(
                    (&raw mut __tmp_27),
                    (
                        (&mut (CxxInitializerList::new((&mut ([1, 2,]) as *const i32), 2)))
                            .bind_parameter_object(),
                        (temporary!(__tmp_28, Arena_int_::constructor_1(&raw mut __tmp_28, 9)))
                            .bind_lvalue_const()
                    )
                )
            ))
            .bind_rvalue(),
        )
    };
    {
        let mut __begin1: RandomAccessIterator<CxxVector<i32, Arena_int_>> = (rows).begin();
        let mut __end1: RandomAccessIterator<CxxVector<i32, Arena_int_>> = (rows).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let row: *const CxxVector<i32, Arena_int_> =
                &(*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut CxxVector<i32, Arena_int_>));
            {
                temporary!(__tmp_31: Arena_int_ = ZeroInitialization::zero_init());
                {
                    match (({
                        match (({
                            {
                                (*libcc2rs::cout_unsafe()).put(
                                    ((*temporary!(
                                        __tmp_31,
                                        Constructor::construct(
                                            (&raw mut __tmp_31),
                                            ((*row).get_allocator(),)
                                        )
                                    ))
                                    .id),
                                );
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                                &raw mut (*libcc2rs::cout_unsafe())
                            }
                        } as *mut Stream),)
                        {
                            (__tmp_30,) => {
                                (*__tmp_30).put((((*row).size()) as u64));
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                            &raw mut (*libcc2rs::cout_unsafe())
                        }
                    } as *mut Stream),)
                    {
                        (__tmp_29,) => {
                            (*__tmp_29).put((*(*row).back()));
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                    }
                }
            };
        }
    }
    object!(list, (std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ ), |list| { temporary!(__tmp_33: Arena_std_vector_int__Arena_int___ = ZeroInitialization::zero_init());temporary!(__tmp_34: Arena_int_ = ZeroInitialization::zero_init());temporary!(__tmp_32: std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ = ZeroInitialization::zero_init());std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::constructor_2(list, LvalueRef::bind(temporary!(__tmp_32, std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__::constructor_2_1(&raw mut __tmp_32, RvalueRef::bind(temporary!(__tmp_33, Arena_std_vector_int__Arena_int___::constructor_1(&raw mut __tmp_33, 1 ) ) ), LvalueRef::bind(temporary!(__tmp_34, Arena_int_::constructor_1(&raw mut __tmp_34, 2 ) ) )) ) ))  });
    std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::emplace_back_46 ( LvalueRef::bind(&raw mut list ) , ) ;
    CxxVector::push_back((((std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::back_38 ( LvalueRef::bind(&raw mut list ) , ) ).as_ptr() as *mut CxxVector<i32, Arena_int_> ) ).bind_lvalue(), (& mut (5 )).bind_rvalue()) ;
    ({
        let _value: *const CxxVector<i32, Arena_int_>  = ((std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::back_38 ( LvalueRef::bind(&raw mut list ) , ) ).as_ptr() as *mut CxxVector<i32, Arena_int_> ) ;
        std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::push_front_40 ( LvalueRef::bind(&raw mut list ) , LvalueRef ::bind ( _value ) , )
    });
    {
        let mut __begin1 : std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_ = std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::begin_19 ( LvalueRef::bind(&raw mut list ) , ) ;
        let mut __end1 : std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_ = std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::end_22 ( LvalueRef::bind(&raw mut list ) , ) ;
        'loop_: while ({
            let _a: *const std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_ =
                &__begin1;
            operator_ne_21(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let row : *const CxxVector<i32, Arena_int_> = & ( * ((std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut CxxVector<i32, Arena_int_> ) ) ;
                {
                    temporary!(__tmp_36: Arena_int_ = ZeroInitialization::zero_init());
                    {
                        match (({
                            (*libcc2rs::cout_unsafe()).put(
                                ((*temporary!(
                                    __tmp_36,
                                    Constructor::construct(
                                        (&raw mut __tmp_36),
                                        ((*row).get_allocator(),)
                                    )
                                ))
                                .id),
                            );
                            &raw mut (*libcc2rs::cout_unsafe())
                        } as *mut Stream),)
                        {
                            (__tmp_35,) => {
                                (*__tmp_35).put((*(*row).element((0_usize))));
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                        }
                    }
                };
            }
            std___cpp2rust_list_iterator_std_vector_int__Arena_int____false_::operator_inc_6(
                LvalueRef::bind(&raw mut __begin1),
            );
        }
    }
    {
        temporary!(__tmp_39: std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ = ZeroInitialization::zero_init());
        temporary!(__tmp_40: std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__ = ZeroInitialization::zero_init());
        {
            match (({
                let mut __tmp_38 = {
                    ( * ((std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__::outer_allocator_8 ( LvalueRef::bind(&mut ( * (temporary!(__tmp_39, std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::get_allocator ( LvalueRef::bind(&raw const list ) , &raw mut __tmp_39 , ) ) ) ) ) , ) ).as_ptr() as *mut Arena_std_vector_int__Arena_int___ ) ) . id
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_38));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_37,) => {
                    (( * __tmp_37 ) ).put((( * ((std_scoped_allocator_adaptor_Arena_int__::outer_allocator_8 ( LvalueRef::bind(&raw mut ( * ((std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int__::inner_allocator_6 ( LvalueRef::bind(&mut ( * (temporary!(__tmp_40, std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::get_allocator ( LvalueRef::bind(&raw const list ) , &raw mut __tmp_40 , ) ) ) ) ) , ) ).as_ptr() as *mut std_scoped_allocator_adaptor_Arena_int__ ) ) ) , ) ).as_ptr() as *mut Arena_int_ ) ) . id ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    object!(map, (std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ ), |map| { temporary!(__tmp_42: Arena_std_pair_const_int__std_vector_int__Arena_int____ = ZeroInitialization::zero_init());temporary!(__tmp_41: std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____ = ZeroInitialization::zero_init());std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::constructor_7(map, LvalueRef::bind(temporary!(__tmp_41, std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::constructor_2_2(&raw mut __tmp_41, RvalueRef::bind(temporary!(__tmp_42, Arena_std_pair_const_int__std_vector_int__Arena_int____::constructor_1(&raw mut __tmp_42, 6 ) ) )) ) ))  });
    {
        temporary!(__tmp_43: i32 = ZeroInitialization::zero_init());
        CxxVector::push_back((((( { temporary!(__tmp_43 = 3 ); std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______ :: operator_index_4 ( LvalueRef::bind(&raw mut map ) , RvalueRef ::bind ( & mut __tmp_43 ) , ) } ) ).as_ptr() as *mut CxxVector<i32, Arena_int_> ) ).bind_lvalue(), (& mut (1 )).bind_rvalue())
    };
    {
        temporary!(__tmp_44: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_46: Arena_int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_45: CxxVector<i32, Arena_int_> = ZeroInitialization::zero_init());
        {
            let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_, bool)  = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_44 = 4);
                temporary!(
                    __tmp_45,
                    Constructor::construct(
                        (&raw mut __tmp_45),
                        (
                            (2_usize),
                            (&mut (8)).bind_lvalue_const(),
                            (temporary!(__tmp_46, Arena_int_::constructor_1(&raw mut __tmp_46, 0)))
                                .bind_lvalue_const()
                        )
                    )
                );
                std_map_int__std_vector_int__Arena_int____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int______::emplace_7_int_class_std_vector_int__struct_Arena_int____0 ( LvalueRef::bind(&raw mut map ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_44 ) , RvalueRef ::bind ( & mut __tmp_45 ) , )
            });
        }
    };
    {
        let mut __begin1 : std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::begin_18 ( LvalueRef::bind(&raw mut map . __base ) , ) ;
        let mut __end1 : std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__Arena_int_____std___cpp2rust_key_of_map_int__std_vector_int__Arena_int_____std_less_int___std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_______true_::end_21 ( LvalueRef::bind(&raw mut map . __base ) , ) ;
        'loop_: while ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_  = & __begin1 ;
            operator_ne_28(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let entry : *const (i32, CxxVector<i32, Arena_int_>) = & ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut (i32, CxxVector<i32, Arena_int_>) ) ) ;
                {
                    temporary!(__tmp_49: Arena_int_ = ZeroInitialization::zero_init());
                    {
                        match ((match (({
                            (*libcc2rs::cout_unsafe()).put(((*entry).0));
                            &raw mut (*libcc2rs::cout_unsafe())
                        } as *mut Stream),)
                        {
                            (__tmp_48,) => {
                                (*__tmp_48).put(
                                    ((*temporary!(
                                        __tmp_49,
                                        Constructor::construct(
                                            (&raw mut __tmp_49),
                                            (((*entry).1).get_allocator(),)
                                        )
                                    ))
                                    .id),
                                );
                                &raw mut (*__tmp_48)
                            }
                        } as *mut Stream),)
                        {
                            (__tmp_47,) => {
                                (*__tmp_47).put(((((*entry).1).size()) as u64));
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                        }
                    }
                };
            }
            std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    object!(
        plain,
        (CxxVector<i32, std_scoped_allocator_adaptor_std_allocator_int__>),
        |plain| Constructor::construct((plain), ())
    );
    CxxVector::push_back((&mut plain).bind_lvalue(), (&mut (3)).bind_rvalue());
    {
        {
            let mut __tmp_50 = { (*(plain).element((0_usize))) };
            (*libcc2rs::cout_unsafe()).put((__tmp_50));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    0
}
pub unsafe fn allocator_traits_allocate_1(
    allocator: LvalueRef<std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ >,
    mut size: usize,
) -> *mut std___cpp2rust_list_node_std_vector_int__Arena_int___ {
    let allocator = (allocator.as_ptr() as *mut std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ );
    return std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__::allocate ( LvalueRef::bind(&raw mut ( * allocator ) ) , size , ) ;
}
pub unsafe fn allocator_traits_allocate_3(
    allocator: LvalueRef<std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ >,
    mut size: usize,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ {
    let allocator = (allocator.as_ptr() as *mut std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ );
    return std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______::allocate ( LvalueRef::bind(&raw mut ( * allocator ) ) , size , ) ;
}
pub unsafe fn allocator_traits_allocate_29(
    allocator: LvalueRef<Arena_std_vector_int__Arena_int___>,
    mut size: usize,
) -> *mut CxxVector<i32, Arena_int_> {
    let allocator = (allocator.as_ptr() as *mut Arena_std_vector_int__Arena_int___);
    return Arena_std_vector_int__Arena_int___::allocate(
        LvalueRef::bind(&raw mut (*allocator)),
        size,
    );
}
pub unsafe fn allocator_traits_allocate_31(
    allocator: LvalueRef<Arena_std_pair_const_int__std_vector_int__Arena_int____>,
    mut size: usize,
) -> *mut (i32, CxxVector<i32, Arena_int_>) {
    let allocator =
        (allocator.as_ptr() as *mut Arena_std_pair_const_int__std_vector_int__Arena_int____);
    return Arena_std_pair_const_int__std_vector_int__Arena_int____::allocate(
        LvalueRef::bind(&raw mut (*allocator)),
        size,
    );
}
pub unsafe fn allocator_traits_allocate_33(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut size: usize,
) -> *mut i32 {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<i32>);
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((allocator).bind_lvalue(), (size));
}
pub unsafe fn allocator_traits_allocate_35(
    allocator: LvalueRef<Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____>,
    mut size: usize,
) -> *mut std___cpp2rust_list_node_std_vector_int__Arena_int___ {
    let allocator =
        (allocator.as_ptr() as *mut Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____);
    return Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____::allocate(
        LvalueRef::bind(&raw mut (*allocator)),
        size,
    );
}
pub unsafe fn allocator_traits_allocate_37(
    allocator: LvalueRef<
        Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____,
    >,
    mut size: usize,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____ {
    let allocator = (allocator.as_ptr()
        as *mut Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____);
    return Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____::allocate ( LvalueRef::bind(&raw mut ( * allocator ) ) , size , ) ;
}
pub unsafe fn allocator_traits_deallocate_2(
    allocator: LvalueRef<std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ >,
    mut pointer: *mut std___cpp2rust_list_node_std_vector_int__Arena_int___,
    mut size: usize,
) {
    let allocator = (allocator.as_ptr() as *mut std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ );
    std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__::deallocate ( LvalueRef::bind(&raw mut ( * allocator ) ) , pointer , size , ) ;
}
pub unsafe fn allocator_traits_deallocate_4(
    allocator: LvalueRef<std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ >,
    mut pointer: *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____,
    mut size: usize,
) {
    let allocator = (allocator.as_ptr() as *mut std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ );
    std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______::deallocate ( LvalueRef::bind(&raw mut ( * allocator ) ) , pointer , size , ) ;
}
pub unsafe fn allocator_traits_deallocate_30(
    allocator: LvalueRef<Arena_std_vector_int__Arena_int___>,
    mut pointer: *mut CxxVector<i32, Arena_int_>,
    mut size: usize,
) {
    let allocator = (allocator.as_ptr() as *mut Arena_std_vector_int__Arena_int___);
    Arena_std_vector_int__Arena_int___::deallocate(
        LvalueRef::bind(&raw mut (*allocator)),
        pointer,
        size,
    );
}
pub unsafe fn allocator_traits_deallocate_32(
    allocator: LvalueRef<Arena_std_pair_const_int__std_vector_int__Arena_int____>,
    mut pointer: *mut (i32, CxxVector<i32, Arena_int_>),
    mut size: usize,
) {
    let allocator =
        (allocator.as_ptr() as *mut Arena_std_pair_const_int__std_vector_int__Arena_int____);
    Arena_std_pair_const_int__std_vector_int__Arena_int____::deallocate(
        LvalueRef::bind(&raw mut (*allocator)),
        pointer,
        size,
    );
}
pub unsafe fn allocator_traits_deallocate_34(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut pointer: *mut i32,
    mut size: usize,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<i32>);
    <CxxAllocator<i32> as Cpp17Allocator>::deallocate((allocator).bind_lvalue(), (pointer), (size));
}
pub unsafe fn allocator_traits_deallocate_36(
    allocator: LvalueRef<Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____>,
    mut pointer: *mut std___cpp2rust_list_node_std_vector_int__Arena_int___,
    mut size: usize,
) {
    let allocator =
        (allocator.as_ptr() as *mut Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____);
    Arena_std___cpp2rust_list_node_std_vector_int__Arena_int____::deallocate(
        LvalueRef::bind(&raw mut (*allocator)),
        pointer,
        size,
    );
}
pub unsafe fn allocator_traits_deallocate_38(
    allocator: LvalueRef<
        Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____,
    >,
    mut pointer: *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____,
    mut size: usize,
) {
    let allocator = (allocator.as_ptr()
        as *mut Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____);
    Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int_____::deallocate(
        LvalueRef::bind(&raw mut (*allocator)),
        pointer,
        size,
    );
}
pub unsafe fn __allocator_destroy_42(
    mut _a0: i32,
    allocator: LvalueRef<std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ >,
    mut object: *mut std___cpp2rust_list_node_std_vector_int__Arena_int___,
) {
    let allocator = (allocator.as_ptr() as *mut std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ );
    std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__::destroy_14_struct_std___cpp2rust_list_node_class_std_vector_int__struct_Arena_int_____ ( LvalueRef::bind(&raw mut ( * allocator ) ) , object , ) ;
}
pub unsafe fn __allocator_destroy_43(
    mut _a0: i32,
    allocator: LvalueRef<std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ >,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____,
) {
    let allocator = (allocator.as_ptr() as *mut std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ );
    std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______::destroy_14_struct_std___cpp2rust_tree_node_struct_std_pair_const_int__class_std_vector_int__struct_Arena_int_______ ( LvalueRef::bind(&raw mut ( * allocator ) ) , object , ) ;
}
pub unsafe fn allocator_traits_destroy_12(
    allocator: LvalueRef<std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ >,
    mut object: *mut std___cpp2rust_list_node_std_vector_int__Arena_int___,
) {
    let allocator = (allocator.as_ptr() as *mut std_scoped_allocator_adaptor_Arena_std___cpp2rust_list_node_std_vector_int__Arena_int______Arena_int__ );
    __allocator_destroy_42(0, LvalueRef::bind(allocator), object);
}
pub unsafe fn allocator_traits_destroy_14(
    allocator: LvalueRef<std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ >,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int____,
) {
    let allocator = (allocator.as_ptr() as *mut std_scoped_allocator_adaptor_Arena_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__Arena_int______ );
    __allocator_destroy_43(0, LvalueRef::bind(allocator), object);
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Arena_int_ {
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _a: *const Self = a;
                operator_eq_40(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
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
    unsafe fn emplace_construct(
        a: LvalueRef<std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____>,
        p: *mut CxxVector<i32, Arena_int_>,
        __args: (RvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a =
            (a.as_ptr() as *mut std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let args_3 = (args_3.as_ptr() as *mut i32);
        & ( std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____::construct_13_class_std_vector_int__struct_Arena_int____int_int ( LvalueRef::bind(&raw mut ( * a ) ) , p , RvalueRef ::bind ( args_2 ) , RvalueRef ::bind ( args_3 ) , ) ) ;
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
    unsafe fn allocate(a: LvalueRef<Self>, n: usize) -> *mut i32 {
        let a = (a.as_ptr() as *mut Self);
        Self::allocate(LvalueRef::bind(&raw mut (*a)), n)
    }
    unsafe fn deallocate(a: LvalueRef<Self>, p: *mut i32, n: usize) {
        let a = (a.as_ptr() as *mut Self);
        &(Self::deallocate(LvalueRef::bind(&raw mut (*a)), p, n));
    }
}
impl Cpp17AllocatorConstruct<i32, (LvalueRef<Const<i32>>,)> for Arena_int_ {
    unsafe fn construct_at(
        __return: *mut i32,
        a: LvalueRef<Self>,
        __args: (LvalueRef<Const<i32>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *const i32);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Arena_int_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Cpp17Allocator
    for std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____
{
    type ValueType = (i32, CxxVector<i32, Arena_int_>);
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    unsafe fn allocate(a: LvalueRef<Self>, n: usize) -> *mut (i32, CxxVector<i32, Arena_int_>) {
        let a = (a.as_ptr() as *mut Self);
        Self::allocate(LvalueRef::bind(&raw mut (*a)), n)
    }
    unsafe fn deallocate(a: LvalueRef<Self>, p: *mut (i32, CxxVector<i32, Arena_int_>), n: usize) {
        let a = (a.as_ptr() as *mut Self);
        &(Self::deallocate(LvalueRef::bind(&raw mut (*a)), p, n));
    }
    unsafe fn max_size(a: LvalueRef<Const<Self>>) -> usize {
        let a = (a.as_ptr() as *const Self);
        Self::max_size(LvalueRef::bind(&raw const (*a)))
    }
    unsafe fn select_on_container_copy_construction(
        __return: *mut Self,
        a: LvalueRef<Const<Self>>,
    ) {
        let a = (a.as_ptr() as *const Self);
        Self::select_on_container_copy_construction(LvalueRef::bind(&raw const (*a)), __return);
    }
}
impl Cpp17AllocatorDestroy<CxxVector<i32, Arena_int_>>
    for std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____
{
    unsafe fn destroy(a: LvalueRef<Self>, p: *mut CxxVector<i32, Arena_int_>) {
        let a = (a.as_ptr() as *mut Self);
        &(Self::destroy_14_class_std_vector_int__struct_Arena_int___(
            LvalueRef::bind(&raw mut (*a)),
            p,
        ));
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
    unsafe fn allocate(a: LvalueRef<Self>, n: usize) -> *mut CxxVector<i32, Arena_int_> {
        let a = (a.as_ptr() as *mut Self);
        Self::allocate(LvalueRef::bind(&raw mut (*a)), n)
    }
    unsafe fn deallocate(a: LvalueRef<Self>, p: *mut CxxVector<i32, Arena_int_>, n: usize) {
        let a = (a.as_ptr() as *mut Self);
        &(Self::deallocate(LvalueRef::bind(&raw mut (*a)), p, n));
    }
    unsafe fn max_size(a: LvalueRef<Const<Self>>) -> usize {
        let a = (a.as_ptr() as *const Self);
        Self::max_size(LvalueRef::bind(&raw const (*a)))
    }
    unsafe fn select_on_container_copy_construction(
        __return: *mut Self,
        a: LvalueRef<Const<Self>>,
    ) {
        let a = (a.as_ptr() as *const Self);
        Self::select_on_container_copy_construction(LvalueRef::bind(&raw const (*a)), __return);
    }
}
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_
{
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_
{
    type IndirectionResult = LvalueRef<(i32, CxxVector<i32, Arena_int_>)>;
    unsafe fn indirection(
        a: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(i32, CxxVector<i32, Arena_int_>)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, CxxVector<i32, Arena_int_>))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Arena_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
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
    unsafe fn allocate(a: LvalueRef<Self>, n: usize) -> *mut CxxVector<i32, Arena_int_> {
        let a = (a.as_ptr() as *mut Self);
        Self::allocate(LvalueRef::bind(&raw mut (*a)), n)
    }
    unsafe fn deallocate(a: LvalueRef<Self>, p: *mut CxxVector<i32, Arena_int_>, n: usize) {
        let a = (a.as_ptr() as *mut Self);
        &(Self::deallocate(LvalueRef::bind(&raw mut (*a)), p, n));
    }
}
impl Cpp17Allocator for Arena_std_pair_const_int__std_vector_int__Arena_int____ {
    type ValueType = (i32, CxxVector<i32, Arena_int_>);
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    unsafe fn allocate(a: LvalueRef<Self>, n: usize) -> *mut (i32, CxxVector<i32, Arena_int_>) {
        let a = (a.as_ptr() as *mut Self);
        Self::allocate(LvalueRef::bind(&raw mut (*a)), n)
    }
    unsafe fn deallocate(a: LvalueRef<Self>, p: *mut (i32, CxxVector<i32, Arena_int_>), n: usize) {
        let a = (a.as_ptr() as *mut Self);
        &(Self::deallocate(LvalueRef::bind(&raw mut (*a)), p, n));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____::constructor_3(
            __return,
            LvalueRef::bind(args),
        );
    }
}
impl Cpp17AllocatorConstruct<CxxVector<i32, Arena_int_>, (RvalueRef<CxxVector<i32, Arena_int_>>,)>
    for std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____
{
    unsafe fn construct(
        a: LvalueRef<Self>,
        p: *mut CxxVector<i32, Arena_int_>,
        __args: (RvalueRef<CxxVector<i32, Arena_int_>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *mut CxxVector<i32, Arena_int_>);
        & ( Self::construct_13_class_std_vector_int__struct_Arena_int____class_std_vector_int__struct_Arena_int___ ( LvalueRef::bind(&raw mut ( * a ) ) , p , RvalueRef ::bind ( args ) , ) ) ;
    }
    unsafe fn construct_at(
        __return: *mut CxxVector<i32, Arena_int_>,
        a: LvalueRef<Self>,
        __args: (RvalueRef<CxxVector<i32, Arena_int_>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *mut CxxVector<i32, Arena_int_>);
        Constructor::construct((__return), ((args).bind_rvalue(),));
    }
}
impl Cpp17AllocatorConstruct<i32, (RvalueRef<i32>,)> for Arena_int_ {
    unsafe fn construct_at(__return: *mut i32, a: LvalueRef<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *mut i32);
        __return.write((*args));
    }
}
impl Cpp17AllocatorDestroy<i32> for std_scoped_allocator_adaptor_std_allocator_int__ {
    unsafe fn destroy(a: LvalueRef<Self>, p: *mut i32) {
        let a = (a.as_ptr() as *mut Self);
        &(Self::destroy_14_int(LvalueRef::bind(&raw mut (*a)), p));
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
    unsafe fn allocate(a: LvalueRef<Self>, n: usize) -> *mut i32 {
        let a = (a.as_ptr() as *mut Self);
        Self::allocate(LvalueRef::bind(&raw mut (*a)), n)
    }
    unsafe fn deallocate(a: LvalueRef<Self>, p: *mut i32, n: usize) {
        let a = (a.as_ptr() as *mut Self);
        &(Self::deallocate(LvalueRef::bind(&raw mut (*a)), p, n));
    }
    unsafe fn max_size(a: LvalueRef<Const<Self>>) -> usize {
        let a = (a.as_ptr() as *const Self);
        Self::max_size(LvalueRef::bind(&raw const (*a)))
    }
    unsafe fn select_on_container_copy_construction(
        __return: *mut Self,
        a: LvalueRef<Const<Self>>,
    ) {
        let a = (a.as_ptr() as *const Self);
        Self::select_on_container_copy_construction(LvalueRef::bind(&raw const (*a)), __return);
    }
}
impl Constructor<()> for std_scoped_allocator_adaptor_std_allocator_int__ {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        std_scoped_allocator_adaptor_std_allocator_int__::constructor_1(__return);
    }
}
impl Cpp17AllocatorConstruct<i32, (RvalueRef<i32>,)>
    for std_scoped_allocator_adaptor_std_allocator_int__
{
    unsafe fn construct(a: LvalueRef<Self>, p: *mut i32, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *mut i32);
        &(Self::construct_13_int_int(LvalueRef::bind(&raw mut (*a)), p, RvalueRef::bind(args)));
    }
    unsafe fn construct_at(__return: *mut i32, a: LvalueRef<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *mut i32);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::constructor_3(__return, LvalueRef::bind(args )) ;
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Arena_std_vector_int__Arena_int___ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for Arena_std_pair_const_int__std_vector_int__Arena_int____
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int____::constructor_2_2(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_scoped_allocator_adaptor_std_allocator_int__ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        std_scoped_allocator_adaptor_std_allocator_int__::constructor_3(
            __return,
            LvalueRef::bind(args),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_scoped_allocator_adaptor_Arena_std_pair_const_int__std_vector_int__Arena_int_____::constructor_2_3(__return, RvalueRef::bind(args )) ;
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__Arena_int_____false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Arena_std_vector_int__Arena_int___ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Arena_std_pair_const_int__std_vector_int__Arena_int____ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_scoped_allocator_adaptor_std_allocator_int__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_scoped_allocator_adaptor_std_allocator_int__::constructor_2_1(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl CopyAssignable for std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::copy_assign is never defined") } }
impl MoveAssignable for std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_list_std_vector_int__Arena_int____std_scoped_allocator_adaptor_Arena_std_vector_int__Arena_int_____Arena_int___::move_assign is never defined") } }
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut allocator_arg_0);
}
