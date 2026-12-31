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
pub struct std_allocator_arg_t {
    __empty: u8,
}
pub unsafe fn __cpp2rust_new_node_0(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_forward_node_int_ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
    let args = (args.as_ptr() as *const i32);
    {
        return {
            let __p: *mut std___cpp2rust_forward_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_forward_node_int_>::zero_init()));
            std___cpp2rust_forward_node_int_::constructor_1_1(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> *mut std___cpp2rust_forward_node_int_ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
    let args = (args.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_forward_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_forward_node_int_>::zero_init()));
            std___cpp2rust_forward_node_int_::constructor_1_2(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) -> *mut std___cpp2rust_forward_node_int_ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
    {
        return {
            let __p: *mut std___cpp2rust_forward_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_forward_node_int_>::zero_init()));
            std___cpp2rust_forward_node_int_::constructor_1_3(__p);
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_3 ( allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>> >>, args_1: RvalueRef<i32 >, args_2: RvalueRef<libc::c_char >, ) -> *mut std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut libc::c_char);
    {
        return {
            let __p: *mut std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  = Box::leak(Box::new(<std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::zero_init()));
            std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__p, RvalueRef::bind(args_1 ), RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_4 ( allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>> >>, args: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  = Box::leak(Box::new(<std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::zero_init()));
            std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_2(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_5 ( allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>> >>, args: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *const Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  = Box::leak(Box::new(<std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::zero_init()));
            std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_3(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<D>>>,
    args: RvalueRef<i32>,
) -> *mut std___cpp2rust_forward_node_D_ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<D>);
    let args = (args.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_forward_node_D_ =
                Box::leak(Box::new(<std___cpp2rust_forward_node_D_>::zero_init()));
            std___cpp2rust_forward_node_D_::constructor_1_1(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_7(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: *mut std___cpp2rust_forward_node_int_,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_8(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    mut object : *mut std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_9(
    allocator: LvalueRef<Const<CxxAllocator<D>>>,
    mut object: *mut std___cpp2rust_forward_node_D_,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<D>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_10(
    __return: *mut CxxAllocator<i32>,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_11(
    a: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let b = (b.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_12(
    a: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let b = (b.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_13(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    other: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    let other = (other.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    {}
}
pub unsafe fn __cpp2rust_replaces_allocator_14(
    a: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let b = (b.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copy_allocator_15(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    other: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    let other = (other.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {}
}
pub unsafe fn __cpp2rust_swap_allocators_16(
    a: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    b: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
) {
    let a = (a.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    let b = (b.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_int_ {
    __empty: u8,
}
impl std_equal_to_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_equal_to_int_);
        let a = (a.as_ptr() as *const i32);
        let b = (b.as_ptr() as *const i32);
        return ((*a) == (*b));
    }
}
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
pub unsafe fn __cpp2rust_equal_17(
    a: LvalueRef<Const<std_forward_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_forward_list_int__std_allocator_int__>>,
) -> bool {
    let a = (a.as_ptr() as *const std_forward_list_int__std_allocator_int__);
    let b = (b.as_ptr() as *const std_forward_list_int__std_allocator_int__);
    let mut i: std___cpp2rust_forward_iterator_int__true_ =
        std_forward_list_int__std_allocator_int__::begin_23(LvalueRef::bind(&raw const (*a)));
    let mut j: std___cpp2rust_forward_iterator_int__true_ =
        std_forward_list_int__std_allocator_int__::begin_23(LvalueRef::bind(&raw const (*b)));
    'loop_: while {
        temporary!(__tmp_0: std___cpp2rust_forward_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_1: std___cpp2rust_forward_iterator_int__true_ = ZeroInitialization::zero_init());
        (!({
            let _a: *const std___cpp2rust_forward_iterator_int__true_ = &i;
            temporary!(
                __tmp_0 = std_forward_list_int__std_allocator_int__::end_26(LvalueRef::bind(
                    &raw const (*a)
                ),)
            );
            operator_eq_18(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_0))
        })) && (!({
            let _a: *const std___cpp2rust_forward_iterator_int__true_ = &j;
            temporary!(
                __tmp_1 = std_forward_list_int__std_allocator_int__::end_26(LvalueRef::bind(
                    &raw const (*b)
                ),)
            );
            operator_eq_18(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_1))
        }))
    } {
        if !((*((std___cpp2rust_forward_iterator_int__true_::operator_deref(LvalueRef::bind(
            &raw const i,
        )))
        .as_ptr() as *const i32))
            == (*((std___cpp2rust_forward_iterator_int__true_::operator_deref(LvalueRef::bind(
                &raw const j,
            )))
            .as_ptr() as *const i32)))
        {
            return false;
        }
        std___cpp2rust_forward_iterator_int__true_::operator_inc_6(LvalueRef::bind(&raw mut i));
        std___cpp2rust_forward_iterator_int__true_::operator_inc_6(LvalueRef::bind(&raw mut j));
    }
    return {
        temporary!(__tmp_2: std___cpp2rust_forward_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_3: std___cpp2rust_forward_iterator_int__true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_forward_iterator_int__true_ = &i;
            temporary!(
                __tmp_2 = std_forward_list_int__std_allocator_int__::end_26(LvalueRef::bind(
                    &raw const (*a)
                ),)
            );
            operator_eq_18(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_2))
        }) && ({
            let _a: *const std___cpp2rust_forward_iterator_int__true_ = &j;
            temporary!(
                __tmp_3 = std_forward_list_int__std_allocator_int__::end_26(LvalueRef::bind(
                    &raw const (*b)
                ),)
            );
            operator_eq_18(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_3))
        })
    };
}
pub unsafe fn __cpp2rust_three_way_19(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const i32);
    let b = (b.as_ptr() as *const i32);
    {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(*a), &(*b)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_compare_20(
    a: LvalueRef<Const<std_forward_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_forward_list_int__std_allocator_int__>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_forward_list_int__std_allocator_int__);
    let b = (b.as_ptr() as *const std_forward_list_int__std_allocator_int__);
    let mut i: std___cpp2rust_forward_iterator_int__true_ =
        std_forward_list_int__std_allocator_int__::begin_23(LvalueRef::bind(&raw const (*a)));
    let mut j: std___cpp2rust_forward_iterator_int__true_ =
        std_forward_list_int__std_allocator_int__::begin_23(LvalueRef::bind(&raw const (*b)));
    'loop_: while {
        temporary!(__tmp_4: std___cpp2rust_forward_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_5: std___cpp2rust_forward_iterator_int__true_ = ZeroInitialization::zero_init());
        (!({
            let _a: *const std___cpp2rust_forward_iterator_int__true_ = &i;
            temporary!(
                __tmp_4 = std_forward_list_int__std_allocator_int__::end_26(LvalueRef::bind(
                    &raw const (*a)
                ),)
            );
            operator_eq_18(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_4))
        })) && (!({
            let _a: *const std___cpp2rust_forward_iterator_int__true_ = &j;
            temporary!(
                __tmp_5 = std_forward_list_int__std_allocator_int__::end_26(LvalueRef::bind(
                    &raw const (*b)
                ),)
            );
            operator_eq_18(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_5))
        }))
    } {
        let mut order: libcc2rs::StrongOrdering = ({
            let _a: *const i32 = &(*((std___cpp2rust_forward_iterator_int__true_::operator_deref(
                LvalueRef::bind(&raw const i),
            ))
            .as_ptr() as *const i32));
            let _b: *const i32 = &(*((std___cpp2rust_forward_iterator_int__true_::operator_deref(
                LvalueRef::bind(&raw const j),
            ))
            .as_ptr() as *const i32));
            __cpp2rust_three_way_19(LvalueRef::bind(_a), LvalueRef::bind(_b))
        });
        if !(libcc2rs::is_eq((order))) {
            return order;
        }
        std___cpp2rust_forward_iterator_int__true_::operator_inc_6(LvalueRef::bind(&raw mut i));
        std___cpp2rust_forward_iterator_int__true_::operator_inc_6(LvalueRef::bind(&raw mut j));
    }
    return if {
        temporary!(__tmp_6: std___cpp2rust_forward_iterator_int__true_ = ZeroInitialization::zero_init());
        !({
            let _a: *const std___cpp2rust_forward_iterator_int__true_ = &i;
            temporary!(
                __tmp_6 = std_forward_list_int__std_allocator_int__::end_26(LvalueRef::bind(
                    &raw const (*a)
                ),)
            );
            operator_eq_18(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_6))
        })
    } {
        (libcc2rs::STRONG_ORDERING_GREATER)
    } else {
        if {
            temporary!(__tmp_7: std___cpp2rust_forward_iterator_int__true_ = ZeroInitialization::zero_init());
            !({
                let _a: *const std___cpp2rust_forward_iterator_int__true_ = &j;
                temporary!(
                    __tmp_7 = std_forward_list_int__std_allocator_int__::end_26(LvalueRef::bind(
                        &raw const (*b)
                    ),)
                );
                operator_eq_18(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_7))
            })
        } {
            (libcc2rs::STRONG_ORDERING_LESS)
        } else {
            (libcc2rs::STRONG_ORDERING_EQUAL)
        }
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_forward_link {
    pub next: *mut std___cpp2rust_forward_link,
}
impl std___cpp2rust_forward_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_forward_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_forward_link {
                next: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_forward_node_int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<i32>>) {
        let args = (args.as_ptr() as *const i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_forward_link>::default());
        (&raw mut (*this).value).write((*args));
    }
}
impl std___cpp2rust_forward_node_int_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<i32>) {
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_forward_link>::default());
        (&raw mut (*this).value).write((*args));
    }
}
impl std___cpp2rust_forward_node_int_ {
    pub unsafe fn constructor_1_3(this: *mut Self) {
        (&raw mut (*this).__base).write(<std___cpp2rust_forward_link>::default());
        (&raw mut (*this).value).write(0_i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_forward_node_int_ {
    pub __base: std___cpp2rust_forward_link,
    pub value: i32,
}
impl Upcast<std___cpp2rust_forward_link> for std___cpp2rust_forward_node_int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_forward_node_int_,
    ) -> *mut std___cpp2rust_forward_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_forward_link)
    }
}
impl Downcast<std___cpp2rust_forward_node_int_> for std___cpp2rust_forward_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_forward_link,
    ) -> *mut std___cpp2rust_forward_node_int_ {
        (derived_ptr!(__p, std___cpp2rust_forward_node_int_, __base)
            as *mut std___cpp2rust_forward_node_int_)
    }
}
impl
    std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        args_0: RvalueRef<i32>,
        args_1: RvalueRef<libc::c_char>,
    ) {
        let args_0 = (args_0.as_ptr() as *mut i32);
        let args_1 = (args_1.as_ptr() as *mut libc::c_char);
        (&raw mut (*this).__base).write(<std___cpp2rust_forward_link>::default());
        (&raw mut (*this).value).write(
            vec![(*args_1); ((*args_0) as usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>(),
        );
    }
}
impl
    std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<Vec<libc::c_char>>) {
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_forward_link>::default());
        (&raw mut (*this).value).write(std::mem::replace((&mut (*args)), vec![0]));
    }
}
impl
    std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub unsafe fn constructor_1_3(this: *mut Self, args: LvalueRef<Const<Vec<libc::c_char>>>) {
        let args = (args.as_ptr() as *const Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_forward_link>::default());
        (&raw mut (*this).value).write((*args).clone());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub __base: std___cpp2rust_forward_link,
    pub value: Vec<libc::c_char>,
}
impl Upcast<std___cpp2rust_forward_link> for std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn upcast(__p: *mut std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) -> *mut std___cpp2rust_forward_link  { (base_ptr!(__p, __base) as *mut std___cpp2rust_forward_link ) } }
impl Downcast<std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_forward_link { unsafe fn downcast(__p: *mut std___cpp2rust_forward_link ) -> *mut std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  { (derived_ptr!(__p, std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) } }
impl
    std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).value).write(std::mem::replace((&mut (*_a0).value), vec![0]));
    }
}
impl std___cpp2rust_forward_node_D_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: RvalueRef<i32>) {
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_forward_link>::default());
        D::constructor_1(&raw mut (*this).value, (*args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct std___cpp2rust_forward_node_D_ {
    pub __base: std___cpp2rust_forward_link,
    pub value: D,
}
impl Upcast<std___cpp2rust_forward_link> for std___cpp2rust_forward_node_D_ {
    unsafe fn upcast(__p: *mut std___cpp2rust_forward_node_D_) -> *mut std___cpp2rust_forward_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_forward_link)
    }
}
impl Downcast<std___cpp2rust_forward_node_D_> for std___cpp2rust_forward_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_forward_link,
    ) -> *mut std___cpp2rust_forward_node_D_ {
        (derived_ptr!(__p, std___cpp2rust_forward_node_D_, __base)
            as *mut std___cpp2rust_forward_node_D_)
    }
}
impl std___cpp2rust_forward_node_D_ {
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_forward_node_D_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_forward_node_D_);
        (&raw mut (*this).__base).write((*_a0).__base);
        D::constructor_2(&raw mut (*this).value, LvalueRef::bind(&(*_a0).value));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_forward_node_D_>) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_forward_node_D_);
        (&raw mut (*this).__base).write((*_a0).__base);
        D::constructor_2(&raw mut (*this).value, LvalueRef::bind(&(*_a0).value));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_forward_iterator_int__false_ {
    pub __link_: *mut std___cpp2rust_forward_link,
}
impl std___cpp2rust_forward_iterator_int__false_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_forward_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std___cpp2rust_forward_iterator_int__false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!((*this).__link_, std___cpp2rust_forward_node_int_, __base)
                as *mut std___cpp2rust_forward_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_forward_iterator_int__false_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_forward_iterator_int__false_);
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_forward_iterator_int__false_);
        let mut old: std___cpp2rust_forward_iterator_int__false_ = (*this);
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_forward_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = ForwardIteratorTag;
}
impl std___cpp2rust_forward_iterator_int__true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_forward_iterator_int__false_>>,
    ) {
        let other = (other.as_ptr() as *const std___cpp2rust_forward_iterator_int__false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_forward_iterator_int__true_ {
    pub __link_: *mut std___cpp2rust_forward_link,
}
impl std___cpp2rust_forward_iterator_int__true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_forward_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *const std___cpp2rust_forward_iterator_int__true_);
        return LvalueRef::bind(
            &(*(derived_ptr!((*this).__link_, std___cpp2rust_forward_node_int_, __base)
                as *mut std___cpp2rust_forward_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_forward_iterator_int__true_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_forward_iterator_int__true_);
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_forward_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    pub __link_: *mut std___cpp2rust_forward_link,
}
impl std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_forward_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *const std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . value ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ ); ( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ ); let mut old : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ( * this ) ;
;
;
( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *mut Vec<libc::c_char> ; type Reference = LvalueRef<Vec<libc::c_char> >; type IteratorCategory = ForwardIteratorTag ; }
impl std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ ); (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_
{
    pub __link_: *mut std___cpp2rust_forward_link,
}
impl std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_forward_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Vec<libc::c_char> >> { let this = (this.as_ptr() as *const std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ ); return LvalueRef ::bind ( & ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . value ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ ); ( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *const Vec<libc::c_char> ; type Reference = LvalueRef<Const<Vec<libc::c_char> >>; type IteratorCategory = ForwardIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_forward_iterator_D__false_ {
    pub __link_: *mut std___cpp2rust_forward_link,
}
impl std___cpp2rust_forward_iterator_D__false_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_forward_link) {
        (&raw mut (*this).__link_).write(link);
    }
}
impl IteratorTraits for std___cpp2rust_forward_iterator_D__false_ {
    type DifferenceType = isize;
    type ValueType = D;
    type Pointer = *mut D;
    type Reference = LvalueRef<D>;
    type IteratorCategory = ForwardIteratorTag;
}
impl std___cpp2rust_forward_iterator_D__true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_forward_iterator_D__false_>>,
    ) {
        let other = (other.as_ptr() as *const std___cpp2rust_forward_iterator_D__false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_forward_iterator_D__true_ {
    pub __link_: *mut std___cpp2rust_forward_link,
}
impl std___cpp2rust_forward_iterator_D__true_ {}
impl IteratorTraits for std___cpp2rust_forward_iterator_D__true_ {
    type DifferenceType = isize;
    type ValueType = D;
    type Pointer = *const D;
    type Reference = LvalueRef<Const<D>>;
    type IteratorCategory = ForwardIteratorTag;
}
pub unsafe fn operator_eq_21(
    a: LvalueRef<Const<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ );
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_18(
    a: LvalueRef<Const<std___cpp2rust_forward_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_forward_iterator_int__true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_forward_iterator_int__true_);
    let b = (b.as_ptr() as *const std___cpp2rust_forward_iterator_int__true_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_22(
    a: LvalueRef<Const<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ );
    let b = (b.as_ptr() as *const std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ );
    return (((*a).__link_) == ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_forward_list_int__std_allocator_int__ {
    head_: *mut std___cpp2rust_forward_link,
    allocator_: CxxAllocator<i32>,
}
impl std_forward_list_int__std_allocator_int__ {
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<i32>>>) {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
        (&raw mut (*this).head_).write(
            (Box::leak(Box::<std___cpp2rust_forward_link>::new(
                <std___cpp2rust_forward_link>::default(),
            )) as *mut std___cpp2rust_forward_link),
        );
        (&raw mut (*this).allocator_).write(Default::default());
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        values: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let values = (values.as_ptr() as *mut CxxInitializerList<i32>);
        let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
        (&raw mut (*this).head_).write(
            (Box::leak(Box::<std___cpp2rust_forward_link>::new(
                <std___cpp2rust_forward_link>::default(),
            )) as *mut std___cpp2rust_forward_link),
        );
        (&raw mut (*this).allocator_).write(Default::default());
        {
            temporary!(__tmp_8: std___cpp2rust_forward_iterator_int__false_ = ZeroInitialization::zero_init());
            ({
                let _position: std___cpp2rust_forward_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_8 = std_forward_list_int__std_allocator_int__::before_begin_19(
                                LvalueRef::bind(this),
                            )
                        )),
                    );
                    __v
                };
                let _first: *const i32 = (*values).begin();
                let _last: *const i32 = (*values).end();
                std_forward_list_int__std_allocator_int__::insert_after_40_const_int_ptr_0(
                    LvalueRef::bind(this),
                    _position,
                    _first,
                    _last,
                )
            })
        };
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: LvalueRef<Const<std_forward_list_int__std_allocator_int__>>,
    ) {
        let other = (other.as_ptr() as *const std_forward_list_int__std_allocator_int__);
        (&raw mut (*this).head_).write(
            (Box::leak(Box::<std___cpp2rust_forward_link>::new(
                <std___cpp2rust_forward_link>::default(),
            )) as *mut std___cpp2rust_forward_link),
        );
        __cpp2rust_copied_10(
            &raw mut (*this).allocator_,
            LvalueRef::bind(&(*other).allocator_),
        );
        {
            temporary!(__tmp_9: std___cpp2rust_forward_iterator_int__false_ = ZeroInitialization::zero_init());
            ({
                let _position: std___cpp2rust_forward_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_9 = std_forward_list_int__std_allocator_int__::before_begin_19(
                                LvalueRef::bind(this),
                            )
                        )),
                    );
                    __v
                };
                let _first: std___cpp2rust_forward_iterator_int__true_ =
                    std_forward_list_int__std_allocator_int__::begin_23(LvalueRef::bind(
                        &raw const (*other),
                    ));
                let _last: std___cpp2rust_forward_iterator_int__true_ =
                    std_forward_list_int__std_allocator_int__::end_26(LvalueRef::bind(
                        &raw const (*other),
                    ));
                std_forward_list_int__std_allocator_int__::insert_after_40_class_std___cpp2rust_forward_iterator_int__true__0 ( LvalueRef::bind(this ) , _position , _first , _last , )
            })
        };
    }
    pub unsafe fn assign_16(this: LvalueRef<Self>, mut count: usize, value: LvalueRef<Const<i32>>) {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        let value = (value.as_ptr() as *const i32);
        let mut before: std___cpp2rust_forward_iterator_int__false_ =
            std_forward_list_int__std_allocator_int__::before_begin_19(LvalueRef::bind(this));
        'loop_: while (!(((*before.__link_).next).is_null())) && ((count) > (0_usize)) {
            std___cpp2rust_forward_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                &raw mut before,
            ));
            (*((std___cpp2rust_forward_iterator_int__false_::operator_deref(LvalueRef::bind(
                &raw const before,
            )))
            .as_ptr() as *mut i32)) = (*value);
            count.prefix_dec();
        }
        if ((count) > (0_usize)) {
            std_forward_list_int__std_allocator_int__::insert_after_39(
                LvalueRef::bind(this),
                {
                    let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(&before),
                    );
                    __v
                },
                count,
                LvalueRef::bind(value),
            );
        } else {
            {
                temporary!(__tmp_10: std___cpp2rust_forward_iterator_int__false_ = ZeroInitialization::zero_init());
                ({
                    let _last: std___cpp2rust_forward_iterator_int__true_ = {
                        let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(temporary!(
                                __tmp_10 = std_forward_list_int__std_allocator_int__::end_25(
                                    LvalueRef::bind(this),
                                )
                            )),
                        );
                        __v
                    };
                    std_forward_list_int__std_allocator_int__::erase_after_43(
                        LvalueRef::bind(this),
                        {
                            let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                                ZeroInitialization::zero_init();
                            std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                                &raw mut __v,
                                LvalueRef::bind(&before),
                            );
                            __v
                        },
                        _last,
                    )
                })
            };
        }
    }
    pub unsafe fn before_begin_19(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        return {
            let mut __v: std___cpp2rust_forward_iterator_int__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_forward_iterator_int__false_::constructor_2(&raw mut __v, (*this).head_);
            __v
        };
    }
    pub unsafe fn begin_22(this: LvalueRef<Self>) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        return {
            let mut __v: std___cpp2rust_forward_iterator_int__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                &raw mut __v,
                (*(*this).head_).next,
            );
            __v
        };
    }
    pub unsafe fn begin_23(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_forward_iterator_int__true_ {
        let this = (this.as_ptr() as *const std_forward_list_int__std_allocator_int__);
        return {
            let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_forward_iterator_int__true_::constructor_2(
                &raw mut __v,
                (*(*this).head_).next,
            );
            __v
        };
    }
    pub unsafe fn end_25(this: LvalueRef<Self>) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        return {
            let mut __v: std___cpp2rust_forward_iterator_int__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                &raw mut __v,
                std::ptr::null_mut(),
            );
            __v
        };
    }
    pub unsafe fn end_26(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_forward_iterator_int__true_ {
        let this = (this.as_ptr() as *const std_forward_list_int__std_allocator_int__);
        return {
            let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_forward_iterator_int__true_::constructor_2(
                &raw mut __v,
                std::ptr::null_mut(),
            );
            __v
        };
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_forward_list_int__std_allocator_int__);
        return ((*(*this).head_).next).is_null();
    }
    pub unsafe fn front_30(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*(*this).head_).next,
                std___cpp2rust_forward_node_int_,
                __base
            ) as *mut std___cpp2rust_forward_node_int_))
                .value,
        );
    }
    pub unsafe fn push_front_33(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        let value = (value.as_ptr() as *mut i32);
        ({
            let _before: *mut std___cpp2rust_forward_link = (*this).head_;
            let _link: *mut std___cpp2rust_forward_link = (base_ptr!(
                std_forward_list_int__std_allocator_int__::__new_65_int(
                    LvalueRef::bind(this),
                    RvalueRef::bind(value),
                ),
                __base
            )
                as *mut std___cpp2rust_forward_link);
            std_forward_list_int__std_allocator_int__::__link(_before, _link)
        });
    }
    pub unsafe fn insert_after_39(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_forward_iterator_int__true_,
        mut count: usize,
        value: LvalueRef<Const<i32>>,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        let value = (value.as_ptr() as *const i32);
        object!(
            last,
            std___cpp2rust_forward_iterator_int__false_::constructor_2(position.__link_)
        );
        'loop_: while ((count) > (0_usize)) {
            'for_body: {
                MoveAssignable::move_assign(
                    (&mut last).bind_lvalue(),
                    (&mut (std_forward_list_int__std_allocator_int__::__link(
                        last.__link_,
                        (base_ptr!(
                            std_forward_list_int__std_allocator_int__::__new_65_const_int_ref(
                                LvalueRef::bind(this),
                                LvalueRef::bind(value),
                            ),
                            __base
                        ) as *mut std___cpp2rust_forward_link),
                    )))
                        .bind_rvalue(),
                )
                .as_ptr();
            }
            count.prefix_dec();
        }
        return last;
    }
    pub unsafe fn insert_after_41(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_forward_iterator_int__true_,
        values: ParameterObject<CxxInitializerList<i32>>,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let values = (values.as_ptr() as *mut CxxInitializerList<i32>);
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        return ({
            let _first: *const i32 = (*values).begin();
            let _last: *const i32 = (*values).end();
            std_forward_list_int__std_allocator_int__::insert_after_40_const_int_ptr_0(
                LvalueRef::bind(this),
                position,
                _first,
                _last,
            )
        });
    }
    pub unsafe fn erase_after_42(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_forward_iterator_int__true_,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        std_forward_list_int__std_allocator_int__::__delete(
            LvalueRef::bind(this),
            std_forward_list_int__std_allocator_int__::__unlink_after(position.__link_),
        );
        return {
            let mut __v: std___cpp2rust_forward_iterator_int__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                &raw mut __v,
                (*position.__link_).next,
            );
            __v
        };
    }
    pub unsafe fn erase_after_43(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_forward_iterator_int__true_,
        mut last: std___cpp2rust_forward_iterator_int__true_,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        'loop_: while (((*first.__link_).next) != (last.__link_)) {
            std_forward_list_int__std_allocator_int__::__delete(
                LvalueRef::bind(this),
                std_forward_list_int__std_allocator_int__::__unlink_after(first.__link_),
            );
        }
        return {
            let mut __v: std___cpp2rust_forward_iterator_int__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_forward_iterator_int__false_::constructor_2(&raw mut __v, last.__link_);
            __v
        };
    }
    pub unsafe fn resize_44(this: LvalueRef<Self>, mut count: usize) {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        let mut before: std___cpp2rust_forward_iterator_int__false_ =
            std_forward_list_int__std_allocator_int__::before_begin_19(LvalueRef::bind(this));
        'loop_: while (!(((*before.__link_).next).is_null())) && ((count) > (0_usize)) {
            std___cpp2rust_forward_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                &raw mut before,
            ));
            count.prefix_dec();
        }
        {
            temporary!(__tmp_11: std___cpp2rust_forward_iterator_int__false_ = ZeroInitialization::zero_init());
            ({
                let _last: std___cpp2rust_forward_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_11 = std_forward_list_int__std_allocator_int__::end_25(
                                LvalueRef::bind(this),
                            )
                        )),
                    );
                    __v
                };
                std_forward_list_int__std_allocator_int__::erase_after_43(
                    LvalueRef::bind(this),
                    {
                        let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(&before),
                        );
                        __v
                    },
                    _last,
                )
            })
        };
        'loop_: while ((count) > (0_usize)) {
            'for_body: {
                MoveAssignable::move_assign(
                    (&mut before).bind_lvalue(),
                    (&mut (std_forward_list_int__std_allocator_int__::emplace_after_36(
                        LvalueRef::bind(this),
                        {
                            let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                                ZeroInitialization::zero_init();
                            std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                                &raw mut __v,
                                LvalueRef::bind(&before),
                            );
                            __v
                        },
                    )))
                        .bind_rvalue(),
                )
                .as_ptr();
            }
            count.prefix_dec();
        }
    }
    pub unsafe fn resize_45(this: LvalueRef<Self>, mut count: usize, value: LvalueRef<Const<i32>>) {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        let value = (value.as_ptr() as *const i32);
        let mut before: std___cpp2rust_forward_iterator_int__false_ =
            std_forward_list_int__std_allocator_int__::before_begin_19(LvalueRef::bind(this));
        'loop_: while (!(((*before.__link_).next).is_null())) && ((count) > (0_usize)) {
            std___cpp2rust_forward_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                &raw mut before,
            ));
            count.prefix_dec();
        }
        {
            temporary!(__tmp_12: std___cpp2rust_forward_iterator_int__false_ = ZeroInitialization::zero_init());
            ({
                let _last: std___cpp2rust_forward_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_12 = std_forward_list_int__std_allocator_int__::end_25(
                                LvalueRef::bind(this),
                            )
                        )),
                    );
                    __v
                };
                std_forward_list_int__std_allocator_int__::erase_after_43(
                    LvalueRef::bind(this),
                    {
                        let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(&before),
                        );
                        __v
                    },
                    _last,
                )
            })
        };
        std_forward_list_int__std_allocator_int__::insert_after_39(
            LvalueRef::bind(this),
            {
                let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                    ZeroInitialization::zero_init();
                std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(&before),
                );
                __v
            },
            count,
            LvalueRef::bind(value),
        );
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        {
            temporary!(__tmp_13: std___cpp2rust_forward_iterator_int__false_ = ZeroInitialization::zero_init());
            temporary!(__tmp_14: std___cpp2rust_forward_iterator_int__false_ = ZeroInitialization::zero_init());
            ({
                let _first: std___cpp2rust_forward_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_13 = std_forward_list_int__std_allocator_int__::before_begin_19(
                                LvalueRef::bind(this),
                            )
                        )),
                    );
                    __v
                };
                let _last: std___cpp2rust_forward_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_14 = std_forward_list_int__std_allocator_int__::end_25(
                                LvalueRef::bind(this),
                            )
                        )),
                    );
                    __v
                };
                std_forward_list_int__std_allocator_int__::erase_after_43(
                    LvalueRef::bind(this),
                    _first,
                    _last,
                )
            })
        };
    }
    pub unsafe fn splice_after_48(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_forward_iterator_int__true_,
        other: LvalueRef<std_forward_list_int__std_allocator_int__>,
    ) {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        let other = (other.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        {
            temporary!(__tmp_15: std___cpp2rust_forward_iterator_int__false_ = ZeroInitialization::zero_init());
            temporary!(__tmp_16: std___cpp2rust_forward_iterator_int__false_ = ZeroInitialization::zero_init());
            ({
                let _arg1: *mut std_forward_list_int__std_allocator_int__ = other;
                let _before: std___cpp2rust_forward_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_15 = std_forward_list_int__std_allocator_int__::before_begin_19(
                                LvalueRef::bind(&raw mut (*other)),
                            )
                        )),
                    );
                    __v
                };
                let _last: std___cpp2rust_forward_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_16 = std_forward_list_int__std_allocator_int__::end_25(
                                LvalueRef::bind(&raw mut (*other)),
                            )
                        )),
                    );
                    __v
                };
                std_forward_list_int__std_allocator_int__::splice_after_52(
                    LvalueRef::bind(this),
                    position,
                    LvalueRef::bind(_arg1),
                    _before,
                    _last,
                )
            })
        };
    }
    pub unsafe fn splice_after_52(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_forward_iterator_int__true_,
        _a1: LvalueRef<std_forward_list_int__std_allocator_int__>,
        mut before: std___cpp2rust_forward_iterator_int__true_,
        mut last: std___cpp2rust_forward_iterator_int__true_,
    ) {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        let _a1 = (_a1.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        if ((position.__link_) == (before.__link_)) {
            return;
        }
        let mut link: *mut std___cpp2rust_forward_link = position.__link_;
        'loop_: while (((*before.__link_).next) != (last.__link_)) {
            link = std_forward_list_int__std_allocator_int__::__link(
                link,
                (base_ptr!(
                    std_forward_list_int__std_allocator_int__::__unlink_after(before.__link_,),
                    __base
                ) as *mut std___cpp2rust_forward_link),
            )
            .__link_;
        }
    }
    pub unsafe fn remove(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) -> usize {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        let value = (value.as_ptr() as *const i32);
        object!(
            removed,
            std_forward_list_int__std_allocator_int__::constructor_2(LvalueRef::bind(
                &(*this).allocator_
            ))
        );
        let mut count: usize = 0_usize;
        let mut before: *mut std___cpp2rust_forward_link = (*this).head_;
        'loop_: while !(((*before).next).is_null()) {
            if (((*(derived_ptr!((*before).next, std___cpp2rust_forward_node_int_, __base)
                as *mut std___cpp2rust_forward_node_int_))
                .value)
                == (*value))
            {
                ({
                    let _before: *mut std___cpp2rust_forward_link = removed.head_;
                    std_forward_list_int__std_allocator_int__::__link(
                        _before,
                        (base_ptr!(
                            std_forward_list_int__std_allocator_int__::__unlink_after(before,),
                            __base
                        ) as *mut std___cpp2rust_forward_link),
                    )
                });
                count.prefix_inc();
            } else {
                before = (*before).next;
            }
        }
        return (count as usize);
    }
    pub unsafe fn unique(this: LvalueRef<Self>) -> usize {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        return std_forward_list_int__std_allocator_int__::unique_57_struct_std_equal_to_int_(
            LvalueRef::bind(this),
            <std_equal_to_int_>::default(),
        );
    }
    pub unsafe fn sort(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        std_forward_list_int__std_allocator_int__::sort_63_struct_std_less_int_(
            LvalueRef::bind(this),
            <std_less_int_>::default(),
        );
    }
    pub unsafe fn reverse(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        let mut reversed: *mut std___cpp2rust_forward_link = std::ptr::null_mut();
        let mut link: *mut std___cpp2rust_forward_link = (*(*this).head_).next;
        'loop_: while !((link).is_null()) {
            let mut next: *mut std___cpp2rust_forward_link = (*link).next;
            (*link).next = reversed;
            reversed = link;
            link = next;
        }
        (*(*this).head_).next = reversed;
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut node: *mut std___cpp2rust_forward_node_int_) {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        __cpp2rust_delete_7(LvalueRef::bind(&(*this).allocator_), node);
    }
    unsafe fn __link(
        mut before: *mut std___cpp2rust_forward_link,
        mut link: *mut std___cpp2rust_forward_link,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        (*link).next = (*before).next;
        (*before).next = link;
        return {
            let mut __v: std___cpp2rust_forward_iterator_int__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_forward_iterator_int__false_::constructor_2(&raw mut __v, link);
            __v
        };
    }
    unsafe fn __unlink_after(
        mut before: *mut std___cpp2rust_forward_link,
    ) -> *mut std___cpp2rust_forward_node_int_ {
        let mut link: *mut std___cpp2rust_forward_link = (*before).next;
        (*before).next = (*link).next;
        return (derived_ptr!(link, std___cpp2rust_forward_node_int_, __base)
            as *mut std___cpp2rust_forward_node_int_);
    }
    pub unsafe fn emplace_after_36(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_forward_iterator_int__true_,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        return std_forward_list_int__std_allocator_int__::__link(
            position.__link_,
            (base_ptr!(
                std_forward_list_int__std_allocator_int__::__new_65(LvalueRef::bind(this),),
                __base
            ) as *mut std___cpp2rust_forward_link),
        );
    }
    pub unsafe fn insert_after_40_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_forward_iterator_int__true_,
        mut first: *const i32,
        mut last: *const i32,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        object!(
            inserted,
            std___cpp2rust_forward_iterator_int__false_::constructor_2(position.__link_)
        );
        'loop_: while ((first) != (last)) {
            MoveAssignable::move_assign(
                (&mut inserted).bind_lvalue(),
                (&mut (std_forward_list_int__std_allocator_int__::__link(
                    inserted.__link_,
                    (base_ptr!(
                        std_forward_list_int__std_allocator_int__::__new_65_const_int_ref(
                            LvalueRef::bind(this),
                            LvalueRef::bind(&(*first)),
                        ),
                        __base
                    ) as *mut std___cpp2rust_forward_link),
                )))
                    .bind_rvalue(),
            )
            .as_ptr();
            first.prefix_inc();
        }
        return inserted;
    }
    pub unsafe fn insert_after_40_class_std___cpp2rust_forward_iterator_int__true__0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_forward_iterator_int__true_,
        mut first: std___cpp2rust_forward_iterator_int__true_,
        mut last: std___cpp2rust_forward_iterator_int__true_,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        object!(
            inserted,
            std___cpp2rust_forward_iterator_int__false_::constructor_2(position.__link_)
        );
        'loop_: while !({
            let _a: *const std___cpp2rust_forward_iterator_int__true_ = &first;
            operator_eq_18(LvalueRef::bind(_a), LvalueRef::bind(&last))
        }) {
            MoveAssignable::move_assign(
                (&mut inserted).bind_lvalue(),
                (&mut (std_forward_list_int__std_allocator_int__::__link(
                    inserted.__link_,
                    (base_ptr!(
                        std_forward_list_int__std_allocator_int__::__new_65_const_int_ref(
                            LvalueRef::bind(this),
                            LvalueRef::bind(
                                &(*((std___cpp2rust_forward_iterator_int__true_::operator_deref(
                                    LvalueRef::bind(&raw const first),
                                ))
                                .as_ptr() as *const i32))
                            ),
                        ),
                        __base
                    ) as *mut std___cpp2rust_forward_link),
                )))
                    .bind_rvalue(),
            )
            .as_ptr();
            std___cpp2rust_forward_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                &raw mut first,
            ));
        }
        return inserted;
    }
    pub unsafe fn remove_if_55_class__lambda_at_forward_list_cpp_35_43_(
        this: LvalueRef<Self>,
        mut pred: FnPtr<fn(i32) -> bool>,
    ) -> usize {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        object!(
            removed,
            std_forward_list_int__std_allocator_int__::constructor_2(LvalueRef::bind(
                &(*this).allocator_
            ))
        );
        let mut count: usize = 0_usize;
        let mut before: *mut std___cpp2rust_forward_link = (*this).head_;
        'loop_: while !(((*before).next).is_null()) {
            if pred.call(
                (*(derived_ptr!((*before).next, std___cpp2rust_forward_node_int_, __base)
                    as *mut std___cpp2rust_forward_node_int_))
                    .value,
            ) {
                ({
                    let _before: *mut std___cpp2rust_forward_link = removed.head_;
                    std_forward_list_int__std_allocator_int__::__link(
                        _before,
                        (base_ptr!(
                            std_forward_list_int__std_allocator_int__::__unlink_after(before,),
                            __base
                        ) as *mut std___cpp2rust_forward_link),
                    )
                });
                count.prefix_inc();
            } else {
                before = (*before).next;
            }
        }
        return (count as usize);
    }
    pub unsafe fn unique_57_struct_std_equal_to_int_(
        this: LvalueRef<Self>,
        mut pred: std_equal_to_int_,
    ) -> usize {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        object!(
            removed,
            std_forward_list_int__std_allocator_int__::constructor_2(LvalueRef::bind(
                &(*this).allocator_
            ))
        );
        let mut count: usize = 0_usize;
        let mut kept: *mut std___cpp2rust_forward_link = (*(*this).head_).next;
        'loop_: while (!((kept).is_null())) && (!(((*kept).next).is_null())) {
            if ({
                let _a: *const i32 =
                    &(*(derived_ptr!(kept, std___cpp2rust_forward_node_int_, __base)
                        as *mut std___cpp2rust_forward_node_int_))
                        .value;
                let _b: *const i32 =
                    &(*(derived_ptr!((*kept).next, std___cpp2rust_forward_node_int_, __base)
                        as *mut std___cpp2rust_forward_node_int_))
                        .value;
                std_equal_to_int_::operator_call(
                    LvalueRef::bind(&raw const pred),
                    LvalueRef::bind(_a),
                    LvalueRef::bind(_b),
                )
            }) {
                ({
                    let _before: *mut std___cpp2rust_forward_link = removed.head_;
                    std_forward_list_int__std_allocator_int__::__link(
                        _before,
                        (base_ptr!(
                            std_forward_list_int__std_allocator_int__::__unlink_after(kept,),
                            __base
                        ) as *mut std___cpp2rust_forward_link),
                    )
                });
                count.prefix_inc();
            } else {
                kept = (*kept).next;
            }
        }
        return (count as usize);
    }
    pub unsafe fn merge_60_struct_std_less_int_(
        this: LvalueRef<Self>,
        other: LvalueRef<std_forward_list_int__std_allocator_int__>,
        mut compare: std_less_int_,
    ) {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        let other = (other.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        if ((this) == (other)) {
            return;
        }
        let mut before: *mut std___cpp2rust_forward_link = (*this).head_;
        'loop_: while (!(((*before).next).is_null()))
            && (!(std_forward_list_int__std_allocator_int__::empty(LvalueRef::bind(
                &raw const (*other),
            ))))
        {
            if std_less_int_::operator_call(
                LvalueRef::bind(&raw const compare),
                LvalueRef::bind(
                    ((std_forward_list_int__std_allocator_int__::front_30(LvalueRef::bind(
                        &raw mut (*other),
                    )))
                    .as_ptr() as *mut i32),
                ),
                LvalueRef::bind(
                    &(*(derived_ptr!((*before).next, std___cpp2rust_forward_node_int_, __base)
                        as *mut std___cpp2rust_forward_node_int_))
                        .value,
                ),
            ) {
                std_forward_list_int__std_allocator_int__::__link(
                    before,
                    (base_ptr!(
                        std_forward_list_int__std_allocator_int__::__unlink_after((*other).head_,),
                        __base
                    ) as *mut std___cpp2rust_forward_link),
                );
            }
            before = (*before).next;
        }
        {
            temporary!(__tmp_17: std___cpp2rust_forward_iterator_int__false_ = ZeroInitialization::zero_init());
            std_forward_list_int__std_allocator_int__::splice_after_48(
                LvalueRef::bind(this),
                {
                    let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_17,
                            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                                &raw mut __tmp_17,
                                before
                            )
                        )),
                    );
                    __v
                },
                LvalueRef::bind(other),
            )
        };
    }
    pub unsafe fn merge_60_class__lambda_at_forward_list_cpp_29_45_(
        this: LvalueRef<Self>,
        other: LvalueRef<std_forward_list_int__std_allocator_int__>,
        mut compare: FnPtr<fn(i32, i32) -> bool>,
    ) {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        let other = (other.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        if ((this) == (other)) {
            return;
        }
        let mut before: *mut std___cpp2rust_forward_link = (*this).head_;
        'loop_: while (!(((*before).next).is_null()))
            && (!(std_forward_list_int__std_allocator_int__::empty(LvalueRef::bind(
                &raw const (*other),
            ))))
        {
            if compare.call(
                (*((std_forward_list_int__std_allocator_int__::front_30(LvalueRef::bind(
                    &raw mut (*other),
                )))
                .as_ptr() as *mut i32)),
                (*(derived_ptr!((*before).next, std___cpp2rust_forward_node_int_, __base)
                    as *mut std___cpp2rust_forward_node_int_))
                    .value,
            ) {
                std_forward_list_int__std_allocator_int__::__link(
                    before,
                    (base_ptr!(
                        std_forward_list_int__std_allocator_int__::__unlink_after((*other).head_,),
                        __base
                    ) as *mut std___cpp2rust_forward_link),
                );
            }
            before = (*before).next;
        }
        {
            temporary!(__tmp_18: std___cpp2rust_forward_iterator_int__false_ = ZeroInitialization::zero_init());
            std_forward_list_int__std_allocator_int__::splice_after_48(
                LvalueRef::bind(this),
                {
                    let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_18,
                            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                                &raw mut __tmp_18,
                                before
                            )
                        )),
                    );
                    __v
                },
                LvalueRef::bind(other),
            )
        };
    }
    pub unsafe fn merge_61_class__lambda_at_forward_list_cpp_29_45_(
        this: LvalueRef<Self>,
        other: RvalueRef<std_forward_list_int__std_allocator_int__>,
        mut compare: FnPtr<fn(i32, i32) -> bool>,
    ) {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        let other = (other.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        std_forward_list_int__std_allocator_int__::merge_60_class__lambda_at_forward_list_cpp_29_45_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , compare .copy_from() , ) ;
    }
    pub unsafe fn sort_63_struct_std_less_int_(this: LvalueRef<Self>, mut compare: std_less_int_) {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        let mut count: usize = 0_usize;
        {
            let mut link: *mut std___cpp2rust_forward_link = (*(*this).head_).next;
            'loop_: while !((link).is_null()) {
                'for_body: {
                    count.prefix_inc();
                }
                link = (*link).next;
            }
        }
        if ((count) < (2_usize)) {
            return;
        }
        let mut middle: *mut std___cpp2rust_forward_link = (*this).head_;
        {
            let mut i: usize = (count).wrapping_div(2_usize);
            'loop_: while ((i) > (0_usize)) {
                'for_body: {
                    middle = (*middle).next;
                }
                i.prefix_dec();
            }
        }
        object!(
            half,
            std_forward_list_int__std_allocator_int__::constructor_2(LvalueRef::bind(
                &(*this).allocator_
            ))
        );
        (*half.head_).next = (*middle).next;
        (*middle).next = std::ptr::null_mut();
        std_forward_list_int__std_allocator_int__::sort_63_struct_std_less_int_(
            LvalueRef::bind(this),
            compare,
        );
        std_forward_list_int__std_allocator_int__::sort_63_struct_std_less_int_(
            LvalueRef::bind(&raw mut half),
            compare,
        );
        std_forward_list_int__std_allocator_int__::merge_60_struct_std_less_int_(
            LvalueRef::bind(this),
            LvalueRef::bind(&mut half),
            compare,
        );
    }
    unsafe fn __new_65_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> *mut std___cpp2rust_forward_node_int_ {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        let args = (args.as_ptr() as *const i32);
        return __cpp2rust_new_node_0(LvalueRef::bind(&(*this).allocator_), LvalueRef::bind(args));
    }
    unsafe fn __new_65_int(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> *mut std___cpp2rust_forward_node_int_ {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        let args = (args.as_ptr() as *mut i32);
        return __cpp2rust_new_node_1(LvalueRef::bind(&(*this).allocator_), RvalueRef::bind(args));
    }
    unsafe fn __new_65(this: LvalueRef<Self>) -> *mut std___cpp2rust_forward_node_int_ {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        return __cpp2rust_new_node_2(LvalueRef::bind(&(*this).allocator_));
    }
}
impl Destructible for std_forward_list_int__std_allocator_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
        std_forward_list_int__std_allocator_int__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).head_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    head_: *mut std___cpp2rust_forward_link,
    allocator_: CxxAllocator<Vec<libc::c_char>>,
}
impl std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_forward_link >::new(<std___cpp2rust_forward_link >::default() )) as *mut std___cpp2rust_forward_link ) ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); } pub unsafe fn constructor_9(this: *mut Self, other: RvalueRef<std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let other = (other.as_ptr() as *mut std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . head_ = (Box::leak(Box::<std___cpp2rust_forward_link >::new(<std___cpp2rust_forward_link >::default() )) as *mut std___cpp2rust_forward_link ) ;
} pub unsafe fn before_begin_19 ( this: LvalueRef<Self> , ) -> std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = (this.as_ptr() as *mut std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return { let mut __v: std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(&raw mut __v, ( * this ) . head_ ) ;
__v } ;
} pub unsafe fn begin_22 ( this: LvalueRef<Self> , ) -> std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = (this.as_ptr() as *mut std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return { let mut __v: std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn begin_23 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *const std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return { let mut __v: std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_25 ( this: LvalueRef<Self> , ) -> std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = (this.as_ptr() as *mut std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return { let mut __v: std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn end_26 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *const std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return { let mut __v: std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return ( ( * ( * this ) . head_ ) . next ).is_null() ;
} pub unsafe fn front_30 ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *mut std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * ( * this ) . head_ ) . next , std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . value ) ;
} pub unsafe fn push_front_33 ( this: LvalueRef<Self> , value: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let value = (value.as_ptr() as *mut Vec<libc::c_char> ); ( { let _before: *mut std___cpp2rust_forward_link  = ( * this ) . head_ ; let _link: *mut std___cpp2rust_forward_link  = (base_ptr!(std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_65_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( value ) , ) , __base) as *mut std___cpp2rust_forward_link ) ; std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link ( _before , _link , ) } ) ;
} pub unsafe fn erase_after_43 ( this: LvalueRef<Self> , mut first : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , mut last : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) -> std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = (this.as_ptr() as *mut std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); 'loop_: while ( ( ( * first . __link_ ) . next ) != ( last . __link_ ) ) { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this ) , std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__unlink_after ( first . __link_ , ) , ) ;
} return { let mut __v: std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(&raw mut __v, last . __link_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); { temporary!(__tmp_19: std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());temporary!(__tmp_20: std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());( { let _first: std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = { let mut __v: std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_19 = std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::before_begin_19 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _last: std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = { let mut __v: std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_20 = std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_25 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::erase_after_43 ( LvalueRef::bind(this ) , _first , _last , ) } ) } ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = (this.as_ptr() as *mut std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *mut std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
( { let _a: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . allocator_ ; let _b: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * other ) . allocator_ ; __cpp2rust_swap_allocators_16 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) ;
} unsafe fn __delete ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { let this = (this.as_ptr() as *mut std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); __cpp2rust_delete_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = (this.as_ptr() as *mut std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *mut std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ( { let _a: *const CxxAllocator<Vec<libc::c_char>>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_11 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
;
return ;
;
} let mut last : *mut std___cpp2rust_forward_link = ( * this ) . head_ ;
;
;
{ let mut position : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_22 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_21: std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = & position ; temporary!(__tmp_21 = std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_25 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_21 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_21 ) , ) } ) ) } { 'for_body: { last = std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link ( last , (base_ptr!(std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_65_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) , ) , __base) as *mut std___cpp2rust_forward_link ) , ) . __link_ ;
} std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __link ( mut before : *mut std___cpp2rust_forward_link , mut link : *mut std___cpp2rust_forward_link , ) -> std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { ( * link ) . next = ( * before ) . next ;
( * before ) . next = link ;
return { let mut __v: std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(&raw mut __v, link ) ;
__v } ;
} unsafe fn __unlink_after ( mut before : *mut std___cpp2rust_forward_link , ) -> *mut std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let mut link : *mut std___cpp2rust_forward_link = ( * before ) . next ;
;
;
( * before ) . next = ( * link ) . next ;
return (derived_ptr!(link , std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ;
} pub unsafe fn assign_15_class_std___cpp2rust_forward_iterator_class_std_basic_string_char___true__0 ( this: LvalueRef<Self> , mut first : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , mut last : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this = (this.as_ptr() as *mut std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let mut before : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::before_begin_19 ( LvalueRef::bind(this ) , ) ;
;
;
'loop_: while ( ! ( ( ( * before . __link_ ) . next ).is_null() ) ) && ( ! ( ( { let _a: *const std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & first ; operator_eq_22 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) ) ) { std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut before ) , ) ;
match ((((std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_deref ( LvalueRef::bind(&raw const before ) , ) ).as_ptr() as *mut Vec<libc::c_char> )  as *mut Vec<libc::c_char> ), (((std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const Vec<libc::c_char> )  as *const Vec<libc::c_char> ),) { (__tmp_22, __tmp_23,) => { {( * __tmp_22 ) = ((( * __tmp_23 ) ).clone()) ;
} } } ;
std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut first ) , ) ;
} if ( { let _a: *const std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & first ; operator_eq_22 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) { { temporary!(__tmp_24: std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());( { let _last: std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = { let mut __v: std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_24 = std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_25 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::erase_after_43 ( LvalueRef::bind(this ) , { let mut __v: std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& before )) ;
__v } , _last , ) } ) } ;
} else { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::insert_after_40_class_std___cpp2rust_forward_iterator_class_std_basic_string_char___true__0 ( LvalueRef::bind(this ) , { let mut __v: std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& before )) ;
__v } , first , last , ) ;
} } pub unsafe fn emplace_front_34_int_char ( this: LvalueRef<Self> , args_0: RvalueRef<i32 >, args_1: RvalueRef<libc::c_char >, ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *mut std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let args_0 = (args_0.as_ptr() as *mut i32 ); let args_1 = (args_1.as_ptr() as *mut libc::c_char ); ( { let _before: *mut std___cpp2rust_forward_link  = ( * this ) . head_ ; let _link: *mut std___cpp2rust_forward_link  = (base_ptr!(std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_65_int_char ( LvalueRef::bind(this ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) , __base) as *mut std___cpp2rust_forward_link ) ; std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link ( _before , _link , ) } ) ;
return LvalueRef ::bind ( ((std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::front_30 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ;
} pub unsafe fn insert_after_40_class_std___cpp2rust_forward_iterator_class_std_basic_string_char___true__0 ( this: LvalueRef<Self> , mut position : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , mut first : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , mut last : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) -> std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = (this.as_ptr() as *mut std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); object!(inserted, std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(position . __link_ )); ;
;
'loop_: while ! ( ( { let _a: *const std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & first ; operator_eq_22 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) ) { MoveAssignable::move_assign((& mut inserted ).bind_lvalue(), (& mut (std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link ( inserted . __link_ , (base_ptr!(std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_65_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * ((std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) , ) , __base) as *mut std___cpp2rust_forward_link ) , ) )).bind_rvalue()).as_ptr() ;
std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut first ) , ) ;
} return inserted ;
} unsafe fn __new_65_int_char ( this: LvalueRef<Self> , args_0: RvalueRef<i32 >, args_1: RvalueRef<libc::c_char >, ) -> *mut std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this = (this.as_ptr() as *mut std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let args_0 = (args_0.as_ptr() as *mut i32 ); let args_1 = (args_1.as_ptr() as *mut libc::c_char ); return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_65_class_std_basic_string_char_ ( this: LvalueRef<Self> , args: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this = (this.as_ptr() as *mut std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let args = (args.as_ptr() as *mut Vec<libc::c_char> ); return __cpp2rust_new_node_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_65_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this = (this.as_ptr() as *mut std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let args = (args.as_ptr() as *const Vec<libc::c_char> ); return __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} }
impl Destructible for std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) -> LvalueRef<std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = (this.as_ptr() as *mut std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *const std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { if ( { let _a: *const CxxAllocator<Vec<libc::c_char>>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_replaces_allocator_14 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this ) , ) ;
} ( { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_15 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
( { let _first: std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_23 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _last: std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_26 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::assign_15_class_std___cpp2rust_forward_iterator_class_std_basic_string_char___true__0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) -> LvalueRef<std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = (this.as_ptr() as *mut std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *mut std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ( ( this ) != ( ( other ) ) ) { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<Vec<libc::c_char>>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_12 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_13 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
} else { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_forward_list_D__std_allocator_D__ {
    head_: *mut std___cpp2rust_forward_link,
    allocator_: CxxAllocator<D>,
}
impl std_forward_list_D__std_allocator_D__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).head_).write(
            (Box::leak(Box::<std___cpp2rust_forward_link>::new(
                <std___cpp2rust_forward_link>::default(),
            )) as *mut std___cpp2rust_forward_link),
        );
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
    }
    pub unsafe fn before_begin_19(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_forward_iterator_D__false_ {
        let this = (this.as_ptr() as *mut std_forward_list_D__std_allocator_D__);
        return {
            let mut __v: std___cpp2rust_forward_iterator_D__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_forward_iterator_D__false_::constructor_2(&raw mut __v, (*this).head_);
            __v
        };
    }
    pub unsafe fn begin_22(this: LvalueRef<Self>) -> std___cpp2rust_forward_iterator_D__false_ {
        let this = (this.as_ptr() as *mut std_forward_list_D__std_allocator_D__);
        return {
            let mut __v: std___cpp2rust_forward_iterator_D__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_forward_iterator_D__false_::constructor_2(
                &raw mut __v,
                (*(*this).head_).next,
            );
            __v
        };
    }
    pub unsafe fn end_25(this: LvalueRef<Self>) -> std___cpp2rust_forward_iterator_D__false_ {
        let this = (this.as_ptr() as *mut std_forward_list_D__std_allocator_D__);
        return {
            let mut __v: std___cpp2rust_forward_iterator_D__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_forward_iterator_D__false_::constructor_2(
                &raw mut __v,
                std::ptr::null_mut(),
            );
            __v
        };
    }
    pub unsafe fn front_30(this: LvalueRef<Self>) -> LvalueRef<D> {
        let this = (this.as_ptr() as *mut std_forward_list_D__std_allocator_D__);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*(*this).head_).next,
                std___cpp2rust_forward_node_D_,
                __base
            ) as *mut std___cpp2rust_forward_node_D_))
                .value,
        );
    }
    pub unsafe fn pop_front(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_forward_list_D__std_allocator_D__);
        ({
            let _node: *mut std___cpp2rust_forward_node_D_ =
                std_forward_list_D__std_allocator_D__::__unlink_after((*this).head_);
            std_forward_list_D__std_allocator_D__::__delete(LvalueRef::bind(this), _node)
        });
    }
    pub unsafe fn erase_after_43(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_forward_iterator_D__true_,
        mut last: std___cpp2rust_forward_iterator_D__true_,
    ) -> std___cpp2rust_forward_iterator_D__false_ {
        let this = (this.as_ptr() as *mut std_forward_list_D__std_allocator_D__);
        'loop_: while (((*first.__link_).next) != (last.__link_)) {
            std_forward_list_D__std_allocator_D__::__delete(
                LvalueRef::bind(this),
                std_forward_list_D__std_allocator_D__::__unlink_after(first.__link_),
            );
        }
        return {
            let mut __v: std___cpp2rust_forward_iterator_D__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_forward_iterator_D__false_::constructor_2(&raw mut __v, last.__link_);
            __v
        };
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_forward_list_D__std_allocator_D__);
        {
            temporary!(__tmp_25: std___cpp2rust_forward_iterator_D__false_ = ZeroInitialization::zero_init());
            temporary!(__tmp_26: std___cpp2rust_forward_iterator_D__false_ = ZeroInitialization::zero_init());
            ({
                let _first: std___cpp2rust_forward_iterator_D__true_ = {
                    let mut __v: std___cpp2rust_forward_iterator_D__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_forward_iterator_D__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_25 = std_forward_list_D__std_allocator_D__::before_begin_19(
                                LvalueRef::bind(this),
                            )
                        )),
                    );
                    __v
                };
                let _last: std___cpp2rust_forward_iterator_D__true_ = {
                    let mut __v: std___cpp2rust_forward_iterator_D__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_forward_iterator_D__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_26 = std_forward_list_D__std_allocator_D__::end_25(
                                LvalueRef::bind(this),
                            )
                        )),
                    );
                    __v
                };
                std_forward_list_D__std_allocator_D__::erase_after_43(
                    LvalueRef::bind(this),
                    _first,
                    _last,
                )
            })
        };
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut node: *mut std___cpp2rust_forward_node_D_) {
        let this = (this.as_ptr() as *mut std_forward_list_D__std_allocator_D__);
        __cpp2rust_delete_9(LvalueRef::bind(&(*this).allocator_), node);
    }
    unsafe fn __link(
        mut before: *mut std___cpp2rust_forward_link,
        mut link: *mut std___cpp2rust_forward_link,
    ) -> std___cpp2rust_forward_iterator_D__false_ {
        (*link).next = (*before).next;
        (*before).next = link;
        return {
            let mut __v: std___cpp2rust_forward_iterator_D__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_forward_iterator_D__false_::constructor_2(&raw mut __v, link);
            __v
        };
    }
    unsafe fn __unlink_after(
        mut before: *mut std___cpp2rust_forward_link,
    ) -> *mut std___cpp2rust_forward_node_D_ {
        let mut link: *mut std___cpp2rust_forward_link = (*before).next;
        (*before).next = (*link).next;
        return (derived_ptr!(link, std___cpp2rust_forward_node_D_, __base)
            as *mut std___cpp2rust_forward_node_D_);
    }
    pub unsafe fn emplace_front_34_int(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> LvalueRef<D> {
        let this = (this.as_ptr() as *mut std_forward_list_D__std_allocator_D__);
        let args = (args.as_ptr() as *mut i32);
        ({
            let _before: *mut std___cpp2rust_forward_link = (*this).head_;
            let _link: *mut std___cpp2rust_forward_link = (base_ptr!(
                std_forward_list_D__std_allocator_D__::__new_65_int(
                    LvalueRef::bind(this),
                    RvalueRef::bind(args),
                ),
                __base
            )
                as *mut std___cpp2rust_forward_link);
            std_forward_list_D__std_allocator_D__::__link(_before, _link)
        });
        return LvalueRef::bind(
            ((std_forward_list_D__std_allocator_D__::front_30(LvalueRef::bind(this))).as_ptr()
                as *mut D),
        );
    }
    pub unsafe fn emplace_after_36_int(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_forward_iterator_D__true_,
        args: RvalueRef<i32>,
    ) -> std___cpp2rust_forward_iterator_D__false_ {
        let this = (this.as_ptr() as *mut std_forward_list_D__std_allocator_D__);
        let args = (args.as_ptr() as *mut i32);
        return std_forward_list_D__std_allocator_D__::__link(
            position.__link_,
            (base_ptr!(
                std_forward_list_D__std_allocator_D__::__new_65_int(
                    LvalueRef::bind(this),
                    RvalueRef::bind(args),
                ),
                __base
            ) as *mut std___cpp2rust_forward_link),
        );
    }
    unsafe fn __new_65_int(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> *mut std___cpp2rust_forward_node_D_ {
        let this = (this.as_ptr() as *mut std_forward_list_D__std_allocator_D__);
        let args = (args.as_ptr() as *mut i32);
        return __cpp2rust_new_node_6(LvalueRef::bind(&(*this).allocator_), RvalueRef::bind(args));
    }
}
impl Destructible for std_forward_list_D__std_allocator_D__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_forward_list_D__std_allocator_D__);
        std_forward_list_D__std_allocator_D__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).head_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
pub unsafe fn operator_eq_23(
    a: LvalueRef<Const<std_forward_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_forward_list_int__std_allocator_int__>>,
) -> bool {
    let a = (a.as_ptr() as *const std_forward_list_int__std_allocator_int__);
    let b = (b.as_ptr() as *const std_forward_list_int__std_allocator_int__);
    return __cpp2rust_equal_17(LvalueRef::bind(a), LvalueRef::bind(b));
}
pub unsafe fn operator_cmp_24(
    a: LvalueRef<Const<std_forward_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_forward_list_int__std_allocator_int__>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_forward_list_int__std_allocator_int__);
    let b = (b.as_ptr() as *const std_forward_list_int__std_allocator_int__);
    return __cpp2rust_compare_20(LvalueRef::bind(a), LvalueRef::bind(b));
}
pub unsafe fn swap_25(
    a: LvalueRef<std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
    b: LvalueRef<std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
) {
    let a = (a.as_ptr() as *mut std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    let b = (b.as_ptr() as *mut std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::swap ( LvalueRef::bind(&raw mut ( * a ) ) , LvalueRef ::bind ( b ) , ) ;
}
pub unsafe fn erase_if_26(
    container: LvalueRef<std_forward_list_int__std_allocator_int__>,
    mut pred: FnPtr<fn(i32) -> bool>,
) -> usize {
    let container = (container.as_ptr() as *mut std_forward_list_int__std_allocator_int__);
    let mut count: usize = 0_usize;
    let mut before: std___cpp2rust_forward_iterator_int__false_ =
        std_forward_list_int__std_allocator_int__::before_begin_19(LvalueRef::bind(
            &raw mut (*container),
        ));
    'loop_: while !(((*before.__link_).next).is_null()) {
        let mut position: std___cpp2rust_forward_iterator_int__false_ = before;
        std___cpp2rust_forward_iterator_int__false_::operator_inc_6(LvalueRef::bind(
            &raw mut position,
        ));
        if pred.call(
            (*((std___cpp2rust_forward_iterator_int__false_::operator_deref(LvalueRef::bind(
                &raw const position,
            )))
            .as_ptr() as *mut i32)),
        ) {
            std_forward_list_int__std_allocator_int__::erase_after_42(
                LvalueRef::bind(&raw mut (*container)),
                {
                    let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(&before),
                    );
                    __v
                },
            );
            count.prefix_inc();
        } else {
            CopyAssignable::copy_assign(
                (&mut before).bind_lvalue(),
                (&mut position).bind_lvalue_const(),
            )
            .as_ptr();
        }
    }
    return count;
}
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
pub unsafe fn show_27(l: LvalueRef<Const<std_forward_list_int__std_allocator_int__>>) {
    let l = (l.as_ptr() as *const std_forward_list_int__std_allocator_int__);
    {
        let mut __begin0: std___cpp2rust_forward_iterator_int__true_ =
            std_forward_list_int__std_allocator_int__::begin_23(LvalueRef::bind(&raw const (*l)));
        let mut __end0: std___cpp2rust_forward_iterator_int__true_ =
            std_forward_list_int__std_allocator_int__::end_26(LvalueRef::bind(&raw const (*l)));
        'loop_: while !({
            let _a: *const std___cpp2rust_forward_iterator_int__true_ = &__begin0;
            operator_eq_18(LvalueRef::bind(_a), LvalueRef::bind(&__end0))
        }) {
            'for_body: {
                let x: *const i32 = &(*((std___cpp2rust_forward_iterator_int__true_::operator_deref(
                    LvalueRef::bind(&raw const __begin0),
                ))
                .as_ptr() as *const i32));
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((*x));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                    }
                };
            }
            std___cpp2rust_forward_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                &raw mut __begin0,
            ));
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"|\n".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
}
pub unsafe fn show_28(
    l: LvalueRef<Const<std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) {
    let l = (l.as_ptr() as *const std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    {
        let mut __begin0 : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_23 ( LvalueRef::bind(&raw const ( * l ) ) , ) ;
        let mut __end0 : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_26 ( LvalueRef::bind(&raw const ( * l ) ) , ) ;
        'loop_: while !({
            let _a: *const std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & __begin0 ;
            operator_eq_22(LvalueRef::bind(_a), LvalueRef::bind(&__end0))
        }) {
            'for_body: {
                let x : *const Vec<libc::c_char> = & ( * ((std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const __begin0 ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
                {
                    {
                        (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*x))));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                    }
                };
            }
            std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut __begin0 ) , ) ;
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"|\n".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct D {
    pub id: i32,
}
impl D {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32) {
        (&raw mut (*this).id).write(i);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<D>>) {
        let o = (o.as_ptr() as *const D);
        (&raw mut (*this).id).write((*o).id);
        {
            (*libcc2rs::cout_unsafe()).put(('c' as libc::c_char));
        };
    }
}
impl Destructible for D {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut D);
        {
            {
                (*libcc2rs::cout_unsafe()).put(('~' as libc::c_char));
            };
            {
                (*libcc2rs::cout_unsafe()).put(((*this).id));
            }
        };
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, (std_forward_list_int__std_allocator_int__), |a| {
        temporary!(__tmp_28: [ i32 ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_27: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_29: CxxAllocator<i32> = ZeroInitialization::zero_init());
        std_forward_list_int__std_allocator_int__::constructor_6(
            a,
            ParameterObject::bind(temporary!(
                __tmp_27 =
                    CxxInitializerList::new((temporary!(__tmp_28 = [3, 1, 2,]) as *const i32), 3)
            )),
            LvalueRef::bind(temporary!(__tmp_29 = CxxAllocator::zero_init())),
        )
    });
    show_27(LvalueRef::bind(&a));
    {
        temporary!(__tmp_30: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_30 = 9);
            std_forward_list_int__std_allocator_int__::push_front_33(
                LvalueRef::bind(&raw mut a),
                RvalueRef::bind(&mut __tmp_30),
            )
        })
    };
    std_forward_list_int__std_allocator_int__::sort(LvalueRef::bind(&raw mut a));
    show_27(LvalueRef::bind(&a));
    std_forward_list_int__std_allocator_int__::reverse(LvalueRef::bind(&raw mut a));
    show_27(LvalueRef::bind(&a));
    object!(
        b,
        std_forward_list_int__std_allocator_int__::constructor_7(LvalueRef::bind(&a))
    );
    {
        temporary!(__tmp_33: [ i32 ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_32: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_34: CxxAllocator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_31: std_forward_list_int__std_allocator_int__ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_31,
                std_forward_list_int__std_allocator_int__::constructor_6(
                    &raw mut __tmp_31,
                    ParameterObject::bind(temporary!(
                        __tmp_32 = CxxInitializerList::new(
                            (temporary!(__tmp_33 = [100, 200,]) as *const i32),
                            2
                        )
                    )),
                    LvalueRef::bind(temporary!(__tmp_34 = CxxAllocator::zero_init()))
                )
            );
            std_forward_list_int__std_allocator_int__::merge_61_class__lambda_at_forward_list_cpp_29_45_ ( LvalueRef::bind(&raw mut b ) , RvalueRef ::bind ( & mut __tmp_31 ) , FnPtr::<fn(i32 ,i32 ,) -> bool >::new ( | mut x : i32 , mut y : i32 , | -> bool { unsafe { return ( ( x ) > ( y ) ) ;
} } ) , )
        })
    };
    show_27(LvalueRef::bind(&b));
    let mut it: std___cpp2rust_forward_iterator_int__false_ = {
        temporary!(__tmp_35: std___cpp2rust_forward_iterator_int__false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_37: [ i32 ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_36: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        ({
            let _position: std___cpp2rust_forward_iterator_int__true_ = {
                let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                    ZeroInitialization::zero_init();
                std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_35 = std_forward_list_int__std_allocator_int__::before_begin_19(
                            LvalueRef::bind(&raw mut a),
                        )
                    )),
                );
                __v
            };
            temporary!(
                __tmp_36 =
                    CxxInitializerList::new((temporary!(__tmp_37 = [7, 7, 8,]) as *const i32), 3)
            );
            std_forward_list_int__std_allocator_int__::insert_after_41(
                LvalueRef::bind(&raw mut a),
                _position,
                ParameterObject::bind(&mut __tmp_36),
            )
        })
    };
    {
        {
            let mut __tmp_38 = {
                (*((std___cpp2rust_forward_iterator_int__false_::operator_deref(LvalueRef::bind(
                    &raw const it,
                )))
                .as_ptr() as *mut i32))
            };
            (*libcc2rs::cout_unsafe()).put((__tmp_38));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        {
            let mut __tmp_39 = {
                (std_forward_list_int__std_allocator_int__::unique(LvalueRef::bind(&raw mut a))
                    as u64)
            };
            (*libcc2rs::cout_unsafe()).put((__tmp_39));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    show_27(LvalueRef::bind(&a));
    {
        temporary!(__tmp_42: i32 = ZeroInitialization::zero_init());
        {
            match (({
                let mut __tmp_41 = {
                    (({
                        temporary!(__tmp_42 = 7);
                        std_forward_list_int__std_allocator_int__::remove(
                            LvalueRef::bind(&raw mut a),
                            LvalueRef::bind(&mut __tmp_42),
                        )
                    }) as u64)
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_41));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_40,) => {
                    (( * __tmp_40 ) ).put((( std_forward_list_int__std_allocator_int__::remove_if_55_class__lambda_at_forward_list_cpp_35_43_ ( LvalueRef::bind(&raw mut a ) , FnPtr::<fn(i32 ,) -> bool >::new ( | mut x : i32 , | -> bool { unsafe { return ( ( x ) > ( 8 ) ) ;
} } ) , ) as u64 ) ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    show_27(LvalueRef::bind(&a));
    {
        temporary!(__tmp_43: std___cpp2rust_forward_iterator_int__false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_44: std___cpp2rust_forward_iterator_int__false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_45: std___cpp2rust_forward_iterator_int__false_ = ZeroInitialization::zero_init());
        ({
            let _position: std___cpp2rust_forward_iterator_int__true_ = {
                let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                    ZeroInitialization::zero_init();
                std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_43 = std_forward_list_int__std_allocator_int__::before_begin_19(
                            LvalueRef::bind(&raw mut a),
                        )
                    )),
                );
                __v
            };
            let _arg1: *mut std_forward_list_int__std_allocator_int__ = &mut b;
            let _before: std___cpp2rust_forward_iterator_int__true_ = {
                let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                    ZeroInitialization::zero_init();
                std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_44 = std_forward_list_int__std_allocator_int__::before_begin_19(
                            LvalueRef::bind(&raw mut b),
                        )
                    )),
                );
                __v
            };
            let _last: std___cpp2rust_forward_iterator_int__true_ = {
                let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                    ZeroInitialization::zero_init();
                std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_45 = next_29(
                            std_forward_list_int__std_allocator_int__::begin_22(LvalueRef::bind(
                                &raw mut b
                            ),),
                            2_isize,
                        )
                    )),
                );
                __v
            };
            std_forward_list_int__std_allocator_int__::splice_after_52(
                LvalueRef::bind(&raw mut a),
                _position,
                LvalueRef::bind(_arg1),
                _before,
                _last,
            )
        })
    };
    show_27(LvalueRef::bind(&a));
    show_27(LvalueRef::bind(&b));
    {
        temporary!(__tmp_46: std___cpp2rust_forward_iterator_int__false_ = ZeroInitialization::zero_init());
        ({
            let _position: std___cpp2rust_forward_iterator_int__true_ = {
                let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                    ZeroInitialization::zero_init();
                std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_46 = std_forward_list_int__std_allocator_int__::begin_22(
                            LvalueRef::bind(&raw mut a),
                        )
                    )),
                );
                __v
            };
            std_forward_list_int__std_allocator_int__::splice_after_48(
                LvalueRef::bind(&raw mut a),
                _position,
                LvalueRef::bind(&mut b),
            )
        })
    };
    show_27(LvalueRef::bind(&a));
    {
        match ((match ((match (({
            let mut __tmp_50 =
                { std_forward_list_int__std_allocator_int__::empty(LvalueRef::bind(&raw const b)) };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_50));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_49,) => {
                (*__tmp_49).put(
                    ({
                        let _a: *const std_forward_list_int__std_allocator_int__ = &a;
                        operator_eq_23(LvalueRef::bind(_a), LvalueRef::bind(&b))
                    }),
                );
                &raw mut (*__tmp_49)
            }
        } as *mut Stream),)
        {
            (__tmp_48,) => {
                (*__tmp_48).put(
                    (libcc2rs::is_lt(
                        ({
                            let _a: *const std_forward_list_int__std_allocator_int__ = &a;
                            operator_cmp_24(LvalueRef::bind(_a), LvalueRef::bind(&b))
                        }),
                    )),
                );
                &raw mut (*__tmp_48)
            }
        } as *mut Stream),)
        {
            (__tmp_47,) => {
                (*__tmp_47).put(
                    (libcc2rs::is_lt(
                        ({
                            let _a: *const std_forward_list_int__std_allocator_int__ = &b;
                            operator_cmp_24(LvalueRef::bind(_a), LvalueRef::bind(&a))
                        }),
                    )),
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    std_forward_list_int__std_allocator_int__::resize_44(LvalueRef::bind(&raw mut a), 2_usize);
    {
        temporary!(__tmp_51: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_51 = 5);
            std_forward_list_int__std_allocator_int__::resize_45(
                LvalueRef::bind(&raw mut a),
                4_usize,
                LvalueRef::bind(&mut __tmp_51),
            )
        })
    };
    show_27(LvalueRef::bind(&a));
    {
        temporary!(__tmp_52: std___cpp2rust_forward_iterator_int__false_ = ZeroInitialization::zero_init());
        ({
            let _position: std___cpp2rust_forward_iterator_int__true_ = {
                let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                    ZeroInitialization::zero_init();
                std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_52 = std_forward_list_int__std_allocator_int__::begin_22(
                            LvalueRef::bind(&raw mut a),
                        )
                    )),
                );
                __v
            };
            std_forward_list_int__std_allocator_int__::erase_after_42(
                LvalueRef::bind(&raw mut a),
                _position,
            )
        })
    };
    show_27(LvalueRef::bind(&a));
    {
        temporary!(__tmp_53: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_53 = 6);
            std_forward_list_int__std_allocator_int__::assign_16(
                LvalueRef::bind(&raw mut a),
                3_usize,
                LvalueRef::bind(&mut __tmp_53),
            )
        })
    };
    show_27(LvalueRef::bind(&a));
    {
        match (({
            let mut __tmp_55 = {
                (erase_if_26(
                    LvalueRef::bind(&mut a),
                    FnPtr::<fn(i32) -> bool>::new(|mut _a0: i32| -> bool {
                        unsafe {
                            return true;
                        }
                    }),
                ) as u64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_55));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_54,) => {
                (*__tmp_54).put(
                    (std_forward_list_int__std_allocator_int__::empty(LvalueRef::bind(
                        &raw const a,
                    ))),
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(s, std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1());
    {
        temporary!(__tmp_56: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_57: libc::c_char = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_56 = 3);
            temporary!(__tmp_57 = ('x' as libc::c_char));
            std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::emplace_front_34_int_char ( LvalueRef::bind(&raw mut s ) , RvalueRef ::bind ( & mut __tmp_56 ) , RvalueRef ::bind ( & mut __tmp_57 ) , )
        })
    };
    {
        temporary!(__tmp_58: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_58 = std::slice::from_raw_parts(
                    (c"hello".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"hello".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_front_33 ( LvalueRef::bind(&raw mut s ) , RvalueRef ::bind ( & mut __tmp_58 ) , )
        })
    };
    object!(t, std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_9(RvalueRef::bind(& mut s )));
    show_28(LvalueRef::bind(&t));
    {
        match (({
            let mut __tmp_60 = {
                std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::empty ( LvalueRef::bind(&raw const s ) , )
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_60));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_59,) => {
                (( * __tmp_59 ) ).put_str(&string_bytes((&( * ((std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::front_30 ( LvalueRef::bind(&raw mut t ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) )));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    assign!(s = t);
    assign!(t = RvalueRef(s));
    swap_25(LvalueRef::bind(&mut s), LvalueRef::bind(&mut t));
    show_28(LvalueRef::bind(&s));
    {
        {
            let mut __tmp_61 = {
                (({
                    let _first: std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_22 ( LvalueRef::bind(&raw mut s ) , ) ;
                    let _last: std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_25 ( LvalueRef::bind(&raw mut s ) , ) ;
                    distance_30(_first, _last)
                }) as i64)
            };
            (*libcc2rs::cout_unsafe()).put((__tmp_61));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        object!(d, std_forward_list_D__std_allocator_D__::constructor_1());
        {
            temporary!(__tmp_62: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_62 = 1);
                std_forward_list_D__std_allocator_D__::emplace_front_34_int(
                    LvalueRef::bind(&raw mut d),
                    RvalueRef::bind(&mut __tmp_62),
                )
            })
        };
        {
            temporary!(__tmp_63: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_63 = 2);
                std_forward_list_D__std_allocator_D__::emplace_front_34_int(
                    LvalueRef::bind(&raw mut d),
                    RvalueRef::bind(&mut __tmp_63),
                )
            })
        };
        std_forward_list_D__std_allocator_D__::pop_front(LvalueRef::bind(&raw mut d));
        {
            temporary!(__tmp_64: std___cpp2rust_forward_iterator_D__false_ = ZeroInitialization::zero_init());
            temporary!(__tmp_65: i32 = ZeroInitialization::zero_init());
            ({
                let _position: std___cpp2rust_forward_iterator_D__true_ = {
                    let mut __v: std___cpp2rust_forward_iterator_D__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_forward_iterator_D__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_64 = std_forward_list_D__std_allocator_D__::begin_22(
                                LvalueRef::bind(&raw mut d),
                            )
                        )),
                    );
                    __v
                };
                temporary!(__tmp_65 = 3);
                std_forward_list_D__std_allocator_D__::emplace_after_36_int(
                    LvalueRef::bind(&raw mut d),
                    _position,
                    RvalueRef::bind(&mut __tmp_65),
                )
            })
        };
    }
    {
        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
    };
    0
}
pub unsafe fn advance_by_31(
    it: LvalueRef<std___cpp2rust_forward_iterator_int__false_>,
    mut n: i64,
    mut _a2: InputIteratorTag,
) {
    let it = (it.as_ptr() as *mut std___cpp2rust_forward_iterator_int__false_);
    'loop_: while ((n) > (0_i64)) {
        'for_body: {
            std___cpp2rust_forward_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                &raw mut (*it),
            ));
        }
        n.prefix_dec();
    }
}
pub unsafe fn advance_32(it: LvalueRef<std___cpp2rust_forward_iterator_int__false_>, mut n: i64) {
    let it = (it.as_ptr() as *mut std___cpp2rust_forward_iterator_int__false_);
    advance_by_31(LvalueRef::bind(it), n, InputIteratorTag);
}
pub unsafe fn distance_between_33(
    mut first : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_,
    mut last : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_,
    mut _a2: InputIteratorTag,
) -> isize {
    let mut n: isize = 0_isize;
    'loop_: while !({
        let _a: *const std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = & first ;
        operator_eq_21(LvalueRef::bind(_a), LvalueRef::bind(&last))
    }) {
        'for_body: {
            n.prefix_inc();
        }
        std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut first ) , ) ;
    }
    return n;
}
pub unsafe fn distance_30(
    mut first : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_,
    mut last : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_,
) -> isize {
    return distance_between_33(first, last, InputIteratorTag);
}
pub unsafe fn next_29(
    mut it: std___cpp2rust_forward_iterator_int__false_,
    mut n: isize,
) -> std___cpp2rust_forward_iterator_int__false_ {
    advance_32(LvalueRef::bind(&mut it), (n as i64));
    return it;
}
impl Swappable for std___cpp2rust_forward_iterator_int__false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_forward_iterator_int__false_ {
    type IndirectionResult = LvalueRef<i32>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *mut i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_forward_iterator_int__false_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_forward_iterator_int__false_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type IndirectionResult = LvalueRef<Vec<libc::c_char> >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<Vec<libc::c_char> > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_forward_iterator_int__false_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_forward_iterator_int__false_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl CopyAssignable for std_forward_list_D__std_allocator_D__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_forward_list_D__std_allocator_D__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_forward_list_D__std_allocator_D__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_forward_list_D__std_allocator_D__::move_assign is never defined")
    }
}
impl CopyAssignable for std_forward_list_int__std_allocator_int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_forward_list_int__std_allocator_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_forward_list_int__std_allocator_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_forward_list_int__std_allocator_int__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
