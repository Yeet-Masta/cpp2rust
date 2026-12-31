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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_MinHeapNode_ptrarrarr_ {
    __empty: u8,
}
impl std_default_delete_MinHeapNode_ptrarrarr_ {
    pub unsafe fn operator_call_3_class_MinHeapNode_ptr(
        this: LvalueRef<Const<Self>>,
        mut p: *mut *mut MinHeapNode,
    ) {
        let this = (this.as_ptr() as *const std_default_delete_MinHeapNode_ptrarrarr_);
        const _: () = assert!(
            ((::std::mem::size_of::<*mut MinHeapNode>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut MinHeapNode>(),
                )))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_MinHeapNodearrarr_ {
    __empty: u8,
}
impl std_default_delete_MinHeapNodearrarr_ {
    pub unsafe fn operator_call_3_class_MinHeapNode(
        this: LvalueRef<Const<Self>>,
        mut p: *mut MinHeapNode,
    ) {
        let this = (this.as_ptr() as *const std_default_delete_MinHeapNodearrarr_);
        const _: () = assert!(
            ((::std::mem::size_of::<MinHeapNode>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<MinHeapNode>(),
                )))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_chararrarr_ {
    __empty: u8,
}
impl std_default_delete_chararrarr_ {
    pub unsafe fn operator_call_3_char(this: LvalueRef<Const<Self>>, mut p: *mut libc::c_char) {
        let this = (this.as_ptr() as *const std_default_delete_chararrarr_);
        const _: () = assert!(
            ((::std::mem::size_of::<libc::c_char>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<libc::c_char>(),
                )))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_intarrarr_ {
    __empty: u8,
}
impl std_default_delete_intarrarr_ {
    pub unsafe fn operator_call_3_int(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = (this.as_ptr() as *const std_default_delete_intarrarr_);
        const _: () = assert!(
            ((::std::mem::size_of::<i32>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<i32>(),
                )))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_MinHeap_ {
    __empty: u8,
}
impl std_default_delete_MinHeap_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut MinHeap) {
        let this = (this.as_ptr() as *const std_default_delete_MinHeap_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<MinHeap>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut *mut MinHeapNode,
        _a1: LvalueRef<std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_ >,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr() as *mut std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_ );
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_
{
    pub pointer_: *mut *mut MinHeapNode,
}
impl std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut *mut MinHeapNode) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut *mut MinHeapNode) {
        let this = (this.as_ptr() as *mut std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_ );
        let mut deleter: std_default_delete_MinHeapNode_ptrarrarr_ =
            <std_default_delete_MinHeapNode_ptrarrarr_>::default();
        std_default_delete_MinHeapNode_ptrarrarr_::operator_call_3_class_MinHeapNode_ptr(
            LvalueRef::bind(&raw const deleter),
            p,
        );
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut *mut MinHeapNode) {
        let this = (this.as_ptr() as *mut std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_ );
        let mut old: *mut *mut MinHeapNode = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_::__destroy ( LvalueRef::bind(this ) , old , ) ;
        }
    }
    pub unsafe fn __assign_8_class_MinHeapNode_ptrptr_struct_std_default_delete_class_MinHeapNode_ptrarrarr__1(
        this: LvalueRef<Self>,
        mut p: *mut *mut MinHeapNode,
        _a1: LvalueRef<std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_ >,
    ) {
        let this = (this.as_ptr() as *mut std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_ );
        let _a1 = (_a1.as_ptr() as *mut std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_ );
        std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_::__reset ( LvalueRef::bind(this ) , p , ) ;
    }
}
impl Default
    for std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_
{
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_ { pointer_ : std::ptr::null_mut() , }
        }
    }
}
impl std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut MinHeapNode,
        _a1: LvalueRef<
            std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_,
        >,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr() as *mut std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_ );
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_ {
    pub pointer_: *mut MinHeapNode,
}
impl std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut MinHeapNode) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut MinHeapNode) {
        let this = (this.as_ptr() as *mut std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_ );
        let mut deleter: std_default_delete_MinHeapNodearrarr_ =
            <std_default_delete_MinHeapNodearrarr_>::default();
        std_default_delete_MinHeapNodearrarr_::operator_call_3_class_MinHeapNode(
            LvalueRef::bind(&raw const deleter),
            p,
        );
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut MinHeapNode) {
        let this = (this.as_ptr() as *mut std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_ );
        let mut old: *mut MinHeapNode = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_::__destroy ( LvalueRef::bind(this ) , old , ) ;
        }
    }
    pub unsafe fn __assign_8_class_MinHeapNode_ptr_struct_std_default_delete_class_MinHeapNodearrarr__1(
        this: LvalueRef<Self>,
        mut p: *mut MinHeapNode,
        _a1: LvalueRef<
            std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_,
        >,
    ) {
        let this = (this.as_ptr() as *mut std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_ );
        let _a1 = (_a1.as_ptr() as *mut std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_ );
        std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_::__reset ( LvalueRef::bind(this ) , p , ) ;
    }
}
impl Default
    for std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_
{
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_char_ptr__std_default_delete_chararrarr___true_ {
    pub pointer_: *mut libc::c_char,
}
impl std___unique_ptr_data_char_ptr__std_default_delete_chararrarr___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut libc::c_char) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut libc::c_char) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_char_ptr__std_default_delete_chararrarr___true_);
        let mut deleter: std_default_delete_chararrarr_ =
            <std_default_delete_chararrarr_>::default();
        std_default_delete_chararrarr_::operator_call_3_char(
            LvalueRef::bind(&raw const deleter),
            p,
        );
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr()
            as *mut std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    pub pointer_: *mut i32,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_);
        let mut deleter: std_default_delete_intarrarr_ = <std_default_delete_intarrarr_>::default();
        std_default_delete_intarrarr_::operator_call_3_int(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std___unique_ptr_data_MinHeap_ptr__std_default_delete_MinHeap___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut MinHeap,
        _a1: LvalueRef<std___unique_ptr_data_MinHeap_ptr__std_default_delete_MinHeap___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr()
            as *mut std___unique_ptr_data_MinHeap_ptr__std_default_delete_MinHeap___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_MinHeap_ptr__std_default_delete_MinHeap___true_ {
    pub pointer_: *mut MinHeap,
}
impl std___unique_ptr_data_MinHeap_ptr__std_default_delete_MinHeap___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut MinHeap) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut MinHeap) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_MinHeap_ptr__std_default_delete_MinHeap___true_);
        let mut deleter: std_default_delete_MinHeap_ = <std_default_delete_MinHeap_>::default();
        std_default_delete_MinHeap_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ {
    pub unsafe fn constructor_1_1(this: *mut Self) {
        (&raw mut (*this).data_).write(<std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_ >::default() );
    }
}
impl std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ {
    pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut *mut MinHeapNode) {
        std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_::constructor_2(&raw mut (*this).data_, p ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ {
    data_:
        std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_,
}
impl std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<
            std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__,
        >,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ );
        std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_::constructor_4_1(&raw mut (*this).data_, std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__::release ( LvalueRef::bind(&raw mut ( * other ) ) , ) , LvalueRef::bind(& mut ( * other ) . data_ ), TrueType ) ;
    }
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<*mut MinHeapNode> {
        let this = (this.as_ptr() as *const std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ );
        return LvalueRef::bind(&mut (*(*this).data_.pointer_.offset((i) as isize)));
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut *mut MinHeapNode {
        let this = (this.as_ptr() as *mut std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ );
        let mut p: *mut *mut MinHeapNode = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible
    for std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ );
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut *mut MinHeapNode = (*this).data_.pointer_;
                std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable
    for std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__
{
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__,
        >,
    ) -> LvalueRef<std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__>
    {
        let this = (this.as_ptr() as *mut std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ );
        let other = (other.as_ptr() as *mut std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ );
        ({
            let _p: *mut *mut MinHeapNode  = std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__::release ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
            let _arg1: *mut std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_  = & mut ( * other ) . data_ ;
            std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_::__assign_8_class_MinHeapNode_ptrptr_struct_std_default_delete_class_MinHeapNode_ptrarrarr__1 ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , LvalueRef ::bind ( _arg1 ) , )
        });
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__ {
    pub unsafe fn constructor_1_1(this: *mut Self) {
        (&raw mut (*this).data_).write(<std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_ >::default() );
    }
}
impl std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__ {
    pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut MinHeapNode) {
        std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_::constructor_2(&raw mut (*this).data_, p ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__ {
    data_: std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_,
}
impl std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__>,
    ) {
        let other = (other.as_ptr()
            as *mut std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__);
        std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_::constructor_4_1(&raw mut (*this).data_, std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__::release ( LvalueRef::bind(&raw mut ( * other ) ) , ) , LvalueRef::bind(& mut ( * other ) . data_ ), TrueType ) ;
    }
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<MinHeapNode> {
        let this = (this.as_ptr()
            as *const std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_.offset((i) as isize)));
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut MinHeapNode {
        let this = (this.as_ptr()
            as *mut std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__);
        let mut p: *mut MinHeapNode = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut MinHeapNode = (*this).data_.pointer_;
                std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__>,
    ) -> LvalueRef<std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__> {
        let this = (this.as_ptr()
            as *mut std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__);
        let other = (other.as_ptr()
            as *mut std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__);
        ({
            let _p: *mut MinHeapNode =
                std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__::release(
                    LvalueRef::bind(&raw mut (*other)),
                );
            let _arg1: *mut std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_  = & mut ( * other ) . data_ ;
            std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_::__assign_8_class_MinHeapNode_ptr_struct_std_default_delete_class_MinHeapNodearrarr__1 ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , LvalueRef ::bind ( _arg1 ) , )
        });
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_unique_ptr_chararrarr__std_default_delete_chararrarr__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut libc::c_char) {
        std___unique_ptr_data_char_ptr__std_default_delete_chararrarr___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_chararrarr__std_default_delete_chararrarr__ {
    data_: std___unique_ptr_data_char_ptr__std_default_delete_chararrarr___true_,
}
impl std_unique_ptr_chararrarr__std_default_delete_chararrarr__ {
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<libc::c_char> {
        let this =
            (this.as_ptr() as *const std_unique_ptr_chararrarr__std_default_delete_chararrarr__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_.offset((i) as isize)));
    }
}
impl Destructible for std_unique_ptr_chararrarr__std_default_delete_chararrarr__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut std_unique_ptr_chararrarr__std_default_delete_chararrarr__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut libc::c_char = (*this).data_.pointer_;
                std___unique_ptr_data_char_ptr__std_default_delete_chararrarr___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut i32) {
        std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    data_: std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_,
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    ) {
        let other =
            (other.as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__);
        std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_intarrarr__std_default_delete_intarrarr__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<i32> {
        let this =
            (this.as_ptr() as *const std_unique_ptr_intarrarr__std_default_delete_intarrarr__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_.offset((i) as isize)));
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = (this.as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__);
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_MinHeap__std_default_delete_MinHeap__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut MinHeap) {
        std___unique_ptr_data_MinHeap_ptr__std_default_delete_MinHeap___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_MinHeap__std_default_delete_MinHeap__ {
    data_: std___unique_ptr_data_MinHeap_ptr__std_default_delete_MinHeap___true_,
}
impl std_unique_ptr_MinHeap__std_default_delete_MinHeap__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_MinHeap__std_default_delete_MinHeap__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_MinHeap__std_default_delete_MinHeap__);
        std___unique_ptr_data_MinHeap_ptr__std_default_delete_MinHeap___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_MinHeap__std_default_delete_MinHeap__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<MinHeap> {
        let this = (this.as_ptr() as *const std_unique_ptr_MinHeap__std_default_delete_MinHeap__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut MinHeap {
        let this = (this.as_ptr() as *mut std_unique_ptr_MinHeap__std_default_delete_MinHeap__);
        let mut p: *mut MinHeap = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_MinHeap__std_default_delete_MinHeap__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_MinHeap__std_default_delete_MinHeap__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut MinHeap = (*this).data_.pointer_;
                std___unique_ptr_data_MinHeap_ptr__std_default_delete_MinHeap___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_0(
    __return: *mut std_unique_ptr_MinHeap__std_default_delete_MinHeap__,
    args: RvalueRef<MinHeap>,
) {
    let args = (args.as_ptr() as *mut MinHeap);
    std_unique_ptr_MinHeap__std_default_delete_MinHeap__::constructor_3_1(__return, {
        let __p: *mut MinHeap = Box::leak(Box::new(<MinHeap>::zero_init()));
        MinHeap::constructor_3(__p, RvalueRef::bind(args));
        __p
    });
    return;
}
pub unsafe fn make_unique_1(
    __return: *mut std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__,
    mut size: usize,
) {
    std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__::constructor_3_2(__return, Box::leak((0..size ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut MinHeapNode ]>>()) .as_mut_ptr() ) ;
    return;
}
pub unsafe fn make_unique_2(
    __return: *mut std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__,
    mut size: usize,
) {
    std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__::constructor_3_2(
        __return,
        Box::leak(
            (0..size)
                .map(|_| <MinHeapNode>::default())
                .collect::<Box<[MinHeapNode]>>(),
        )
        .as_mut_ptr(),
    );
    return;
}
pub unsafe fn make_unique_3(
    __return: *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__,
    mut size: usize,
) {
    std_unique_ptr_intarrarr__std_default_delete_intarrarr__::constructor_3_1(
        __return,
        Box::leak((0..size).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr(),
    );
    return;
}
pub unsafe fn make_unique_4(
    __return: *mut std_unique_ptr_chararrarr__std_default_delete_chararrarr__,
    mut size: usize,
) {
    std_unique_ptr_chararrarr__std_default_delete_chararrarr__::constructor_3_1(
        __return,
        Box::leak(
            (0..size)
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        )
        .as_mut_ptr(),
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct MinHeapNode {
    pub data: libc::c_char,
    pub freq: i32,
    pub left: *mut MinHeapNode,
    pub right: *mut MinHeapNode,
}
impl MinHeapNode {
    pub unsafe fn IsLeaf(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const MinHeapNode);
        return (((*this).left).is_null()) && (((*this).right).is_null());
    }
}
pub unsafe fn Swap_5(a: LvalueRef<MinHeapNode>, b: LvalueRef<MinHeapNode>) {
    let a = (a.as_ptr() as *mut MinHeapNode);
    let b = (b.as_ptr() as *mut MinHeapNode);
    let mut t: MinHeapNode = MinHeapNode {
        data: (*a).data,
        freq: (*a).freq,
        left: (*a).left,
        right: (*a).right,
    };
    (*a) = MinHeapNode {
        data: (*b).data,
        freq: (*b).freq,
        left: (*b).left,
        right: (*b).right,
    };
    (*b) = MinHeapNode {
        data: t.data,
        freq: t.freq,
        left: t.left,
        right: t.right,
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct MinHeap {
    pub size: i32,
    pub capacity: i32,
    pub arr: std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__,
    pub next: i32,
    pub alloc: std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__,
}
impl MinHeap {
    pub unsafe fn Alloc(
        this: LvalueRef<Self>,
        mut data: libc::c_char,
        mut freq: i32,
    ) -> *mut MinHeapNode {
        let this = (this.as_ptr() as *mut MinHeap);
        ( * ((( { let _i: usize  = ( ( * this ) . next as usize ) ; std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . alloc ) , _i , ) } ) ).as_ptr() as *mut MinHeapNode ) ) = MinHeapNode { data : data , freq : freq , left : std::ptr::null_mut() , right : std::ptr::null_mut() , } ;
        return ( & mut ( * ((( { let _i: usize  = ( ( * this ) . next .postfix_inc() as usize ) ; std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . alloc ) , _i , ) } ) ).as_ptr() as *mut MinHeapNode ) ) as *mut MinHeapNode ) ;
    }
    pub unsafe fn Heapify(this: LvalueRef<Self>, mut idx: i32) {
        let this = (this.as_ptr() as *mut MinHeap);
        let mut smallest: i32 = idx;
        let mut left: i32 = (((2) * (idx)) + (1));
        let mut right: i32 = (((2) * (idx)) + (2));
        if ( ( ( left ) < ( ( * this ) . size ) ) ) && ( ( ( ( * ( * ((std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . arr ) , ( left as usize ) , ) ).as_ptr() as *mut *mut MinHeapNode ) ) ) . freq ) < ( ( * ( * ((std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . arr ) , ( smallest as usize ) , ) ).as_ptr() as *mut *mut MinHeapNode ) ) ) . freq ) ) ) { smallest = left ;
}
        if ( ( ( right ) < ( ( * this ) . size ) ) ) && ( ( ( ( * ( * ((std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . arr ) , ( right as usize ) , ) ).as_ptr() as *mut *mut MinHeapNode ) ) ) . freq ) < ( ( * ( * ((std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . arr ) , ( smallest as usize ) , ) ).as_ptr() as *mut *mut MinHeapNode ) ) ) . freq ) ) ) { smallest = right ;
}
        if ((smallest) != (idx)) {
            ({
                let _a: *mut MinHeapNode  = & mut ( * ( * ((std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . arr ) , ( smallest as usize ) , ) ).as_ptr() as *mut *mut MinHeapNode ) ) ) ;
                let _b: *mut MinHeapNode  = & mut ( * ( * ((std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . arr ) , ( idx as usize ) , ) ).as_ptr() as *mut *mut MinHeapNode ) ) ) ;
                Swap_5(LvalueRef::bind(_a), LvalueRef::bind(_b))
            });
            MinHeap::Heapify(LvalueRef::bind(this), smallest);
        }
    }
    pub unsafe fn ExtractMin(this: LvalueRef<Self>) -> *mut MinHeapNode {
        let this = (this.as_ptr() as *mut MinHeap);
        let mut out : *mut MinHeapNode = ( * ((std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . arr ) , 0_usize , ) ).as_ptr() as *mut *mut MinHeapNode ) ) ;
        (*this).size.prefix_dec();
        ( * ((std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . arr ) , 0_usize , ) ).as_ptr() as *mut *mut MinHeapNode ) ) = ( * ((( { let _i: usize  = ( ( * this ) . size as usize ) ; std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . arr ) , _i , ) } ) ).as_ptr() as *mut *mut MinHeapNode ) ) ;
        MinHeap::Heapify(LvalueRef::bind(this), 0);
        return out;
    }
    pub unsafe fn Insert(this: LvalueRef<Self>, mut node: *mut MinHeapNode) {
        let this = (this.as_ptr() as *mut MinHeap);
        (*this).size.prefix_inc();
        let mut i: i32 = (((*this).size) - (1));
        'loop_: while ( ( ( i ) != ( 0 ) ) ) && ( ( ( ( * node ) . freq ) < ( ( * ( * ((std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . arr ) , ( ( ( ( ( ( ( i ) - ( 1 ) ) ) ) / ( 2 ) ) ) as usize ) , ) ).as_ptr() as *mut *mut MinHeapNode ) ) ) . freq ) ) ) { ( * ((std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . arr ) , ( i as usize ) , ) ).as_ptr() as *mut *mut MinHeapNode ) ) = ( * ((std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . arr ) , ( ( ( ( ( ( ( i ) - ( 1 ) ) ) ) / ( 2 ) ) ) as usize ) , ) ).as_ptr() as *mut *mut MinHeapNode ) ) ;
i = ( ( ( ( ( i ) - ( 1 ) ) ) ) / ( 2 ) ) ;
}
        ( * ((std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . arr ) , ( i as usize ) , ) ).as_ptr() as *mut *mut MinHeapNode ) ) = node ;
    }
    pub unsafe fn Build(
        this: LvalueRef<Self>,
        data: LvalueRef<std_unique_ptr_chararrarr__std_default_delete_chararrarr__>,
        freq: LvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
        mut n: i32,
    ) {
        let this = (this.as_ptr() as *mut MinHeap);
        let data =
            (data.as_ptr() as *mut std_unique_ptr_chararrarr__std_default_delete_chararrarr__);
        let freq = (freq.as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (n)) {
                'for_body: {
                    ( * ((( { let _i: usize  = ( ( * this ) . size .postfix_inc() as usize ) ; std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . arr ) , _i , ) } ) ).as_ptr() as *mut *mut MinHeapNode ) ) = ( { let _data: libc::c_char  = ( * ((std_unique_ptr_chararrarr__std_default_delete_chararrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * data ) ) , ( i as usize ) , ) ).as_ptr() as *mut libc::c_char ) ) ; let _freq: i32  = ( * ((std_unique_ptr_intarrarr__std_default_delete_intarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * freq ) ) , ( i as usize ) , ) ).as_ptr() as *mut i32 ) ) ; MinHeap::Alloc ( LvalueRef::bind(this ) , _data , _freq , ) } ) ;
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: i32 = ((((*this).size) - (2)) / (2));
            'loop_: while ((i) >= (0)) {
                'for_body: {
                    MinHeap::Heapify(LvalueRef::bind(this), i);
                }
                i.prefix_dec();
            }
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<MinHeap>) {
        let _a0 = (_a0.as_ptr() as *mut MinHeap);
        (&raw mut (*this).size).write((*_a0).size);
        (&raw mut (*this).capacity).write((*_a0).capacity);
        std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__::constructor_6(&raw mut (*this).arr, RvalueRef::bind(& mut ( * _a0 ) . arr )) ;
        (&raw mut (*this).next).write((*_a0).next);
        std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__::constructor_6(
            &raw mut (*this).alloc,
            RvalueRef::bind(&mut (*_a0).alloc),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).size).write(0_i32);
        (&raw mut (*this).capacity).write(0_i32);
        std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__::constructor_1_1(&raw mut (*this).arr) ;
        (&raw mut (*this).next).write(0_i32);
        std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__::constructor_1_1(
            &raw mut (*this).alloc,
        );
    }
}
pub unsafe fn AllocMinHeap_6(
    __return: *mut std_unique_ptr_MinHeap__std_default_delete_MinHeap__,
    mut capacity: i32,
) {
    object!(
        minHeap,
        (std_unique_ptr_MinHeap__std_default_delete_MinHeap__),
        |minHeap| {
            temporary!(__tmp_0: MinHeap = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_0, {
                    (&raw mut (*&raw mut __tmp_0).size).write(0);
                    (&raw mut (*&raw mut __tmp_0).capacity).write(capacity);
                    make_unique_1(&raw mut (*&raw mut __tmp_0).arr, (capacity as usize));
                    (&raw mut (*&raw mut __tmp_0).next).write(0);
                    make_unique_2(&raw mut (*&raw mut __tmp_0).alloc, 10000_usize);
                });
                make_unique_0(minHeap, RvalueRef::bind(&mut __tmp_0))
            })
        }
    );
    std_unique_ptr_MinHeap__std_default_delete_MinHeap__::constructor_6(
        __return,
        RvalueRef::bind(&mut minHeap),
    );
    return;
}
pub unsafe fn Huffman_7(
    __return: *mut std_unique_ptr_MinHeap__std_default_delete_MinHeap__,
    data: LvalueRef<std_unique_ptr_chararrarr__std_default_delete_chararrarr__>,
    freq: LvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    mut size: i32,
) {
    let data = (data.as_ptr() as *mut std_unique_ptr_chararrarr__std_default_delete_chararrarr__);
    let freq = (freq.as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__);
    object!(
        minHeap,
        (std_unique_ptr_MinHeap__std_default_delete_MinHeap__),
        |minHeap| AllocMinHeap_6(minHeap, size,)
    );
    MinHeap::Build(
        LvalueRef::bind(
            &raw mut (*((std_unique_ptr_MinHeap__std_default_delete_MinHeap__::operator_deref(
                LvalueRef::bind(&raw const minHeap),
            ))
            .as_ptr() as *mut MinHeap)),
        ),
        LvalueRef::bind(data),
        LvalueRef::bind(freq),
        size,
    );
    'loop_: while (((*((std_unique_ptr_MinHeap__std_default_delete_MinHeap__::operator_deref(
        LvalueRef::bind(&raw const minHeap),
    ))
    .as_ptr() as *mut MinHeap))
        .size)
        != (1))
    {
        let mut left: *mut MinHeapNode = MinHeap::ExtractMin(LvalueRef::bind(
            &raw mut (*((std_unique_ptr_MinHeap__std_default_delete_MinHeap__::operator_deref(
                LvalueRef::bind(&raw const minHeap),
            ))
            .as_ptr() as *mut MinHeap)),
        ));
        let mut right: *mut MinHeapNode = MinHeap::ExtractMin(LvalueRef::bind(
            &raw mut (*((std_unique_ptr_MinHeap__std_default_delete_MinHeap__::operator_deref(
                LvalueRef::bind(&raw const minHeap),
            ))
            .as_ptr() as *mut MinHeap)),
        ));
        let mut top: *mut MinHeapNode = MinHeap::Alloc(
            LvalueRef::bind(
                &raw mut (*((std_unique_ptr_MinHeap__std_default_delete_MinHeap__::operator_deref(
                    LvalueRef::bind(&raw const minHeap),
                ))
                .as_ptr() as *mut MinHeap)),
            ),
            ('$' as libc::c_char),
            (((*left).freq) + ((*right).freq)),
        );
        (*top).left = left;
        (*top).right = right;
        MinHeap::Insert(
            LvalueRef::bind(
                &raw mut (*((std_unique_ptr_MinHeap__std_default_delete_MinHeap__::operator_deref(
                    LvalueRef::bind(&raw const minHeap),
                ))
                .as_ptr() as *mut MinHeap)),
            ),
            top,
        );
    }
    std_unique_ptr_MinHeap__std_default_delete_MinHeap__::constructor_6(
        __return,
        RvalueRef::bind(&mut minHeap),
    );
    return;
}
pub unsafe fn CollectCode_8(
    arr: LvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    mut top: i32,
    out: LvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    next: LvalueRef<i32>,
) {
    let arr = (arr.as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__);
    let out = (out.as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__);
    let next = (next.as_ptr() as *mut i32);
    (*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
        LvalueRef::bind(&raw const (*out)),
        ((*next) as usize),
    ))
    .as_ptr() as *mut i32)) = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (top)) {
            'for_body: {
                (*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                    LvalueRef::bind(&raw const (*out)),
                    ((*next) as usize),
                ))
                .as_ptr() as *mut i32)) =
                    ((*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                        LvalueRef::bind(&raw const (*out)),
                        ((*next) as usize),
                    ))
                    .as_ptr() as *mut i32))
                        * (10));
                ( * ((std_unique_ptr_intarrarr__std_default_delete_intarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * out ) ) , ( ( * next ) as usize ) , ) ).as_ptr() as *mut i32 ) ) = ( ( ( * ((std_unique_ptr_intarrarr__std_default_delete_intarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * out ) ) , ( ( * next ) as usize ) , ) ).as_ptr() as *mut i32 ) ) ) + ( ( * ((std_unique_ptr_intarrarr__std_default_delete_intarrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * arr ) ) , ( i as usize ) , ) ).as_ptr() as *mut i32 ) ) ) ) ;
            }
            i.prefix_inc();
        }
    }
    (*next).prefix_inc();
}
pub unsafe fn CollectCodes_9(
    mut root: *mut MinHeapNode,
    arr: LvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    mut top: i32,
    out: LvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    next: LvalueRef<i32>,
) {
    let arr = (arr.as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__);
    let out = (out.as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__);
    let next = (next.as_ptr() as *mut i32);
    if !(((*root).left).is_null()) {
        (*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
            LvalueRef::bind(&raw const (*arr)),
            (top as usize),
        ))
        .as_ptr() as *mut i32)) = 0;
        CollectCodes_9(
            (*root).left,
            LvalueRef::bind(arr),
            ((top) + (1)),
            LvalueRef::bind(out),
            LvalueRef::bind(next),
        );
    }
    if !(((*root).right).is_null()) {
        (*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
            LvalueRef::bind(&raw const (*arr)),
            (top as usize),
        ))
        .as_ptr() as *mut i32)) = 1;
        CollectCodes_9(
            (*root).right,
            LvalueRef::bind(arr),
            ((top) + (1)),
            LvalueRef::bind(out),
            LvalueRef::bind(next),
        );
    }
    if MinHeapNode::IsLeaf(LvalueRef::bind(&raw const (*(root).cast_const()))) {
        CollectCode_8(
            LvalueRef::bind(arr),
            top,
            LvalueRef::bind(out),
            LvalueRef::bind(next),
        );
    }
}
pub unsafe fn HuffmanCodes_10(
    __return: *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__,
    data: LvalueRef<std_unique_ptr_chararrarr__std_default_delete_chararrarr__>,
    freq: LvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    mut size: i32,
) {
    let data = (data.as_ptr() as *mut std_unique_ptr_chararrarr__std_default_delete_chararrarr__);
    let freq = (freq.as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__);
    object!(
        minHeap,
        (std_unique_ptr_MinHeap__std_default_delete_MinHeap__),
        |minHeap| Huffman_7(minHeap, LvalueRef::bind(data), LvalueRef::bind(freq), size,)
    );
    let mut root: *mut MinHeapNode = MinHeap::ExtractMin(LvalueRef::bind(
        &raw mut (*((std_unique_ptr_MinHeap__std_default_delete_MinHeap__::operator_deref(
            LvalueRef::bind(&raw const minHeap),
        ))
        .as_ptr() as *mut MinHeap)),
    ));
    object!(
        arr,
        (std_unique_ptr_intarrarr__std_default_delete_intarrarr__),
        |arr| make_unique_3(arr, 100_usize,)
    );
    object!(
        out,
        (std_unique_ptr_intarrarr__std_default_delete_intarrarr__),
        |out| make_unique_3(out, 100_usize,)
    );
    let mut top: i32 = 0;
    let mut next: i32 = 0;
    CollectCodes_9(
        root,
        LvalueRef::bind(&mut arr),
        top,
        LvalueRef::bind(&mut out),
        LvalueRef::bind(&mut next),
    );
    std_unique_ptr_intarrarr__std_default_delete_intarrarr__::constructor_6(
        __return,
        RvalueRef::bind(&mut out),
    );
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut size: i32 = 6;
    let mut arr1: [libc::c_char; 6] = [
        ('a' as libc::c_char),
        ('b' as libc::c_char),
        ('c' as libc::c_char),
        ('d' as libc::c_char),
        ('e' as libc::c_char),
        ('f' as libc::c_char),
    ];
    let mut arr2: [i32; 6] = [5, 9, 12, 13, 16, 45];
    object!(
        data,
        (std_unique_ptr_chararrarr__std_default_delete_chararrarr__),
        |data| make_unique_4(data, (size as usize),)
    );
    object!(
        freq,
        (std_unique_ptr_intarrarr__std_default_delete_intarrarr__),
        |freq| make_unique_3(freq, (size as usize),)
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (size)) {
            'for_body: {
                (*((std_unique_ptr_chararrarr__std_default_delete_chararrarr__::operator_index(
                    LvalueRef::bind(&raw const data),
                    (i as usize),
                ))
                .as_ptr() as *mut libc::c_char)) = arr1[(i) as usize];
                (*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                    LvalueRef::bind(&raw const freq),
                    (i as usize),
                ))
                .as_ptr() as *mut i32)) = arr2[(i) as usize];
            }
            i.prefix_inc();
        }
    }
    object!(
        out,
        (std_unique_ptr_intarrarr__std_default_delete_intarrarr__),
        |out| HuffmanCodes_10(
            out,
            LvalueRef::bind(&mut data),
            LvalueRef::bind(&mut freq),
            size,
        )
    );
    assert!(
        (((*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
            LvalueRef::bind(&raw const out),
            0_usize,
        ))
        .as_ptr() as *mut i32))
            == (0))
            && ((*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(&raw const out),
                1_usize,
            ))
            .as_ptr() as *mut i32))
                == (100))
            && ((*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(&raw const out),
                2_usize,
            ))
            .as_ptr() as *mut i32))
                == (101))
            && ((*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(&raw const out),
                3_usize,
            ))
            .as_ptr() as *mut i32))
                == (1100))
            && ((*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(&raw const out),
                4_usize,
            ))
            .as_ptr() as *mut i32))
                == (1101))
            && ((*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(&raw const out),
                5_usize,
            ))
            .as_ptr() as *mut i32))
                == (111)))
    );
    return 0;
}
impl MoveAssignable for std_unique_ptr_MinHeap__std_default_delete_MinHeap__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_MinHeap__std_default_delete_MinHeap__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_chararrarr__std_default_delete_chararrarr__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_chararrarr__std_default_delete_chararrarr__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_intarrarr__std_default_delete_intarrarr__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
