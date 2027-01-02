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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int__int___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_int__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int__int___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *const (i32, i32);
    type Reference = LvalueRef<Const<(i32, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_S__true__ {
    base_: std___cpp2rust_tree_iterator_S__true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_S__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_S__true__ {
    type DifferenceType = isize;
    type ValueType = S;
    type Pointer = *const S;
    type Reference = LvalueRef<Const<S>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_new_node_0(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args: LvalueRef<Const<(i32, i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_int__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let args = args.as_ptr() as *const (i32, i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_int__int__::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<S>>>,
    args: LvalueRef<Const<S>>,
) -> *mut std___cpp2rust_tree_node_S_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<S>;
    let args = args.as_ptr() as *const S;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_S_ =
                Box::leak(Box::new(<std___cpp2rust_tree_node_S_>::zero_init()));
            std___cpp2rust_tree_node_S_::constructor_1_1(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<S>>>,
    args: RvalueRef<S>,
) -> *mut std___cpp2rust_tree_node_S_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<S>;
    let args = args.as_ptr() as *mut S;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_S_ =
                Box::leak(Box::new(<std___cpp2rust_tree_node_S_>::zero_init()));
            std___cpp2rust_tree_node_S_::constructor_1_2(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args: RvalueRef<(i32, i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_int__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let args = args.as_ptr() as *mut (i32, i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_int__int__::constructor_1_2(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_4(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_int__int__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_5(
    allocator: LvalueRef<Const<CxxAllocator<S>>>,
    mut object: *mut std___cpp2rust_tree_node_S_,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<S>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_6(
    __return: *mut CxxAllocator<S>,
    allocator: LvalueRef<Const<CxxAllocator<S>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<S>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_7(
    __return: *mut CxxAllocator<(i32, i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_8(
    a: LvalueRef<Const<CxxAllocator<S>>>,
    b: LvalueRef<Const<CxxAllocator<S>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<S>;
    let b = b.as_ptr() as *const CxxAllocator<S>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_9(
    a: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_10(
    a: LvalueRef<Const<CxxAllocator<S>>>,
    b: LvalueRef<Const<CxxAllocator<S>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<S>;
    let b = b.as_ptr() as *const CxxAllocator<S>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_11(
    a: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_12(
    allocator: LvalueRef<CxxAllocator<S>>,
    other: LvalueRef<CxxAllocator<S>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<S>;
    let other = other.as_ptr() as *mut CxxAllocator<S>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_13(
    allocator: LvalueRef<CxxAllocator<(i32, i32)>>,
    other: LvalueRef<CxxAllocator<(i32, i32)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    let other = other.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_14(
    allocator: LvalueRef<CxxAllocator<S>>,
    other: LvalueRef<Const<CxxAllocator<S>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<S>;
    let other = other.as_ptr() as *const CxxAllocator<S>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_15(
    allocator: LvalueRef<CxxAllocator<(i32, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    let other = other.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_pair_int__int__ {
    __empty: EmptyObject,
}
impl std_less_std_pair_int__int__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<(i32, i32)>>,
        b: LvalueRef<Const<(i32, i32)>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_std_pair_int__int__;
        let a = a.as_ptr() as *const (i32, i32);
        let b = b.as_ptr() as *const (i32, i32);
        return LessThanComparable::is_less((a).bind_lvalue_const(), (b).bind_lvalue_const());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_S_ {
    __empty: EmptyObject,
}
impl std_less_S_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<S>>,
        b: LvalueRef<Const<S>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_S_;
        let a = a.as_ptr() as *const S;
        let b = b.as_ptr() as *const S;
        return {
            let _a: *const S = a;
            operator_lt_16(LvalueRef::bind(_a), LvalueRef::bind(b))
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_std_pair_int__int__ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_set_std_pair_int__int__ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, i32)>>) -> LvalueRef<Const<(i32, i32)>> {
        let value = value.as_ptr() as *const (i32, i32);
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_S_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_set_S_ {
    pub unsafe fn key(value: LvalueRef<Const<S>>) -> LvalueRef<Const<S>> {
        let value = value.as_ptr() as *const S;
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_int__int__,
    pub __allocator_: *mut CxxAllocator<(i32, i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_int__int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(i32, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_int__int__  = ( * this ) . __node_ ; __cpp2rust_delete_4 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__ {
    pub __node_: *mut std___cpp2rust_tree_node_S_,
    pub __allocator_: *mut CxxAllocator<S>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__,
        >,
    ) {
        let other = other.as_ptr()
            as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__;
        (&raw mut (*this).__node_).write((*other).__node_);
        (&raw mut (*this).__allocator_).write((*other).__allocator_);
        (*other).__node_ = std::ptr::null_mut();
        (*other).__allocator_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__,
        >,
    ) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__;
        let other = other.as_ptr()
            as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__;
        let mut node: *mut std___cpp2rust_tree_node_S_ = (*this).__node_;
        (*this).__node_ = (*other).__node_;
        (*other).__node_ = node;
        let mut allocator: *mut CxxAllocator<S> = (*this).__allocator_;
        (*this).__allocator_ = (*other).__allocator_;
        (*other).__allocator_ = allocator;
    }
}
impl MoveAssignable
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__
{
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__,
        >,
    ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__>
    {
        let this = this.as_ptr()
            as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__;
        let other = other.as_ptr()
            as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__;
        object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__::constructor_3(RvalueRef::bind(other )));
        if (this) != (other) {
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__::swap(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut taken),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__;
        if !(((*this).__node_).is_null()) {
            {
                let _allocator: *const CxxAllocator<S> = &(*(*this).__allocator_);
                let _object: *mut std___cpp2rust_tree_node_S_ = (*this).__node_;
                __cpp2rust_delete_5(LvalueRef::bind(_allocator), _object)
            };
        }
        {
            let __p = (*this).__allocator_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__ {
                __node_: std::ptr::null_mut(),
                __allocator_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_S__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S___
{
    pub position: std___cpp2rust_tree_iterator_S__true_,
    pub inserted: bool,
    pub node: std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__,
}
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_S__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_S__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_S__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S___  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_S__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_S__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S___ { position : <std___cpp2rust_tree_iterator_S__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_int__int__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(i32, i32)>>) {
        let args = args.as_ptr() as *const (i32, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_int__int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<(i32, i32)>) {
        let args = args.as_ptr() as *mut (i32, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_rvalue(),));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise, CopyAssignable,
)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_tree_node_std_pair_int__int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, i32),
}
impl std___cpp2rust_tree_node_S_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<S>>) {
        let args = args.as_ptr() as *const S;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write(*args);
    }
}
impl std___cpp2rust_tree_node_S_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<S>) {
        let args = args.as_ptr() as *mut S;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write(*args);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_S_ {
    pub __base: std___cpp2rust_tree_link,
    pub value: S,
}
pub unsafe fn __cpp2rust_tree_next_17(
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
    'loop_: while (link) == ((*parent).right) {
        link = parent;
        parent = (*parent).parent;
    }
    return if ((*link).right) != (parent) {
        parent
    } else {
        link
    };
}
pub unsafe fn __cpp2rust_tree_previous_18(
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
    'loop_: while (link) == ((*parent).left) {
        link = parent;
        parent = (*parent).parent;
    }
    return parent;
}
pub unsafe fn __cpp2rust_tree_replace_19(
    mut header: *mut std___cpp2rust_tree_link,
    mut from: *mut std___cpp2rust_tree_link,
    mut to: *mut std___cpp2rust_tree_link,
) {
    let mut parent: *mut std___cpp2rust_tree_link = (*from).parent;
    if (parent) == (header) {
        (*header).parent = to;
    } else if (from) == ((*parent).left) {
        (*parent).left = to;
    } else {
        (*parent).right = to;
    }
    if !((to).is_null()) {
        (*to).parent = parent;
    }
}
pub unsafe fn __cpp2rust_tree_rotate_left_20(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_19(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_21(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_19(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_22(
    mut header: *mut std___cpp2rust_tree_link,
    mut parent: *mut std___cpp2rust_tree_link,
    mut left: bool,
    mut link: *mut std___cpp2rust_tree_link,
) {
    (*link).parent = parent;
    (*link).left = std::ptr::null_mut();
    (*link).right = std::ptr::null_mut();
    (*link).red = true;
    if (parent) == (header) {
        (*header).parent = link;
        (*header).left = link;
        (*header).right = link;
    } else if left {
        (*parent).left = link;
        if (parent) == ((*header).left) {
            (*header).left = link;
        }
    } else {
        (*parent).right = link;
        if (parent) == ((*header).right) {
            (*header).right = link;
        }
    }
    'loop_: while ((link) != ((*header).parent)) && ((*(*link).parent).red) {
        parent = (*link).parent;
        let mut grandparent: *mut std___cpp2rust_tree_link = (*parent).parent;
        let mut parent_left: bool = (parent) == ((*grandparent).left);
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
            if (link) == ((*parent).right) {
                __cpp2rust_tree_rotate_left_20(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_21(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
                __cpp2rust_tree_rotate_right_21(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_20(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<(i32, i32)>> {
        let this = this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_int__int___true_;
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_int__int__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_int__int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *const (i32, i32) {
        let this = this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_int__int___true_;
        return (&raw mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_int__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_int__int__))
            .value as *mut (i32, i32))
            .cast_const();
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_int__int___true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_int__int___true_;
        (*this).__link_ = __cpp2rust_tree_next_17((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
        let this = this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_int__int___true_;
        let mut old: std___cpp2rust_tree_iterator_std_pair_int__int___true_ = *this;
        (*this).__link_ = __cpp2rust_tree_next_17((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *const (i32, i32);
    type Reference = LvalueRef<Const<(i32, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_S__true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_S__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<S>> {
        let this = this.as_ptr() as *const std___cpp2rust_tree_iterator_S__true_;
        return LvalueRef::bind(
            &(*(derived_ptr!((*this).__link_, std___cpp2rust_tree_node_S_, __base)
                as *mut std___cpp2rust_tree_node_S_))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *const S {
        let this = this.as_ptr() as *const std___cpp2rust_tree_iterator_S__true_;
        return (&raw mut (*(derived_ptr!((*this).__link_, std___cpp2rust_tree_node_S_, __base)
            as *mut std___cpp2rust_tree_node_S_))
            .value as *mut S)
            .cast_const();
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_S__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_tree_iterator_S__true_;
        (*this).__link_ = __cpp2rust_tree_next_17((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_S__true_ {
        let this = this.as_ptr() as *mut std___cpp2rust_tree_iterator_S__true_;
        let mut old: std___cpp2rust_tree_iterator_S__true_ = *this;
        (*this).__link_ = __cpp2rust_tree_next_17((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_S__true_ {
    type DifferenceType = isize;
    type ValueType = S;
    type Pointer = *const S;
    type Reference = LvalueRef<Const<S>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_S__true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_S__true_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
pub unsafe fn operator_ne_23(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_S__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_S__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_S__true_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_S__true_;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_24(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_int__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_int__int___true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_int__int___true_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_int__int___true_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_pair_int__int__,
    allocator_: CxxAllocator<(i32, i32)>,
}
impl std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_pair_int__int__ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_7 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_int__int___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_int__int___true_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_int__int___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_int__int___true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_37 ( this: LvalueRef<Self> , value: LvalueRef<Const<(i32, i32) >>, ) -> std___cpp2rust_tree_iterator_std_pair_int__int___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_  ; let value =  value.as_ptr() as *const (i32, i32)  ; { return   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_int__int__  = std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__new_77_const_struct_std_pair_int__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__insert_node ( LvalueRef::bind(__object) , _node , ) }   ;
} panic!("ub: non-void function does not return a value") } unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_int__int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_  ; __cpp2rust_delete_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_  ; if   { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_9 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_int__int___true_ = std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_int__int___true_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_int__int___true_  = & position ; temporary!(__tmp_0 = std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_24 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) }   } { 'for_body: {   { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_int__int___true_  = std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::end_21 ( LvalueRef::bind(this ) , ) ; let _node: *mut std___cpp2rust_tree_node_std_pair_int__int__  = std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__new_77_struct_std_pair_int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_tree_iterator_std_pair_int__int___true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const (i32, i32) ) )  as *mut (i32, i32)) ) ) , ) ; std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   ;
} std___cpp2rust_tree_iterator_std_pair_int__int___true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<(i32, i32) >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_pair_int__int__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_int__int__, __base) as *const std___cpp2rust_tree_node_std_pair_int__int__ ) ) . value ) , ) ).as_ptr() as *const (i32, i32)   ) ;
} unsafe fn __parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<(i32, i32) >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_  ; let key =  key.as_ptr() as *const (i32, i32)  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
link = if std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const (i32, i32)   ) , ) { ( * link ) . left } else { ( * link ) . right } ;
} return parent ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_int__int___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_pair_int__int__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const (i32, i32)   ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const (i32, i32)   ) , ) ) ;
;
;
__cpp2rust_tree_insert_22 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_int__int___true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_tree_node_std_pair_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_int__int___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_  ; { return   { let __object = this ; let _parent: *mut std___cpp2rust_tree_link  = std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_pair_int__int__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const (i32, i32)   ) , ) ; let _node: *mut std___cpp2rust_tree_node_std_pair_int__int__  = node ; std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__attach ( LvalueRef::bind(__object) , _parent , _node , ) }   ;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_int__int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_int__int___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_  ; { let key : *const (i32, i32) =  (std___cpp2rust_key_of_set_std_pair_int__int__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const (i32, i32)   ;
;
;
let mut next : *mut std___cpp2rust_tree_link = hint . __link_ ;
;
;
if (   ( next ) != ( ( * this ) . header_ )   ) && ( std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__key ( ( next ) .cast_const() , ) ).as_ptr() as *const (i32, i32)   ) , LvalueRef ::bind ( key ) , ) ) { next = std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__lower_bound_81_struct_std_pair_int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ;
} else if (   ( next ) != ( ( * ( * this ) . header_ ) . left )   ) && ( std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__key ( ( __cpp2rust_tree_previous_18 ( next , ) ) .cast_const() , ) ).as_ptr() as *const (i32, i32)   ) , ) ) { next = std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__upper_bound_82_struct_std_pair_int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ;
} let mut left : bool = if   ( next ) == ( ( * this ) . header_ )   {   ( ( * this ) . size_ ) == ( 0_usize )   } else { ( ( * next ) . left ).is_null() } ;
;
;
  { let _parent: *mut std___cpp2rust_tree_link  = if left { next } else { __cpp2rust_tree_previous_18 ( next , ) } ; let _left: bool  = left ; __cpp2rust_tree_insert_22 ( ( * this ) . header_ , _parent , _left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) }   ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_int__int___true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_int__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_int__int__   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__new_77_const_struct_std_pair_int__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_int__int__, __base) as *const std___cpp2rust_tree_node_std_pair_int__int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_77_const_struct_std_pair_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_  ; let args =  args.as_ptr() as *const (i32, i32)  ; return __cpp2rust_new_node_0 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_  ; let args =  args.as_ptr() as *mut (i32, i32)  ; return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_struct_std_pair_int__int_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<(i32, i32) >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_  ; let key =  key.as_ptr() as *const (i32, i32)  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const (i32, i32)   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __upper_bound_82_struct_std_pair_int__int_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<(i32, i32) >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_  ; let key =  key.as_ptr() as *const (i32, i32)  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const (i32, i32)   ) , ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_15 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_ >, ) -> LvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_11 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_13 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_S_,
    allocator_: CxxAllocator<S>,
}
impl std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_ {
    pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<S>>) {
        let values = values.as_ptr() as *mut CxxInitializerList<S>;
        (&raw mut (*this).header_).write(Box::leak(Box::<std___cpp2rust_tree_link>::new(
            <std___cpp2rust_tree_link>::default(),
        )) as *mut std___cpp2rust_tree_link);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).compare_).write(<std_less_S_>::default());
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
        std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__reset ( LvalueRef::bind(this ) , ) ;
        {
            let _first: *const S = (*values).begin();
            let _last: *const S = (*values).end();
            std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::insert_43_const_struct_S_ptr_0 ( LvalueRef::bind(this ) , _first , _last , )
        };
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_ >>,
    ) {
        let other =  other.as_ptr() as *const std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        (&raw mut (*this).header_).write(Box::leak(Box::<std___cpp2rust_tree_link>::new(
            <std___cpp2rust_tree_link>::default(),
        )) as *mut std___cpp2rust_tree_link);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).compare_).write((*other).compare_);
        __cpp2rust_copied_6(
            &raw mut (*this).allocator_,
            LvalueRef::bind(&(*other).allocator_),
        );
        std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__reset ( LvalueRef::bind(this ) , ) ;
        std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
    }
    pub unsafe fn constructor_12(
        this: *mut Self,
        other: RvalueRef<std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_ >,
    ) {
        let other =  other.as_ptr() as *mut std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        (&raw mut (*this).header_).write((*other).header_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).compare_).write((*other).compare_);
        (&raw mut (*this).allocator_).write(Default::default());
        (*other).header_ = Box::leak(Box::<std___cpp2rust_tree_link>::new(
            <std___cpp2rust_tree_link>::default(),
        )) as *mut std___cpp2rust_tree_link;
        std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
    }
    pub unsafe fn begin_18(this: LvalueRef<Self>) -> std___cpp2rust_tree_iterator_S__true_ {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        return {
            let mut __v: std___cpp2rust_tree_iterator_S__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_S__true_::constructor_2(
                &raw mut __v,
                (*(*this).header_).left,
            );
            __v
        };
    }
    pub unsafe fn end_21(this: LvalueRef<Self>) -> std___cpp2rust_tree_iterator_S__true_ {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        return {
            let mut __v: std___cpp2rust_tree_iterator_S__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_S__true_::constructor_2(&raw mut __v, (*this).header_);
            __v
        };
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        {
            let _link: *mut std___cpp2rust_tree_link = (*(*this).header_).parent;
            std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__destroy ( LvalueRef::bind(this ) , _link , )
        };
        std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__reset ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn insert_37(
        this: LvalueRef<Self>,
        __return: *mut (std___cpp2rust_tree_iterator_S__true_, bool),
        value: LvalueRef<Const<S>>,
    ) {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        let value = value.as_ptr() as *const S;
        {
            let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_S_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const S   ) , ) ;
            if (parent).is_null() {
                __return .write ( ( std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_S_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const S   ) , )  ,  false  ) ) ;
                return;
            }
            __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_S_  = std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__new_77_const_struct_S_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) ) ;
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn insert_40(
        this: LvalueRef<Self>,
        mut hint: std___cpp2rust_tree_iterator_S__true_,
        value: LvalueRef<Const<S>>,
    ) -> std___cpp2rust_tree_iterator_S__true_ {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        let value = value.as_ptr() as *const S;
        {
            return {
                temporary!(__tmp_1: (std___cpp2rust_tree_iterator_S__true_, bool) = ZeroInitialization::zero_init());
                ( *temporary!(__tmp_1, std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::insert_37 ( LvalueRef::bind(this ) , &raw mut __tmp_1 , LvalueRef ::bind ( value ) , ) )   ).0
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn lower_bound_60(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<S>>,
    ) -> std___cpp2rust_tree_iterator_S__true_ {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        let key = key.as_ptr() as *const S;
        return {
            let mut __v: std___cpp2rust_tree_iterator_S__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_S__true_::constructor_2(&raw mut __v, std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__lower_bound_81_struct_S ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
            __v
        };
    }
    unsafe fn __delete(this: LvalueRef<Const<Self>>, mut node: *mut std___cpp2rust_tree_node_S_) {
        let this =  this.as_ptr() as *const std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        __cpp2rust_delete_5(LvalueRef::bind(&(*this).allocator_), node);
    }
    unsafe fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_ >,
    ) {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        let other =  other.as_ptr() as *mut std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        if {
            let _a: *const CxxAllocator<S> = &(*this).allocator_;
            let _b: *const CxxAllocator<S> = &(*other).allocator_;
            __cpp2rust_same_allocator_8(LvalueRef::bind(_a), LvalueRef::bind(_b))
        } {
            swap(
                (&mut (*this).header_).bind_lvalue(),
                (&mut (*other).header_).bind_lvalue(),
            );
            swap(
                ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
                ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
            );
            return;
        }
        {
            let mut position : std___cpp2rust_tree_iterator_S__true_ = std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
            'loop_: while {
                temporary!(__tmp_2: std___cpp2rust_tree_iterator_S__true_ = ZeroInitialization::zero_init());
                {
                    let _a: *const std___cpp2rust_tree_iterator_S__true_ = &position;
                    temporary!(__tmp_2 = std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) );
                    operator_ne_23(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_2))
                }
            } {
                'for_body: {
                    {
                        let __object = this;
                        let _hint: std___cpp2rust_tree_iterator_S__true_  = std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::end_21 ( LvalueRef::bind(this ) , ) ;
                        let _node: *mut std___cpp2rust_tree_node_S_  = std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__new_77_struct_S ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_tree_iterator_S__true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const S ) )  as *mut S) ) ) , ) ;
                        std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , )
                    };
                }
                std___cpp2rust_tree_iterator_S__true_::operator_inc_6(LvalueRef::bind(
                    &raw mut position,
                ));
            }
        }
        std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
    }
    unsafe fn __key(mut link: *const std___cpp2rust_tree_link) -> LvalueRef<Const<S>> {
        return LvalueRef::bind(
            (std___cpp2rust_key_of_set_S_::key(LvalueRef::bind(
                &(*(derived_ptr!(link, std___cpp2rust_tree_node_S_, __base)
                    as *const std___cpp2rust_tree_node_S_))
                    .value,
            )))
            .as_ptr() as *const S,
        );
    }
    unsafe fn __unique_parent(
        this: LvalueRef<Const<Self>>,
        key: LvalueRef<Const<S>>,
    ) -> *mut std___cpp2rust_tree_link {
        let this =  this.as_ptr() as *const std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        let key = key.as_ptr() as *const S;
        let mut parent: *mut std___cpp2rust_tree_link = (*this).header_;
        let mut link: *mut std___cpp2rust_tree_link = (*(*this).header_).parent;
        let mut left: bool = true;
        'loop_: while !((link).is_null()) {
            parent = link;
            left = std_less_S_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const S   ) , ) ;
            link = if left { (*link).left } else { (*link).right };
        }
        let mut previous: *mut std___cpp2rust_tree_link = parent;
        if left {
            if (parent) == ((*(*this).header_).left) {
                return parent;
            }
            previous = __cpp2rust_tree_previous_18(parent);
        }
        return if std_less_S_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const S   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
    }
    unsafe fn __attach(
        this: LvalueRef<Self>,
        mut parent: *mut std___cpp2rust_tree_link,
        mut node: *mut std___cpp2rust_tree_node_S_,
    ) -> std___cpp2rust_tree_iterator_S__true_ {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_S_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_S_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const S   ) , LvalueRef ::bind (  (std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const S   ) , ) ) ;
        __cpp2rust_tree_insert_22(
            (*this).header_,
            parent,
            left,
            base_ptr!(node, __base) as *mut std___cpp2rust_tree_link,
        );
        (*this).size_.prefix_inc();
        return {
            let mut __v: std___cpp2rust_tree_iterator_S__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_S__true_::constructor_2(
                &raw mut __v,
                base_ptr!(node, __base) as *mut std___cpp2rust_tree_link,
            );
            __v
        };
    }
    unsafe fn __insert_node(
        this: LvalueRef<Self>,
        __return: *mut (std___cpp2rust_tree_iterator_S__true_, bool),
        mut node: *mut std___cpp2rust_tree_node_S_,
    ) {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        {
            let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_S_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const S   ) , ) ;
            if (parent).is_null() {
                let mut position : std___cpp2rust_tree_iterator_S__true_ = std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_S_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const S   ) , ) ;
                std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
                __return.write((position, false));
                return;
            }
            __return .write ( ( std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __insert_hint(
        this: LvalueRef<Self>,
        mut hint: std___cpp2rust_tree_iterator_S__true_,
        mut node: *mut std___cpp2rust_tree_node_S_,
    ) -> std___cpp2rust_tree_iterator_S__true_ {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        {
            return {
                temporary!(__tmp_3: (std___cpp2rust_tree_iterator_S__true_, bool) = ZeroInitialization::zero_init());
                ( *temporary!(__tmp_3, std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_3 , node , ) )   ).0
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __reset(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        (*(*this).header_).parent = std::ptr::null_mut();
        (*(*this).header_).left = (*this).header_;
        (*(*this).header_).right = (*this).header_;
        (*this).size_ = 0_usize;
    }
    unsafe fn __destroy(this: LvalueRef<Self>, mut link: *mut std___cpp2rust_tree_link) {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        'loop_: while !((link).is_null()) {
            std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
            let mut left: *mut std___cpp2rust_tree_link = (*link).left;
            std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_S_, __base) as *mut std___cpp2rust_tree_node_S_   , ) ;
            link = left;
        }
    }
    unsafe fn __copy(
        this: LvalueRef<Self>,
        mut from: *const std___cpp2rust_tree_link,
        mut parent: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_link {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        let mut top: *mut std___cpp2rust_tree_link = std::ptr::null_mut();
        'loop_: while !((from).is_null()) {
            let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__new_77_const_struct_S_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_S_, __base) as *const std___cpp2rust_tree_node_S_ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
            (*link).red = (*from).red;
            (*link).parent = parent;
            if (top).is_null() {
                top = link;
            } else {
                (*parent).left = link;
            }
            ( * link ) . right = std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
            parent = link;
            from = ((*from).left).cast_const();
        }
        return top;
    }
    unsafe fn __copy_from(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_ >>,
    ) {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        let other =  other.as_ptr() as *const std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        if ((*other).size_) == (0_usize) {
            return;
        }
        (*(*this).header_).parent = {
            let _from: *const std___cpp2rust_tree_link = ((*(*other).header_).parent).cast_const();
            let _parent: *mut std___cpp2rust_tree_link = (*this).header_;
            std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__copy ( LvalueRef::bind(this ) , _from , _parent , )
        };
        (*(*this).header_).left = (*(*this).header_).parent;
        'loop_: while !(((*(*(*this).header_).left).left).is_null()) {
            (*(*this).header_).left = (*(*(*this).header_).left).left;
        }
        (*(*this).header_).right = (*(*this).header_).parent;
        'loop_: while !(((*(*(*this).header_).right).right).is_null()) {
            (*(*this).header_).right = (*(*(*this).header_).right).right;
        }
        (*this).size_ = (*other).size_;
    }
    pub unsafe fn insert_43_const_struct_S_ptr_0(
        this: LvalueRef<Self>,
        mut first: *const S,
        mut last: *const S,
    ) {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        'loop_: while (first) != (last) {
            {
                {
                    let __object = this;
                    let _hint: std___cpp2rust_tree_iterator_S__true_  = std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::end_21 ( LvalueRef::bind(this ) , ) ;
                    std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::insert_40 ( LvalueRef::bind(__object) , _hint , LvalueRef ::bind ( & ( * first ) ) , )
                };
            }
            first.prefix_inc();
        }
    }
    unsafe fn __new_77_const_struct_S_ref(
        this: LvalueRef<Const<Self>>,
        args: LvalueRef<Const<S>>,
    ) -> *mut std___cpp2rust_tree_node_S_ {
        let this =  this.as_ptr() as *const std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        let args = args.as_ptr() as *const S;
        return __cpp2rust_new_node_1(LvalueRef::bind(&(*this).allocator_), LvalueRef::bind(args));
    }
    unsafe fn __new_77_struct_S(
        this: LvalueRef<Const<Self>>,
        args: RvalueRef<S>,
    ) -> *mut std___cpp2rust_tree_node_S_ {
        let this =  this.as_ptr() as *const std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        let args = args.as_ptr() as *mut S;
        return __cpp2rust_new_node_2(LvalueRef::bind(&(*this).allocator_), RvalueRef::bind(args));
    }
    unsafe fn __lower_bound_81_struct_S(
        this: LvalueRef<Const<Self>>,
        key: LvalueRef<Const<S>>,
    ) -> *mut std___cpp2rust_tree_link {
        let this =  this.as_ptr() as *const std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        let key = key.as_ptr() as *const S;
        let mut bound: *mut std___cpp2rust_tree_link = (*this).header_;
        let mut link: *mut std___cpp2rust_tree_link = (*(*this).header_).parent;
        'loop_: while !((link).is_null()) {
            if ! ( std_less_S_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const S   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
}
        }
        return bound;
    }
}
impl Destructible
    for std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        {
            let _link: *mut std___cpp2rust_tree_link = (*(*this).header_).parent;
            std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__destroy ( LvalueRef::bind(this ) , _link , )
        };
        {
            let __p = (*this).header_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
impl CopyAssignable
    for std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_
{
    unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_ >{
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        let other =  other.as_ptr() as *const std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        if ((this).cast_const()) != (other) {
            std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::clear ( LvalueRef::bind(this ) , ) ;
            _ = (&raw const (*this).compare_, (*other).compare_);
            {
                let _allocator: *mut CxxAllocator<S> = &mut (*this).allocator_;
                let _other: *const CxxAllocator<S> = &(*other).allocator_;
                __cpp2rust_copy_allocator_14(LvalueRef::bind(_allocator), LvalueRef::bind(_other))
            };
            std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable
    for std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_
{
    unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_ >, ) -> LvalueRef<std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_ >{
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        let other =  other.as_ptr() as *mut std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_  ;
        if (this) != (other) {
            std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::clear ( LvalueRef::bind(this ) , ) ;
            if {
                let _a: *const CxxAllocator<S> = &(*this).allocator_;
                let _b: *const CxxAllocator<S> = &(*other).allocator_;
                __cpp2rust_takes_memory_10(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                {
                    let _allocator: *mut CxxAllocator<S> = &mut (*this).allocator_;
                    let _other: *mut CxxAllocator<S> = &mut (*other).allocator_;
                    __cpp2rust_move_allocator_12(
                        LvalueRef::bind(_allocator),
                        LvalueRef::bind(_other),
                    )
                };
                swap(
                    (&mut (*this).header_).bind_lvalue(),
                    (&mut (*other).header_).bind_lvalue(),
                );
                swap(
                    ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
                    ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
                );
            } else {
                std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            }
            _ = (&raw const (*this).compare_, (*other).compare_);
        }
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_set_S__std_less_S___std_allocator_S__ { pub __base : std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_ , }
impl std_set_S__std_less_S___std_allocator_S__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_set_S__std_less_S___std_allocator_S__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_set_S__std_less_S___std_allocator_S__;
        std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_set_S__std_less_S___std_allocator_S__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_set_S__std_less_S___std_allocator_S__;
        std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_11(this: *mut Self, __a0: ParameterObject<CxxInitializerList<S>>) {
        let __a0 = __a0.as_ptr() as *mut CxxInitializerList<S>;
        std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(__a0) ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_multiset_std_pair_int__int___std_less_std_pair_int__int____std_allocator_std_pair_int__int___ { pub __base : std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_ , }
impl std_multiset_std_pair_int__int___std_less_std_pair_int__int____std_allocator_std_pair_int__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_multiset_std_pair_int__int___std_less_std_pair_int__int____std_allocator_std_pair_int__int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_multiset_std_pair_int__int___std_less_std_pair_int__int____std_allocator_std_pair_int__int___  ; std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_multiset_std_pair_int__int___std_less_std_pair_int__int____std_allocator_std_pair_int__int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_multiset_std_pair_int__int___std_less_std_pair_int__int____std_allocator_std_pair_int__int___  ; std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} }
pub unsafe fn operator_lt_25(
    a: LvalueRef<Const<(i32, i32)>>,
    b: LvalueRef<Const<(i32, i32)>>,
) -> bool {
    let a = a.as_ptr() as *const (i32, i32);
    let b = b.as_ptr() as *const (i32, i32);
    return ((*a).0) < ((*b).0);
}
pub unsafe fn operator_eq_26(
    a: LvalueRef<Const<Vec<libc::c_char>>>,
    b: LvalueRef<Const<Vec<libc::c_char>>>,
) -> bool {
    let a = a.as_ptr() as *const Vec<libc::c_char>;
    let b = b.as_ptr() as *const Vec<libc::c_char>;
    return true;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub v: i32,
}
pub unsafe fn operator_lt_16(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> bool {
    let a = a.as_ptr() as *const S;
    let b = b.as_ptr() as *const S;
    return ((*a).v) > ((*b).v);
}
pub unsafe fn operator_add_27(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    let a = a.as_ptr() as *const S;
    let b = b.as_ptr() as *const S;
    return S {
        v: (((*a).v) + ((*b).v)),
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(s, std_multiset_std_pair_int__int___std_less_std_pair_int__int____std_allocator_std_pair_int__int___::constructor_1());
    let mut p: (i32, i32) = (1, 2);
    std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::insert_37 ( LvalueRef::bind(&raw mut s . __base ) , LvalueRef ::bind ( & p ) , ) ;
    (p).1 = 1;
    std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::insert_37 ( LvalueRef::bind(&raw mut s . __base ) , LvalueRef ::bind ( & p ) , ) ;
    {
        temporary!(__tmp_4: std___cpp2rust_tree_iterator_std_pair_int__int___true_ = ZeroInitialization::zero_init());
        libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char ,   (  * std___cpp2rust_tree_iterator_std_pair_int__int___true_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_4 = std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::begin_18 ( LvalueRef::bind(&raw mut s . __base ) , ) ) ) ) ) , )   ).1   , )
    };
    object!(v, CxxVector<Vec<libc::c_char>>, |v| {
        temporary!(__tmp_5: [ Vec<libc::c_char> ; 2] = ZeroInitialization::zero_init());
        Constructor::construct(
            v,
            ((&mut (CxxInitializerList::new(
                temporary!(
                    __tmp_5 = [
                        std::slice::from_raw_parts(
                            c"a".as_ptr(),
                            (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            c"b".as_ptr(),
                            (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                    ]
                ) as *const Vec<libc::c_char>,
                2,
            )))
                .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_8: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (match (
                temporary!(__tmp_7, {
                    temporary!(__tmp_8 = (v).begin());
                    temporary!(__tmp_9 = (v).end());
                    find_28(
                        &raw mut __tmp_7,
                        ParameterObject::bind(&mut __tmp_8),
                        ParameterObject::bind(&mut __tmp_9),
                        &std::mem::transmute(*b"b\0"),
                    )
                }) as *const RandomAccessIterator<Vec<libc::c_char>>,
                temporary!(__tmp_11 = (v).begin())
                    as *const RandomAccessIterator<Vec<libc::c_char>>,
            ) {
                (__tmp_6, __tmp_10) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (__tmp_6).bind_lvalue_const(),
                        (__tmp_10).bind_lvalue_const(),
                    );
                    __r
                }
            }) as i32,
        )
    };
    {
        temporary!(__tmp_15: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_19: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (match (
                temporary!(
                    __tmp_13,
                    match (
                        temporary!(__tmp_15 = (v).begin())
                            as *mut RandomAccessIterator<Vec<libc::c_char>>,
                        temporary!(__tmp_17 = (v).end())
                            as *mut RandomAccessIterator<Vec<libc::c_char>>,
                        temporary!(
                            __tmp_19 = std::slice::from_raw_parts(
                                c"b".as_ptr(),
                                (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec()
                        ) as *const Vec<libc::c_char>,
                    ) {
                        (__tmp_14, __tmp_16, __tmp_18) => {
                            {
                                let __it = (__tmp_14).bind_parameter_object().as_ptr();
                                let __last = (__tmp_16).bind_parameter_object().as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_18)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct(&raw mut __tmp_13, (__it.bind_rvalue(),));
                            }
                        }
                    }
                ) as *const RandomAccessIterator<Vec<libc::c_char>>,
                temporary!(__tmp_21 = (v).begin())
                    as *const RandomAccessIterator<Vec<libc::c_char>>,
            ) {
                (__tmp_12, __tmp_20) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (__tmp_12).bind_lvalue_const(),
                        (__tmp_20).bind_lvalue_const(),
                    );
                    __r
                }
            }) as i32,
        )
    };
    object!(t, std_set_S__std_less_S___std_allocator_S__, |t| {
        temporary!(__tmp_23: [ S ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_22: CxxInitializerList<S> = ZeroInitialization::zero_init());
        std_set_S__std_less_S___std_allocator_S__::constructor_11(
            t,
            ParameterObject::bind(temporary!(
                __tmp_22 = CxxInitializerList::new(
                    temporary!(__tmp_23 = [S { v: 1 }, S { v: 2 },]) as *const S,
                    2
                )
            )),
        )
    });
    {
        temporary!(__tmp_24: std___cpp2rust_tree_iterator_S__true_ = ZeroInitialization::zero_init());
        libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char ,   ( * std___cpp2rust_tree_iterator_S__true_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_24 = std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::begin_18 ( LvalueRef::bind(&raw mut t . __base ) , ) ) ) ) ) , ) ) . v   , )
    };
    0
}
pub unsafe fn find_28(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    value: *const [libc::c_char; 2],
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(match (
        ((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char>)
            as *const Vec<libc::c_char>,
        { (*value).as_ptr() },
    ) {
        (__tmp_25, mut __tmp_26) => {
            (*__tmp_25) == {
                std::slice::from_raw_parts(
                    __tmp_26,
                    (0..).take_while(|&i| *(__tmp_26).add(i) != 0).count() + 1,
                )
                .to_vec()
            }
        }
    })) {
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((first).bind_rvalue(),));
    return;
}
pub unsafe fn allocator_allocate_29(
    self_: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Vec<libc::c_char> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_30(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize;
}
pub unsafe fn allocator_construct_31(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_construct_32(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: RvalueRef<Vec<libc::c_char>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write(std::mem::replace(&mut (*args), vec![0]));
        __p
    };
}
pub unsafe fn allocator_destroy_33(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_int__int___true_
{
    type IndirectionResult = LvalueRef<Const<(i32, i32)>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(i32, i32)>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const (i32, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_S__true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_tree_iterator_S__true_ {
    type IndirectionResult = LvalueRef<Const<S>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<S>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *const S)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_S__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_S__true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_int__int___true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_tree_iterator_S__true_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_S__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
