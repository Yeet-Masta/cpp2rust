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
pub struct std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_basic_string_view_char__std_char_traits_char___ {
    __empty: u8,
}
impl std_hash_std_basic_string_view_char__std_char_traits_char___ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        chars: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    ) -> usize {
        let this =
            (this.as_ptr() as *const std_hash_std_basic_string_view_char__std_char_traits_char___);
        let chars = (chars.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return {
            temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
            StringHash::hash(
                (&(*temporary!(
                    __tmp_0 = std::slice::from_raw_parts(
                        (std_basic_string_view_char__std_char_traits_char__::data(
                            LvalueRef::bind(&raw const (*chars)),
                        )),
                        (std_basic_string_view_char__std_char_traits_char__::size(
                            LvalueRef::bind(&raw const (*chars)),
                        ))
                    )
                    .to_vec()
                    .iter()
                    .copied()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>()
                ))),
            )
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_void_ {
    __empty: u8,
}
impl std_equal_to_void_ {
    pub unsafe fn operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_equal_to_void_);
        let a = (a.as_ptr() as *const Vec<libc::c_char>);
        let b = (b.as_ptr() as *const Vec<libc::c_char>);
        return (&(*a)) == (&(*b));
    }
    pub unsafe fn operator_call_1_const_class_std_basic_string_view_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_equal_to_void_);
        let a = (a.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        let b = (b.as_ptr() as *const Vec<libc::c_char>);
        return ({
            let _a: std_basic_string_view_char__std_char_traits_char__ = (*a);
            operator_eq_0(_a, basic_string_convert_1(LvalueRef::bind(b)))
        });
    }
    pub unsafe fn operator_call_1_const_char__ref_arr2arr_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: *const [libc::c_char; 2],
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_equal_to_void_);
        let b = (b.as_ptr() as *const Vec<libc::c_char>);
        return {
            let mut __tmp_1 = { (*a).as_ptr() };
            (*b) == {
                std::slice::from_raw_parts(
                    (__tmp_1),
                    (0..).take_while(|&i| *(__tmp_1).add(i) != 0).count() + 1,
                )
                .to_vec()
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_const_char_ptr_ {
    base_: *const libc::c_char,
}
impl std_reverse_iterator_const_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = libc::c_char;
    type Pointer = *const libc::c_char;
    type Reference = LvalueRef<Const<libc::c_char>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: u8,
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *const Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::zero_init()));
            std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_3 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)> >>, args: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    let args = (args.as_ptr() as *const (Vec<libc::c_char>, i32));
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_1(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_4 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)> >>, args: LvalueRef<(Vec<libc::c_char>, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    let args = (args.as_ptr() as *mut (Vec<libc::c_char>, i32));
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_2(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_5 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)> >>, args: RvalueRef<(Vec<libc::c_char>, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    let args = (args.as_ptr() as *mut (Vec<libc::c_char>, i32));
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Vec<libc::c_char>>,
) -> *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::zero_init()));
            std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_2(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: RvalueRef<Vec<libc::c_char>>,
) -> *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::zero_init()));
            std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_8(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    mut object : *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___,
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
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    mut object : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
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
    __return: *mut CxxAllocator<(Vec<libc::c_char>, i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_11(
    __return: *mut CxxAllocator<Vec<libc::c_char>>,
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_12(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_13(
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
pub unsafe fn __cpp2rust_takes_memory_14(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_15(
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
pub unsafe fn __cpp2rust_move_allocator_16(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
    other: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_17(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    other: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    let other = (other.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_18(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>);
    let other = (other.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_19(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    other: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    let other = (other.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    __empty: u8,
}
impl std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn key(
        value: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value = (value.as_ptr() as *const Vec<libc::c_char>);
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub unsafe fn key ( value: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) -> LvalueRef<Const<Vec<libc::c_char> >> { let value = (value.as_ptr() as *const (Vec<libc::c_char>, i32) ); return LvalueRef ::bind ( & (( * value ) ).0 ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub __node_ : *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ , pub __allocator_ : *mut CxxAllocator<Vec<libc::c_char>> , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let mut node : *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<Vec<libc::c_char>> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<Vec<libc::c_char>>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  = ( * this ) . __node_ ; __cpp2rust_delete_8 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub __node_ : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , pub __allocator_ : *mut CxxAllocator<(Vec<libc::c_char>, i32)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Vec<libc::c_char>, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = ( * this ) . __node_ ; __cpp2rust_delete_9 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub position : std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { position : <std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { pub position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { position : <std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_link {
    pub next: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_hash_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_link {
                next: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<Vec<libc::c_char>>>) {
        let args = (args.as_ptr() as *const Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        (&raw mut (*this).value).write((*args).clone());
    }
}
impl std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Vec<libc::c_char>>) {
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        (&raw mut (*this).value).write((*args).clone());
    }
}
impl std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<Vec<libc::c_char>>) {
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        (&raw mut (*this).value).write(std::mem::replace((&mut (*args)), vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: Vec<libc::c_char>,
}
impl Upcast<std___cpp2rust_hash_link>
    for std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    ) -> *mut std___cpp2rust_hash_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_link)
    }
}
impl Downcast<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_hash_link { unsafe fn downcast(__p: *mut std___cpp2rust_hash_link ) -> *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  { (derived_ptr!(__p, std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) } }
impl std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).code).write((*_a0).code);
        (&raw mut (*this).value).write(std::mem::replace((&mut (*_a0).value), vec![0]));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) { let args = (args.as_ptr() as *const (Vec<libc::c_char>, i32) ); (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); Constructor::construct((&raw mut (*this).value), ((args ).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<(Vec<libc::c_char>, i32) >, ) { let args = (args.as_ptr() as *mut (Vec<libc::c_char>, i32) ); (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); Constructor::construct((&raw mut (*this).value), ((args ).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(Vec<libc::c_char>, i32) >, ) { let args = (args.as_ptr() as *mut (Vec<libc::c_char>, i32) ); (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); Constructor::construct((&raw mut (*this).value), ((args ).bind_rvalue(),)) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__
{
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: (Vec<libc::c_char>, i32),
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { unsafe fn upcast(__p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) -> *mut std___cpp2rust_hash_link  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_link ) } }
impl Downcast<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__> for std___cpp2rust_hash_link { unsafe fn downcast(__p: *mut std___cpp2rust_hash_link ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  { (derived_ptr!(__p, std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) } }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); (&raw mut (*this).code).write(( * _a0 ) . code ); Constructor::construct((&raw mut (*this).value), ((& mut ( * _a0 ) . value ).bind_rvalue(),)) ;
} }
pub unsafe fn __cpp2rust_next_bucket_count_20(mut n: usize) -> usize {
    if ((n) < (14_usize)) {
        return ((*libcc2rs::LazyStatic::get(&raw mut small_21))[(n)] as usize);
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div((::std::mem::size_of::<u32>() as usize));
    let mut first: usize = 0_usize;
    'loop_: while ((count) > (0_usize)) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if (((*libcc2rs::LazyStatic::get(&raw mut primes_22))[((first).wrapping_add(half))]
            as usize)
            < (n))
        {
            first = (first).wrapping_add((half).wrapping_add(1_usize));
            count = (count).wrapping_sub((half).wrapping_add(1_usize));
        } else {
            count = half;
        }
    }
    return if ((first)
        < ((::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div((::std::mem::size_of::<u32>() as usize))))
    {
        ((*libcc2rs::LazyStatic::get(&raw mut primes_22))[(first)] as usize)
    } else {
        ((n) | (1_usize))
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_
{
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Vec<libc::c_char> >> { let this = (this.as_ptr() as *const std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ ); return LvalueRef ::bind ( & ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . value ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ ); ( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ ); let mut old : std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ( * this ) ;
;
;
( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *const Vec<libc::c_char> ; type Reference = LvalueRef<Const<Vec<libc::c_char> >>; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { fn default() -> Self { unsafe { std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { __link_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_
{
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Vec<libc::c_char>, i32) > { let this = (this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (Vec<libc::c_char>, i32) { let this = (this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ ); return ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . value as *mut (Vec<libc::c_char>, i32) ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ ); ( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ ); let mut old : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = ( * this ) ;
;
;
( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = *mut (Vec<libc::c_char>, i32) ; type Reference = LvalueRef<(Vec<libc::c_char>, i32) >; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn default() -> Self { unsafe { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { __link_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_
{
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *const (Vec<libc::c_char>, i32) { let this = (this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ ); return ( ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . value as *mut (Vec<libc::c_char>, i32) ) ) .cast_const() ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = *const (Vec<libc::c_char>, i32) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, i32) >>; type IteratorCategory = ForwardIteratorTag ; }
pub unsafe fn operator_eq_23(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ );
    let b = (b.as_ptr() as *const std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ );
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_24(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ );
    return (((*a).__link_) == ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: Hash,
    equal_: std_equal_to_void_,
    allocator_: CxxAllocator<Vec<libc::c_char>>,
}
impl std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { pub unsafe fn constructor_9(this: *mut Self, values: ParameterObject<CxxInitializerList<Vec<libc::c_char>> >, mut buckets: usize , hash: LvalueRef<Const<Hash >>, equal: LvalueRef<Const<std_equal_to_void_ >>, allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>> >>, ) { let values = (values.as_ptr() as *mut CxxInitializerList<Vec<libc::c_char>> ); let hash = (hash.as_ptr() as *const Hash ); let equal = (equal.as_ptr() as *const std_equal_to_void_ ); let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>> ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * hash ) ); (&raw mut (*this).equal_).write(( * equal ) ); (&raw mut (*this).allocator_).write(Default::default() ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
( { let _first: *const Vec<libc::c_char>  = (( * values ) ).begin() ; let _last: *const Vec<libc::c_char>  = (( * values ) ).end() ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__insert_all_78_const_class_std_basic_string_char__ptr ( LvalueRef::bind(this ) , _first , _last , buckets , ) } ) ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_11 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . head_ = (Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__destroy ( LvalueRef::bind(this ) , ) ;
( { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn insert_35 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_, bool) , value: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let value = (value.as_ptr() as *const Vec<libc::c_char> ); { let mut code : usize = Hash :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , basic_string_convert_1 ( LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) , ) ;
;
;
{ let mut node : *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__find_88_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , code , ) ;
;
;
if ! ( node ).is_null() { __return .write ( (({ let mut __v: std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ), (false )) ) ;
return ;
;
} } __return .write ( ((( { let _node: *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__new_75_const_class_std_basic_string_char__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__attach ( LvalueRef::bind(this ) , _node , code , ) } ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); __cpp2rust_delete_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); if ( { let _a: *const CxxAllocator<Vec<libc::c_char>>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_13 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_2: std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & position ; temporary!(__tmp_2 = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_23 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_2 ) , ) } ) ) } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_, bool)  = ZeroInitialization::zero_init(); ( { let _node: *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__new_75_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const Vec<libc::c_char> ) )  as *mut Vec<libc::c_char>) ) ) , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __v , _node , ) } ) ;
} ;
} std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *const std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *const std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let mut count : usize = __cpp2rust_next_bucket_count_20 ( n , ) ;
;
;
if ( ( n ) != ( 0_usize ) ) { ( * this ) . next_resize_ = ( ( ( ( ( count as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); if ( ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( ( * this ) . size_ ) . wrapping_add ( n ) ;
;
;
if ( ( ( ( * this ) . next_resize_ ) == ( 0_usize ) ) ) && ( ( ( size ) < ( 11_usize ) ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( ( size as f64 ) ) / ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ;
;
;
if ( ( needed ) >= ( ( ( * this ) . bucket_count_ as f64 ) ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( ( count ) < ( ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ) ) { count = ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ;
} ( { let _count: usize  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__rehash ( LvalueRef::bind(this ) , _count , ) } ) ;
} else { ( * this ) . next_resize_ = ( ( ( ( ( ( * this ) . bucket_count_ as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
( { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__link_first ( LvalueRef::bind(this ) , (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) , _bucket , ) } ) ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); if ! ( ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_, bool) , mut node : *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let mut code : usize = Hash :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , basic_string_convert_1 ( LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__find_88_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( (({ let mut __v: std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(&raw mut __v, (base_ptr!(found , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ), (false )) ) ;
return ;
;
} } __return .write ( ((std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__attach ( LvalueRef::bind(this ) , node , code , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); if ( ( ( count ) != ( ( * this ) . bucket_count_ ) ) ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..count ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( ( i ) < ( count ) ) { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__new_75_class_std_basic_string_char__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . code ;
( * last ) . next = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , (base_ptr!(node , __base) as *const std___cpp2rust_hash_link ) , ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} pub unsafe fn find_58_class_std_basic_string_view_char__struct_Hash_struct_std_equal_to_void__void_struct_std___is_transparent ( this: LvalueRef<Self> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let key = (key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ); return { let mut __v: std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(&raw mut __v, (base_ptr!(( { let _key: *const std_basic_string_view_char__std_char_traits_char__  = key ; let _code: usize  = Hash :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , ( * key ) , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__find_88_class_std_basic_string_view_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( _key ) , _code , ) } ) , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} pub unsafe fn contains_60_class_std_basic_string_view_char__struct_Hash_struct_std_equal_to_void__void_struct_std___is_transparent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> bool { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let key = (key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ); return ! ( ( ( { let _key: *const std_basic_string_view_char__std_char_traits_char__  = key ; let _code: usize  = Hash :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , ( * key ) , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__find_88_class_std_basic_string_view_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( _key ) , _code , ) } ) ).is_null() ) ;
} pub unsafe fn count_61_chararr2arr_struct_Hash_struct_std_equal_to_void__void_struct_std___is_transparent ( this: LvalueRef<Const<Self>> , key : *const [ libc::c_char ; 2] , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); return std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__count_87_chararr2arr ( LvalueRef::bind(this ) , key , ) ;
} unsafe fn __new_75_const_class_std_basic_string_char__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let args = (args.as_ptr() as *const Vec<libc::c_char> ); return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_class_std_basic_string_char__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let args = (args.as_ptr() as *mut Vec<libc::c_char> ); return __cpp2rust_new_node_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let args = (args.as_ptr() as *mut Vec<libc::c_char> ); return __cpp2rust_new_node_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __insert_all_78_const_class_std_basic_string_char__ptr ( this: LvalueRef<Self> , mut first : *const Vec<libc::c_char> , mut last : *const Vec<libc::c_char> , mut buckets : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); { } ( { let _count: usize  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__reset ( LvalueRef::bind(this ) , _count , ) } ) ;
'loop_: while ( ( first ) != ( last ) ) { { let mut __v: (std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_, bool)  = ZeroInitialization::zero_init(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::insert_35 ( LvalueRef::bind(this ) , &raw mut __v , LvalueRef ::bind ( & ( * first ) ) , ) ;
} ;
first .prefix_inc() ;
} } unsafe fn __count_87_chararr2arr ( this: LvalueRef<Const<Self>> , key : *const [ libc::c_char ; 2] , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let mut link : *mut std___cpp2rust_hash_link = (base_ptr!(( { let _key: *const [ libc::c_char ; 2]  = key ; let _code: usize  = Hash :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __v, ( * key ) .as_ptr() ) ;
__v } , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__find_88_chararr2arr ( LvalueRef::bind(this ) , _key , _code , ) } ) , __base) as *mut std___cpp2rust_hash_link ) ;
;
;
let mut count : usize = 0_usize ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( std_equal_to_void_ :: operator_call_1_const_char__ref_arr2arr_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , key , LvalueRef ::bind ( ((std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) { count .prefix_inc() ;
link = ( * link ) . next ;
} return count ;
} unsafe fn __find_88_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket ) ) ) { let mut node : *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ = (derived_ptr!(link , std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ;
;
;
if ( ( ( ( * node ) . code ) == ( code ) ) ) && ( std_equal_to_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} unsafe fn __find_88_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let key = (key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ); let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket ) ) ) { let mut node : *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ = (derived_ptr!(link , std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ;
;
;
if ( ( ( ( * node ) . code ) == ( code ) ) ) && ( std_equal_to_void_ :: operator_call_1_const_class_std_basic_string_view_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} unsafe fn __find_88_chararr2arr ( this: LvalueRef<Const<Self>> , key : *const [ libc::c_char ; 2] , mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket ) ) ) { let mut node : *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ = (derived_ptr!(link , std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ;
;
;
if ( ( ( ( * node ) . code ) == ( code ) ) ) && ( std_equal_to_void_ :: operator_call_1_const_char__ref_arr2arr_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , key , LvalueRef ::bind ( ((std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__destroy ( LvalueRef::bind(this ) , ) ;
( * this ) . hash_ = ( * other ) . hash_ ;
( * this ) . equal_ = ( * other ) . equal_ ;
( { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_19 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<Vec<libc::c_char>>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_15 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_17 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: Hash,
    equal_: std_equal_to_void_,
    allocator_: CxxAllocator<(Vec<libc::c_char>, i32)>,
}
impl std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { pub unsafe fn constructor_9(this: *mut Self, values: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, i32)> >, mut buckets: usize , hash: LvalueRef<Const<Hash >>, equal: LvalueRef<Const<std_equal_to_void_ >>, allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)> >>, ) { let values = (values.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, i32)> ); let hash = (hash.as_ptr() as *const Hash ); let equal = (equal.as_ptr() as *const std_equal_to_void_ ); let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)> ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * hash ) ); (&raw mut (*this).equal_).write(( * equal ) ); (&raw mut (*this).allocator_).write(Default::default() ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
( { let _first: *const (Vec<libc::c_char>, i32)  = (( * values ) ).begin() ; let _last: *const (Vec<libc::c_char>, i32)  = (( * values ) ).end() ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__insert_all_78_const_struct_std_pair_const_class_std_basic_string_char___int__ptr ( LvalueRef::bind(this ) , _first , _last , buckets , ) } ) ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_10 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . head_ = (Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
( { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn insert_35 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_, bool) , value: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let value = (value.as_ptr() as *const (Vec<libc::c_char>, i32) ); { let mut code : usize = Hash :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , basic_string_convert_1 ( LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) , ) ;
;
;
{ let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__find_88_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , code , ) ;
;
;
if ! ( node ).is_null() { __return .write ( (({ let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ), (false )) ) ;
return ;
;
} } __return .write ( ((( { let _node: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__attach ( LvalueRef::bind(this ) , _node , code , ) } ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); __cpp2rust_delete_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); if ( { let _a: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_12 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_3: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = & position ; temporary!(__tmp_3 = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_24 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_3 ) , ) } ) ) } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_, bool)  = ZeroInitialization::zero_init(); ( { let _node: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_75_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i32) ) ) ) , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __v , _node , ) } ) ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let mut count : usize = __cpp2rust_next_bucket_count_20 ( n , ) ;
;
;
if ( ( n ) != ( 0_usize ) ) { ( * this ) . next_resize_ = ( ( ( ( ( count as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); if ( ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( ( * this ) . size_ ) . wrapping_add ( n ) ;
;
;
if ( ( ( ( * this ) . next_resize_ ) == ( 0_usize ) ) ) && ( ( ( size ) < ( 11_usize ) ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( ( size as f64 ) ) / ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ;
;
;
if ( ( needed ) >= ( ( ( * this ) . bucket_count_ as f64 ) ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( ( count ) < ( ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ) ) { count = ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ;
} ( { let _count: usize  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__rehash ( LvalueRef::bind(this ) , _count , ) } ) ;
} else { ( * this ) . next_resize_ = ( ( ( ( ( ( * this ) . bucket_count_ as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
( { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__link_first ( LvalueRef::bind(this ) , (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) , _bucket , ) } ) ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); if ! ( ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_, bool) , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let mut code : usize = Hash :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , basic_string_convert_1 ( LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__find_88_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( (({ let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, (base_ptr!(found , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ), (false )) ) ;
return ;
;
} } __return .write ( ((std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__attach ( LvalueRef::bind(this ) , node , code , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); if ( ( ( count ) != ( ( * this ) . bucket_count_ ) ) ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..count ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( ( i ) < ( count ) ) { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_75_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . code ;
( * last ) . next = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , (base_ptr!(node , __base) as *const std___cpp2rust_hash_link ) , ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} pub unsafe fn find_58_class_std_basic_string_view_char__struct_Hash_struct_std_equal_to_void__void_struct_std___is_transparent ( this: LvalueRef<Self> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let key = (key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, (base_ptr!(( { let _key: *const std_basic_string_view_char__std_char_traits_char__  = key ; let _code: usize  = Hash :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , ( * key ) , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__find_88_class_std_basic_string_view_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( _key ) , _code , ) } ) , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} pub unsafe fn find_59_class_std_basic_string_view_char__struct_Hash_struct_std_equal_to_void__void_struct_std___is_transparent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let key = (key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_::constructor_2(&raw mut __v, (base_ptr!(( { let _key: *const std_basic_string_view_char__std_char_traits_char__  = key ; let _code: usize  = Hash :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , ( * key ) , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__find_88_class_std_basic_string_view_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( _key ) , _code , ) } ) , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} pub unsafe fn count_61_class_std_basic_string_view_char__struct_Hash_struct_std_equal_to_void__void_struct_std___is_transparent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let key = (key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ); return std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__count_87_class_std_basic_string_view_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let args = (args.as_ptr() as *const (Vec<libc::c_char>, i32) ); return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Vec<libc::c_char>, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let args = (args.as_ptr() as *mut (Vec<libc::c_char>, i32) ); return __cpp2rust_new_node_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_class_std_basic_string_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let args = (args.as_ptr() as *mut (Vec<libc::c_char>, i32) ); return __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __insert_all_78_const_struct_std_pair_const_class_std_basic_string_char___int__ptr ( this: LvalueRef<Self> , mut first : *const (Vec<libc::c_char>, i32) , mut last : *const (Vec<libc::c_char>, i32) , mut buckets : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); { } ( { let _count: usize  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this ) , _count , ) } ) ;
'loop_: while ( ( first ) != ( last ) ) { { let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_, bool)  = ZeroInitialization::zero_init(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::insert_35 ( LvalueRef::bind(this ) , &raw mut __v , LvalueRef ::bind ( & ( * first ) ) , ) ;
} ;
first .prefix_inc() ;
} } unsafe fn __count_87_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let key = (key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ); let mut link : *mut std___cpp2rust_hash_link = (base_ptr!(( { let _key: *const std_basic_string_view_char__std_char_traits_char__  = key ; let _code: usize  = Hash :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , ( * key ) , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__find_88_class_std_basic_string_view_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( _key ) , _code , ) } ) , __base) as *mut std___cpp2rust_hash_link ) ;
;
;
let mut count : usize = 0_usize ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( std_equal_to_void_ :: operator_call_1_const_class_std_basic_string_view_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) { count .prefix_inc() ;
link = ( * link ) . next ;
} return count ;
} unsafe fn __find_88_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket ) ) ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ = (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ;
;
;
if ( ( ( ( * node ) . code ) == ( code ) ) ) && ( std_equal_to_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} unsafe fn __find_88_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let key = (key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ); let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket ) ) ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ = (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ;
;
;
if ( ( ( ( * node ) . code ) == ( code ) ) ) && ( std_equal_to_void_ :: operator_call_1_const_class_std_basic_string_view_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
( * this ) . hash_ = ( * other ) . hash_ ;
( * this ) . equal_ = ( * other ) . equal_ ;
( { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_18 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_14 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_16 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: Hash,
    equal_: std_equal_to_void_,
    allocator_: CxxAllocator<(Vec<libc::c_char>, i32)>,
}
impl std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ { pub unsafe fn constructor_9(this: *mut Self, values: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, i32)> >, mut buckets: usize , hash: LvalueRef<Const<Hash >>, equal: LvalueRef<Const<std_equal_to_void_ >>, allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)> >>, ) { let values = (values.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, i32)> ); let hash = (hash.as_ptr() as *const Hash ); let equal = (equal.as_ptr() as *const std_equal_to_void_ ); let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)> ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * hash ) ); (&raw mut (*this).equal_).write(( * equal ) ); (&raw mut (*this).allocator_).write(Default::default() ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
( { let _first: *const (Vec<libc::c_char>, i32)  = (( * values ) ).begin() ; let _last: *const (Vec<libc::c_char>, i32)  = (( * values ) ).end() ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__insert_all_78_const_struct_std_pair_const_class_std_basic_string_char___int__ptr ( LvalueRef::bind(this ) , _first , _last , buckets , ) } ) ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_10 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . head_ = (Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__destroy ( LvalueRef::bind(this ) , ) ;
( { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn insert_35 ( this: LvalueRef<Self> , value: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); let value = (value.as_ptr() as *const (Vec<libc::c_char>, i32) ); { return ( { let _node: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__insert_node ( LvalueRef::bind(this ) , _node , ) } ) ;
} panic!("ub: non-void function does not return a value") } unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); __cpp2rust_delete_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); if ( { let _a: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_12 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_4: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = & position ; temporary!(__tmp_4 = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_24 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_4 ) , ) } ) ) } { 'for_body: { ( { let _node: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__new_75_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i32) ) ) ) , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__insert_node ( LvalueRef::bind(this ) , _node , ) } ) ;
} std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); let mut count : usize = __cpp2rust_next_bucket_count_20 ( n , ) ;
;
;
if ( ( n ) != ( 0_usize ) ) { ( * this ) . next_resize_ = ( ( ( ( ( count as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); if ( ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( ( * this ) . size_ ) . wrapping_add ( n ) ;
;
;
if ( ( ( ( * this ) . next_resize_ ) == ( 0_usize ) ) ) && ( ( ( size ) < ( 11_usize ) ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( ( size as f64 ) ) / ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ;
;
;
if ( ( needed ) >= ( ( ( * this ) . bucket_count_ as f64 ) ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( ( count ) < ( ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ) ) { count = ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ;
} ( { let _count: usize  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__rehash ( LvalueRef::bind(this ) , _count , ) } ) ;
} else { ( * this ) . next_resize_ = ( ( ( ( ( ( * this ) . bucket_count_ as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); { let mut after : bool = ( ! ( true ) ) && ( ( ( ( * this ) . size_ ) <= ( 20_usize ) ) ) ;
;
;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
let mut previous : *mut std___cpp2rust_hash_link = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__before ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , code , ) ;
;
;
if ( previous ).is_null() { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__link_first ( LvalueRef::bind(this ) , (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) , bucket , ) ;
} else { if after { previous = ( * previous ) . next ;
} ( * node ) . __base . next = ( * previous ) . next ;
( * previous ) . next = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
if ( ! ( ( ( * node ) . __base . next ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * node ) . __base . next ) .cast_const() , ) ) != ( bucket ) ) ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * node ) . __base . next ) .cast_const() , ) ) as isize ) ) = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
} } } ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} unsafe fn __before ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, mut code : usize , ) -> *mut std___cpp2rust_hash_link { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
let mut previous : *mut std___cpp2rust_hash_link = ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ;
;
;
if ( previous ).is_null() { return std::ptr::null_mut() ;
} 'loop_: while ( ! ( ( ( * previous ) . next ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__bucket ( LvalueRef::bind(this ) , ( ( * previous ) . next ) .cast_const() , ) ) == ( bucket ) ) ) { if ( ( ( ( * (derived_ptr!(( * previous ) . next , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . code ) == ( code ) ) ) && ( std_equal_to_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__key ( ( ( * previous ) . next ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) { return previous ;
} previous = ( * previous ) . next ;
} return std::ptr::null_mut() ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); if ! ( ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); let mut code : usize = Hash :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , basic_string_convert_1 ( LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) , ) ;
;
;
{ return std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__attach ( LvalueRef::bind(this ) , node , code , ) ;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
if ( ! ( false ) ) && ( ! ( ( previous ).is_null() ) ) && ( ( ( previous_bucket ) == ( bucket ) ) ) { ( * link ) . next = ( * previous ) . next ;
( * previous ) . next = link ;
if ( ! ( ( ( * link ) . next ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) != ( bucket ) ) ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} } else { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); if ( ( ( count ) != ( ( * this ) . bucket_count_ ) ) ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..count ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( ( i ) < ( count ) ) { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__new_75_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . code ;
( * last ) . next = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , (base_ptr!(node , __base) as *const std___cpp2rust_hash_link ) , ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} pub unsafe fn count_61_class_std_basic_string_view_char__struct_Hash_struct_std_equal_to_void__void_struct_std___is_transparent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); let key = (key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ); return std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__count_87_class_std_basic_string_view_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
} pub unsafe fn equal_range_62_class_std_basic_string_view_char__struct_Hash_struct_std_equal_to_void__void_struct_std___is_transparent ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_, std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_) , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); let key = (key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ); let mut first : *mut std___cpp2rust_hash_link = (base_ptr!(( { let _key: *const std_basic_string_view_char__std_char_traits_char__  = key ; let _code: usize  = Hash :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , ( * key ) , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__find_88_class_std_basic_string_view_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( _key ) , _code , ) } ) , __base) as *mut std___cpp2rust_hash_link ) ;
;
;
__return .write ( (({ let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, first ) ;
__v } ), ({ let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__after_equal_89_class_std_basic_string_view_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , first , ) ) ;
__v } )) ) ;
return ;
;
} unsafe fn __new_75_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); let args = (args.as_ptr() as *const (Vec<libc::c_char>, i32) ); return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Vec<libc::c_char>, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); let args = (args.as_ptr() as *mut (Vec<libc::c_char>, i32) ); return __cpp2rust_new_node_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_class_std_basic_string_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); let args = (args.as_ptr() as *mut (Vec<libc::c_char>, i32) ); return __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __insert_all_78_const_struct_std_pair_const_class_std_basic_string_char___int__ptr ( this: LvalueRef<Self> , mut first : *const (Vec<libc::c_char>, i32) , mut last : *const (Vec<libc::c_char>, i32) , mut buckets : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); { let mut count : usize = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__distance_84_const_struct_std_pair_const_class_std_basic_string_char___int__ptr ( first , last , ) ;
;
;
if ( ( buckets ) < ( count ) ) { buckets = count ;
} } ( { let _count: usize  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__reset ( LvalueRef::bind(this ) , _count , ) } ) ;
'loop_: while ( ( first ) != ( last ) ) { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::insert_35 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * first ) ) , ) ;
first .prefix_inc() ;
} } unsafe fn __distance_84_const_struct_std_pair_const_class_std_basic_string_char___int__ptr ( mut first : *const (Vec<libc::c_char>, i32) , mut last : *const (Vec<libc::c_char>, i32) , ) -> usize { { let mut count : usize = 0_usize ;
;
;
'loop_: while ( ( first ) != ( last ) ) { count .prefix_inc() ;
first .prefix_inc() ;
} return count ;
} panic!("ub: non-void function does not return a value") } unsafe fn __count_87_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); let key = (key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ); let mut link : *mut std___cpp2rust_hash_link = (base_ptr!(( { let _key: *const std_basic_string_view_char__std_char_traits_char__  = key ; let _code: usize  = Hash :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , ( * key ) , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__find_88_class_std_basic_string_view_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( _key ) , _code , ) } ) , __base) as *mut std___cpp2rust_hash_link ) ;
;
;
let mut count : usize = 0_usize ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( std_equal_to_void_ :: operator_call_1_const_class_std_basic_string_view_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) { count .prefix_inc() ;
link = ( * link ) . next ;
} return count ;
} unsafe fn __find_88_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); let key = (key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ); let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket ) ) ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ = (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ;
;
;
if ( ( ( ( * node ) . code ) == ( code ) ) ) && ( std_equal_to_void_ :: operator_call_1_const_class_std_basic_string_view_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} unsafe fn __after_equal_89_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, mut link : *mut std___cpp2rust_hash_link , ) -> *mut std___cpp2rust_hash_link { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); let key = (key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ); 'loop_: while ( ! ( ( link ).is_null() ) ) && ( std_equal_to_void_ :: operator_call_1_const_class_std_basic_string_view_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) { link = ( * link ) . next ;
} return link ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__destroy ( LvalueRef::bind(this ) , ) ;
( * this ) . hash_ = ( * other ) . hash_ ;
( * this ) . equal_ = ( * other ) . equal_ ;
( { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_18 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_14 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_16 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut small_21: libcc2rs::LazyStatic<[u32; 14]> = libcc2rs::LazyStatic::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_22: libcc2rs::LazyStatic<[u32; 239]> = libcc2rs::LazyStatic::new(|| unsafe {
    [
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
    ]
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub __base : std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ , }
impl Upcast<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_> for std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { unsafe fn upcast(__p: *mut std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ) -> *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ) } }
impl Downcast<std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___> for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ) -> *mut std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  { (derived_ptr!(__p, std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___, __base) as *mut std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ) } }
impl std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_13(this: *mut Self, __a0: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, i32)> >, mut __a1: usize , __a2: LvalueRef<Const<Hash >>, __a3: LvalueRef<Const<std_equal_to_void_ >>, __a4: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)> >>, ) { let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, i32)> ); let __a2 = (__a2.as_ptr() as *const Hash ); let __a3 = (__a3.as_ptr() as *const std_equal_to_void_ ); let __a4 = (__a4.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)> ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_9(&raw mut (*this).__base, ParameterObject::bind(__a0) , __a1 , LvalueRef::bind(__a2 ), LvalueRef::bind(__a3 ), LvalueRef::bind(__a4 )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub __base : std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ , }
impl Upcast<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_> for std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { unsafe fn upcast(__p: *mut std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ) -> *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ) } }
impl Downcast<std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___> for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ { unsafe fn downcast(__p: *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ ) -> *mut std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  { (derived_ptr!(__p, std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___, __base) as *mut std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ) } }
impl std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_13(this: *mut Self, __a0: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, i32)> >, mut __a1: usize , __a2: LvalueRef<Const<Hash >>, __a3: LvalueRef<Const<std_equal_to_void_ >>, __a4: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)> >>, ) { let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, i32)> ); let __a2 = (__a2.as_ptr() as *const Hash ); let __a3 = (__a3.as_ptr() as *const std_equal_to_void_ ); let __a4 = (__a4.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)> ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::constructor_9(&raw mut (*this).__base, ParameterObject::bind(__a0) , __a1 , LvalueRef::bind(__a2 ), LvalueRef::bind(__a3 ), LvalueRef::bind(__a4 )) ;
} }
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
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    data_: *const libc::c_char,
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const libc::c_char, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn constructor_4(this: *mut Self, mut chars: *const libc::c_char) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_)
            .write(std_basic_string_view_char__std_char_traits_char__::__length(chars));
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return (*this).data_;
    }
    pub unsafe fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if ({
                        let _a: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        char_traits_lt_26(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }) {
                        return -1_i32;
                    }
                    if ({
                        let _a: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_26(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }) {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if (((*this).size_) < (other.size_)) {
            -1_i32
        } else {
            if (((*this).size_) > (other.size_)) {
                1
            } else {
                0
            }
        };
    }
    unsafe fn __length(mut chars: *const libc::c_char) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_5: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_5 = (0 as libc::c_char));
                char_traits_eq_27(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_5),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
pub unsafe fn operator_eq_0(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return ((std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const a,
    ))) == (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const b,
    )))) && ((std_basic_string_view_char__std_char_traits_char__::compare_29(
        LvalueRef::bind(&raw const a),
        b,
    )) == (0));
}
pub unsafe fn operator_literal_sv_28(
    mut chars: *const libc::c_char,
    mut n: usize,
) -> std_basic_string_view_char__std_char_traits_char__ {
    return {
        let mut __v: std_basic_string_view_char__std_char_traits_char__ =
            ZeroInitialization::zero_init();
        std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, chars, n);
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub __base : std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , }
impl Upcast<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_> for std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn upcast(__p: *mut std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ) -> *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ) } }
impl Downcast<std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ) -> *mut std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  { (derived_ptr!(__p, std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *mut std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ) } }
impl std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) { let _a0 = (_a0.as_ptr() as *const std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let _a0 = (_a0.as_ptr() as *mut std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_13(this: *mut Self, __a0: ParameterObject<CxxInitializerList<Vec<libc::c_char>> >, mut __a1: usize , __a2: LvalueRef<Const<Hash >>, __a3: LvalueRef<Const<std_equal_to_void_ >>, __a4: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>> >>, ) { let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<Vec<libc::c_char>> ); let __a2 = (__a2.as_ptr() as *const Hash ); let __a3 = (__a3.as_ptr() as *const std_equal_to_void_ ); let __a4 = (__a4.as_ptr() as *const CxxAllocator<Vec<libc::c_char>> ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_9(&raw mut (*this).__base, ParameterObject::bind(__a0) , __a1 , LvalueRef::bind(__a2 ), LvalueRef::bind(__a3 ), LvalueRef::bind(__a4 )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Hash {
    __empty: u8,
}
impl Hash {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut s: std_basic_string_view_char__std_char_traits_char__,
    ) -> usize {
        let this = (this.as_ptr() as *const Hash);
        return {
            temporary!(__tmp_6: std_hash_std_basic_string_view_char__std_char_traits_char___ = ZeroInitialization::zero_init());
            std_hash_std_basic_string_view_char__std_char_traits_char___::operator_call(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_6 =
                            <std_hash_std_basic_string_view_char__std_char_traits_char___>::default(
                            )
                    ))),
                ),
                LvalueRef::bind(&s),
            )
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
    object!(words, (std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ), |words| { temporary!(__tmp_8: [ Vec<libc::c_char> ; 2] = ZeroInitialization::zero_init());temporary!(__tmp_7: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_9: Hash = ZeroInitialization::zero_init());temporary!(__tmp_10: std_equal_to_void_ = ZeroInitialization::zero_init());temporary!(__tmp_11: CxxAllocator<Vec<libc::c_char>> = ZeroInitialization::zero_init());std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_13(words, ParameterObject::bind(temporary!(__tmp_7 = CxxInitializerList::new(((temporary!(__tmp_8 = [ std::slice::from_raw_parts((c"a" .as_ptr() ), (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , std::slice::from_raw_parts((c"bc" .as_ptr() ), (0..).take_while(|&i| *(c"bc" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , ] )  as *const Vec<libc::c_char> )), 2) )) , 0_usize , LvalueRef::bind(temporary!(__tmp_9 = <Hash >::default() ) ), LvalueRef::bind(temporary!(__tmp_10 = <std_equal_to_void_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_11 = CxxAllocator::zero_init() ) ))  });
    {
        temporary!(__tmp_16: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        temporary!(__tmp_17: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        temporary!(__tmp_19: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        temporary!(__tmp_18: std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_20: std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());
        {
            match ((match ((match (({
                let mut __tmp_15 = {
                    ({
                        temporary!(__tmp_16 = operator_literal_sv_28(c"bc".as_ptr(), 2_usize,));
                        std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::contains_60_class_std_basic_string_view_char__struct_Hash_struct_std_equal_to_void__void_struct_std___is_transparent ( LvalueRef::bind(&raw const words . __base ) , LvalueRef ::bind ( & mut __tmp_16 ) , )
                    })
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_15));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_14,) => {
                    (( * __tmp_14 ) ).put((( { temporary!(__tmp_17 = operator_literal_sv_28 ( c"c" .as_ptr() , 1_usize , ) ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::contains_60_class_std_basic_string_view_char__struct_Hash_struct_std_equal_to_void__void_struct_std___is_transparent ( LvalueRef::bind(&raw const words . __base ) , LvalueRef ::bind ( & mut __tmp_17 ) , ) } ) ));
                    &raw mut (*__tmp_14)
                }
            } as *mut Stream),)
            {
                (__tmp_13,) => {
                    (( * __tmp_13 ) ).put((( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::count_61_chararr2arr_struct_Hash_struct_std_equal_to_void__void_struct_std___is_transparent ( LvalueRef::bind(&raw const words . __base ) , & std::mem::transmute(*b"a\0") , ) as u64 ) ));
                    &raw mut (*__tmp_13)
                }
            } as *mut Stream),)
            {
                (__tmp_12,) => {
                    (( * __tmp_12 ) ).put((( ( { temporary!(__tmp_18 = ( { temporary!(__tmp_19 = operator_literal_sv_28 ( c"d" .as_ptr() , 1_usize , ) ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::find_58_class_std_basic_string_view_char__struct_Hash_struct_std_equal_to_void__void_struct_std___is_transparent ( LvalueRef::bind(&raw mut words . __base ) , LvalueRef ::bind ( & mut __tmp_19 ) , ) } ) ); temporary!(__tmp_20 = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____Hash__std_equal_to_void___std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::end_24 ( LvalueRef::bind(&raw mut words . __base ) , ) ); operator_eq_23 ( LvalueRef ::bind ( & mut __tmp_18 ) , LvalueRef ::bind ( & mut __tmp_20 ) , ) } ) ) ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    object!(map, (std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ), |map| { temporary!(__tmp_22: [ (Vec<libc::c_char>, i32) ; 1] = ZeroInitialization::zero_init());temporary!(__tmp_21: CxxInitializerList<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());temporary!(__tmp_23: Hash = ZeroInitialization::zero_init());temporary!(__tmp_24: std_equal_to_void_ = ZeroInitialization::zero_init());temporary!(__tmp_25: CxxAllocator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_13(map, ParameterObject::bind(temporary!(__tmp_21 = CxxInitializerList::new(((temporary!(__tmp_22 = [ ((std::slice::from_raw_parts((c"x" .as_ptr() ), (0..).take_while(|&i| *(c"x" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ), (1 )) , ] )  as *const (Vec<libc::c_char>, i32) )), 1) )) , 0_usize , LvalueRef::bind(temporary!(__tmp_23 = <Hash >::default() ) ), LvalueRef::bind(temporary!(__tmp_24 = <std_equal_to_void_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_25 = CxxAllocator::zero_init() ) ))  });
    {
        temporary!(__tmp_27: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        temporary!(__tmp_26: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = ZeroInitialization::zero_init());
        (( * std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_26 = ( { temporary!(__tmp_27 = operator_literal_sv_28 ( c"x" .as_ptr() , 1_usize , ) ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::find_58_class_std_basic_string_view_char__struct_Hash_struct_std_equal_to_void__void_struct_std___is_transparent ( LvalueRef::bind(&raw mut map . __base ) , LvalueRef ::bind ( & mut __tmp_27 ) , ) } ) ) ) ) ) , ) ) ).1 = 5
    };
    let same : *const std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ = & map ;
    {
        temporary!(__tmp_31: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        temporary!(__tmp_30: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_32: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        {
            match (({
                let mut __tmp_29 = {
                    (( * std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_30 = ( { temporary!(__tmp_31 = operator_literal_sv_28 ( c"x" .as_ptr() , 1_usize , ) ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::find_59_class_std_basic_string_view_char__struct_Hash_struct_std_equal_to_void__void_struct_std___is_transparent ( LvalueRef::bind(&raw const ( * same ) . __base ) , LvalueRef ::bind ( & mut __tmp_31 ) , ) } ) ) ) ) ) , ) ) ).1
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_29));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_28,) => {
                    (( * __tmp_28 ) ).put((( ( { temporary!(__tmp_32 = operator_literal_sv_28 ( c"y" .as_ptr() , 1_usize , ) ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::count_61_class_std_basic_string_view_char__struct_Hash_struct_std_equal_to_void__void_struct_std___is_transparent ( LvalueRef::bind(&raw const ( * same ) . __base ) , LvalueRef ::bind ( & mut __tmp_32 ) , ) } ) as u64 ) ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    object!(many, (std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ), |many| { temporary!(__tmp_34: [ (Vec<libc::c_char>, i32) ; 3] = ZeroInitialization::zero_init());temporary!(__tmp_33: CxxInitializerList<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());temporary!(__tmp_35: Hash = ZeroInitialization::zero_init());temporary!(__tmp_36: std_equal_to_void_ = ZeroInitialization::zero_init());temporary!(__tmp_37: CxxAllocator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_13(many, ParameterObject::bind(temporary!(__tmp_33 = CxxInitializerList::new(((temporary!(__tmp_34 = [ ((std::slice::from_raw_parts((c"k" .as_ptr() ), (0..).take_while(|&i| *(c"k" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ), (1 )) , ((std::slice::from_raw_parts((c"k" .as_ptr() ), (0..).take_while(|&i| *(c"k" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ), (2 )) , ((std::slice::from_raw_parts((c"l" .as_ptr() ), (0..).take_while(|&i| *(c"l" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ), (4 )) , ] )  as *const (Vec<libc::c_char>, i32) )), 3) )) , 0_usize , LvalueRef::bind(temporary!(__tmp_35 = <Hash >::default() ) ), LvalueRef::bind(temporary!(__tmp_36 = <std_equal_to_void_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_37 = CxxAllocator::zero_init() ) ))  });
    let mut sum: i32 = 0;
    object!(__decomp_29, ((std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_, std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_) ), |__decomp_29| { temporary!(__tmp_38: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());( { temporary!(__tmp_38 = operator_literal_sv_28 ( c"k" .as_ptr() , 1_usize , ) ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::equal_range_62_class_std_basic_string_view_char__struct_Hash_struct_std_equal_to_void__void_struct_std___is_transparent ( LvalueRef::bind(&raw mut many . __base ) , __decomp_29 , LvalueRef ::bind ( & mut __tmp_38 ) , ) } )  });
    let first : *mut std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = &mut *(__decomp_29 ).get_mut::<0>() ;
    let last : *mut std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = &mut *(__decomp_29 ).get_mut::<1>() ;
    {
        let mut it : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = ( * first ) ;
        'loop_: while !({
            let _a: *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = & it ;
            operator_eq_24(LvalueRef::bind(_a), LvalueRef::bind(&(*last)))
        }) {
            'for_body: {
                sum += (( * std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_arrow ( LvalueRef::bind(&raw const it ) , ) ) ).1 ;
            }
            std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut it ) , ) ;
        }
    }
    {
        temporary!(__tmp_40: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        {
            match (({
                (*libcc2rs::cout_unsafe()).put((sum));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_39,) => {
                    (( * __tmp_39 ) ).put((( ( { temporary!(__tmp_40 = operator_literal_sv_28 ( c"k" .as_ptr() , 1_usize , ) ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::count_61_class_std_basic_string_view_char__struct_Hash_struct_std_equal_to_void__void_struct_std___is_transparent ( LvalueRef::bind(&raw const many . __base ) , LvalueRef ::bind ( & mut __tmp_40 ) , ) } ) as u64 ) ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    0
}
pub unsafe fn basic_string_convert_1(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
) -> std_basic_string_view_char__std_char_traits_char__ {
    let self_ = (self_.as_ptr() as *const Vec<libc::c_char>);
    return {
        let mut __v: std_basic_string_view_char__std_char_traits_char__ =
            ZeroInitialization::zero_init();
        std_basic_string_view_char__std_char_traits_char__::constructor_3(
            &raw mut __v,
            (*self_).as_ptr(),
            ((*self_).len() - 1),
        );
        __v
    };
}
pub unsafe fn char_traits_eq_27(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = (a.as_ptr() as *const libc::c_char);
    let b = (b.as_ptr() as *const libc::c_char);
    return (((*a) as i32) == ((*b) as i32));
}
pub unsafe fn char_traits_lt_26(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = (a.as_ptr() as *const libc::c_char);
    let b = (b.as_ptr() as *const libc::c_char);
    {
        return ((((*a) as u8) as i32) < (((*b) as u8) as i32));
    }
    panic!("ub: non-void function does not return a value")
}
impl Swappable for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type IndirectionResult = LvalueRef<Const<Vec<libc::c_char> >>; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<Const<Vec<libc::c_char> >> { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type IndirectionResult = LvalueRef<(Vec<libc::c_char>, i32) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Vec<libc::c_char>, i32) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i32) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for Hash {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_void_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
pub unsafe fn __cpp2rust_init_globals() {}
