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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_,
}
impl
    std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false__
{
}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false__ { type DifferenceType = isize ; type ValueType = (i32, *const libc::c_char) ; type Pointer = *mut (i32, *const libc::c_char) ; type Reference = LvalueRef<(i32, *const libc::c_char) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true__ { type DifferenceType = isize ; type ValueType = (i32, *const libc::c_char) ; type Pointer = *const (i32, *const libc::c_char) ; type Reference = LvalueRef<Const<(i32, *const libc::c_char) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
    allocator: LvalueRef<Const<CxxAllocator<(i32, *const libc::c_char)>>>,
    args: LvalueRef<Const<(i32, *const libc::c_char)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, *const libc::c_char)>;
    let args = args.as_ptr() as *const (i32, *const libc::c_char);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__>::zero_init(),
                ));
            std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(i32, *const libc::c_char)>>>,
    args: RvalueRef<(i32, *const libc::c_char)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, *const libc::c_char)>;
    let args = args.as_ptr() as *mut (i32, *const libc::c_char);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__>::zero_init(),
                ));
            std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__::constructor_1_2(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(i32, *const libc::c_char)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
    args_3: *const [libc::c_char; 4],
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, *const libc::c_char)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__>::zero_init(),
                ));
            std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__::constructor_2_3(
                __p,
                *args_1,
                RvalueRef::bind(args_2),
                args_3,
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<(i32, *const libc::c_char)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, *const libc::c_char)>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_4(
    __return: *mut CxxAllocator<(i32, *const libc::c_char)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, *const libc::c_char)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, *const libc::c_char)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_5(
    a: LvalueRef<Const<CxxAllocator<(i32, *const libc::c_char)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, *const libc::c_char)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, *const libc::c_char)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, *const libc::c_char)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_6(
    a: LvalueRef<Const<CxxAllocator<(i32, *const libc::c_char)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, *const libc::c_char)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, *const libc::c_char)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, *const libc::c_char)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<(i32, *const libc::c_char)>>,
    other: LvalueRef<CxxAllocator<(i32, *const libc::c_char)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, *const libc::c_char)>;
    let other = other.as_ptr() as *mut CxxAllocator<(i32, *const libc::c_char)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_8(
    allocator: LvalueRef<CxxAllocator<(i32, *const libc::c_char)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, *const libc::c_char)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, *const libc::c_char)>;
    let other = other.as_ptr() as *const CxxAllocator<(i32, *const libc::c_char)>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_int_ {
    __empty: EmptyObject,
}
impl std_less_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_int_;
        let a = a.as_ptr() as *const i32;
        let b = b.as_ptr() as *const i32;
        return (*a) < (*b);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__const_char_ptr_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_int__const_char_ptr_ {
    pub unsafe fn key(
        value: LvalueRef<Const<(i32, *const libc::c_char)>>,
    ) -> LvalueRef<Const<i32>> {
        let value = value.as_ptr() as *const (i32, *const libc::c_char);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__,
    pub __allocator_: *mut CxxAllocator<(i32, *const libc::c_char)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, *const libc::c_char)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(i32, *const libc::c_char)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__  = ( * this ) . __node_ ; __cpp2rust_delete_3 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        args: LvalueRef<Const<(i32, *const libc::c_char)>>,
    ) {
        let args = args.as_ptr() as *const (i32, *const libc::c_char);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<(i32, *const libc::c_char)>) {
        let args = args.as_ptr() as *mut (i32, *const libc::c_char);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ {
    pub unsafe fn constructor_2_3(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
        args: *const [libc::c_char; 4],
    ) {
        let key = key.as_ptr() as *mut i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write(*key);
            (&raw mut (*&raw mut (*this).value).1).write((*args).as_ptr());
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, *const libc::c_char),
}
pub unsafe fn __cpp2rust_tree_next_9(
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
pub unsafe fn __cpp2rust_tree_previous_10(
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
pub unsafe fn __cpp2rust_tree_replace_11(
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
pub unsafe fn __cpp2rust_tree_rotate_left_12(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_11(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_13(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_11(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_14(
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
                __cpp2rust_tree_rotate_left_12(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_13(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
                __cpp2rust_tree_rotate_right_13(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_12(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(i32, *const libc::c_char)> {
        let this = this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_> {
        let this = this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_;
        (*this).__link_ = __cpp2rust_tree_next_9((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ {
        let this = this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_;
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ =
            *this;
        (*this).__link_ = __cpp2rust_tree_next_9((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, *const libc::c_char);
    type Pointer = *mut (i32, *const libc::c_char);
    type Reference = LvalueRef<(i32, *const libc::c_char)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_>,
        >,
    ) {
        let other = other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, *const libc::c_char);
    type Pointer = *const (i32, *const libc::c_char);
    type Reference = LvalueRef<Const<(i32, *const libc::c_char)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_ne_15(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_>>,
) -> bool {
    let a = a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_;
    let b = b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<(i32, *const libc::c_char)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ { pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<(i32, *const libc::c_char)> >, ) { let values =  values.as_ptr() as *mut CxxInitializerList<(i32, *const libc::c_char)>  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__reset ( LvalueRef::bind(this ) , ) ;
  { let _first: *const (i32, *const libc::c_char)  = (  * values   ).begin() ; let _last: *const (i32, *const libc::c_char)  = (  * values   ).end() ; std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::insert_43_const_struct_std_pair_const_int__const_char_ptr__ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) }   ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_4 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_37 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_, bool) , value: LvalueRef<Const<(i32, *const libc::c_char) >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; let value =  value.as_ptr() as *const (i32, *const libc::c_char)  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__const_char_ptr_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__const_char_ptr_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__  = std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__new_77_const_struct_std_pair_const_int__const_char_ptr__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn insert_38 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_, bool) , value: RvalueRef<(i32, *const libc::c_char) >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; let value =  value.as_ptr() as *mut (i32, *const libc::c_char)  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__const_char_ptr_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__const_char_ptr_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__  = std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__new_77_struct_std_pair_const_int__const_char_ptr_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true_ , value: LvalueRef<Const<(i32, *const libc::c_char) >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; let value =  value.as_ptr() as *const (i32, *const libc::c_char)  ; { return { temporary!(__tmp_0: (std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_0, std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::insert_37 ( LvalueRef::bind(this ) , &raw mut __tmp_0 , LvalueRef ::bind ( value ) , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; let key =  key.as_ptr() as *const i32  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__lower_bound_81_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; __cpp2rust_delete_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; if   { let _a: *const CxxAllocator<(i32, *const libc::c_char)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, *const libc::c_char)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_5 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ = std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_  = & position ; temporary!(__tmp_1 = std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_15 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_1 ) , ) }   } { 'for_body: { { temporary!(__tmp_2: std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_2 = std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__  = std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__new_77_struct_std_pair_const_int__const_char_ptr_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, *const libc::c_char) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__const_char_ptr_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ ) ) . value ) , ) ).as_ptr() as *const i32   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; let key =  key.as_ptr() as *const i32  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_10 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__const_char_ptr_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) ;
;
;
__cpp2rust_tree_insert_14 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__const_char_ptr_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ = std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__const_char_ptr_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; { return { temporary!(__tmp_3: (std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_3, std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_3 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__new_77_const_struct_std_pair_const_int__const_char_ptr__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_43_const_struct_std_pair_const_int__const_char_ptr__ptr_0 ( this: LvalueRef<Self> , mut first : *const (i32, *const libc::c_char) , mut last : *const (i32, *const libc::c_char) , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; 'loop_: while   ( first ) != ( last )   { { { temporary!(__tmp_4: std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_4 = std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::insert_40 ( LvalueRef::bind(__object) , _hint , LvalueRef ::bind ( & ( * first ) ) , ) }   } ;
} first .prefix_inc() ;
} } unsafe fn __new_77_const_struct_std_pair_const_int__const_char_ptr__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, *const libc::c_char) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; let args =  args.as_ptr() as *const (i32, *const libc::c_char)  ; return __cpp2rust_new_node_0 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_int__const_char_ptr_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, *const libc::c_char) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; let args =  args.as_ptr() as *mut (i32, *const libc::c_char)  ; return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_int_const_char__ref_arr4arr ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2 : *const [ libc::c_char ; 4] , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut i32  ; return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , args_2 , ) ;
} unsafe fn __lower_bound_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; let key =  key.as_ptr() as *const i32  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(i32, *const libc::c_char)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, *const libc::c_char)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_8 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(i32, *const libc::c_char)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, *const libc::c_char)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_6 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(i32, *const libc::c_char)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, *const libc::c_char)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_7 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__const_char_ptr__value_compare {
    compare_: std_less_int_,
}
impl std_map_int__const_char_ptr__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__const_char_ptr__std_less_int___std_allocator_std_pair_const_int__const_char_ptr___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ , }
impl
    std_map_int__const_char_ptr__std_less_int___std_allocator_std_pair_const_int__const_char_ptr___
{
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_map_int__const_char_ptr__std_less_int___std_allocator_std_pair_const_int__const_char_ptr___ >>,
    ) {
        let _a0 =  _a0.as_ptr() as *const std_map_int__const_char_ptr__std_less_int___std_allocator_std_pair_const_int__const_char_ptr___  ;
        std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_map_int__const_char_ptr__std_less_int___std_allocator_std_pair_const_int__const_char_ptr___ >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std_map_int__const_char_ptr__std_less_int___std_allocator_std_pair_const_int__const_char_ptr___  ;
        std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        __a0: ParameterObject<CxxInitializerList<(i32, *const libc::c_char)>>,
    ) {
        let __a0 = __a0.as_ptr() as *mut CxxInitializerList<(i32, *const libc::c_char)>;
        std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(__a0) ) ;
    }
    pub unsafe fn emplace_8_int_const_char__ref_arr4arr_0(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_,
            bool,
        ),
        key: RvalueRef<i32>,
        value: *const [libc::c_char; 4],
    ) {
        let this =  this.as_ptr() as *mut std_map_int__const_char_ptr__std_less_int___std_allocator_std_pair_const_int__const_char_ptr___  ;
        let key = key.as_ptr() as *mut i32;
        std_map_int__const_char_ptr__std_less_int___std_allocator_std_pair_const_int__const_char_ptr___::__try_emplace_18_int_const_char__ref_arr4arr ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , value , ) ;
        return;
    }
    unsafe fn __try_emplace_18_int_const_char__ref_arr4arr(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_,
            bool,
        ),
        key: RvalueRef<i32>,
        args: *const [libc::c_char; 4],
    ) {
        let this =  this.as_ptr() as *mut std_map_int__const_char_ptr__std_less_int___std_allocator_std_pair_const_int__const_char_ptr___  ;
        let key = key.as_ptr() as *mut i32;
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_5: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__  =   { temporary!(__tmp_5 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__new_77_struct_std___cpp2rust_mapped_int_const_char__ref_arr4arr ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_5 ) , RvalueRef ::bind ( key ) , args , ) }   ; std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
        return;
    }
}
pub unsafe fn y_16(p: ParameterObject<(i32, *const libc::c_char)>) {
    let p = p.as_ptr() as *mut (i32, *const libc::c_char);
    libc::printf(c"%d %s\n".as_ptr() as *const libc::c_char, (*p).0, (*p).1);
}
pub unsafe fn z_17(p: LvalueRef<Const<(i32, *const libc::c_char)>>) {
    let p = p.as_ptr() as *const (i32, *const libc::c_char);
    libc::printf(c"%d %s\n".as_ptr() as *const libc::c_char, (*p).0, (*p).1);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub n: *const libc::c_char,
}
impl S {
    pub unsafe fn m(this: LvalueRef<Self>, p: ParameterObject<(i32, *const libc::c_char)>) {
        let p = p.as_ptr() as *mut (i32, *const libc::c_char);
        let this = this.as_ptr() as *mut S;
        {
            temporary!(__tmp_6: (i32, *const libc::c_char) = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_6,
                    Constructor::construct(&raw mut __tmp_6, ((p).bind_lvalue_const(),))
                );
                y_16(ParameterObject::bind(&mut __tmp_6))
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
    let mut n: i32 = 1;
    let mut q: *const libc::c_char = c"q".as_ptr();
    {
        temporary!(__tmp_7: (i32, *const libc::c_char) = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_7 = (n, c"t".as_ptr()));
            y_16(ParameterObject::bind(&mut __tmp_7))
        }
    };
    {
        temporary!(__tmp_8: (i32, *const libc::c_char) = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_8 = (2, c"u".as_ptr()));
            y_16(ParameterObject::bind(&mut __tmp_8))
        }
    };
    {
        temporary!(__tmp_9: (i32, *const libc::c_char) = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_9 = (2, q));
            y_16(ParameterObject::bind(&mut __tmp_9))
        }
    };
    {
        temporary!(__tmp_10: (i32, *const libc::c_char) = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_10 = (n, c"v".as_ptr()));
            z_17(LvalueRef::bind(&mut __tmp_10))
        }
    };
    let mut s: S = S { n: c"n".as_ptr() };
    {
        temporary!(__tmp_11: (i32, *const libc::c_char) = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_11 = (n, s.n));
            S::m(
                LvalueRef::bind(&raw mut s),
                ParameterObject::bind(&mut __tmp_11),
            )
        }
    };
    {
        temporary!(__tmp_12: (i32, *const libc::c_char) = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_12 = (n, c"lit".as_ptr()));
            S::m(
                LvalueRef::bind(&raw mut s),
                ParameterObject::bind(&mut __tmp_12),
            )
        }
    };
    let mut a: (i32, *const libc::c_char) = (n, c"w".as_ptr());
    let mut b: (i32, *const libc::c_char) = (n, c"xx".as_ptr());
    MoveAssignable::move_assign(
        (&mut a).bind_lvalue(),
        (&mut ((3, c"yy".as_ptr()))).bind_rvalue(),
    )
    .as_ptr();
    {
        temporary!(__tmp_13: (i32, *const libc::c_char) = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_13,
                Constructor::construct(&raw mut __tmp_13, ((&mut a).bind_lvalue_const(),))
            );
            y_16(ParameterObject::bind(&mut __tmp_13))
        }
    };
    {
        temporary!(__tmp_14: (i32, *const libc::c_char) = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_14,
                Constructor::construct(&raw mut __tmp_14, ((&mut b).bind_lvalue_const(),))
            );
            y_16(ParameterObject::bind(&mut __tmp_14))
        }
    };
    {
        temporary!(__tmp_15: (i32, *const libc::c_char) = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_15 = (n, c"ctor".as_ptr()));
            y_16(ParameterObject::bind(&mut __tmp_15))
        }
    };
    {
        temporary!(__tmp_16: (i32, *const libc::c_char) = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_16,
                make_pair_18(
                    &raw mut __tmp_16,
                    LvalueRef::bind(&mut n),
                    &std::mem::transmute(*b"made\0"),
                )
            );
            y_16(ParameterObject::bind(&mut __tmp_16))
        }
    };
    object!(v, CxxVector<(i32, *const libc::c_char)>, |v| {
        Constructor::construct(
            v,
            ((&mut (CxxInitializerList::new(
                &mut ([(n, c"a".as_ptr()), (2, c"bc".as_ptr())])
                    as *const (i32, *const libc::c_char),
                2,
            )))
                .bind_parameter_object(),),
        )
    });
    CxxVector::push_back(
        (&mut v).bind_lvalue(),
        (&mut ((n, c"pb".as_ptr()))).bind_rvalue(),
    );
    &mut *CxxVector::emplace_back(
        (&mut v).bind_lvalue(),
        (
            <LvalueRef<i32>>::bind(&mut n),
            c"eb".as_ptr().cast::<[libc::c_char; 3]>() as *const [libc::c_char; 3],
        ),
    );
    {
        let mut __begin1: RandomAccessIterator<(i32, *const libc::c_char)> = (v).begin();
        let mut __end1: RandomAccessIterator<(i32, *const libc::c_char)> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let e: *mut (i32, *const libc::c_char) =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut (i32, *const libc::c_char)));
            {
                temporary!(__tmp_17: (i32, *const libc::c_char) = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_17,
                        Constructor::construct(&raw mut __tmp_17, ((e).bind_lvalue_const(),))
                    );
                    y_16(ParameterObject::bind(&mut __tmp_17))
                }
            };
        }
    }
    object!(m,  std_map_int__const_char_ptr__std_less_int___std_allocator_std_pair_const_int__const_char_ptr___  , |m| { temporary!(__tmp_19: [ (i32, *const libc::c_char) ; 1] = ZeroInitialization::zero_init());temporary!(__tmp_18: CxxInitializerList<(i32, *const libc::c_char)> = ZeroInitialization::zero_init());std_map_int__const_char_ptr__std_less_int___std_allocator_std_pair_const_int__const_char_ptr___::constructor_11(m, ParameterObject::bind(temporary!(__tmp_18 = CxxInitializerList::new(  temporary!(__tmp_19 = [ ( n  ,  c"m" .as_ptr()  ) , ] )  as *const (i32, *const libc::c_char)   , 1) )) )  });
    {
        temporary!(__tmp_20: (i32, *const libc::c_char) = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            {
                temporary!(__tmp_20 = (2, c"ins".as_ptr()));
                std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::insert_38 ( LvalueRef::bind(&raw mut m . __base ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_20 ) , )
            };
        }
    };
    {
        temporary!(__tmp_21: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            {
                temporary!(__tmp_21 = 3);
                std_map_int__const_char_ptr__std_less_int___std_allocator_std_pair_const_int__const_char_ptr___::emplace_8_int_const_char__ref_arr4arr_0 ( LvalueRef::bind(&raw mut m ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_21 ) , & std::mem::transmute(*b"emp\0") , )
            };
        }
    };
    {
        let mut __begin1 : std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ = std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::begin_18 ( LvalueRef::bind(&raw mut m . __base ) , ) ;
        let mut __end1 : std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ = std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::end_21 ( LvalueRef::bind(&raw mut m . __base ) , ) ;
        'loop_: while {
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_  = & __begin1 ;
            operator_ne_15(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        } {
            'for_body: {
                let e : *mut (i32, *const libc::c_char) = & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut (i32, *const libc::c_char) ) ) ;
                libc::printf(c"%d %s\n".as_ptr() as *const libc::c_char, (*e).0, (*e).1);
            }
            std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    0
}
pub unsafe fn make_pair_18(
    __return: *mut (i32, *const libc::c_char),
    x: LvalueRef<i32>,
    y: *const [libc::c_char; 5],
) {
    let x = x.as_ptr() as *mut i32;
    {
        {
            let mut second: *const libc::c_char = (*y).as_ptr();
            __return.write((*x, second));
            return;
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn allocator_allocate_19(
    self_: LvalueRef<CxxAllocator<(i32, *const libc::c_char)>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut (i32, *const libc::c_char) {
    let self_ = self_.as_ptr() as *mut CxxAllocator<(i32, *const libc::c_char)>;
    return <CxxAllocator<(i32, *const libc::c_char)> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn allocator_max_size_20(
    _a0: LvalueRef<Const<CxxAllocator<(i32, *const libc::c_char)>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<(i32, *const libc::c_char)>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<(i32, *const libc::c_char)>() as u64)
        as usize;
}
pub unsafe fn allocator_construct_21(
    _a0: LvalueRef<CxxAllocator<(i32, *const libc::c_char)>>,
    mut object: *mut (i32, *const libc::c_char),
    args: LvalueRef<Const<(i32, *const libc::c_char)>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(i32, *const libc::c_char)>;
    let args = args.as_ptr() as *const (i32, *const libc::c_char);
    {
        let __p: *mut (i32, *const libc::c_char) = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_lvalue_const(),));
        __p
    };
}
pub unsafe fn allocator_construct_22(
    _a0: LvalueRef<CxxAllocator<(i32, *const libc::c_char)>>,
    mut object: *mut (i32, *const libc::c_char),
    args: RvalueRef<(i32, *const libc::c_char)>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(i32, *const libc::c_char)>;
    let args = args.as_ptr() as *mut (i32, *const libc::c_char);
    {
        let __p: *mut (i32, *const libc::c_char) = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_rvalue(),));
        __p
    };
}
pub unsafe fn allocator_destroy_23(
    _a0: LvalueRef<CxxAllocator<(i32, *const libc::c_char)>>,
    mut object: *mut (i32, *const libc::c_char),
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(i32, *const libc::c_char)>;
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, *const libc::c_char)>,
        (LvalueRef<i32>, *const [libc::c_char; 3]),
        OrphanRuleMarker,
    > for (i32, *const libc::c_char)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, *const libc::c_char)>>,
        p: *mut (i32, *const libc::c_char),
        __args: (LvalueRef<i32>, *const [libc::c_char; 3]),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<(i32, *const libc::c_char)>;
        let args_2 = args_2.as_ptr() as *mut i32;
        &({
            let __p: *mut (i32, *const libc::c_char) = (p as *mut ::libc::c_void).cast();
            (__p).write((*args_2, (*args_3).as_ptr()));
            __p
        });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_
{
    type IndirectionResult = LvalueRef<(i32, *const libc::c_char)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, *const libc::c_char)> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, *const libc::c_char))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
