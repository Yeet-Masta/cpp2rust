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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, std_shared_ptr_P_) ; type Pointer = *mut (Vec<libc::c_char>, std_shared_ptr_P_) ; type Reference = LvalueRef<(Vec<libc::c_char>, std_shared_ptr_P_) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____true__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, std_shared_ptr_P_) ; type Pointer = *const (Vec<libc::c_char>, std_shared_ptr_P_) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, std_shared_ptr_P_) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_exception {
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_exception, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_exception),
    pub __destroy: unsafe fn(*mut std_exception),
    pub what: unsafe fn(LvalueRef<Const<std_exception>>) -> *const libc::c_char,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_exception::what(LvalueRef::bind((__this.as_ptr() as *const std_exception)))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_exception>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_exception)).__vptr.get().what;
        __f(this)
    }
}
impl Polymorphic for std_exception {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_exception) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_exception {
    unsafe fn delete_virtual(__p: *mut std_exception) {
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_exception {
    unsafe fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = (this.as_ptr() as *mut std_exception);
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = (_a0.as_ptr() as *const std_exception);
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_exception);
        return c"std::exception".as_ptr();
    }
}
impl Destructible for std_exception {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_exception);
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_basic_string_char__ {
    __empty: u8,
}
impl std_less_std_basic_string_char__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_std_basic_string_char__);
        let a = (a.as_ptr() as *const Vec<libc::c_char>);
        let b = (b.as_ptr() as *const Vec<libc::c_char>);
        return (*a).compare_chars((*b).chars()).is_lt();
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
}
pub unsafe fn __cpp2rust_new_node_0(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<Vec<libc::c_char>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ {
    let allocator =
        (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___::constructor_2_1(__p, ( * args_1 ) , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>>>,
    args: LvalueRef<Const<(Vec<libc::c_char>, std_shared_ptr_P_)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ {
    let allocator =
        (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>);
    let args = (args.as_ptr() as *const (Vec<libc::c_char>, std_shared_ptr_P_));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___::constructor_1_2(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>>>,
    args: RvalueRef<(Vec<libc::c_char>, std_shared_ptr_P_)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ {
    let allocator =
        (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>);
    let args = (args.as_ptr() as *mut (Vec<libc::c_char>, std_shared_ptr_P_));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>>>,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___,
) {
    let allocator =
        (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>);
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
    __return: *mut CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>,
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>>>,
) {
    let allocator =
        (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_5(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>);
    let b = (b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_6(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>);
    let b = (b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>>,
    other: LvalueRef<CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>>,
) {
    let allocator =
        (allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_8(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>>,
    other: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>>>,
) {
    let allocator =
        (allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>);
    let other = (other.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>);
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P__ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P__ {
    pub unsafe fn key(
        value: LvalueRef<Const<(Vec<libc::c_char>, std_shared_ptr_P_)>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value = (value.as_ptr() as *const (Vec<libc::c_char>, std_shared_ptr_P_));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____
{
    pub __node_:
        *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___,
    pub __allocator_: *mut CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___  = ( * this ) . __node_ ; __cpp2rust_delete_3 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        args: LvalueRef<Const<(Vec<libc::c_char>, std_shared_ptr_P_)>>,
    ) {
        let args = (args.as_ptr() as *const (Vec<libc::c_char>, std_shared_ptr_P_));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ {
    pub unsafe fn constructor_1_3(
        this: *mut Self,
        args: RvalueRef<(Vec<libc::c_char>, std_shared_ptr_P_)>,
    ) {
        let args = (args.as_ptr() as *mut (Vec<libc::c_char>, std_shared_ptr_P_));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<Vec<libc::c_char>>,
    ) {
        let key = (key.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write(std::mem::replace((&mut (*key)), vec![0]));
            (&raw mut (*&raw mut (*this).value).1).write(<std_shared_ptr_P_>::default());
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (Vec<libc::c_char>, std_shared_ptr_P_),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___>
    for std___cpp2rust_tree_link
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___
    {
        (derived_ptr!(__p, std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ )
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: LvalueRef<
            Const<
                std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___,
            >,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ );
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            (&raw mut (*this).value),
            ((&(*_a0).value).bind_lvalue_const(),),
        );
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ );
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            (&raw mut (*this).value),
            ((&mut (*_a0).value).bind_rvalue(),),
        );
    }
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
    'loop_: while ((link) == ((*parent).left)) {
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
                __cpp2rust_tree_rotate_left_12(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_13(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl
    std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_
{
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Vec<libc::c_char>, std_shared_ptr_P_)> {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ );
        return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ ) ) . value ) ;
    }
    pub unsafe fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> *mut (Vec<libc::c_char>, std_shared_ptr_P_) {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ );
        return ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ ) ) . value as *mut (Vec<libc::c_char>, std_shared_ptr_P_) ) ;
    }    pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ >{
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ );
        (*this).__link_ = __cpp2rust_tree_next_9((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }    pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_{
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ );
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ = ( * this ) ;
        (*this).__link_ = __cpp2rust_tree_next_9((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, std_shared_ptr_P_) ; type Pointer = *mut (Vec<libc::c_char>, std_shared_ptr_P_) ; type Reference = LvalueRef<(Vec<libc::c_char>, std_shared_ptr_P_) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ >>,
    ) {
        let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ );
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____true_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, std_shared_ptr_P_) ; type Pointer = *const (Vec<libc::c_char>, std_shared_ptr_P_) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, std_shared_ptr_P_) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub unsafe fn operator_ne_15(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ );
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_basic_string_char__,
    allocator_: CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_4 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); __cpp2rust_delete_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); if ( { let _a: *const CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_5 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_  = & position ; temporary!(__tmp_0 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_15 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) } ) } { 'for_body: { { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_1 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__new_75_struct_std_pair_const_class_std_basic_string_char___class_std_shared_ptr_struct_P___ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, std_shared_ptr_P_) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_10 ( parent , ) ;
} return if std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_14 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); { return { temporary!(__tmp_2: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_2, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_2 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___class_std_shared_ptr_struct_P____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut Vec<libc::c_char> ); return __cpp2rust_new_node_0 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_class_std_basic_string_char___class_std_shared_ptr_struct_P____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Vec<libc::c_char>, std_shared_ptr_P_) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); let args = (args.as_ptr() as *const (Vec<libc::c_char>, std_shared_ptr_P_) ); return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_class_std_basic_string_char___class_std_shared_ptr_struct_P___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, std_shared_ptr_P_) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); let args = (args.as_ptr() as *mut (Vec<libc::c_char>, std_shared_ptr_P_) ); return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_8 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_6 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, std_shared_ptr_P_)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_7 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_char___std_shared_ptr_P___value_compare {
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___std_shared_ptr_P___value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ { pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_> for std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ { unsafe fn upcast(__p: *mut std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ ) -> *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ) } }
impl Downcast<std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____> for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ ) -> *mut std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____  { (derived_ptr!(__p, std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____, __base) as *mut std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ ) } }
impl std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<Vec<libc::c_char> >, ) -> LvalueRef<std_shared_ptr_P_ > { let this = (this.as_ptr() as *mut std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); return LvalueRef ::bind ( { temporary!(__tmp_3: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_3, std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_3 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn try_emplace_9 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____::__try_emplace_12_class_std_basic_string_char_ ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_4: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___  = ( { temporary!(__tmp_4 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_4 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_W_I_ {
    __empty: u8,
}
impl std_default_delete_W_I_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut W_I) {
        let this = (this.as_ptr() as *const std_default_delete_W_I_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<W_I>()) > (0_usize)),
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_T_ {
    __empty: u8,
}
impl std_default_delete_T_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut T) {
        let this = (this.as_ptr() as *const std_default_delete_T_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(((::std::mem::size_of::<T>()) > (0_usize)), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_L_ {
    __empty: u8,
}
impl std_default_delete_L_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut L) {
        let this = (this.as_ptr() as *const std_default_delete_L_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(((::std::mem::size_of::<L>()) > (0_usize)), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut W_I,
        _a1: LvalueRef<std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            (_a1.as_ptr() as *mut std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_ {
    pub pointer_: *mut W_I,
}
impl std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut W_I) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut W_I) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_);
        let mut deleter: std_default_delete_W_I_ = <std_default_delete_W_I_>::default();
        std_default_delete_W_I_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std___unique_ptr_data_T_ptr__std_default_delete_T___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut T,
        _a1: LvalueRef<std___unique_ptr_data_T_ptr__std_default_delete_T___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr() as *mut std___unique_ptr_data_T_ptr__std_default_delete_T___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_T_ptr__std_default_delete_T___true_ {
    pub pointer_: *mut T,
}
impl std___unique_ptr_data_T_ptr__std_default_delete_T___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut T) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut T) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_T_ptr__std_default_delete_T___true_);
        let mut deleter: std_default_delete_T_ = <std_default_delete_T_>::default();
        std_default_delete_T_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut T) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_T_ptr__std_default_delete_T___true_);
        let mut old: *mut T = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_T_ptr__std_default_delete_T___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_struct_T_ptr_struct_std_default_delete_struct_T__1(
        this: LvalueRef<Self>,
        mut p: *mut T,
        _a1: LvalueRef<std___unique_ptr_data_T_ptr__std_default_delete_T___true_>,
    ) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_T_ptr__std_default_delete_T___true_);
        let _a1 = (_a1.as_ptr() as *mut std___unique_ptr_data_T_ptr__std_default_delete_T___true_);
        std___unique_ptr_data_T_ptr__std_default_delete_T___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl Default for std___unique_ptr_data_T_ptr__std_default_delete_T___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_T_ptr__std_default_delete_T___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___unique_ptr_data_L_ptr__std_default_delete_L___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut L,
        _a1: LvalueRef<std___unique_ptr_data_L_ptr__std_default_delete_L___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr() as *mut std___unique_ptr_data_L_ptr__std_default_delete_L___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_L_ptr__std_default_delete_L___true_ {
    pub pointer_: *mut L,
}
impl std___unique_ptr_data_L_ptr__std_default_delete_L___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut L) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut L) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_L_ptr__std_default_delete_L___true_);
        let mut deleter: std_default_delete_L_ = <std_default_delete_L_>::default();
        std_default_delete_L_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut L) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_L_ptr__std_default_delete_L___true_);
        let mut old: *mut L = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_L_ptr__std_default_delete_L___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_struct_L_ptr_struct_std_default_delete_struct_L__1(
        this: LvalueRef<Self>,
        mut p: *mut L,
        _a1: LvalueRef<std___unique_ptr_data_L_ptr__std_default_delete_L___true_>,
    ) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_L_ptr__std_default_delete_L___true_);
        let _a1 = (_a1.as_ptr() as *mut std___unique_ptr_data_L_ptr__std_default_delete_L___true_);
        std___unique_ptr_data_L_ptr__std_default_delete_L___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl Default for std___unique_ptr_data_L_ptr__std_default_delete_L___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_L_ptr__std_default_delete_L___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_unique_ptr_W_I__std_default_delete_W_I__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut W_I) {
        std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_W_I__std_default_delete_W_I__ {
    data_: std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_,
}
impl std_unique_ptr_W_I__std_default_delete_W_I__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_W_I__std_default_delete_W_I__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_W_I__std_default_delete_W_I__);
        std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_W_I__std_default_delete_W_I__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut W_I {
        let this = (this.as_ptr() as *const std_unique_ptr_W_I__std_default_delete_W_I__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_unique_ptr_W_I__std_default_delete_W_I__);
        return !(((*this).data_.pointer_).is_null());
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut W_I {
        let this = (this.as_ptr() as *mut std_unique_ptr_W_I__std_default_delete_W_I__);
        let mut p: *mut W_I = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_W_I__std_default_delete_W_I__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_W_I__std_default_delete_W_I__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut W_I = (*this).data_.pointer_;
                std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_T__std_default_delete_T__ {
    pub unsafe fn constructor_1_1(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_T_ptr__std_default_delete_T___true_>::default());
    }
}
impl std_unique_ptr_T__std_default_delete_T__ {
    pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut T) {
        std___unique_ptr_data_T_ptr__std_default_delete_T___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_T__std_default_delete_T__ {
    data_: std___unique_ptr_data_T_ptr__std_default_delete_T___true_,
}
impl std_unique_ptr_T__std_default_delete_T__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_T__std_default_delete_T__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_T__std_default_delete_T__);
        std___unique_ptr_data_T_ptr__std_default_delete_T___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_T__std_default_delete_T__::release(LvalueRef::bind(&raw mut (*other))),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut T {
        let this = (this.as_ptr() as *const std_unique_ptr_T__std_default_delete_T__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut T {
        let this = (this.as_ptr() as *const std_unique_ptr_T__std_default_delete_T__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_unique_ptr_T__std_default_delete_T__);
        return !(((*this).data_.pointer_).is_null());
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut T {
        let this = (this.as_ptr() as *mut std_unique_ptr_T__std_default_delete_T__);
        let mut p: *mut T = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_T__std_default_delete_T__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_T__std_default_delete_T__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut T = (*this).data_.pointer_;
                std___unique_ptr_data_T_ptr__std_default_delete_T___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_T__std_default_delete_T__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_T__std_default_delete_T__>,
    ) -> LvalueRef<std_unique_ptr_T__std_default_delete_T__> {
        let this = (this.as_ptr() as *mut std_unique_ptr_T__std_default_delete_T__);
        let other = (other.as_ptr() as *mut std_unique_ptr_T__std_default_delete_T__);
        ({
            let _p: *mut T = std_unique_ptr_T__std_default_delete_T__::release(LvalueRef::bind(
                &raw mut (*other),
            ));
            let _arg1: *mut std___unique_ptr_data_T_ptr__std_default_delete_T___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_T_ptr__std_default_delete_T___true_::__assign_8_struct_T_ptr_struct_std_default_delete_struct_T__1 ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , LvalueRef ::bind ( _arg1 ) , )
        });
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_unique_ptr_L__std_default_delete_L__ {
    pub unsafe fn constructor_1_1(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_L_ptr__std_default_delete_L___true_>::default());
    }
}
impl std_unique_ptr_L__std_default_delete_L__ {
    pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut L) {
        std___unique_ptr_data_L_ptr__std_default_delete_L___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_L__std_default_delete_L__ {
    data_: std___unique_ptr_data_L_ptr__std_default_delete_L___true_,
}
impl std_unique_ptr_L__std_default_delete_L__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_L__std_default_delete_L__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_L__std_default_delete_L__);
        std___unique_ptr_data_L_ptr__std_default_delete_L___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_L__std_default_delete_L__::release(LvalueRef::bind(&raw mut (*other))),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut L {
        let this = (this.as_ptr() as *const std_unique_ptr_L__std_default_delete_L__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut L {
        let this = (this.as_ptr() as *const std_unique_ptr_L__std_default_delete_L__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut L {
        let this = (this.as_ptr() as *mut std_unique_ptr_L__std_default_delete_L__);
        let mut p: *mut L = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_L__std_default_delete_L__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_L__std_default_delete_L__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut L = (*this).data_.pointer_;
                std___unique_ptr_data_L_ptr__std_default_delete_L___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_L__std_default_delete_L__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_L__std_default_delete_L__>,
    ) -> LvalueRef<std_unique_ptr_L__std_default_delete_L__> {
        let this = (this.as_ptr() as *mut std_unique_ptr_L__std_default_delete_L__);
        let other = (other.as_ptr() as *mut std_unique_ptr_L__std_default_delete_L__);
        ({
            let _p: *mut L = std_unique_ptr_L__std_default_delete_L__::release(LvalueRef::bind(
                &raw mut (*other),
            ));
            let _arg1: *mut std___unique_ptr_data_L_ptr__std_default_delete_L___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_L_ptr__std_default_delete_L___true_::__assign_8_struct_L_ptr_struct_std_default_delete_struct_L__1 ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , LvalueRef ::bind ( _arg1 ) , )
        });
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn make_unique_16(
    __return: *mut std_unique_ptr_T__std_default_delete_T__,
    args: LvalueRef<i32>,
) {
    let args = (args.as_ptr() as *mut i32);
    std_unique_ptr_T__std_default_delete_T__::constructor_3_2(__return, {
        let __p: *mut T = Box::leak(Box::new(<T>::zero_init()));
        T::constructor_1(__p, (*args));
        __p
    });
    return;
}
pub unsafe fn make_unique_17(__return: *mut std_unique_ptr_L__std_default_delete_L__) {
    std_unique_ptr_L__std_default_delete_L__::constructor_3_2(__return, {
        let __p: *mut L = Box::leak(Box::new(<L>::zero_init()));
        L::constructor_1(__p);
        __p
    });
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_type_info {
    name_: *const libc::c_char,
}
impl std_type_info {
    pub unsafe fn constructor_1(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).name_).write(name);
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_type_info);
        return (*this).name_;
    }
    pub unsafe fn before(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        return ((std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) < (0));
    }
    pub unsafe fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_type_info);
        let mut hash: usize = (14695981039346656037_u64 as usize);
        {
            let mut c: *const libc::c_char = (*this).name_;
            'loop_: while (((*c) as i32) != (0)) {
                'for_body: {
                    hash = ((((hash) ^ (((*c) as u8) as usize)) as u64)
                        .wrapping_mul((1099511628211_u64 as u64))
                        as usize);
                }
                c.prefix_inc();
            }
        }
        return hash;
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        return ((std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) == (0));
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        return ((std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) != (0));
    }
    unsafe fn __compare(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        let mut a: *const libc::c_char = (*this).name_;
        let mut b: *const libc::c_char = (*other).name_;
        'loop_: while (((*a) as i32) != (0)) && (((*a) as i32) == ((*b) as i32)) {
            a.prefix_inc();
            b.prefix_inc();
        }
        return ((((*a) as u8) as i32) - (((*b) as u8) as i32));
    }
}
impl std_shared_ptr_Obs_ {
    pub unsafe fn constructor_13_1(this: *mut Self, other: LvalueRef<Const<std_weak_ptr_Obs_>>) {
        let other = (other.as_ptr() as *const std_weak_ptr_Obs_);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        if std_weak_ptr_Obs_::expired(LvalueRef::bind(&raw const (*other))) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_bad_weak_ptr =
                        Box::leak(Box::new(<std_bad_weak_ptr>::zero_init()));
                    std_bad_weak_ptr::constructor_1(__p);
                    __p
                },
                "bad_weak_ptr",
                [
                    ("St12bad_weak_ptr", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_exception))
                    }),
                ],
            );
        }
        std___control_block::acquire((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_Obs_ {
    pointer_: *mut Obs,
    block_: *mut std___control_block,
}
impl std_shared_ptr_Obs_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Obs {
        let this = (this.as_ptr() as *const std_shared_ptr_Obs_);
        return (*this).pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_shared_ptr_Obs_);
        return !(((*this).pointer_).is_null());
    }
}
impl Destructible for std_shared_ptr_Obs_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_Obs_);
        std___control_block::release((*this).block_);
    }
}
impl Default for std_shared_ptr_Obs_ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_Obs_ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_shared_ptr_std_basic_string_char__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Vec<libc::c_char>) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(
            std_shared_ptr_std_basic_string_char__::__new_block_39_class_std_basic_string_char_(
                p, FalseType,
            ),
        );
        std_shared_ptr_std_basic_string_char__::__share_this_43_class_std_basic_string_char_(
            LvalueRef::bind(this),
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_std_basic_string_char__ {
    pointer_: *mut Vec<libc::c_char>,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std_basic_string_char__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: *mut ::libc::c_void) {
        (&raw mut (*this).pointer_).write(std::ptr::null_mut());
        (&raw mut (*this).block_).write(std::ptr::null_mut());
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_std_basic_string_char__>>,
    ) {
        let other = (other.as_ptr() as *const std_shared_ptr_std_basic_string_char__);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        other: RvalueRef<std_shared_ptr_std_basic_string_char__>,
    ) {
        let other = (other.as_ptr() as *mut std_shared_ptr_std_basic_string_char__);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std_basic_string_char__>,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_basic_string_char__);
        let other = (other.as_ptr() as *mut std_shared_ptr_std_basic_string_char__);
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Vec<libc::c_char> {
        let this = (this.as_ptr() as *const std_shared_ptr_std_basic_string_char__);
        return (*this).pointer_;
    }
    pub unsafe fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const std_shared_ptr_std_basic_string_char__);
        return if ((*this).block_).is_null() {
            0_i64
        } else {
            (*(*this).block_).uses
        };
    }
    unsafe fn __new_block_39_class_std_basic_string_char_(
        mut p: *mut Vec<libc::c_char>,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Vec<libc::c_char>>()) > (0_usize)),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(
                (base_ptr!(
                    {
                        let __p: *mut std___pointer_block_std_basic_string_char__ = Box::leak(
                            Box::new(<std___pointer_block_std_basic_string_char__>::zero_init()),
                        );
                        std___pointer_block_std_basic_string_char__::constructor_1(__p, p);
                        __p
                    },
                    __base
                ) as *mut std___control_block),
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_42_class_std_basic_string_char__struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut Vec<libc::c_char>,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_basic_string_char__);
    }
    unsafe fn __share_this_43_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        mut p: *mut Vec<libc::c_char>,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_basic_string_char__);
        std_shared_ptr_std_basic_string_char__::__share_42_class_std_basic_string_char__struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_std_basic_string_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_basic_string_char__);
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_std_basic_string_char__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std_basic_string_char__>>,
    ) -> LvalueRef<std_shared_ptr_std_basic_string_char__> {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_basic_string_char__);
        let other = (other.as_ptr() as *const std_shared_ptr_std_basic_string_char__);
        {
            temporary!(__tmp_5: std_shared_ptr_std_basic_string_char__ = ZeroInitialization::zero_init());
            std_shared_ptr_std_basic_string_char__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_5,
                        std_shared_ptr_std_basic_string_char__::constructor_9(
                            &raw mut __tmp_5,
                            LvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_shared_ptr_std_basic_string_char__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std_basic_string_char__>,
    ) -> LvalueRef<std_shared_ptr_std_basic_string_char__> {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_basic_string_char__);
        let other = (other.as_ptr() as *mut std_shared_ptr_std_basic_string_char__);
        {
            temporary!(__tmp_6: std_shared_ptr_std_basic_string_char__ = ZeroInitialization::zero_init());
            std_shared_ptr_std_basic_string_char__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_6,
                        std_shared_ptr_std_basic_string_char__::constructor_11(
                            &raw mut __tmp_6,
                            RvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_shared_ptr_std_basic_string_char__ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_std_basic_string_char__ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_shared_ptr_P_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut P) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_P_::__new_block_39_struct_P(p, FalseType));
        std_shared_ptr_P_::__share_this_43_struct_P(LvalueRef::bind(this), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_P_ {
    pointer_: *mut P,
    block_: *mut std___control_block,
}
impl std_shared_ptr_P_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: *mut ::libc::c_void) {
        (&raw mut (*this).pointer_).write(std::ptr::null_mut());
        (&raw mut (*this).block_).write(std::ptr::null_mut());
    }
    pub unsafe fn constructor_9(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_P_>>) {
        let other = (other.as_ptr() as *const std_shared_ptr_P_);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_11(this: *mut Self, other: RvalueRef<std_shared_ptr_P_>) {
        let other = (other.as_ptr() as *mut std_shared_ptr_P_);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_P_>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_P_);
        let other = (other.as_ptr() as *mut std_shared_ptr_P_);
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut P {
        let this = (this.as_ptr() as *const std_shared_ptr_P_);
        return (*this).pointer_;
    }
    unsafe fn __new_block_39_struct_P(
        mut p: *mut P,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(((::std::mem::size_of::<P>()) > (0_usize)), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(
                (base_ptr!(
                    {
                        let __p: *mut std___pointer_block_P_ =
                            Box::leak(Box::new(<std___pointer_block_P_>::zero_init()));
                        std___pointer_block_P_::constructor_1(__p, p);
                        __p
                    },
                    __base
                ) as *mut std___control_block),
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        let __p = (base_ptr!(__p, __base) as *mut Obs);
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_42_struct_P_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut P,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_P_);
    }
    unsafe fn __share_this_43_struct_P(this: LvalueRef<Self>, mut p: *mut P) {
        let this = (this.as_ptr() as *mut std_shared_ptr_P_);
        std_shared_ptr_P_::__share_42_struct_P_struct_std_integral_constant__Bool__false_(
            LvalueRef::bind(this),
            p,
            FalseType,
            0_i64,
        );
    }
}
impl Destructible for std_shared_ptr_P_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_P_);
        std___control_block::release((*this).block_);
    }
}
impl MoveAssignable for std_shared_ptr_P_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_P_>,
    ) -> LvalueRef<std_shared_ptr_P_> {
        let this = (this.as_ptr() as *mut std_shared_ptr_P_);
        let other = (other.as_ptr() as *mut std_shared_ptr_P_);
        {
            temporary!(__tmp_7: std_shared_ptr_P_ = ZeroInitialization::zero_init());
            std_shared_ptr_P_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_7,
                        std_shared_ptr_P_::constructor_11(&raw mut __tmp_7, RvalueRef::bind(other))
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_shared_ptr_P_ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_P_ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_weak_ptr_Obs_ {
    pub unsafe fn constructor_4_1(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_P_>>) {
        let other = (other.as_ptr() as *const std_shared_ptr_P_);
        (&raw mut (*this).pointer_).write((base_ptr!((*other).pointer_, __base) as *mut Obs));
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire_weak((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_weak_ptr_Obs_ {
    pointer_: *mut Obs,
    block_: *mut std___control_block,
}
impl std_weak_ptr_Obs_ {
    pub unsafe fn constructor_2(this: *mut Self, other: LvalueRef<Const<std_weak_ptr_Obs_>>) {
        let other = (other.as_ptr() as *const std_weak_ptr_Obs_);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire_weak((*this).block_);
    }
    pub unsafe fn constructor_5(this: *mut Self, other: RvalueRef<std_weak_ptr_Obs_>) {
        let other = (other.as_ptr() as *mut std_weak_ptr_Obs_);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_weak_ptr_Obs_>) {
        let this = (this.as_ptr() as *mut std_weak_ptr_Obs_);
        let other = (other.as_ptr() as *mut std_weak_ptr_Obs_);
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const std_weak_ptr_Obs_);
        return if ((*this).block_).is_null() {
            0_i64
        } else {
            (*(*this).block_).uses
        };
    }
    pub unsafe fn expired(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_weak_ptr_Obs_);
        return ((std_weak_ptr_Obs_::use_count(LvalueRef::bind(this))) == (0_i64));
    }
    pub unsafe fn lock(this: LvalueRef<Const<Self>>, __return: *mut std_shared_ptr_Obs_) {
        let this = (this.as_ptr() as *const std_weak_ptr_Obs_);
        if std_weak_ptr_Obs_::expired(LvalueRef::bind(this)) {
            (__return).write(<std_shared_ptr_Obs_>::default());
        } else {
            std_shared_ptr_Obs_::constructor_13_1(__return, LvalueRef::bind(&(*this)));
        };
        return;
    }
}
impl Destructible for std_weak_ptr_Obs_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_weak_ptr_Obs_);
        std___control_block::release_weak((*this).block_);
    }
}
impl CopyAssignable for std_weak_ptr_Obs_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_weak_ptr_Obs_>>,
    ) -> LvalueRef<std_weak_ptr_Obs_> {
        let this = (this.as_ptr() as *mut std_weak_ptr_Obs_);
        let other = (other.as_ptr() as *const std_weak_ptr_Obs_);
        {
            temporary!(__tmp_8: std_weak_ptr_Obs_ = ZeroInitialization::zero_init());
            std_weak_ptr_Obs_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_8,
                        std_weak_ptr_Obs_::constructor_2(&raw mut __tmp_8, LvalueRef::bind(other))
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_weak_ptr {
    pub __base: std_exception,
}
impl std_bad_weak_ptr {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_weak_ptr>(c"St12bad_weak_ptr"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_bad_weak_ptr, __base) as *mut std_bad_weak_ptr);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_weak_ptr>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_weak_ptr, __base) as *mut std_bad_weak_ptr);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_weak_ptr, __base) as *mut std_bad_weak_ptr);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_weak_ptr::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_bad_weak_ptr,
                    __base
                ) as *const std_bad_weak_ptr),
            ))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_weak_ptr>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std_bad_weak_ptr), __base) as *const std_exception),
        ))
    }
}
impl Upcast<std_exception> for std_bad_weak_ptr {
    unsafe fn upcast(__p: *mut std_bad_weak_ptr) -> *mut std_exception {
        (base_ptr!(__p, __base) as *mut std_exception)
    }
}
impl Downcast<std_bad_weak_ptr> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_bad_weak_ptr {
        (derived_ptr!(__p, std_bad_weak_ptr, __base) as *mut std_bad_weak_ptr)
    }
}
impl Polymorphic for std_bad_weak_ptr {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_bad_weak_ptr) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_bad_weak_ptr {
    unsafe fn delete_virtual(__p: *mut std_bad_weak_ptr) {
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_weak_ptr {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_weak_ptr>) {
        let __p = (this.as_ptr() as *mut std_bad_weak_ptr);
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_weak_ptr {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_bad_weak_ptr);
        return c"bad_weak_ptr".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_weak_ptr>>) {
        let _a0 = (_a0.as_ptr() as *const std_bad_weak_ptr);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_weak_ptr::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_weak_ptr>) {
        let _a0 = (_a0.as_ptr() as *mut std_bad_weak_ptr);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_weak_ptr::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_weak_ptr::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___control_block {
    pub __vptr: VPtr<std___control_block_VTable>,
    pub uses: i64,
    pub weak_uses: i64,
}
pub struct std___control_block_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___control_block, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___control_block),
    pub __destroy: unsafe fn(*mut std___control_block),
    pub dispose: unsafe fn(LvalueRef<std___control_block>),
    pub deleter: unsafe fn(
        LvalueRef<std___control_block>,
        LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void,
}
impl std___control_block {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___control_block>(c"St15__control_block"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___control_block>) {
        let __f = (*(this.as_ptr() as *mut std___control_block))
            .__vptr
            .get()
            .dispose;
        __f(this)
    }
    pub unsafe fn deleter_virtual(
        this: LvalueRef<std___control_block>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let __f = (*(this.as_ptr() as *mut std___control_block))
            .__vptr
            .get()
            .deleter;
        __f(this, __a0)
    }
}
impl Polymorphic for std___control_block {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___control_block) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___control_block {
    unsafe fn delete_virtual(__p: *mut std___control_block) {
        let __p = (__p as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___control_block {
    unsafe fn destroy_virtual(this: LvalueRef<std___control_block>) {
        let __p = (this.as_ptr() as *mut std___control_block);
        let __p = (__p as *mut std___control_block);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___control_block {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write(1_i64);
        (&raw mut (*this).weak_uses).write(1_i64);
    }
    pub unsafe fn deleter(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let this = (this.as_ptr() as *mut std___control_block);
        let _a0 = (_a0.as_ptr() as *const std_type_info);
        return std::ptr::null_mut();
    }
    pub unsafe fn acquire(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).uses = (((*block).uses) + (1_i64));
        }
    }
    pub unsafe fn release(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).uses = (((*block).uses) - (1_i64));
            if (((*block).uses) == (0_i64)) {
                std___control_block::dispose_virtual(LvalueRef::bind(&raw mut (*block)));
                std___control_block::release_weak(block);
            }
        }
    }
    pub unsafe fn acquire_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).weak_uses = (((*block).weak_uses) + (1_i64));
        }
    }
    pub unsafe fn release_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).weak_uses = (((*block).weak_uses) - (1_i64));
            if (((*block).weak_uses) == (0_i64)) {
                {
                    let __p = block;
                    if !__p.is_null() {
                        let __p = (__p as *mut std___control_block);
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = (_a0.as_ptr() as *const std___control_block);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write((*_a0).uses);
        (&raw mut (*this).weak_uses).write((*_a0).weak_uses);
    }
}
impl Destructible for std___control_block {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___control_block);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_P_ {
    pub __base: std___control_block,
    pointer_: *mut P,
}
impl std___pointer_block_P_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_P_>(c"St15__pointer_blockI1PE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_P_, __base)
                as *mut std___pointer_block_P_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_P_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return (base_ptr!(__p, __base) as *mut std___control_block).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_P_, __base)
                as *mut std___pointer_block_P_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_P_, __base)
                as *mut std___pointer_block_P_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_P_::dispose(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *mut std___control_block),
                    std___pointer_block_P_,
                    __base
                ) as *mut std___pointer_block_P_),
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_P_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *mut std___pointer_block_P_), __base)
                as *mut std___control_block),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_P_ {
    unsafe fn upcast(__p: *mut std___pointer_block_P_) -> *mut std___control_block {
        (base_ptr!(__p, __base) as *mut std___control_block)
    }
}
impl Downcast<std___pointer_block_P_> for std___control_block {
    unsafe fn downcast(__p: *mut std___control_block) -> *mut std___pointer_block_P_ {
        (derived_ptr!(__p, std___pointer_block_P_, __base) as *mut std___pointer_block_P_)
    }
}
impl Polymorphic for std___pointer_block_P_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___pointer_block_P_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___pointer_block_P_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_P_) {
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_P_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_P_>) {
        let __p = (this.as_ptr() as *mut std___pointer_block_P_);
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_P_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut P) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_P_::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___pointer_block_P_);
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                let __p = (base_ptr!(__p, __base) as *mut Obs);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_P_>>) {
        let _a0 = (_a0.as_ptr() as *const std___pointer_block_P_);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_P_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_P_>) {
        let _a0 = (_a0.as_ptr() as *mut std___pointer_block_P_);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_P_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std_basic_string_char__ {
    pub __base: std___control_block,
    pointer_: *mut Vec<libc::c_char>,
}
impl std___pointer_block_std_basic_string_char__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std_basic_string_char__>(
            c"St15__pointer_blockINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_std_basic_string_char__, __base)
                as *mut std___pointer_block_std_basic_string_char__);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_std_basic_string_char__>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return (base_ptr!(__p, __base) as *mut std___control_block).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_std_basic_string_char__, __base)
                as *mut std___pointer_block_std_basic_string_char__);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_std_basic_string_char__, __base)
                as *mut std___pointer_block_std_basic_string_char__);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_std_basic_string_char__::dispose(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *mut std___control_block),
                    std___pointer_block_std_basic_string_char__,
                    __base
                ) as *mut std___pointer_block_std_basic_string_char__),
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_std_basic_string_char__>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *mut std___pointer_block_std_basic_string_char__),
                __base
            ) as *mut std___control_block),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_std_basic_string_char__ {
    unsafe fn upcast(
        __p: *mut std___pointer_block_std_basic_string_char__,
    ) -> *mut std___control_block {
        (base_ptr!(__p, __base) as *mut std___control_block)
    }
}
impl Downcast<std___pointer_block_std_basic_string_char__> for std___control_block {
    unsafe fn downcast(
        __p: *mut std___control_block,
    ) -> *mut std___pointer_block_std_basic_string_char__ {
        (derived_ptr!(__p, std___pointer_block_std_basic_string_char__, __base)
            as *mut std___pointer_block_std_basic_string_char__)
    }
}
impl Polymorphic for std___pointer_block_std_basic_string_char__ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___pointer_block_std_basic_string_char__,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___pointer_block_std_basic_string_char__ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_std_basic_string_char__) {
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_basic_string_char__ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_std_basic_string_char__>) {
        let __p = (this.as_ptr() as *mut std___pointer_block_std_basic_string_char__);
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_basic_string_char__ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut Vec<libc::c_char>) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_basic_string_char__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___pointer_block_std_basic_string_char__);
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_std_basic_string_char__>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___pointer_block_std_basic_string_char__);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_basic_string_char__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___pointer_block_std_basic_string_char__>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___pointer_block_std_basic_string_char__);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_basic_string_char__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
impl std_shared_ptr_Obs_ {}
impl std_shared_ptr_std_basic_string_char__ {}
impl std_shared_ptr_P_ {}
impl std_weak_ptr_Obs_ {}
pub unsafe fn make_shared_18(__return: *mut std_shared_ptr_P_, args: *const [libc::c_char; 2]) {
    let mut p: *mut P = {
        let __p: *mut P = Box::leak(Box::new(<P>::zero_init()));
        {
            temporary!(__tmp_9: Vec<libc::c_char> = ZeroInitialization::zero_init());
            P::constructor_1(
                __p,
                ParameterObject::bind(temporary!(
                    __tmp_9 = {
                        let mut __tmp_10 = { (*args).as_ptr() };
                        std::slice::from_raw_parts(
                            (__tmp_10),
                            (0..).take_while(|&i| *(__tmp_10).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }
                )),
            )
        };
        __p
    };
    std_shared_ptr_P_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn make_shared_19(
    __return: *mut std_shared_ptr_std_basic_string_char__,
    args: *const [libc::c_char; 3],
) {
    let mut p: *mut Vec<libc::c_char> = (Box::leak(Box::new({
        let mut __tmp_11 = { (*args).as_ptr() };
        std::slice::from_raw_parts(
            (__tmp_11),
            (0..).take_while(|&i| *(__tmp_11).add(i) != 0).count() + 1,
        )
        .to_vec()
    })) as *mut Vec<libc::c_char>);
    std_shared_ptr_std_basic_string_char__::constructor_3_1(__return, p);
    return;
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct W {
    p: std_unique_ptr_W_I__std_default_delete_W_I__,
}
impl W {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        std_unique_ptr_W_I__std_default_delete_W_I__::constructor_3_1(
            &raw mut (*this).p,
            (Box::leak(Box::new(W_I { v: v })) as *mut W_I),
        );
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<W>) {
        let _a0 = (_a0.as_ptr() as *mut W);
        std_unique_ptr_W_I__std_default_delete_W_I__::constructor_6(
            &raw mut (*this).p,
            RvalueRef::bind(&mut (*_a0).p),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
struct W_I {
    pub v: i32,
}
impl Destructible for W_I {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut W_I);
        libc::printf(c"~I%d ".as_ptr() as *const libc::c_char, ((*this).v));
    }
}
impl W {}
impl Destructible for W {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut W);
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).p));
    }
}
impl W {}
impl W {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const W);
        return if std_unique_ptr_W_I__std_default_delete_W_I__::to_bool(LvalueRef::bind(
            &raw const (*this).p,
        )) {
            (*std_unique_ptr_W_I__std_default_delete_W_I__::operator_arrow(LvalueRef::bind(
                &raw const (*this).p,
            )))
            .v
        } else {
            -1_i32
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct T {
    pub k: i32,
    pub l: std_unique_ptr_T__std_default_delete_T__,
    pub r: std_unique_ptr_T__std_default_delete_T__,
}
impl T {
    pub unsafe fn constructor_1(this: *mut Self, mut k: i32) {
        (&raw mut (*this).k).write(k);
        std_unique_ptr_T__std_default_delete_T__::constructor_1_1(&raw mut (*this).l);
        std_unique_ptr_T__std_default_delete_T__::constructor_1_1(&raw mut (*this).r);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<T>) {
        let _a0 = (_a0.as_ptr() as *mut T);
        (&raw mut (*this).k).write((*_a0).k);
        std_unique_ptr_T__std_default_delete_T__::constructor_6(
            &raw mut (*this).l,
            RvalueRef::bind(&mut (*_a0).l),
        );
        std_unique_ptr_T__std_default_delete_T__::constructor_6(
            &raw mut (*this).r,
            RvalueRef::bind(&mut (*_a0).r),
        );
    }
}
pub unsafe fn ins_20(t: LvalueRef<std_unique_ptr_T__std_default_delete_T__>, mut k: i32) {
    let t = (t.as_ptr() as *mut std_unique_ptr_T__std_default_delete_T__);
    if !(std_unique_ptr_T__std_default_delete_T__::to_bool(LvalueRef::bind(&raw const (*t)))) {
        {
            temporary!(__tmp_12: std_unique_ptr_T__std_default_delete_T__ = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_12,
                    make_unique_16(&raw mut __tmp_12, LvalueRef::bind(&mut k),)
                );
                assign!((*t) = RvalueRef(__tmp_12))
            })
        };
    } else if ((k)
        < ((*std_unique_ptr_T__std_default_delete_T__::operator_arrow(LvalueRef::bind(
            &raw const (*t),
        )))
        .k))
    {
        ins_20(
            LvalueRef::bind(
                &mut (*std_unique_ptr_T__std_default_delete_T__::operator_arrow(LvalueRef::bind(
                    &raw const (*t),
                )))
                .l,
            ),
            k,
        );
    } else {
        ins_20(
            LvalueRef::bind(
                &mut (*std_unique_ptr_T__std_default_delete_T__::operator_arrow(LvalueRef::bind(
                    &raw const (*t),
                )))
                .r,
            ),
            k,
        );
    }
}
pub unsafe fn sum_21(mut t: *const T) -> i32 {
    return if !(t).is_null() {
        ((((*t).k)
            + (sum_21(
                (std_unique_ptr_T__std_default_delete_T__::get(LvalueRef::bind(&raw const (*t).l)))
                    .cast_const(),
            )))
            + (sum_21(
                (std_unique_ptr_T__std_default_delete_T__::get(LvalueRef::bind(&raw const (*t).r)))
                    .cast_const(),
            )))
    } else {
        0
    };
}
pub unsafe fn walk_22(t: LvalueRef<Const<std_unique_ptr_T__std_default_delete_T__>>) {
    let t = (t.as_ptr() as *const std_unique_ptr_T__std_default_delete_T__);
    if std_unique_ptr_T__std_default_delete_T__::to_bool(LvalueRef::bind(&raw const (*t))) {
        walk_22(LvalueRef::bind(
            &(*std_unique_ptr_T__std_default_delete_T__::operator_arrow(LvalueRef::bind(
                &raw const (*t),
            )))
            .l,
        ));
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            ((*std_unique_ptr_T__std_default_delete_T__::operator_arrow(LvalueRef::bind(
                &raw const (*t),
            )))
            .k),
        );
        walk_22(LvalueRef::bind(
            &(*std_unique_ptr_T__std_default_delete_T__::operator_arrow(LvalueRef::bind(
                &raw const (*t),
            )))
            .r,
        ));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Obs {
    pub __vptr: VPtr<Obs_VTable>,
}
pub struct Obs_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Obs, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Obs),
    pub __destroy: unsafe fn(*mut Obs),
    pub on: unsafe fn(LvalueRef<Obs>, i32),
}
impl Obs {
    const __VTABLE_0: Obs_VTable = Obs_VTable {
        __type: TypeInfo::of::<Obs>(c"3Obs"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Obs>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        on: |__this, __a0| pure_virtual_call(),
    };
    pub unsafe fn on_virtual(this: LvalueRef<Obs>, __a0: i32) {
        let __f = (*(this.as_ptr() as *mut Obs)).__vptr.get().on;
        __f(this, __a0)
    }
}
impl Polymorphic for Obs {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Obs) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Obs);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Obs {
    unsafe fn delete_virtual(__p: *mut Obs) {
        let __p = (__p as *mut Obs);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Obs {
    unsafe fn destroy_virtual(this: LvalueRef<Obs>) {
        let __p = (this.as_ptr() as *mut Obs);
        let __p = (__p as *mut Obs);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Obs {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Obs>>) {
        let _a0 = (_a0.as_ptr() as *const Obs);
        (&raw mut (*this).__vptr).write(VPtr::new(&Obs::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Obs::__VTABLE_0));
    }
}
impl Destructible for Obs {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Obs);
        (&raw mut (*this).__vptr).write(VPtr::new(&Obs::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Sub {
    pub o: CxxVector<std_weak_ptr_Obs_>,
}
impl Sub {
    pub unsafe fn fire(this: LvalueRef<Self>, mut x: i32) {
        let this = (this.as_ptr() as *mut Sub);
        {
            let mut __begin1: RandomAccessIterator<std_weak_ptr_Obs_> = ((*this).o).begin();
            let mut __end1: RandomAccessIterator<std_weak_ptr_Obs_> = ((*this).o).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin1).bind_lvalue(),
                (&mut __end1).bind_lvalue_const(),
            ) {
                let w: *mut std_weak_ptr_Obs_ = &mut (*((Indirection::indirection(
                    (&mut __begin1).bind_lvalue_const(),
                ))
                .as_ptr()
                    as *mut std_weak_ptr_Obs_));
                {
                    object!(s, (std_shared_ptr_Obs_), |s| std_weak_ptr_Obs_::lock(
                        LvalueRef::bind(&raw const (*w)),
                        s,
                    ));
                    if std_shared_ptr_Obs_::to_bool(LvalueRef::bind(&raw const s)) {
                        Obs::on_virtual(
                            LvalueRef::bind(
                                &raw mut (*std_shared_ptr_Obs_::operator_arrow(LvalueRef::bind(
                                    &raw const s,
                                ))),
                            ),
                            x,
                        );
                    } else {
                        libc::printf(c"gone ".as_ptr() as *const libc::c_char);
                    }
                }
            }
        }
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Sub>>) {
        let _a0 = (_a0.as_ptr() as *const Sub);
        Constructor::construct((&raw mut (*this).o), ((&(*_a0).o).bind_lvalue_const(),));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Sub>) {
        let _a0 = (_a0.as_ptr() as *mut Sub);
        Constructor::construct((&raw mut (*this).o), ((&mut (*_a0).o).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).o), ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct P {
    pub __base: Obs,
    pub n: Vec<libc::c_char>,
    pub t: i32,
}
impl P {
    const __VTABLE_0: Obs_VTable = Obs_VTable {
        __type: TypeInfo::of::<P>(c"1P"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, P, __base) as *mut P);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<P>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Obs>() {
                return (base_ptr!(__p, __base) as *mut Obs).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, P, __base) as *mut P);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, P, __base) as *mut P);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        on: |__this, __a0| unsafe {
            P::on(
                LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut Obs), P, __base) as *mut P)),
                __a0,
            )
        },
    };
    pub unsafe fn on_virtual(this: LvalueRef<P>, __a0: i32) {
        Obs::on_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *mut P), __base) as *mut Obs)),
            __a0,
        )
    }
}
impl Upcast<Obs> for P {
    unsafe fn upcast(__p: *mut P) -> *mut Obs {
        (base_ptr!(__p, __base) as *mut Obs)
    }
}
impl Downcast<P> for Obs {
    unsafe fn downcast(__p: *mut Obs) -> *mut P {
        (derived_ptr!(__p, P, __base) as *mut P)
    }
}
impl Polymorphic for P {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut P) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Obs);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl P {
    unsafe fn delete_virtual(__p: *mut P) {
        let __p = (base_ptr!(__p, __base) as *mut Obs);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl P {
    unsafe fn destroy_virtual(this: LvalueRef<P>) {
        let __p = (this.as_ptr() as *mut P);
        let __p = (base_ptr!(__p, __base) as *mut Obs);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl P {
    pub unsafe fn constructor_1(this: *mut Self, n: ParameterObject<Vec<libc::c_char>>) {
        let n = (n.as_ptr() as *mut Vec<libc::c_char>);
        Obs::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&P::__VTABLE_0));
        (&raw mut (*this).n).write((*n).clone());
        (&raw mut (*this).t).write(0);
    }
    pub unsafe fn on(this: LvalueRef<Self>, mut x: i32) {
        let this = (this.as_ptr() as *mut P);
        (*this).t += x;
        libc::printf(
            c"%s%d ".as_ptr() as *const libc::c_char,
            (((*this).n).as_ptr()),
            ((*this).t),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<P>>) {
        let _a0 = (_a0.as_ptr() as *const P);
        Obs::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&P::__VTABLE_0));
        (&raw mut (*this).n).write(((*_a0).n).clone());
        (&raw mut (*this).t).write((*_a0).t);
    }
}
impl Destructible for P {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut P);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&P::__VTABLE_0));
        libc::printf(
            c"~P%s ".as_ptr() as *const libc::c_char,
            (((*this).n).as_ptr()),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct L {
    pub v: i32,
    pub next: std_unique_ptr_L__std_default_delete_L__,
}
impl L {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<L>) {
        let _a0 = (_a0.as_ptr() as *mut L);
        (&raw mut (*this).v).write((*_a0).v);
        std_unique_ptr_L__std_default_delete_L__::constructor_6(
            &raw mut (*this).next,
            RvalueRef::bind(&mut (*_a0).next),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).v).write(0_i32);
        std_unique_ptr_L__std_default_delete_L__::constructor_1_1(&raw mut (*this).next);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct S {
    pub s: std_shared_ptr_std_basic_string_char__,
    pub n: i32,
}
impl S {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<S>>) {
        let _a0 = (_a0.as_ptr() as *const S);
        std_shared_ptr_std_basic_string_char__::constructor_9(
            &raw mut (*this).s,
            LvalueRef::bind(&(*_a0).s),
        );
        (&raw mut (*this).n).write((*_a0).n);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<S>) {
        let _a0 = (_a0.as_ptr() as *mut S);
        std_shared_ptr_std_basic_string_char__::constructor_11(
            &raw mut (*this).s,
            RvalueRef::bind(&mut (*_a0).s),
        );
        (&raw mut (*this).n).write((*_a0).n);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for S {
    fn default() -> Self {
        unsafe {
            S {
                s: <std_shared_ptr_std_basic_string_char__>::default(),
                n: 0_i32,
            }
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        object!(a, W::constructor_1(3));
        object!(b, W::constructor_2(RvalueRef::bind(&mut a)));
        libc::printf(
            c"%d %d ".as_ptr() as *const libc::c_char,
            (W::get(LvalueRef::bind(&raw const a))),
            (W::get(LvalueRef::bind(&raw const b))),
        );
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        object!(
            t,
            std_unique_ptr_T__std_default_delete_T__::constructor_1_1()
        );
        {
            temporary!(__tmp_14: [ i32 ; 5] = ZeroInitialization::zero_init());
            temporary!(__tmp_13: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            let __range1: *mut CxxInitializerList<i32> = temporary!(
                __tmp_13 = CxxInitializerList::new(
                    (temporary!(__tmp_14 = [5, 2, 8, 1, 9,]) as *const i32),
                    5
                )
            );
            let mut __begin1: *const i32 = (*__range1).begin();
            let mut __end1: *const i32 = (*__range1).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin1).bind_lvalue(),
                (&mut __end1).bind_lvalue_const(),
            ) {
                let mut k: i32 = (*__begin1);
                ins_20(LvalueRef::bind(&mut t), k);
            }
        }
        walk_22(LvalueRef::bind(&t));
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            (sum_21(
                (std_unique_ptr_T__std_default_delete_T__::get(LvalueRef::bind(&raw const t)))
                    .cast_const(),
            )),
        );
        object!(
            x,
            std_unique_ptr_T__std_default_delete_T__::constructor_6(RvalueRef::bind(
                &mut (*std_unique_ptr_T__std_default_delete_T__::operator_arrow(LvalueRef::bind(
                    &raw const t
                ),))
                .l
            ))
        );
        libc::printf(
            c"%d".as_ptr() as *const libc::c_char,
            (sum_21(
                (std_unique_ptr_T__std_default_delete_T__::get(LvalueRef::bind(&raw const t)))
                    .cast_const(),
            )),
        );
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        object!(s, Sub::constructor_1());
        object!(a, (std_shared_ptr_P_), |a| make_shared_18(
            a,
            &std::mem::transmute(*b"a\0"),
        ));
        {
            temporary!(__tmp_15: std_weak_ptr_Obs_ = ZeroInitialization::zero_init());
            CxxVector::push_back(
                (&mut s.o).bind_lvalue(),
                (temporary!(
                    __tmp_15,
                    std_weak_ptr_Obs_::constructor_4_1(&raw mut __tmp_15, LvalueRef::bind(&a))
                ))
                .bind_rvalue(),
            )
        };
        {
            object!(b, (std_shared_ptr_P_), |b| make_shared_18(
                b,
                &std::mem::transmute(*b"b\0"),
            ));
            {
                temporary!(__tmp_16: std_weak_ptr_Obs_ = ZeroInitialization::zero_init());
                CxxVector::push_back(
                    (&mut s.o).bind_lvalue(),
                    (temporary!(
                        __tmp_16,
                        std_weak_ptr_Obs_::constructor_4_1(&raw mut __tmp_16, LvalueRef::bind(&b))
                    ))
                    .bind_rvalue(),
                )
            };
            Sub::fire(LvalueRef::bind(&raw mut s), 1);
        }
        Sub::fire(LvalueRef::bind(&raw mut s), 2);
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        object!(
            h,
            std_unique_ptr_L__std_default_delete_L__::constructor_1_1()
        );
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (3)) {
                'for_body: {
                    object!(n, (std_unique_ptr_L__std_default_delete_L__), |n| {
                        make_unique_17(n)
                    });
                    (*std_unique_ptr_L__std_default_delete_L__::operator_arrow(LvalueRef::bind(
                        &raw const n,
                    )))
                    .v = i;
                    assign!(
                        (*std_unique_ptr_L__std_default_delete_L__::operator_arrow(
                            LvalueRef::bind(&raw const n),
                        ))
                        .next = RvalueRef(h)
                    );
                    assign!(h = RvalueRef(n));
                }
                i.postfix_inc();
            }
        }
        {
            let mut p: *mut L =
                std_unique_ptr_L__std_default_delete_L__::get(LvalueRef::bind(&raw const h));
            'loop_: while !(p).is_null() {
                'for_body: {
                    libc::printf(c"%d ".as_ptr() as *const libc::c_char, ((*p).v));
                }
                p = std_unique_ptr_L__std_default_delete_L__::get(LvalueRef::bind(
                    &raw const (*p).next,
                ));
            }
        }
        ({
            let _other: *mut std_unique_ptr_L__std_default_delete_L__ =
                &mut (*std_unique_ptr_L__std_default_delete_L__::operator_arrow(LvalueRef::bind(
                    &raw const h,
                )))
                .next;
            assign!(h = RvalueRef(*_other))
        });
        libc::printf(
            c"%d".as_ptr() as *const libc::c_char,
            ((*std_unique_ptr_L__std_default_delete_L__::operator_arrow(LvalueRef::bind(
                &raw const h,
            )))
            .v),
        );
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        object!(a, (S), |a| {
            make_shared_19(&raw mut (*a).s, &std::mem::transmute(*b"hi\0"));
            (&raw mut (*a).n).write(1);
        });
        object!(b, S::constructor_2(LvalueRef::bind(&a)));
        {
            let mut __tmp_17 = {
                std_shared_ptr_std_basic_string_char__::operator_arrow(LvalueRef::bind(
                    &raw const b.s,
                ))
            };
            let __s = ::std::slice::from_raw_parts((c"!".as_ptr()), libc::strlen((c"!".as_ptr())))
                .to_vec();
            (*__tmp_17).append_chars(&__s);
        };
        libc::printf(
            c"%s %ld ".as_ptr() as *const libc::c_char,
            ((*(std_shared_ptr_std_basic_string_char__::operator_arrow(LvalueRef::bind(
                &raw const a.s,
            )))
            .cast_const())
            .as_ptr()),
            (std_shared_ptr_std_basic_string_char__::use_count(LvalueRef::bind(&raw const a.s))),
        );
        {
            temporary!(__tmp_18: S = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_18, {
                    std_shared_ptr_std_basic_string_char__::constructor_2(
                        &raw mut (*&raw mut __tmp_18).s,
                        std::ptr::null_mut(),
                    );
                    (&raw mut (*&raw mut __tmp_18).n).write(2);
                });
                assign!(b = RvalueRef(__tmp_18))
            })
        };
        libc::printf(
            c"%ld".as_ptr() as *const libc::c_char,
            (std_shared_ptr_std_basic_string_char__::use_count(LvalueRef::bind(&raw const a.s))),
        );
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        object!(m, std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____::constructor_1());
        {
            temporary!(__tmp_19: std_shared_ptr_P_ = ZeroInitialization::zero_init());
            temporary!(__tmp_20: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_19,
                    make_shared_18(&raw mut __tmp_19, &std::mem::transmute(*b"x\0"),)
                );
                assign!(( * ((( { temporary!(__tmp_20 = std::slice::from_raw_parts((c"x" .as_ptr() ), (0..).take_while(|&i| *(c"x" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_20 ) , ) } ) ).as_ptr() as *mut std_shared_ptr_P_ ) )  = RvalueRef(__tmp_19))
            })
        };
        {
            temporary!(__tmp_21: Vec<libc::c_char> = ZeroInitialization::zero_init());
            P::on_virtual ( LvalueRef::bind(&raw mut ( * std_shared_ptr_P_ :: operator_arrow ( LvalueRef::bind(&raw const ( * ((( { temporary!(__tmp_21 = std::slice::from_raw_parts((c"x" .as_ptr() ), (0..).take_while(|&i| *(c"x" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_21 ) , ) } ) ).as_ptr() as *mut std_shared_ptr_P_ ) ) ) , ) ) ) , 4 , )
        };
        {
            temporary!(__tmp_22: std_shared_ptr_P_ = ZeroInitialization::zero_init());
            temporary!(__tmp_23: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_22,
                    std_shared_ptr_P_::constructor_2(&raw mut __tmp_22, std::ptr::null_mut())
                );
                assign!(( * ((( { temporary!(__tmp_23 = std::slice::from_raw_parts((c"x" .as_ptr() ), (0..).take_while(|&i| *(c"x" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_23 ) , ) } ) ).as_ptr() as *mut std_shared_ptr_P_ ) )  = RvalueRef(__tmp_22))
            })
        };
        libc:: printf ( c"%zu" .as_ptr() as *const libc::c_char , ( std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::size ( LvalueRef::bind(&raw const m . __base ) , ) ) , ) ;
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    0
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { type IndirectionResult = LvalueRef<(Vec<libc::c_char>, std_shared_ptr_P_) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Vec<libc::c_char>, std_shared_ptr_P_) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, std_shared_ptr_P_) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_shared_ptr_P_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        std_shared_ptr_P_::constructor_9(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_shared_ptr_P_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_shared_ptr_P_::constructor_11(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_weak_ptr_Obs_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        std_weak_ptr_Obs_::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_weak_ptr_Obs_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_weak_ptr_Obs_::constructor_5(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl CopyAssignable for std_shared_ptr_Obs_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Obs_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_Obs_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Obs_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_P_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_P_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_W_I__std_default_delete_W_I__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_W_I__std_default_delete_W_I__::move_assign is never defined")
    }
}
impl MoveAssignable for std_weak_ptr_Obs_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_Obs_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
