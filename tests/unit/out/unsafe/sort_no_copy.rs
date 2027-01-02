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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false__
{
    type DifferenceType = isize;
    type ValueType = (Bag, i32);
    type Pointer = *mut (Bag, i32);
    type Reference = LvalueRef<(Bag, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Bag__int___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_Bag__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Bag__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Bag__int___true__
{
    type DifferenceType = isize;
    type ValueType = (Bag, i32);
    type Pointer = *const (Bag, i32);
    type Reference = LvalueRef<Const<(Bag, i32)>>;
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
    allocator: LvalueRef<Const<CxxAllocator<(Bag, i32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<Bag>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_Bag__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Bag, i32)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut Bag;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_Bag__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_Bag__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_Bag__int__::constructor_2_1(
                __p,
                *args_1,
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(Bag, i32)>>>,
    args: LvalueRef<Const<(Bag, i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_Bag__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Bag, i32)>;
    let args = args.as_ptr() as *const (Bag, i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_Bag__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_Bag__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_Bag__int__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(Bag, i32)>>>,
    args: RvalueRef<(Bag, i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_Bag__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Bag, i32)>;
    let args = args.as_ptr() as *mut (Bag, i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_Bag__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_Bag__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_Bag__int__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<(Bag, i32)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_Bag__int__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Bag, i32)>;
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
pub unsafe fn __cpp2rust_copied_4(
    __return: *mut CxxAllocator<(Bag, i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(Bag, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Bag, i32)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_5(
    a: LvalueRef<Const<CxxAllocator<(Bag, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(Bag, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Bag, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(Bag, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_6(
    a: LvalueRef<Const<CxxAllocator<(Bag, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(Bag, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Bag, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(Bag, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<(Bag, i32)>>,
    other: LvalueRef<CxxAllocator<(Bag, i32)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Bag, i32)>;
    let other = other.as_ptr() as *mut CxxAllocator<(Bag, i32)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_8(
    allocator: LvalueRef<CxxAllocator<(Bag, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(Bag, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Bag, i32)>;
    let other = other.as_ptr() as *const CxxAllocator<(Bag, i32)>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_Bag_ {
    __empty: EmptyObject,
}
impl std_less_Bag_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Bag>>,
        b: LvalueRef<Const<Bag>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_Bag_;
        let a = a.as_ptr() as *const Bag;
        let b = b.as_ptr() as *const Bag;
        return {
            let _a: *const Bag = a;
            operator_lt_9(LvalueRef::bind(_a), LvalueRef::bind(b))
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_Bag__int_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_Bag__int_ {
    pub unsafe fn key(value: LvalueRef<Const<(Bag, i32)>>) -> LvalueRef<Const<Bag>> {
        let value = value.as_ptr() as *const (Bag, i32);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___std_allocator_std_pair_const_Bag__int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_Bag__int__,
    pub __allocator_: *mut CxxAllocator<(Bag, i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___std_allocator_std_pair_const_Bag__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___std_allocator_std_pair_const_Bag__int___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___std_allocator_std_pair_const_Bag__int___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___std_allocator_std_pair_const_Bag__int___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___std_allocator_std_pair_const_Bag__int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___std_allocator_std_pair_const_Bag__int___  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_Bag__int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Bag, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___std_allocator_std_pair_const_Bag__int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___std_allocator_std_pair_const_Bag__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___std_allocator_std_pair_const_Bag__int___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___std_allocator_std_pair_const_Bag__int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___std_allocator_std_pair_const_Bag__int___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___std_allocator_std_pair_const_Bag__int___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___std_allocator_std_pair_const_Bag__int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___std_allocator_std_pair_const_Bag__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___std_allocator_std_pair_const_Bag__int___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(Bag, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_Bag__int__  = ( * this ) . __node_ ; __cpp2rust_delete_3 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___std_allocator_std_pair_const_Bag__int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___std_allocator_std_pair_const_Bag__int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___std_allocator_std_pair_const_Bag__int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___std_allocator_std_pair_const_Bag__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___std_allocator_std_pair_const_Bag__int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___std_allocator_std_pair_const_Bag__int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___std_allocator_std_pair_const_Bag__int____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___std_allocator_std_pair_const_Bag__int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___std_allocator_std_pair_const_Bag__int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___std_allocator_std_pair_const_Bag__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___std_allocator_std_pair_const_Bag__int___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_Bag__int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(Bag, i32)>>) {
        let args = args.as_ptr() as *const (Bag, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_Bag__int__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(Bag, i32)>) {
        let args = args.as_ptr() as *mut (Bag, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
impl std___cpp2rust_tree_node_std_pair_const_Bag__int__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<Bag>,
    ) {
        let key = key.as_ptr() as *mut Bag;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            Bag::constructor_3(&raw mut (*&raw mut (*this).value).0, RvalueRef::bind(key));
            (&raw mut (*&raw mut (*this).value).1).write(0_i32);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_tree_node_std_pair_const_Bag__int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (Bag, i32),
}
impl std___cpp2rust_tree_node_std_pair_const_Bag__int__ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_Bag__int__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_tree_node_std_pair_const_Bag__int__;
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            &raw mut (*this).value,
            ((&(*_a0).value).bind_lvalue_const(),),
        );
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_Bag__int__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_Bag__int__;
        (&raw mut (*this).__base).write((*_a0).__base);
        move_keyed_pair(&raw mut (*this).value, (&mut (*_a0).value).bind_rvalue());
    }
}
pub unsafe fn __cpp2rust_tree_next_10(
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
pub unsafe fn __cpp2rust_tree_previous_11(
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
pub unsafe fn __cpp2rust_tree_replace_12(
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
pub unsafe fn __cpp2rust_tree_rotate_left_13(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_12(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_14(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_12(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_15(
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
                __cpp2rust_tree_rotate_left_13(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_14(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
                __cpp2rust_tree_rotate_right_14(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_13(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Bag, i32)> {
        let this =
            this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_Bag__int__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_Bag__int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (Bag, i32) {
        let this =
            this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_;
        return &mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_Bag__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_Bag__int__))
            .value as *mut (Bag, i32);
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_;
        (*this).__link_ = __cpp2rust_tree_next_10((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ {
        let this =
            this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_;
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ = *this;
        (*this).__link_ = __cpp2rust_tree_next_10((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Bag, i32);
    type Pointer = *mut (Bag, i32);
    type Reference = LvalueRef<(Bag, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_Bag__int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_>>,
    ) {
        let other =
            other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_Bag__int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_Bag__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_Bag__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Bag, i32);
    type Pointer = *const (Bag, i32);
    type Reference = LvalueRef<Const<(Bag, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_16(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_ne_17(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_Bag_,
    allocator_: CxxAllocator<(Bag, i32)>,
}
impl std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_Bag_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_4 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn find_56 ( this: LvalueRef<Self> , key: LvalueRef<Const<Bag >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ; let key =  key.as_ptr() as *const Bag  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__find_83_struct_Bag ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Bag >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ; let key =  key.as_ptr() as *const Bag  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__lower_bound_81_struct_Bag ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_Bag__int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ; __cpp2rust_delete_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ; if   { let _a: *const CxxAllocator<(Bag, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Bag, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_5 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ = std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_  = & position ; temporary!(__tmp_0 = std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_17 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) }   } { 'for_body: { { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_Bag__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_Bag__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_Bag__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_1 = std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_Bag__int__  = std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__new_77_struct_std_pair_const_struct_Bag__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Bag, i32) ) ) ) , ) ; std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Bag >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_Bag__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_Bag__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_Bag__int__ ) ) . value ) , ) ).as_ptr() as *const Bag   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Bag >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ; let key =  key.as_ptr() as *const Bag  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_Bag_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Bag   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_11 ( parent , ) ;
} return if std_less_Bag_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Bag   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_Bag__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_Bag_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_Bag__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Bag   ) , LvalueRef ::bind (  (std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Bag   ) , ) ) ;
;
;
__cpp2rust_tree_insert_15 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_Bag__int__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_Bag__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Bag   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ = std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_Bag__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Bag   ) , ) ;
;
;
std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_Bag__int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_Bag__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ; { return { temporary!(__tmp_2: (std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_2, std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_2 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_Bag__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_Bag__int__   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__new_77_const_struct_std_pair_const_struct_Bag__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_Bag__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_Bag__int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_struct_Bag ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Bag >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_Bag__int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut Bag  ; return __cpp2rust_new_node_0 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_const_struct_std_pair_const_struct_Bag__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Bag, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_Bag__int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ; let args =  args.as_ptr() as *const (Bag, i32)  ; return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_struct_Bag__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Bag, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_Bag__int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ; let args =  args.as_ptr() as *mut (Bag, i32)  ; return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_struct_Bag ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Bag >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ; let key =  key.as_ptr() as *const Bag  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_Bag_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Bag   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_83_struct_Bag ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Bag >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ; let key =  key.as_ptr() as *const Bag  ; let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__lower_bound_81_struct_Bag ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if (   ( bound ) == ( ( * this ) . header_ )   ) || ( std_less_Bag_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const Bag   ) , ) ) { ( * this ) . header_ } else { bound } ;
} }
impl Destructible for std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(Bag, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Bag, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_8 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(Bag, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Bag, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_6 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(Bag, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Bag, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_7 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_Bag__int__value_compare {
    compare_: std_less_Bag_,
}
impl std_map_Bag__int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___ { pub __base : std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_ , }
impl std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn operator_index_5(this: LvalueRef<Self>, key: RvalueRef<Bag>) -> LvalueRef<i32> {
        let this = this.as_ptr()
            as *mut std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___;
        let key = key.as_ptr() as *mut Bag;
        return LvalueRef::bind({
            temporary!(__tmp_3: (std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_, bool) = ZeroInitialization::zero_init());
            & mut (  * std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ :: operator_arrow ( LvalueRef::bind(& ( *temporary!(__tmp_3, std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___::try_emplace_11 ( LvalueRef::bind(this ) , &raw mut __tmp_3 , RvalueRef ::bind ( key ) , ) )   ).0 ) , )   ).1
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___>,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___;
        std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___;
        std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn try_emplace_11(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_,
            bool,
        ),
        key: RvalueRef<Bag>,
    ) {
        let this = this.as_ptr()
            as *mut std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___;
        let key = key.as_ptr() as *mut Bag;
        std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___::__try_emplace_18_struct_Bag ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
        return;
    }
    unsafe fn __try_emplace_18_struct_Bag(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_,
            bool,
        ),
        key: RvalueRef<Bag>,
    ) {
        let this = this.as_ptr()
            as *mut std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___;
        let key = key.as_ptr() as *mut Bag;
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ( std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_4: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_Bag__int__  =   { temporary!(__tmp_4 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__new_77_struct_std___cpp2rust_mapped_struct_Bag ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_4 ) , RvalueRef ::bind ( key ) , ) }   ; std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
        return;
    }
}
pub static mut copies_18: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct Tracked {
    pub v: i32,
}
impl Tracked {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: LvalueRef<Const<Tracked>>) {
        let o = o.as_ptr() as *const Tracked;
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_18)).prefix_inc();
    }
    pub unsafe fn constructor_4(this: *mut Self, o: RvalueRef<Tracked>) {
        let o = o.as_ptr() as *mut Tracked;
        (&raw mut (*this).v).write((*o).v);
    }
}
impl CopyAssignable for Tracked {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<Tracked>>,
    ) -> LvalueRef<Tracked> {
        let this = this.as_ptr() as *mut Tracked;
        let o = o.as_ptr() as *const Tracked;
        (*this).v = (*o).v;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_18)).prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for Tracked {
    unsafe fn move_assign(this: LvalueRef<Self>, o: RvalueRef<Tracked>) -> LvalueRef<Tracked> {
        let this = this.as_ptr() as *mut Tracked;
        let o = o.as_ptr() as *mut Tracked;
        (*this).v = (*o).v;
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for Tracked {
    fn default() -> Self {
        unsafe { Tracked { v: 0 } }
    }
}
pub unsafe fn operator_lt_19(a: LvalueRef<Const<Tracked>>, b: LvalueRef<Const<Tracked>>) -> bool {
    let a = a.as_ptr() as *const Tracked;
    let b = b.as_ptr() as *const Tracked;
    return ((*a).v) < ((*b).v);
}
pub unsafe fn greater_20(a: LvalueRef<Const<Tracked>>, b: LvalueRef<Const<Tracked>>) -> bool {
    let a = a.as_ptr() as *const Tracked;
    let b = b.as_ptr() as *const Tracked;
    return ((*a).v) > ((*b).v);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign)]
pub struct MoveOnly {
    pub v: i32,
}
impl MoveOnly {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<MoveOnly>) {
        let _a0 = _a0.as_ptr() as *mut MoveOnly;
        (&raw mut (*this).v).write((*_a0).v);
    }
}
pub unsafe fn operator_lt_21(a: LvalueRef<Const<MoveOnly>>, b: LvalueRef<Const<MoveOnly>>) -> bool {
    let a = a.as_ptr() as *const MoveOnly;
    let b = b.as_ptr() as *const MoveOnly;
    return ((*a).v) < ((*b).v);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Bag {
    pub items: CxxVector<Tracked>,
}
impl Bag {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Bag>>) {
        let _a0 = _a0.as_ptr() as *const Bag;
        Constructor::construct(
            &raw mut (*this).items,
            ((&(*_a0).items).bind_lvalue_const(),),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Bag>) {
        let _a0 = _a0.as_ptr() as *mut Bag;
        Constructor::construct(&raw mut (*this).items, ((&mut (*_a0).items).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).items, ());
    }
}
pub unsafe fn operator_lt_9(a: LvalueRef<Const<Bag>>, b: LvalueRef<Const<Bag>>) -> bool {
    let a = a.as_ptr() as *const Bag;
    let b = b.as_ptr() as *const Bag;
    return (((*a).items).size()) < (((*b).items).size());
}
pub unsafe fn operator_eq_22(a: LvalueRef<Const<Bag>>, b: LvalueRef<Const<Bag>>) -> bool {
    let a = a.as_ptr() as *const Bag;
    let b = b.as_ptr() as *const Bag;
    return (((*a).items).size()) == (((*b).items).size());
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut arr: [Tracked; 5] = ZeroInitialization::zero_init();
    {
        Tracked::constructor_2(&raw mut (*&raw mut arr)[0], 3);
        Tracked::constructor_2(&raw mut (*&raw mut arr)[1], 1);
        Tracked::constructor_2(&raw mut (*&raw mut arr)[2], 4);
        Tracked::constructor_2(&raw mut (*&raw mut arr)[3], 1);
        Tracked::constructor_2(&raw mut (*&raw mut arr)[4], 5);
    };
    {
        temporary!(__tmp_5: *mut Tracked = ZeroInitialization::zero_init());
        temporary!(__tmp_6: *mut Tracked = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_5 = arr.as_mut_ptr()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_6 = arr.as_mut_ptr().offset((5) as isize)))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut Tracked {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const Tracked;
                let __b = __at(__y) as *const Tracked;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    assert!(
        ((arr[(0) as usize].v) == (1))
            && ((arr[(1) as usize].v) == (1))
            && ((arr[(2) as usize].v) == (3))
            && ((arr[(3) as usize].v) == (4))
            && ((arr[(4) as usize].v) == (5))
    );
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_18)) == (0));
    object!(vec_, CxxVector<Tracked>, |vec_| Constructor::construct(
        vec_,
        ()
    ));
    CxxVector::reserve((&mut vec_).bind_lvalue(), 4_usize);
    &mut *CxxVector::emplace_back(
        (&mut vec_).bind_lvalue(),
        (<RvalueRef<i32>>::bind(&mut (2)),),
    );
    &mut *CxxVector::emplace_back(
        (&mut vec_).bind_lvalue(),
        (<RvalueRef<i32>>::bind(&mut (7)),),
    );
    &mut *CxxVector::emplace_back(
        (&mut vec_).bind_lvalue(),
        (<RvalueRef<i32>>::bind(&mut (1)),),
    );
    &mut *CxxVector::emplace_back(
        (&mut vec_).bind_lvalue(),
        (<RvalueRef<i32>>::bind(&mut (8)),),
    );
    {
        temporary!(__tmp_7: RandomAccessIterator<Tracked> = ZeroInitialization::zero_init());
        temporary!(__tmp_8: RandomAccessIterator<Tracked> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_7 = (vec_).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_8 = (vec_).end()))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut Tracked {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const Tracked;
                let __b = __at(__y) as *const Tracked;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    assert!(
        (((*(vec_).element(0_usize)).v) == (1))
            && (((*(vec_).element(1_usize)).v) == (2))
            && (((*(vec_).element(2_usize)).v) == (7))
            && (((*(vec_).element(3_usize)).v) == (8))
    );
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_18)) == (0));
    stable_sort(
        (&mut ((vec_).begin())).bind_parameter_object(),
        (&mut ((vec_).end())).bind_parameter_object(),
        (&mut (Some(
            greater_20 as unsafe fn(LvalueRef<Const<Tracked>>, LvalueRef<Const<Tracked>>) -> bool,
        )))
            .bind_parameter_object(),
    );
    assert!((((*(vec_).element(0_usize)).v) == (8)) && (((*(vec_).element(3_usize)).v) == (1)));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_18)) == (0));
    stable_sort(
        (&mut ((vec_).begin())).bind_parameter_object(),
        (&mut ((vec_).end())).bind_parameter_object(),
        (&mut (FnPtr::<fn(LvalueRef<Const<Tracked>>, LvalueRef<Const<Tracked>>) -> bool>::new(
            |a: LvalueRef<Const<Tracked>>, b: LvalueRef<Const<Tracked>>| -> bool {
                unsafe {
                    let a = a.as_ptr() as *const Tracked;
                    let b = b.as_ptr() as *const Tracked;
                    return ((*a).v) < ((*b).v);
                }
            },
        )))
            .bind_parameter_object(),
    );
    assert!((((*(vec_).element(0_usize)).v) == (1)) && (((*(vec_).element(3_usize)).v) == (8)));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_18)) == (0));
    {
        temporary!(__tmp_9: RandomAccessIterator<Tracked> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_9,
                Addition::addition(
                    &raw mut __tmp_9,
                    (&mut ((vec_).begin())).bind_lvalue_const(),
                    (&(1_isize)).bind_lvalue_const()
                )
            ))
            .bind_parameter_object(),
            (&mut ((vec_).end())).bind_parameter_object(),
            (&mut (Some(
                greater_20
                    as unsafe fn(LvalueRef<Const<Tracked>>, LvalueRef<Const<Tracked>>) -> bool,
            )))
                .bind_parameter_object(),
        )
    };
    assert!(
        (((*(vec_).element(0_usize)).v) == (1))
            && (((*(vec_).element(1_usize)).v) == (8))
            && (((*(vec_).element(3_usize)).v) == (2))
    );
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_18)) == (0));
    let mut bags: [Bag; 3] = ZeroInitialization::zero_init();
    for __tmp_10 in 0..3 {
        Bag::constructor_1(&raw mut (*&raw mut bags)[__tmp_10]);
    }
    let _dtor_bags = DestroyGuard::new(&raw mut bags);
    &mut *CxxVector::emplace_back(
        (&mut bags[(0) as usize].items).bind_lvalue(),
        (<RvalueRef<i32>>::bind(&mut (1)),),
    );
    &mut *CxxVector::emplace_back(
        (&mut bags[(0) as usize].items).bind_lvalue(),
        (<RvalueRef<i32>>::bind(&mut (2)),),
    );
    &mut *CxxVector::emplace_back(
        (&mut bags[(2) as usize].items).bind_lvalue(),
        (<RvalueRef<i32>>::bind(&mut (3)),),
    );
    {
        temporary!(__tmp_11: *mut Bag = ZeroInitialization::zero_init());
        temporary!(__tmp_12: *mut Bag = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_11 = bags.as_mut_ptr()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_12 = bags.as_mut_ptr().offset((3) as isize)))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut Bag {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const Bag;
                let __b = __at(__y) as *const Bag;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    assert!(
        ((bags[(0) as usize].items).empty())
            && (((bags[(1) as usize].items).size()) == (1_usize))
            && (((bags[(2) as usize].items).size()) == (2_usize))
    );
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_18)) == (0));
    object!(bag_vec, CxxVector<Bag>, |bag_vec| Constructor::construct(
        bag_vec,
        (3_usize,)
    ));
    &mut *CxxVector::emplace_back(
        (&mut (*(bag_vec).element(1_usize)).items).bind_lvalue(),
        (<RvalueRef<i32>>::bind(&mut (4)),),
    );
    &mut *CxxVector::emplace_back(
        (&mut (*(bag_vec).element(1_usize)).items).bind_lvalue(),
        (<RvalueRef<i32>>::bind(&mut (5)),),
    );
    &mut *CxxVector::emplace_back(
        (&mut (*(bag_vec).element(2_usize)).items).bind_lvalue(),
        (<RvalueRef<i32>>::bind(&mut (6)),),
    );
    {
        temporary!(__tmp_13: RandomAccessIterator<Bag> = ZeroInitialization::zero_init());
        temporary!(__tmp_14: RandomAccessIterator<Bag> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_13 = (bag_vec).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_14 = (bag_vec).end()))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut Bag {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const Bag;
                let __b = __at(__y) as *const Bag;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    assert!(
        (((*(bag_vec).element(0_usize)).items).empty())
            && ((((*(bag_vec).element(1_usize)).items).size()) == (1_usize))
            && (((*((*(bag_vec).element(2_usize)).items).element(1_usize)).v) == (5))
    );
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_18)) == (0));
    {
        temporary!(__tmp_16: RandomAccessIterator<Bag> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: RandomAccessIterator<Bag> = ZeroInitialization::zero_init());
        temporary!(__tmp_15: RandomAccessIterator<Bag> = ZeroInitialization::zero_init());
        temporary!(__tmp_18: RandomAccessIterator<Bag> = ZeroInitialization::zero_init());
        assert!(Cpp17EqualityComparable::is_equal(
            (temporary!(__tmp_15, {
                let __it = (temporary!(__tmp_16 = (bag_vec).begin()))
                    .bind_parameter_object()
                    .as_ptr();
                let __last = (temporary!(__tmp_17 = (bag_vec).end()))
                    .bind_parameter_object()
                    .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection(__it.bind_lvalue_const()),
                    (&bags[(1) as usize]).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                }
                Constructor::construct(&raw mut __tmp_15, (__it.bind_rvalue(),));
            }))
            .bind_lvalue_const(),
            (temporary!(
                __tmp_18,
                Addition::addition(
                    &raw mut __tmp_18,
                    (&mut ((bag_vec).begin())).bind_lvalue_const(),
                    (&(1_isize)).bind_lvalue_const()
                )
            ))
            .bind_lvalue_const()
        ))
    };
    {
        temporary!(__tmp_20: RandomAccessIterator<Bag> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: RandomAccessIterator<Bag> = ZeroInitialization::zero_init());
        temporary!(__tmp_19: RandomAccessIterator<Bag> = ZeroInitialization::zero_init());
        temporary!(__tmp_22: RandomAccessIterator<Bag> = ZeroInitialization::zero_init());
        assert!(Cpp17EqualityComparable::is_equal(
            (temporary!(__tmp_19, {
                let __it = (temporary!(__tmp_20 = (bag_vec).begin()))
                    .bind_parameter_object()
                    .as_ptr();
                let __last = (temporary!(__tmp_21 = (bag_vec).end()))
                    .bind_parameter_object()
                    .as_ptr();
                Constructor::construct(&raw mut __tmp_19, (__it.bind_lvalue_const(),));
                if NotEqualComparable::is_not_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                    while NotEqualComparable::is_not_equal(
                        __it.bind_lvalue_const(),
                        __last.bind_lvalue_const(),
                    ) {
                        if LessThanComparable::is_less(
                            Indirection::indirection((&raw mut __tmp_19).bind_lvalue_const()),
                            Indirection::indirection(__it.bind_lvalue_const()),
                        ) {
                            CopyAssignable::copy_assign(
                                (&raw mut __tmp_19).bind_lvalue(),
                                __it.bind_lvalue_const(),
                            );
                        }
                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                    }
                }
            }))
            .bind_lvalue_const(),
            (temporary!(
                __tmp_22,
                Addition::addition(
                    &raw mut __tmp_22,
                    (&mut ((bag_vec).begin())).bind_lvalue_const(),
                    (&(2_isize)).bind_lvalue_const()
                )
            ))
            .bind_lvalue_const()
        ))
    };
    assert!(
        ({
            let __a: *const _ = &mut bags[(0) as usize];
            let __b: *const _ = &mut bags[(2) as usize];
            if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        }) == ((&raw mut bags[(0) as usize] as *mut Bag).cast_const())
    );
    assert!(
        ({
            let __a: *const _ = &mut bags[(0) as usize];
            let __b: *const _ = &mut bags[(2) as usize];
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        }) == ((&raw mut bags[(2) as usize] as *mut Bag).cast_const())
    );
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_18)) == (0));
    object!(
        bag_map,
        std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___::constructor_1()
    );
    (*((std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___::operator_index_5(
        LvalueRef::bind(&raw mut bag_map),
        RvalueRef::bind(&mut (*(bag_vec).element(2_usize))),
    ))
    .as_ptr() as *mut i32)) = 2;
    (*((std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___::operator_index_5(
        LvalueRef::bind(&raw mut bag_map),
        RvalueRef::bind(&mut (*(bag_vec).element(0_usize))),
    ))
    .as_ptr() as *mut i32)) = 0;
    {
        temporary!(__tmp_23: std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ = ZeroInitialization::zero_init());
        assert!(   ( (  * std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_23 = std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::find_56 ( LvalueRef::bind(&raw mut bag_map . __base ) , LvalueRef ::bind ( & bags [ ( 2 ) as usize ] ) , ) ) ) ) ) , )   ).1 ) == ( 2 )    )
    };
    {
        temporary!(__tmp_24: std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_25: std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ = ZeroInitialization::zero_init());
        assert!({
            temporary!(__tmp_24 = std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::find_56 ( LvalueRef::bind(&raw mut bag_map . __base ) , LvalueRef ::bind ( & bags [ ( 1 ) as usize ] ) , ) );
            temporary!(__tmp_25 = std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___std_allocator_std_pair_const_Bag__int____true_::end_21 ( LvalueRef::bind(&raw mut bag_map . __base ) , ) );
            operator_eq_16(
                LvalueRef::bind(&mut __tmp_24),
                LvalueRef::bind(&mut __tmp_25),
            )
        })
    };
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_18)) == (0));
    object!(moves, CxxVector<MoveOnly>, |moves| Constructor::construct(
        moves,
        ()
    ));
    &mut *CxxVector::emplace_back((&mut moves).bind_lvalue(), {
        let mut __v: MoveOnly = ZeroInitialization::zero_init();
        MoveOnly::constructor_1(&raw mut __v, 3);
        __v
    });
    &mut *CxxVector::emplace_back((&mut moves).bind_lvalue(), {
        let mut __v: MoveOnly = ZeroInitialization::zero_init();
        MoveOnly::constructor_1(&raw mut __v, 1);
        __v
    });
    &mut *CxxVector::emplace_back((&mut moves).bind_lvalue(), {
        let mut __v: MoveOnly = ZeroInitialization::zero_init();
        MoveOnly::constructor_1(&raw mut __v, 2);
        __v
    });
    {
        temporary!(__tmp_26: RandomAccessIterator<MoveOnly> = ZeroInitialization::zero_init());
        temporary!(__tmp_27: RandomAccessIterator<MoveOnly> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_26 = (moves).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_27 = (moves).end()))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut MoveOnly {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const MoveOnly;
                let __b = __at(__y) as *const MoveOnly;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    assert!(
        (((*(moves).element(0_usize)).v) == (1))
            && (((*(moves).element(1_usize)).v) == (2))
            && (((*(moves).element(2_usize)).v) == (3))
    );
    stable_sort(
        (&mut ((moves).begin())).bind_parameter_object(),
        (&mut ((moves).end())).bind_parameter_object(),
        (&mut (FnPtr::<fn(LvalueRef<Const<MoveOnly>>, LvalueRef<Const<MoveOnly>>) -> bool>::new(
            |a: LvalueRef<Const<MoveOnly>>, b: LvalueRef<Const<MoveOnly>>| -> bool {
                unsafe {
                    let a = a.as_ptr() as *const MoveOnly;
                    let b = b.as_ptr() as *const MoveOnly;
                    return ((*a).v) > ((*b).v);
                }
            },
        )))
            .bind_parameter_object(),
    );
    assert!(
        (((*(moves).element(0_usize)).v) == (3))
            && (((*(moves).element(1_usize)).v) == (2))
            && (((*(moves).element(2_usize)).v) == (1))
    );
    return *std::cell::LazyCell::force_mut(&mut *&raw mut copies_18);
}
pub unsafe fn allocator_allocate_23(
    self_: LvalueRef<CxxAllocator<Tracked>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Tracked {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Tracked>;
    return <CxxAllocator<Tracked> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_24(
    self_: LvalueRef<CxxAllocator<Bag>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Bag {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Bag>;
    return <CxxAllocator<Bag> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_25(
    self_: LvalueRef<CxxAllocator<MoveOnly>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut MoveOnly {
    let self_ = self_.as_ptr() as *mut CxxAllocator<MoveOnly>;
    return <CxxAllocator<MoveOnly> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_26(_a0: LvalueRef<Const<CxxAllocator<Tracked>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Tracked>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Tracked>() as u64) as usize;
}
pub unsafe fn allocator_max_size_27(_a0: LvalueRef<Const<CxxAllocator<Bag>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Bag>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Bag>() as u64) as usize;
}
pub unsafe fn allocator_max_size_28(_a0: LvalueRef<Const<CxxAllocator<MoveOnly>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<MoveOnly>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<MoveOnly>() as u64) as usize;
}
pub unsafe fn allocator_construct_29(
    _a0: LvalueRef<CxxAllocator<Tracked>>,
    mut object: *mut Tracked,
    args: LvalueRef<Const<Tracked>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Tracked>;
    let args = args.as_ptr() as *const Tracked;
    {
        let __p: *mut Tracked = (object as *mut ::libc::c_void).cast();
        Tracked::constructor_3(__p, LvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_30(
    _a0: LvalueRef<CxxAllocator<Tracked>>,
    mut object: *mut Tracked,
    args: RvalueRef<Tracked>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Tracked>;
    let args = args.as_ptr() as *mut Tracked;
    {
        let __p: *mut Tracked = (object as *mut ::libc::c_void).cast();
        Tracked::constructor_4(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_31(_a0: LvalueRef<CxxAllocator<Bag>>, mut object: *mut Bag) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Bag>;
    {
        let __p: *mut Bag = (object as *mut ::libc::c_void).cast();
        Bag::constructor_1(__p);
        __p
    };
}
pub unsafe fn allocator_construct_32(
    _a0: LvalueRef<CxxAllocator<MoveOnly>>,
    mut object: *mut MoveOnly,
    args: RvalueRef<MoveOnly>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<MoveOnly>;
    let args = args.as_ptr() as *mut MoveOnly;
    {
        let __p: *mut MoveOnly = (object as *mut ::libc::c_void).cast();
        MoveOnly::constructor_2(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_destroy_33(
    _a0: LvalueRef<CxxAllocator<Tracked>>,
    mut object: *mut Tracked,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Tracked>;
}
pub unsafe fn allocator_destroy_34(_a0: LvalueRef<CxxAllocator<Bag>>, mut object: *mut Bag) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Bag>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_35(
    _a0: LvalueRef<CxxAllocator<MoveOnly>>,
    mut object: *mut MoveOnly,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<MoveOnly>;
}
pub unsafe fn allocator_operator_EqualEqual_36(
    _a0: LvalueRef<Const<CxxAllocator<Tracked>>>,
    _a1: LvalueRef<Const<CxxAllocator<Tracked>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Tracked>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<Tracked>;
    return true;
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Tracked {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_lt_19(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<i32>,), OrphanRuleMarker>
    for Tracked
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Self>;
        let args = args.as_ptr() as *mut i32;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Tracked::constructor_2(__p, *args);
            __p
        });
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Bag {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_lt_9(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>> for Bag {
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Self>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *mut Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_eq_22(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl LessThanComparable<Self, LvalueRef<Self>, LvalueRef<Self>> for Bag {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        let b = b.as_ptr() as *mut Self;
        __return.write({
            let _a: *const Self = a;
            operator_lt_9(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for MoveOnly {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_lt_21(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_
{
    type IndirectionResult = LvalueRef<(Bag, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Bag, i32)> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (Bag, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Bag {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        Bag::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for Bag {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Bag::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Tracked {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        Tracked::constructor_3(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Tracked {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Tracked::constructor_4(__return, RvalueRef::bind(args));
    }
}
impl Constructor<()> for Bag {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        Bag::constructor_1(__return);
    }
}
impl Constructor<(RvalueRef<Self>,)> for MoveOnly {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        MoveOnly::constructor_2(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_18);
}
