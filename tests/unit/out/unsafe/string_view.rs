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
pub struct std_reverse_iterator_const_char_ptr_ {
    base_: *const libc::c_char,
}
impl std_reverse_iterator_const_char_ptr_ {
    pub unsafe fn constructor_2(this: *mut Self, mut base: *const libc::c_char) {
        (&raw mut (*this).base_).write(base);
    }
    pub unsafe fn base(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_reverse_iterator_const_char_ptr_);
        return (*this).base_;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<libc::c_char>> {
        let this = (this.as_ptr() as *const std_reverse_iterator_const_char_ptr_);
        let mut position: *const libc::c_char = (*this).base_;
        position.prefix_dec();
        return LvalueRef::bind(&(*position));
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_const_char_ptr_> {
        let this = (this.as_ptr() as *mut std_reverse_iterator_const_char_ptr_);
        (*this).base_.prefix_dec();
        return LvalueRef::bind(&mut (*this));
    }
}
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false__ { type DifferenceType = isize ; type ValueType = (std_basic_string_view_char__std_char_traits_char__, i32) ; type Pointer = *mut (std_basic_string_view_char__std_char_traits_char__, i32) ; type Reference = LvalueRef<(std_basic_string_view_char__std_char_traits_char__, i32) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true__ { type DifferenceType = isize ; type ValueType = (std_basic_string_view_char__std_char_traits_char__, i32) ; type Pointer = *const (std_basic_string_view_char__std_char_traits_char__, i32) ; type Reference = LvalueRef<Const<(std_basic_string_view_char__std_char_traits_char__, i32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub unsafe fn operator_ne_0(
    a: LvalueRef<Const<std_reverse_iterator_const_char_ptr_>>,
    b: LvalueRef<Const<std_reverse_iterator_const_char_ptr_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_reverse_iterator_const_char_ptr_);
    let b = (b.as_ptr() as *const std_reverse_iterator_const_char_ptr_);
    return ((std_reverse_iterator_const_char_ptr_::base(LvalueRef::bind(&raw const (*a))))
        != (std_reverse_iterator_const_char_ptr_::base(LvalueRef::bind(&raw const (*b)))));
}
pub unsafe fn operator_sub_1(
    a: LvalueRef<Const<std_reverse_iterator_const_char_ptr_>>,
    b: LvalueRef<Const<std_reverse_iterator_const_char_ptr_>>,
) -> isize {
    let a = (a.as_ptr() as *const std_reverse_iterator_const_char_ptr_);
    let b = (b.as_ptr() as *const std_reverse_iterator_const_char_ptr_);
    return (((std_reverse_iterator_const_char_ptr_::base(LvalueRef::bind(&raw const (*b)))
        as usize)
        .wrapping_sub(
            std_reverse_iterator_const_char_ptr_::base(LvalueRef::bind(&raw const (*a))) as usize,
        )
        .cast_signed()
        / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64 as isize);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_std_basic_string_view_char__std_char_traits_char___ {
    __empty: u8,
}
impl std_equal_to_std_basic_string_view_char__std_char_traits_char___ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
        b: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    ) -> bool {
        let this = (this.as_ptr()
            as *const std_equal_to_std_basic_string_view_char__std_char_traits_char___);
        let a = (a.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        let b = (b.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return ({
            let _a: std_basic_string_view_char__std_char_traits_char__ = (*a);
            operator_eq_2(_a, (*b))
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_basic_string_view_char__std_char_traits_char___ {
    __empty: u8,
}
impl std_less_std_basic_string_view_char__std_char_traits_char___ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
        b: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    ) -> bool {
        let this =
            (this.as_ptr() as *const std_less_std_basic_string_view_char__std_char_traits_char___);
        let a = (a.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        let b = (b.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return ({
            let _a: std_basic_string_view_char__std_char_traits_char__ = (*a);
            operator_lt_3(_a, (*b))
        });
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: u8,
}pub unsafe fn __cpp2rust_new_node_4 ( allocator: LvalueRef<Const<CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)> >>, args: LvalueRef<Const<(std_basic_string_view_char__std_char_traits_char__, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__{
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>);
    let args = (args.as_ptr() as *const (std_basic_string_view_char__std_char_traits_char__, i32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__::constructor_1_1(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_5 ( allocator: LvalueRef<Const<CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__{
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__::constructor_2_2(__p, ( * args_1 ) , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_6 ( allocator: LvalueRef<Const<CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__{
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__::constructor_2_1(__p, ( * args_1 ) , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_7 ( allocator: LvalueRef<Const<CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)> >>, args: RvalueRef<(std_basic_string_view_char__std_char_traits_char__, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__{
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>);
    let args = (args.as_ptr() as *mut (std_basic_string_view_char__std_char_traits_char__, i32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_8 ( allocator: LvalueRef<Const<CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)> >>, args: LvalueRef<(std_basic_string_view_char__std_char_traits_char__, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__{
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>);
    let args = (args.as_ptr() as *mut (std_basic_string_view_char__std_char_traits_char__, i32));
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__::constructor_1_2(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_9 ( allocator: LvalueRef<Const<CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)> >>, args: RvalueRef<(std_basic_string_view_char__std_char_traits_char__, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__{
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>);
    let args = (args.as_ptr() as *mut (std_basic_string_view_char__std_char_traits_char__, i32));
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_10(
    allocator: LvalueRef<
        Const<CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>>,
    >,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__,
) {
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_11(
    allocator: LvalueRef<
        Const<CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>>,
    >,
    mut object : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__,
) {
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_12(
    __return: *mut CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>,
    allocator: LvalueRef<
        Const<CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>>,
    >,
) {
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_13(
    a: LvalueRef<Const<CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>>>,
) -> bool {
    let a = (a.as_ptr()
        as *const CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>);
    let b = (b.as_ptr()
        as *const CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_14(
    a: LvalueRef<Const<CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>>>,
) -> bool {
    let a = (a.as_ptr()
        as *const CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>);
    let b = (b.as_ptr()
        as *const CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_15(
    allocator: LvalueRef<CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>>,
    other: LvalueRef<CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>>,
) {
    let allocator = (allocator.as_ptr()
        as *mut CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>);
    let other = (other.as_ptr()
        as *mut CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_16(
    allocator: LvalueRef<CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>>,
    other: LvalueRef<
        Const<CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>>,
    >,
) {
    let allocator = (allocator.as_ptr()
        as *mut CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>);
    let other = (other.as_ptr()
        as *const CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>);
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_basic_string_char__ {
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
pub static mut npos_17: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { (-1_i32 as usize) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return (*this).data_.offset(((*this).size_) as isize);
    }
    pub unsafe fn rbegin(this: LvalueRef<Const<Self>>) -> std_reverse_iterator_const_char_ptr_ {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return {
            let mut __v: std_reverse_iterator_const_char_ptr_ = ZeroInitialization::zero_init();
            std_reverse_iterator_const_char_ptr_::constructor_2(
                &raw mut __v,
                std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(this)),
            );
            __v
        };
    }
    pub unsafe fn rend(this: LvalueRef<Const<Self>>) -> std_reverse_iterator_const_char_ptr_ {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return {
            let mut __v: std_reverse_iterator_const_char_ptr_ = ZeroInitialization::zero_init();
            std_reverse_iterator_const_char_ptr_::constructor_2(
                &raw mut __v,
                std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(this)),
            );
            __v
        };
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return (*this).size_;
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return (((*this).size_) == (0_usize));
    }
    pub unsafe fn at(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
    ) -> LvalueRef<Const<libc::c_char>> {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        if ((pos) >= ((*this).size_)) {
            std::process::abort();
        }
        return LvalueRef::bind(&(*(*this).data_.offset((pos) as isize)));
    }
    pub unsafe fn front(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<libc::c_char>> {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return LvalueRef::bind(&(*(*this).data_.offset((0) as isize)));
    }
    pub unsafe fn back(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<libc::c_char>> {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return LvalueRef::bind(
            &(*(*this)
                .data_
                .offset((((*this).size_).wrapping_sub(1_usize)) as isize)),
        );
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return (*this).data_;
    }
    pub unsafe fn remove_prefix(this: LvalueRef<Self>, mut n: usize) {
        let this = (this.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__);
        (*this).data_ = ((*this).data_).wrapping_add(n as usize);
        (*this).size_ = ((*this).size_).wrapping_sub(n);
    }
    pub unsafe fn remove_suffix(this: LvalueRef<Self>, mut n: usize) {
        let this = (this.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__);
        (*this).size_ = ((*this).size_).wrapping_sub(n);
    }
    pub unsafe fn substr(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        if ((pos) > ((*this).size_)) {
            std::process::abort();
        }
        return {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                &raw mut __v,
                (*this).data_.offset((pos) as isize),
                if ((n) < (((*this).size_).wrapping_sub(pos))) {
                    n
                } else {
                    ((*this).size_).wrapping_sub(pos)
                },
            );
            __v
        };
    }
    pub unsafe fn compare_28(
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
                        char_traits_lt_18(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }) {
                        return -1_i32;
                    }
                    if ({
                        let _a: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_18(LvalueRef::bind(_a), LvalueRef::bind(_b))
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
    pub unsafe fn compare_30(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
        mut other: std_basic_string_view_char__std_char_traits_char__,
        mut other_pos: usize,
        mut other_n: usize,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return {
            temporary!(__tmp_1: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
            ({
                let __object = &(*(temporary!(
                    __tmp_1 = std_basic_string_view_char__std_char_traits_char__::substr(
                        LvalueRef::bind(this),
                        pos,
                        n,
                    )
                )));
                let _other: std_basic_string_view_char__std_char_traits_char__ =
                    std_basic_string_view_char__std_char_traits_char__::substr(
                        LvalueRef::bind(&raw const other),
                        other_pos,
                        other_n,
                    );
                std_basic_string_view_char__std_char_traits_char__::compare_28(
                    LvalueRef::bind(__object),
                    _other,
                )
            })
        };
    }
    pub unsafe fn find_43(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        'loop_: while ((pos) <= ((*this).size_))
            && ((other.size_) <= (((*this).size_).wrapping_sub(pos)))
        {
            'for_body: {
                if std_basic_string_view_char__std_char_traits_char__::__has_at(
                    LvalueRef::bind(this),
                    pos,
                    other,
                ) {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return (18446744073709551615 as usize);
    }
    pub unsafe fn find_44(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        'loop_: while ((pos) < ((*this).size_)) {
            'for_body: {
                if char_traits_eq_19(
                    LvalueRef::bind(&(*(*this).data_.offset((pos) as isize))),
                    LvalueRef::bind(&c),
                ) {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return (18446744073709551615 as usize);
    }
    pub unsafe fn find_46(
        this: LvalueRef<Const<Self>>,
        mut chars: *const libc::c_char,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return std_basic_string_view_char__std_char_traits_char__::find_43(
            LvalueRef::bind(this),
            {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    &raw mut __v,
                    chars,
                );
                __v
            },
            pos,
        );
    }
    pub unsafe fn rfind_47(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        if ((other.size_) > ((*this).size_)) {
            return (18446744073709551615 as usize);
        }
        let mut last: usize = ((*this).size_).wrapping_sub(other.size_);
        {
            let mut i: usize = if ((pos) < (last)) {
                (pos).wrapping_add(1_usize)
            } else {
                (last).wrapping_add(1_usize)
            };
            'loop_: while ((i) > (0_usize)) {
                'for_body: {
                    if std_basic_string_view_char__std_char_traits_char__::__has_at(
                        LvalueRef::bind(this),
                        (i).wrapping_sub(1_usize),
                        other,
                    ) {
                        return (i).wrapping_sub(1_usize);
                    }
                }
                i.prefix_dec();
            }
        }
        return (18446744073709551615 as usize);
    }
    pub unsafe fn rfind_48(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return std_basic_string_view_char__std_char_traits_char__::rfind_47(
            LvalueRef::bind(this),
            {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_3(
                    &raw mut __v,
                    (&mut c as *mut libc::c_char).cast_const(),
                    1_usize,
                );
                __v
            },
            pos,
        );
    }
    pub unsafe fn rfind_50(
        this: LvalueRef<Const<Self>>,
        mut chars: *const libc::c_char,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return std_basic_string_view_char__std_char_traits_char__::rfind_47(
            LvalueRef::bind(this),
            {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    &raw mut __v,
                    chars,
                );
                __v
            },
            pos,
        );
    }
    pub unsafe fn find_first_of_51(
        this: LvalueRef<Const<Self>>,
        mut chars: std_basic_string_view_char__std_char_traits_char__,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        {
            let mut i: usize = pos;
            'loop_: while ((i) < ((*this).size_)) {
                'for_body: {
                    if std_basic_string_view_char__std_char_traits_char__::__has(
                        LvalueRef::bind(&raw const chars),
                        (*(*this).data_.offset((i) as isize)),
                    ) {
                        return i;
                    }
                }
                i.prefix_inc();
            }
        }
        return (18446744073709551615 as usize);
    }
    pub unsafe fn find_first_of_54(
        this: LvalueRef<Const<Self>>,
        mut chars: *const libc::c_char,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return std_basic_string_view_char__std_char_traits_char__::find_first_of_51(
            LvalueRef::bind(this),
            {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    &raw mut __v,
                    chars,
                );
                __v
            },
            pos,
        );
    }
    pub unsafe fn find_first_not_of_55(
        this: LvalueRef<Const<Self>>,
        mut chars: std_basic_string_view_char__std_char_traits_char__,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        {
            let mut i: usize = pos;
            'loop_: while ((i) < ((*this).size_)) {
                'for_body: {
                    if !(std_basic_string_view_char__std_char_traits_char__::__has(
                        LvalueRef::bind(&raw const chars),
                        (*(*this).data_.offset((i) as isize)),
                    )) {
                        return i;
                    }
                }
                i.prefix_inc();
            }
        }
        return (18446744073709551615 as usize);
    }
    pub unsafe fn find_first_not_of_58(
        this: LvalueRef<Const<Self>>,
        mut chars: *const libc::c_char,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return std_basic_string_view_char__std_char_traits_char__::find_first_not_of_55(
            LvalueRef::bind(this),
            {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    &raw mut __v,
                    chars,
                );
                __v
            },
            pos,
        );
    }
    pub unsafe fn find_last_of_59(
        this: LvalueRef<Const<Self>>,
        mut chars: std_basic_string_view_char__std_char_traits_char__,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        let mut i: usize = if ((pos) < ((*this).size_)) {
            (pos).wrapping_add(1_usize)
        } else {
            (*this).size_
        };
        'loop_: while ((i) > (0_usize)) {
            'for_body: {
                if std_basic_string_view_char__std_char_traits_char__::__has(
                    LvalueRef::bind(&raw const chars),
                    (*(*this).data_.offset(((i).wrapping_sub(1_usize)) as isize)),
                ) {
                    return (i).wrapping_sub(1_usize);
                }
            }
            i.prefix_dec();
        }
        return (18446744073709551615 as usize);
    }
    pub unsafe fn find_last_of_62(
        this: LvalueRef<Const<Self>>,
        mut chars: *const libc::c_char,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return std_basic_string_view_char__std_char_traits_char__::find_last_of_59(
            LvalueRef::bind(this),
            {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    &raw mut __v,
                    chars,
                );
                __v
            },
            pos,
        );
    }
    pub unsafe fn find_last_not_of_63(
        this: LvalueRef<Const<Self>>,
        mut chars: std_basic_string_view_char__std_char_traits_char__,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        let mut i: usize = if ((pos) < ((*this).size_)) {
            (pos).wrapping_add(1_usize)
        } else {
            (*this).size_
        };
        'loop_: while ((i) > (0_usize)) {
            'for_body: {
                if !(std_basic_string_view_char__std_char_traits_char__::__has(
                    LvalueRef::bind(&raw const chars),
                    (*(*this).data_.offset(((i).wrapping_sub(1_usize)) as isize)),
                )) {
                    return (i).wrapping_sub(1_usize);
                }
            }
            i.prefix_dec();
        }
        return (18446744073709551615 as usize);
    }
    pub unsafe fn find_last_not_of_64(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return std_basic_string_view_char__std_char_traits_char__::find_last_not_of_63(
            LvalueRef::bind(this),
            {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_3(
                    &raw mut __v,
                    (&mut c as *mut libc::c_char).cast_const(),
                    1_usize,
                );
                __v
            },
            pos,
        );
    }
    unsafe fn __length(mut chars: *const libc::c_char) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_2: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_2 = (0 as libc::c_char));
                char_traits_eq_19(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_2),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    unsafe fn __has(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> bool {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) {
                'for_body: {
                    if char_traits_eq_19(
                        LvalueRef::bind(&(*(*this).data_.offset((i) as isize))),
                        LvalueRef::bind(&c),
                    ) {
                        return true;
                    }
                }
                i.prefix_inc();
            }
        }
        return false;
    }
    unsafe fn __has_at(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> bool {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (other.size_)) {
                'for_body: {
                    if !({
                        let _a: *const libc::c_char =
                            &(*(*this).data_.offset(((pos).wrapping_add(i)) as isize));
                        let _b: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        char_traits_eq_19(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }) {
                        return false;
                    }
                }
                i.prefix_inc();
            }
        }
        return true;
    }
}
pub unsafe fn operator_eq_2(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return ((std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const a,
    ))) == (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const b,
    )))) && ((std_basic_string_view_char__std_char_traits_char__::compare_28(
        LvalueRef::bind(&raw const a),
        b,
    )) == (0));
}
pub unsafe fn operator_eq_20(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return ((std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const a,
    ))) == (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const b,
    )))) && ((std_basic_string_view_char__std_char_traits_char__::compare_28(
        LvalueRef::bind(&raw const a),
        b,
    )) == (0));
}
pub unsafe fn operator_eq_21(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return ((std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const a,
    ))) == (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const b,
    )))) && ((std_basic_string_view_char__std_char_traits_char__::compare_28(
        LvalueRef::bind(&raw const a),
        b,
    )) == (0));
}
pub unsafe fn operator_ne_22(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return !({
        let _a: std_basic_string_view_char__std_char_traits_char__ = a;
        operator_eq_2(_a, b)
    });
}
pub unsafe fn operator_ne_23(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return !({
        let _a: std_basic_string_view_char__std_char_traits_char__ = a;
        operator_eq_2(_a, b)
    });
}
pub unsafe fn operator_lt_3(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return ((std_basic_string_view_char__std_char_traits_char__::compare_28(
        LvalueRef::bind(&raw const a),
        b,
    )) < (0));
}
pub unsafe fn operator_lt_24(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return ((std_basic_string_view_char__std_char_traits_char__::compare_28(
        LvalueRef::bind(&raw const a),
        b,
    )) < (0));
}
pub unsafe fn operator_gt_25(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return ((std_basic_string_view_char__std_char_traits_char__::compare_28(
        LvalueRef::bind(&raw const a),
        b,
    )) > (0));
}
pub unsafe fn operator_ge_26(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return ((std_basic_string_view_char__std_char_traits_char__::compare_28(
        LvalueRef::bind(&raw const a),
        b,
    )) >= (0));
}
pub unsafe fn operator_shl_27(
    out: LvalueRef<Stream>,
    mut chars: std_basic_string_view_char__std_char_traits_char__,
) -> LvalueRef<Stream> {
    let out = (out.as_ptr() as *mut Stream);
    return LvalueRef::bind({
        temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*out).put_str(&string_bytes(
                (&(*temporary!(
                    __tmp_3 = std::slice::from_raw_parts(
                        (std_basic_string_view_char__std_char_traits_char__::data(
                            LvalueRef::bind(&raw const chars),
                        )),
                        (std_basic_string_view_char__std_char_traits_char__::size(
                            LvalueRef::bind(&raw const chars),
                        ))
                    )
                    .to_vec()
                    .iter()
                    .copied()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>()
                ))),
            ));
            &mut (*out)
        })
    });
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
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int_ {
    pub unsafe fn key(
        value: LvalueRef<Const<(std_basic_string_view_char__std_char_traits_char__, i32)>>,
    ) -> LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>> {
        let value =
            (value.as_ptr() as *const (std_basic_string_view_char__std_char_traits_char__, i32));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ , pub __allocator_ : *mut CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__  = ( * this ) . __node_ ; __cpp2rust_delete_10 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { pub __node_ : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ , pub __allocator_ : *mut CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ ); let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__  = ( * this ) . __node_ ; __cpp2rust_delete_11 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____ { pub position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____ { position : <std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ { pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(std_basic_string_view_char__std_char_traits_char__, i32) >>, ) { let args = (args.as_ptr() as *const (std_basic_string_view_char__std_char_traits_char__, i32) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((&raw mut (*this).value), ((args ).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ { pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(std_basic_string_view_char__std_char_traits_char__, i32) >, ) { let args = (args.as_ptr() as *mut (std_basic_string_view_char__std_char_traits_char__, i32) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((&raw mut (*this).value), ((args ).bind_rvalue(),)) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ { pub unsafe fn constructor_2_2(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: RvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) { let key = (key.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__ ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); { (&raw mut (*&raw mut (*this).value).0).write(( * key ) ) ;
(&raw mut (*&raw mut (*this).value).1).write(0_i32 ) ;
} ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__
{
    pub __base: std___cpp2rust_tree_link,
    pub value: (std_basic_string_view_char__std_char_traits_char__, i32),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ { unsafe fn upcast(__p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ ) -> *mut std___cpp2rust_tree_link  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link ) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__> for std___cpp2rust_tree_link { unsafe fn downcast(__p: *mut std___cpp2rust_tree_link ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__  { (derived_ptr!(__p, std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ ) } }
pub unsafe fn __cpp2rust_tree_next_29(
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
pub unsafe fn __cpp2rust_tree_previous_30(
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
pub unsafe fn __cpp2rust_tree_replace_31(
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
pub unsafe fn __cpp2rust_tree_rotate_left_32(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_31(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_33(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_31(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_34(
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
                __cpp2rust_tree_rotate_left_32(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_33(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_33(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_32(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(std_basic_string_view_char__std_char_traits_char__, i32) > { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (std_basic_string_view_char__std_char_traits_char__, i32) { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ ); return ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ ) ) . value as *mut (std_basic_string_view_char__std_char_traits_char__, i32) ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ ); ( * this ) . __link_ = __cpp2rust_tree_next_29 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ ); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ = ( * this ) ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_29 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { type DifferenceType = isize ; type ValueType = (std_basic_string_view_char__std_char_traits_char__, i32) ; type Pointer = *mut (std_basic_string_view_char__std_char_traits_char__, i32) ; type Reference = LvalueRef<(std_basic_string_view_char__std_char_traits_char__, i32) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ ); (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_ { type DifferenceType = isize ; type ValueType = (std_basic_string_view_char__std_char_traits_char__, i32) ; type Pointer = *const (std_basic_string_view_char__std_char_traits_char__, i32) ; type Reference = LvalueRef<Const<(std_basic_string_view_char__std_char_traits_char__, i32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub unsafe fn operator_ne_35(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ );
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_basic_string_view_char__std_char_traits_char___,
    allocator_: CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>,
}
impl std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ { pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<(std_basic_string_view_char__std_char_traits_char__, i32)> >, ) { let values = (values.as_ptr() as *mut CxxInitializerList<(std_basic_string_view_char__std_char_traits_char__, i32)> ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_view_char__std_char_traits_char___ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__reset ( LvalueRef::bind(this ) , ) ;
( { let _first: *const (std_basic_string_view_char__std_char_traits_char__, i32)  = (( * values ) ).begin() ; let _last: *const (std_basic_string_view_char__std_char_traits_char__, i32)  = (( * values ) ).end() ; std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::insert_42_const_struct_std_pair_const_class_std_basic_string_view_char___int__ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_12 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); let key = (key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__lower_bound_79_class_std_basic_string_view_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); __cpp2rust_delete_10 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); if ( { let _a: *const CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_13 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ = std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_4: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_  = & position ; temporary!(__tmp_4 = std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_35 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_4 ) , ) } ) } { 'for_body: { { temporary!(__tmp_5: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_5 = std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__  = std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__new_75_struct_std_pair_const_class_std_basic_string_view_char___int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (std_basic_string_view_char__std_char_traits_char__, i32) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ ) ) . value ) , ) ).as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); let key = (key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_view_char__std_char_traits_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_30 ( parent , ) ;
} return if std_less_std_basic_string_view_char__std_char_traits_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_basic_string_view_char__std_char_traits_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_34 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ = std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ) ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); { return { temporary!(__tmp_6: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_6, std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_6 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_view_char___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_42_const_struct_std_pair_const_class_std_basic_string_view_char___int__ptr_0 ( this: LvalueRef<Self> , mut first : *const (std_basic_string_view_char__std_char_traits_char__, i32) , mut last : *const (std_basic_string_view_char__std_char_traits_char__, i32) , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); 'loop_: while ( ( first ) != ( last ) ) { { temporary!(__tmp_7: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_7 = std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__  = std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_view_char___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * first ) ) , ) ; std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
first .prefix_inc() ;
} } unsafe fn __new_75_const_struct_std_pair_const_class_std_basic_string_view_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(std_basic_string_view_char__std_char_traits_char__, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); let args = (args.as_ptr() as *const (std_basic_string_view_char__std_char_traits_char__, i32) ); return __cpp2rust_new_node_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__ ); return __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_class_std_basic_string_view_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(std_basic_string_view_char__std_char_traits_char__, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); let args = (args.as_ptr() as *mut (std_basic_string_view_char__std_char_traits_char__, i32) ); return __cpp2rust_new_node_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); let key = (key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_view_char__std_char_traits_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_16 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_14 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_15 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_view_char___int__value_compare {
    compare_: std_less_std_basic_string_view_char__std_char_traits_char___,
}
impl std_map_std_basic_string_view_char___int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { pub __base : std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_> for std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { unsafe fn upcast(__p: *mut std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ ) -> *mut std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ) } }
impl Downcast<std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___> for std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ) -> *mut std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___  { (derived_ptr!(__p, std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___, __base) as *mut std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ ) } }
impl std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *mut std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ ); let key = (key.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__ ); return LvalueRef ::bind ( { temporary!(__tmp_8: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_8, std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_8 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ ); std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ ); std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_11(this: *mut Self, __a0: ParameterObject<CxxInitializerList<(std_basic_string_view_char__std_char_traits_char__, i32)> >, ) { let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<(std_basic_string_view_char__std_char_traits_char__, i32)> ); std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(__a0) ) ;
} pub unsafe fn try_emplace_9 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_, bool) , key: RvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ ); let key = (key.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__ ); std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___::__try_emplace_12_class_std_basic_string_view_char_ ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_class_std_basic_string_view_char_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_, bool) , key: RvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ ); let key = (key.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__ ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_9: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__  = ( { temporary!(__tmp_9 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__new_75_struct_std___cpp2rust_mapped_class_std_basic_string_view_char_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_9 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} }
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
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ { pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<(std_basic_string_view_char__std_char_traits_char__, i32) >, ) { let args = (args.as_ptr() as *mut (std_basic_string_view_char__std_char_traits_char__, i32) ); (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); Constructor::construct((&raw mut (*this).value), ((args ).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ { pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(std_basic_string_view_char__std_char_traits_char__, i32) >, ) { let args = (args.as_ptr() as *mut (std_basic_string_view_char__std_char_traits_char__, i32) ); (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); Constructor::construct((&raw mut (*this).value), ((args ).bind_rvalue(),)) ;
} }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: RvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) { let key = (key.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__ ); (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); { (&raw mut (*&raw mut (*this).value).0).write(( * key ) ) ;
(&raw mut (*&raw mut (*this).value).1).write(0_i32 ) ;
} ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__
{
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: (std_basic_string_view_char__std_char_traits_char__, i32),
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ { unsafe fn upcast(__p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ ) -> *mut std___cpp2rust_hash_link  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_link ) } }
impl Downcast<std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__> for std___cpp2rust_hash_link { unsafe fn downcast(__p: *mut std___cpp2rust_hash_link ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__  { (derived_ptr!(__p, std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ ) } }
pub unsafe fn __cpp2rust_next_bucket_count_36(mut n: usize) -> usize {
    if ((n) < (14_usize)) {
        return ((*libcc2rs::LazyStatic::get(&raw mut small_37))[(n)] as usize);
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div((::std::mem::size_of::<u32>() as usize));
    let mut first: usize = 0_usize;
    'loop_: while ((count) > (0_usize)) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if (((*libcc2rs::LazyStatic::get(&raw mut primes_38))[((first).wrapping_add(half))]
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
        ((*libcc2rs::LazyStatic::get(&raw mut primes_38))[(first)] as usize)
    } else {
        ((n) | (1_usize))
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_
{
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(std_basic_string_view_char__std_char_traits_char__, i32) > { let this = (this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ ) ) . value ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ ); ( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ ); let mut old : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ = ( * this ) ;
;
;
( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { type DifferenceType = isize ; type ValueType = (std_basic_string_view_char__std_char_traits_char__, i32) ; type Pointer = *mut (std_basic_string_view_char__std_char_traits_char__, i32) ; type Reference = LvalueRef<(std_basic_string_view_char__std_char_traits_char__, i32) >; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { fn default() -> Self { unsafe { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { __link_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_
{
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_ { }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_ { type DifferenceType = isize ; type ValueType = (std_basic_string_view_char__std_char_traits_char__, i32) ; type Pointer = *const (std_basic_string_view_char__std_char_traits_char__, i32) ; type Reference = LvalueRef<Const<(std_basic_string_view_char__std_char_traits_char__, i32) >>; type IteratorCategory = ForwardIteratorTag ; }
pub unsafe fn operator_ne_39(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ );
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_std_basic_string_view_char__std_char_traits_char___,
    equal_: std_equal_to_std_basic_string_view_char__std_char_traits_char___,
    allocator_: CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>,
}
impl std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_basic_string_view_char__std_char_traits_char___ >>, equal: LvalueRef<Const<std_equal_to_std_basic_string_view_char__std_char_traits_char___ >>, allocator: LvalueRef<Const<CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)> >>, ) { let hash = (hash.as_ptr() as *const std_hash_std_basic_string_view_char__std_char_traits_char___ ); let equal = (equal.as_ptr() as *const std_equal_to_std_basic_string_view_char__std_char_traits_char___ ); let allocator = (allocator.as_ptr() as *const CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)> ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * hash ) ); (&raw mut (*this).equal_).write(( * equal ) ); (&raw mut (*this).allocator_).write(Default::default() ); std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
( { let _count: usize  = std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_12 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . head_ = (Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
( { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); let key = (key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ); return std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__count_81_class_std_basic_string_view_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); __cpp2rust_delete_11 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); if ( { let _a: *const CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_13 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ = std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_10: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_  = & position ; temporary!(__tmp_10 = std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_39 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_10 ) , ) } ) } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_, bool)  = ZeroInitialization::zero_init(); ( { let _node: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__  = std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__new_69_struct_std_pair_const_class_std_basic_string_view_char___int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (std_basic_string_view_char__std_char_traits_char__, i32) ) ) ) , ) ; std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __v , _node , ) } ) ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ ) ) . value ) , ) ).as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ) ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); let mut count : usize = __cpp2rust_next_bucket_count_36 ( n , ) ;
;
;
if ( ( n ) != ( 0_usize ) ) { ( * this ) . next_resize_ = ( ( ( ( ( count as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); if ( ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ ) ) { ;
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
} ( { let _count: usize  = std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__rehash ( LvalueRef::bind(this ) , _count , ) } ) ;
} else { ( * this ) . next_resize_ = ( ( ( ( ( ( * this ) . bucket_count_ as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
( { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__link_first ( LvalueRef::bind(this ) , (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) , _bucket , ) } ) ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); if ! ( ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_, bool) , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); let mut code : usize = std_hash_std_basic_string_view_char__std_char_traits_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ) ) , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ = std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__find_82_class_std_basic_string_view_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ) ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( (({ let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_::constructor_2(&raw mut __v, (base_ptr!(found , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ), (false )) ) ;
return ;
;
} } __return .write ( ((std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__attach ( LvalueRef::bind(this ) , node , code , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); if ( ( ( count ) != ( ( * this ) . bucket_count_ ) ) ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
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
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ ) , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ = std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__new_69_struct_std_pair_const_class_std_basic_string_view_char___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ ) ) . code ;
( * last ) . next = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , (base_ptr!(node , __base) as *const std___cpp2rust_hash_link ) , ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __new_69_struct_std___cpp2rust_mapped_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__ ); return __cpp2rust_new_node_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_69_struct_std_pair_const_class_std_basic_string_view_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(std_basic_string_view_char__std_char_traits_char__, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); let args = (args.as_ptr() as *mut (std_basic_string_view_char__std_char_traits_char__, i32) ); return __cpp2rust_new_node_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_69_struct_std_pair_const_class_std_basic_string_view_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(std_basic_string_view_char__std_char_traits_char__, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); let args = (args.as_ptr() as *mut (std_basic_string_view_char__std_char_traits_char__, i32) ); return __cpp2rust_new_node_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __count_81_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); let key = (key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ); let mut link : *mut std___cpp2rust_hash_link = (base_ptr!(( { let _key: *const std_basic_string_view_char__std_char_traits_char__  = key ; let _code: usize  = std_hash_std_basic_string_view_char__std_char_traits_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind ( key ) , ) ; std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__find_82_class_std_basic_string_view_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( _key ) , _code , ) } ) , __base) as *mut std___cpp2rust_hash_link ) ;
;
;
let mut count : usize = 0_usize ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( std_equal_to_std_basic_string_view_char__std_char_traits_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ) ) , ) ) { count .prefix_inc() ;
link = ( * link ) . next ;
} return count ;
} unsafe fn __find_82_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); let key = (key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ); let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket ) ) ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ = (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ ) ;
;
;
if ( ( ( ( * node ) . code ) == ( code ) ) ) && ( std_equal_to_std_basic_string_view_char__std_char_traits_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_basic_string_view_char__std_char_traits_char__ ) ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
( * this ) . hash_ = ( * other ) . hash_ ;
( * this ) . equal_ = ( * other ) . equal_ ;
( { let _allocator: *mut CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_16 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_14 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_15 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut small_37: libcc2rs::LazyStatic<[u32; 14]> = libcc2rs::LazyStatic::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_38: libcc2rs::LazyStatic<[u32; 239]> = libcc2rs::LazyStatic::new(|| unsafe {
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
pub struct std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { pub __base : std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ , }
impl Upcast<std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_> for std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { unsafe fn upcast(__p: *mut std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ ) -> *mut std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ) } }
impl Downcast<std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___> for std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ ) -> *mut std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___  { (derived_ptr!(__p, std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___, __base) as *mut std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ ) } }
impl std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { pub unsafe fn constructor_1(this: *mut Self, ) { { temporary!(__tmp_11: std_hash_std_basic_string_view_char__std_char_traits_char___ = ZeroInitialization::zero_init());temporary!(__tmp_12: std_equal_to_std_basic_string_view_char__std_char_traits_char___ = ZeroInitialization::zero_init());temporary!(__tmp_13: CxxAllocator<(std_basic_string_view_char__std_char_traits_char__, i32)> = ZeroInitialization::zero_init());std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::constructor_1(&raw mut (*this).__base, 0_usize , LvalueRef::bind(temporary!(__tmp_11 = <std_hash_std_basic_string_view_char__std_char_traits_char___ >::default() ) ), LvalueRef::bind(temporary!(__tmp_12 = <std_equal_to_std_basic_string_view_char__std_char_traits_char___ >::default() ) ), LvalueRef::bind(temporary!(__tmp_13 = CxxAllocator::zero_init() ) )) } ;
} pub unsafe fn operator_index_3 ( this: LvalueRef<Self> , key: RvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *mut std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ ); let key = (key.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__ ); let mut code : usize = std_hash_std_basic_string_view_char__std_char_traits_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . __base . hash_ ) , LvalueRef ::bind ( key ) , ) ;
;
;
let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ = std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__find_82_class_std_basic_string_view_char_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , code , ) ;
;
;
if ( node ).is_null() { { temporary!(__tmp_14: std___cpp2rust_mapped = ZeroInitialization::zero_init());node = ( { temporary!(__tmp_14 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__new_69_struct_std___cpp2rust_mapped_class_std_basic_string_view_char_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_14 ) , RvalueRef ::bind ( key ) , ) } ) } ;
std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , node , code , ) ;
} return LvalueRef ::bind ( & mut (( * node ) . value ).1 ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ ); std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ ); std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} }
pub static mut kName_40: libcc2rs::LazyStatic<
    Box<std_basic_string_view_char__std_char_traits_char__>,
> = libcc2rs::LazyStatic::new(|| unsafe {
    {
        let mut __v: Box<std_basic_string_view_char__std_char_traits_char__> =
            Box::new(ZeroInitialization::zero_init());
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut *__v,
            c"constant".as_ptr(),
        );
        __v
    }
});
const _: () = assert!(true, "kName.size() == 8");
pub unsafe fn count_41(
    mut text: std_basic_string_view_char__std_char_traits_char__,
    mut c: libc::c_char,
) -> usize {
    let mut n: usize = 0_usize;
    {
        let mut __begin1: *const libc::c_char =
            std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                &raw const text,
            ));
        let mut __end1: *const libc::c_char =
            std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                &raw const text,
            ));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: libc::c_char = (*__begin1);
            n = (n).wrapping_add((((x as i32) == (c as i32)) as usize));
        }
    }
    return n;
}
pub unsafe fn views_42() {
    let mut text: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"hello world".as_ptr()),
        (0..)
            .take_while(|&i| *(c"hello world".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_text = DestroyGuard::new(&raw mut text);
    let mut view: std_basic_string_view_char__std_char_traits_char__ =
        basic_string_convert_43(LvalueRef::bind(&text));
    assert!(
        (((std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
            &raw const view
        ),)) == (11_usize))
            && ({
                let _a: std_basic_string_view_char__std_char_traits_char__ = view;
                operator_eq_20(_a, {
                    let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                        ZeroInitialization::zero_init();
                    std_basic_string_view_char__std_char_traits_char__::constructor_4(
                        &raw mut __v,
                        c"hello world".as_ptr(),
                    );
                    __v
                })
            })
            && (!(std_basic_string_view_char__std_char_traits_char__::empty(LvalueRef::bind(
                &raw const view
            ),))))
    );
    assert!(
        (((count_41(
            basic_string_convert_43(LvalueRef::bind(&text),),
            ('o' as libc::c_char),
        )) == (2_usize))
            && ((count_41(
                {
                    let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                        ZeroInitialization::zero_init();
                    std_basic_string_view_char__std_char_traits_char__::constructor_4(
                        &raw mut __v,
                        c"ooo".as_ptr(),
                    );
                    __v
                },
                ('o' as libc::c_char),
            )) == (3_usize)))
    );
    text[(0_usize)] = ('j' as libc::c_char);
    assert!(
        ((((*((std_basic_string_view_char__std_char_traits_char__::front(LvalueRef::bind(
            &raw const view
        ),))
        .as_ptr() as *const libc::c_char)) as i32)
            == (('j' as libc::c_char) as i32))
            && ((std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                &raw const view
            ),)) == (((text).as_mut_ptr()).cast_const())))
    );
    std_basic_string_view_char__std_char_traits_char__::remove_prefix(
        LvalueRef::bind(&raw mut view),
        1_usize,
    );
    std_basic_string_view_char__std_char_traits_char__::remove_suffix(
        LvalueRef::bind(&raw mut view),
        2_usize,
    );
    assert!(
        (({
            let _a: std_basic_string_view_char__std_char_traits_char__ = view;
            operator_eq_2(_a, operator_literal_sv_28(c"ello wor".as_ptr(), 8_usize))
        }) && (((*((std_basic_string_view_char__std_char_traits_char__::back(LvalueRef::bind(
            &raw const view
        ),))
        .as_ptr() as *const libc::c_char)) as i32)
            == (('r' as libc::c_char) as i32))
            && (((*((std_basic_string_view_char__std_char_traits_char__::at(
                LvalueRef::bind(&raw const view),
                1_usize,
            ))
            .as_ptr() as *const libc::c_char)) as i32)
                == (('l' as libc::c_char) as i32)))
    );
    assert!(
        (({
            let _a: std_basic_string_view_char__std_char_traits_char__ =
                std_basic_string_view_char__std_char_traits_char__::substr(
                    LvalueRef::bind(&raw const view),
                    5_usize,
                    (18446744073709551615 as usize),
                );
            operator_eq_20(_a, {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    &raw mut __v,
                    c"wor".as_ptr(),
                );
                __v
            })
        }) && ({
            let _a: std_basic_string_view_char__std_char_traits_char__ =
                std_basic_string_view_char__std_char_traits_char__::substr(
                    LvalueRef::bind(&raw const view),
                    0_usize,
                    4_usize,
                );
            operator_eq_20(_a, {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    &raw mut __v,
                    c"ello".as_ptr(),
                );
                __v
            })
        }))
    );
    object!(backwards, (Vec<libc::c_char>), |backwards| {
        temporary!(__tmp_15: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        ({
            let _first: std_reverse_iterator_const_char_ptr_ =
                std_basic_string_view_char__std_char_traits_char__::rbegin(LvalueRef::bind(
                    &raw const view,
                ));
            let _last: std_reverse_iterator_const_char_ptr_ =
                std_basic_string_view_char__std_char_traits_char__::rend(LvalueRef::bind(
                    &raw const view,
                ));
            temporary!(__tmp_15 = CxxAllocator::zero_init());
            basic_string_construct_44(backwards, _first, _last, LvalueRef::bind(&mut __tmp_15))
        })
    });
    assert!(
        ((backwards) == {
            std::slice::from_raw_parts(
                (c"row olle".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"row olle".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
}
pub unsafe fn search_45() {
    object!(
        view,
        std_basic_string_view_char__std_char_traits_char__::constructor_4(c"abcabc".as_ptr())
    );
    assert!(
        (((std_basic_string_view_char__std_char_traits_char__::find_46(
            LvalueRef::bind(&raw const view),
            c"ca".as_ptr(),
            0_usize,
        )) == (2_usize))
            && ((std_basic_string_view_char__std_char_traits_char__::find_44(
                LvalueRef::bind(&raw const view),
                ('c' as libc::c_char),
                3_usize,
            )) == (5_usize)))
    );
    assert!(
        (((std_basic_string_view_char__std_char_traits_char__::rfind_50(
            LvalueRef::bind(&raw const view),
            c"ab".as_ptr(),
            (18446744073709551615 as usize),
        )) == (3_usize))
            && ((std_basic_string_view_char__std_char_traits_char__::rfind_48(
                LvalueRef::bind(&raw const view),
                ('a' as libc::c_char),
                2_usize,
            )) == (0_usize)))
    );
    assert!(
        ((std_basic_string_view_char__std_char_traits_char__::find_46(
            LvalueRef::bind(&raw const view),
            c"x".as_ptr(),
            0_usize,
        )) == (18446744073709551615 as usize))
    );
    assert!(
        (((std_basic_string_view_char__std_char_traits_char__::find_first_of_54(
            LvalueRef::bind(&raw const view),
            c"xc".as_ptr(),
            0_usize,
        )) == (2_usize))
            && ((std_basic_string_view_char__std_char_traits_char__::find_last_of_62(
                LvalueRef::bind(&raw const view),
                c"ab".as_ptr(),
                (18446744073709551615 as usize),
            )) == (4_usize)))
    );
    assert!(
        ((std_basic_string_view_char__std_char_traits_char__::find_first_not_of_58(
            LvalueRef::bind(&raw const view),
            c"ab".as_ptr(),
            0_usize,
        )) == (2_usize))
    );
    assert!(
        ((std_basic_string_view_char__std_char_traits_char__::find_last_not_of_64(
            LvalueRef::bind(&raw const view),
            ('c' as libc::c_char),
            (18446744073709551615 as usize),
        )) == (4_usize))
    );
}
pub unsafe fn compare_46() {
    object!(
        a,
        std_basic_string_view_char__std_char_traits_char__::constructor_4(c"abc".as_ptr())
    );
    object!(
        b,
        std_basic_string_view_char__std_char_traits_char__::constructor_4(c"abd".as_ptr())
    );
    assert!(
        (({
            let _a: std_basic_string_view_char__std_char_traits_char__ = a;
            operator_lt_3(_a, b)
        }) && ({
            let _a: std_basic_string_view_char__std_char_traits_char__ = a;
            operator_ne_22(_a, b)
        }) && ({
            let _a: std_basic_string_view_char__std_char_traits_char__ = b;
            operator_ge_26(_a, a)
        }) && ((std_basic_string_view_char__std_char_traits_char__::compare_28(
            LvalueRef::bind(&raw const a),
            b,
        )) < (0)))
    );
    assert!(
        (((std_basic_string_view_char__std_char_traits_char__::compare_30(
            LvalueRef::bind(&raw const a),
            0_usize,
            2_usize,
            b,
            0_usize,
            2_usize,
        )) == (0))
            && (operator_eq_21(
                {
                    let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                        ZeroInitialization::zero_init();
                    std_basic_string_view_char__std_char_traits_char__::constructor_4(
                        &raw mut __v,
                        c"abc".as_ptr(),
                    );
                    __v
                },
                a,
            ))
            && ({
                let _a: std_basic_string_view_char__std_char_traits_char__ = a;
                operator_lt_24(_a, {
                    let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                        ZeroInitialization::zero_init();
                    std_basic_string_view_char__std_char_traits_char__::constructor_4(
                        &raw mut __v,
                        c"b".as_ptr(),
                    );
                    __v
                })
            }))
    );
    assert!(
        (({
            let _a: std_basic_string_view_char__std_char_traits_char__ =
                operator_literal_sv_28(c"ab".as_ptr(), 2_usize);
            operator_lt_3(_a, a)
        }) && ({
            let _a: std_basic_string_view_char__std_char_traits_char__ =
                operator_literal_sv_28(c"\xff".as_ptr(), 1_usize);
            operator_gt_25(_a, a)
        }))
    );
}
pub unsafe fn strings_47() {
    object!(text, (Vec<libc::c_char>), |text| {
        temporary!(__tmp_16: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_16 = CxxAllocator::zero_init());
            basic_string_construct_48(
                text,
                LvalueRef::bind(&(*&mut **libcc2rs::LazyStatic::get(&raw mut kName_40))),
                LvalueRef::bind(&mut __tmp_16),
            )
        })
    });
    {
        temporary!(__tmp_17: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_17 = operator_literal_sv_28(c" ".as_ptr(), 1_usize,));
            basic_string_operator_PlusEqual_49(
                LvalueRef::bind(&mut text),
                LvalueRef::bind(&mut __tmp_17),
            )
        })
    };
    {
        temporary!(__tmp_18: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        temporary!(__tmp_19: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        ({
            let _self_: *mut Vec<libc::c_char> = (({
                temporary!(__tmp_18 = operator_literal_sv_28(c"view".as_ptr(), 4_usize,));
                basic_string_append_50(LvalueRef::bind(&mut text), LvalueRef::bind(&mut __tmp_18))
            })
            .as_ptr() as *mut Vec<libc::c_char>);
            temporary!(__tmp_19 = operator_literal_sv_28(c"a ".as_ptr(), 2_usize,));
            basic_string_insert_51(
                LvalueRef::bind(_self_),
                0_usize,
                LvalueRef::bind(&mut __tmp_19),
            )
        })
    };
    {
        temporary!(__tmp_20: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        assert!(
            (((text) == {
                std::slice::from_raw_parts(
                    (c"a constant view".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"a constant view".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            }) && ((({
                temporary!(__tmp_20 = operator_literal_sv_28(c"view".as_ptr(), 4_usize,));
                basic_string_find_52(
                    LvalueRef::bind(&text),
                    LvalueRef::bind(&mut __tmp_20),
                    0_usize,
                )
            }) as u64)
                == (11_u64)))
        )
    };
    assert!(
        (((basic_string_compare_53(
            LvalueRef::bind(&text),
            LvalueRef::bind(&(*&mut **libcc2rs::LazyStatic::get(&raw mut kName_40))),
        )) < (0))
            && ({
                let _a: std_basic_string_view_char__std_char_traits_char__ =
                    basic_string_convert_43(LvalueRef::bind(&text));
                operator_ne_23(_a, (*&mut **libcc2rs::LazyStatic::get(&raw mut kName_40)))
            }))
    );
    let mut back: std_basic_string_view_char__std_char_traits_char__ =
        basic_string_convert_43(LvalueRef::bind(&text));
    {
        temporary!(__tmp_22: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        temporary!(__tmp_23: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            text = std::mem::replace(
                (&mut (*(temporary!(
                    __tmp_21,
                    ({
                        temporary!(
                            __tmp_22 = std_basic_string_view_char__std_char_traits_char__::substr(
                                LvalueRef::bind(&raw const back),
                                2_usize,
                                8_usize,
                            )
                        );
                        temporary!(__tmp_23 = CxxAllocator::zero_init());
                        basic_string_construct_48(
                            &raw mut __tmp_21,
                            LvalueRef::bind(&mut __tmp_22),
                            LvalueRef::bind(&mut __tmp_23),
                        )
                    })
                )))),
                vec![0],
            );
        }
    };
    assert!(
        ({
            let _a: std_basic_string_view_char__std_char_traits_char__ =
                basic_string_convert_43(LvalueRef::bind(&text));
            operator_eq_21(_a, (*&mut **libcc2rs::LazyStatic::get(&raw mut kName_40)))
        })
    );
    match (((({
        let _out: *mut Stream = &mut (*match (((({
            let _out: *mut Stream = &mut (*libcc2rs::cout_unsafe());
            operator_shl_27(
                LvalueRef::bind(_out),
                (*&mut **libcc2rs::LazyStatic::get(&raw mut kName_40)),
            )
        })
        .as_ptr() as *mut Stream) as *mut Stream),)
        {
            (__tmp_25,) => {
                (*__tmp_25).put((' ' as libc::c_char));
                &mut (*__tmp_25)
            }
        });
        operator_shl_27(
            LvalueRef::bind(_out),
            operator_literal_sv_28(c"view".as_ptr(), 4_usize),
        )
    })
    .as_ptr() as *mut Stream) as *mut Stream),)
    {
        (__tmp_24,) => {
            (*__tmp_24).put(('\n' as libc::c_char));
        }
    };
}
pub unsafe fn keys_54() {
    object!(sorted, (std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ ), |sorted| { temporary!(__tmp_27: [ (std_basic_string_view_char__std_char_traits_char__, i32) ; 2] = ZeroInitialization::zero_init());temporary!(__tmp_26: CxxInitializerList<(std_basic_string_view_char__std_char_traits_char__, i32)> = ZeroInitialization::zero_init());std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___::constructor_11(sorted, ParameterObject::bind(temporary!(__tmp_26 = CxxInitializerList::new(((temporary!(__tmp_27 = [ (({ let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __v, c"x" .as_ptr() ) ;
__v } ), (1 )) , (({ let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __v, c"a" .as_ptr() ) ;
__v } ), (2 )) , ] )  as *const (std_basic_string_view_char__std_char_traits_char__, i32) )), 2) )) )  });
    {
        temporary!(__tmp_28: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_29: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        assert!((( ( { let _a: std_basic_string_view_char__std_char_traits_char__  = (( * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_28 = std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::begin_18 ( LvalueRef::bind(&raw mut sorted . __base ) , ) ) ) ) ) , ) ) ).0 ; operator_eq_20 ( _a , { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __v, c"a" .as_ptr() ) ;
__v } , ) } ) ) && ( ( ( ( * ((( { temporary!(__tmp_29, std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __tmp_29, c"x" .as_ptr() ) ); std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ :: operator_index_4 ( LvalueRef::bind(&raw mut sorted ) , RvalueRef ::bind ( & mut __tmp_29 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) == ( 1 ) ) ) ))
    };
    object!(hashed, std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___::constructor_1());
    {
        temporary!(__tmp_30: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_30, std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __tmp_30, c"k" .as_ptr() ) ); std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ :: operator_index_3 ( LvalueRef::bind(&raw mut hashed ) , RvalueRef ::bind ( & mut __tmp_30 ) , ) } ) ).as_ptr() as *mut i32 ) ) = 4
    };
    {
        temporary!(__tmp_31: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        temporary!(__tmp_32: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        assert!((( ( ( ( * ((( { temporary!(__tmp_31, std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __tmp_31, c"k" .as_ptr() ) ); std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ :: operator_index_3 ( LvalueRef::bind(&raw mut hashed ) , RvalueRef ::bind ( & mut __tmp_31 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) == ( 4 ) ) ) && ( ( ( ( { temporary!(__tmp_32, std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __tmp_32, c"z" .as_ptr() ) ); std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::count ( LvalueRef::bind(&raw const hashed . __base ) , LvalueRef ::bind ( & mut __tmp_32 ) , ) } ) ) == ( 0_usize ) ) ) ))
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    views_42();
    search_45();
    compare_46();
    strings_47();
    keys_54();
    return 0;
}
pub unsafe fn basic_string_construct_44(
    __return: *mut Vec<libc::c_char>,
    mut first: std_reverse_iterator_const_char_ptr_,
    mut last: std_reverse_iterator_const_char_ptr_,
    _a2: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let _a2 = (_a2.as_ptr() as *const CxxAllocator<libc::c_char>);
    let mut string: Vec<libc::c_char> = vec![0];
    let _dtor_string = DestroyGuard::new(&raw mut string);
    'loop_: while ({
        let _a: *const std_reverse_iterator_const_char_ptr_ = &first;
        operator_ne_0(LvalueRef::bind(_a), LvalueRef::bind(&last))
    }) {
        'for_body: {
            {
                let mut __tmp_33 = {
                    (*((std_reverse_iterator_const_char_ptr_::operator_deref(LvalueRef::bind(
                        &raw const first,
                    )))
                    .as_ptr() as *const libc::c_char))
                };
                (string).pop();
                (string).push((__tmp_33));
                (string).push(0)
            };
        }
        std_reverse_iterator_const_char_ptr_::operator_inc_8(LvalueRef::bind(&raw mut first));
    }
    __return.write(std::mem::replace((&mut string), vec![0]));
    return;
}
pub unsafe fn basic_string_convert_43(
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
pub unsafe fn basic_string_construct_48(
    __return: *mut Vec<libc::c_char>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    _a1: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let view = (view.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
    let _a1 = (_a1.as_ptr() as *const CxxAllocator<libc::c_char>);
    __return.write(
        std::slice::from_raw_parts(
            (std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                &raw const (*view),
            ))),
            (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const (*view),
            ))),
        )
        .to_vec()
        .iter()
        .copied()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>(),
    );
    return;
}
pub unsafe fn basic_string_operator_PlusEqual_49(
    self_: LvalueRef<Vec<libc::c_char>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = (self_.as_ptr() as *mut Vec<libc::c_char>);
    let view = (view.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
    return LvalueRef::bind({
        let mut __tmp_34 = {
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        let mut __tmp_35 = {
            std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        {
            (*self_).splice((*self_).len().saturating_sub(1)..(*self_).len(), {
                let mut v = ::std::slice::from_raw_parts((__tmp_34), (__tmp_35)).to_vec();
                v.push(0);
                v
            });
            &raw mut (*self_)
        }
    });
}
pub unsafe fn basic_string_append_50(
    self_: LvalueRef<Vec<libc::c_char>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = (self_.as_ptr() as *mut Vec<libc::c_char>);
    let view = (view.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
    return LvalueRef::bind({
        let mut __tmp_36 = {
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        let mut __tmp_37 = {
            std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        {
            (*self_).splice((*self_).len().saturating_sub(1)..(*self_).len(), {
                let mut v = ::std::slice::from_raw_parts((__tmp_36), (__tmp_37)).to_vec();
                v.push(0);
                v
            });
            &raw mut (*self_)
        }
    });
}
pub unsafe fn basic_string_insert_51(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut pos: usize,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = (self_.as_ptr() as *mut Vec<libc::c_char>);
    let view = (view.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
    return LvalueRef::bind({
        temporary!(__tmp_39: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_38: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (*self_).insert_chars(
                (pos),
                (*temporary!(
                    __tmp_38,
                    ({
                        temporary!(__tmp_39 = CxxAllocator::zero_init());
                        basic_string_construct_48(
                            &raw mut __tmp_38,
                            LvalueRef::bind(view),
                            LvalueRef::bind(&mut __tmp_39),
                        )
                    })
                ))
                .chars(),
            );
            &raw mut (*self_)
        }
    });
}
pub unsafe fn basic_string_find_52(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    mut pos: usize,
) -> usize {
    let self_ = (self_.as_ptr() as *const Vec<libc::c_char>);
    let view = (view.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
    return {
        temporary!(__tmp_40: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        std_basic_string_view_char__std_char_traits_char__::find_43(
            LvalueRef::bind(
                &(*(temporary!(__tmp_40 = basic_string_convert_43(LvalueRef::bind(self_),)))),
            ),
            (*view),
            pos,
        )
    };
}
pub unsafe fn basic_string_compare_53(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> i32 {
    let self_ = (self_.as_ptr() as *const Vec<libc::c_char>);
    let view = (view.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
    return {
        temporary!(__tmp_41: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        std_basic_string_view_char__std_char_traits_char__::compare_28(
            LvalueRef::bind(
                &(*(temporary!(__tmp_41 = basic_string_convert_43(LvalueRef::bind(self_),)))),
            ),
            (*view),
        )
    };
}
pub unsafe fn char_traits_eq_19(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = (a.as_ptr() as *const libc::c_char);
    let b = (b.as_ptr() as *const libc::c_char);
    return (((*a) as i32) == ((*b) as i32));
}
pub unsafe fn char_traits_lt_18(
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
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { type IndirectionResult = LvalueRef<(std_basic_string_view_char__std_char_traits_char__, i32) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(std_basic_string_view_char__std_char_traits_char__, i32) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (std_basic_string_view_char__std_char_traits_char__, i32) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { type IndirectionResult = LvalueRef<(std_basic_string_view_char__std_char_traits_char__, i32) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(std_basic_string_view_char__std_char_traits_char__, i32) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (std_basic_string_view_char__std_char_traits_char__, i32) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_basic_string_view_char__std_char_traits_char__ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Const<Self>>,)> for std_basic_string_view_char__std_char_traits_char__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_hash_std_basic_string_view_char__std_char_traits_char___
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_equal_to_std_basic_string_view_char__std_char_traits_char___
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_basic_string_view_char__std_char_traits_char__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut npos_17);
    &mut **libcc2rs::LazyStatic::get(&raw mut kName_40);
}
