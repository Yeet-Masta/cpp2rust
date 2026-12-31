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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__D___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__D___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__D___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__D___false__
{
    type DifferenceType = isize;
    type ValueType = (i32, D);
    type Pointer = *mut (i32, D);
    type Reference = LvalueRef<(i32, D)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__D___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__D___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__D___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__D___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, D);
    type Pointer = *const (i32, D);
    type Reference = LvalueRef<Const<(i32, D)>>;
    type IteratorCategory = BidirectionalIteratorTag;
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
    allocator: LvalueRef<Const<CxxAllocator<(i32, D)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__D__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, D)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut i32);
    let args_3 = (args_3.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__D__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__D__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__D__::constructor_2_1(
                __p,
                (*args_1),
                RvalueRef::bind(args_2),
                RvalueRef::bind(args_3),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(i32, D)>>>,
    args: LvalueRef<Const<(i32, D)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__D__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, D)>);
    let args = (args.as_ptr() as *const (i32, D));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__D__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__D__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__D__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(i32, D)>>>,
    args: RvalueRef<(i32, D)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__D__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, D)>);
    let args = (args.as_ptr() as *mut (i32, D));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__D__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__D__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__D__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<(i32, D)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__D__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, D)>);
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
    __return: *mut CxxAllocator<(i32, D)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, D)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, D)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_5(
    a: LvalueRef<Const<CxxAllocator<(i32, D)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, D)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, D)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, D)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_6(
    a: LvalueRef<Const<CxxAllocator<(i32, D)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, D)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, D)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, D)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<(i32, D)>>,
    other: LvalueRef<CxxAllocator<(i32, D)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, D)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(i32, D)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_8(
    allocator: LvalueRef<CxxAllocator<(i32, D)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, D)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, D)>);
    let other = (other.as_ptr() as *const CxxAllocator<(i32, D)>);
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__D_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__D_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, D)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, D));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__D__,
    pub __allocator_: *mut CxxAllocator<(i32, D)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__D__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, D)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(i32, D)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__D__  = ( * this ) . __node_ ; __cpp2rust_delete_3 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__D___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__D___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__D___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__D___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__D___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__D___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_int__D__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(i32, D)>>) {
        let args = (args.as_ptr() as *const (i32, D));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__D__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(i32, D)>) {
        let args = (args.as_ptr() as *mut (i32, D));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__D__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *mut i32);
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            D::constructor_1(&raw mut (*&raw mut (*this).value).1, (*args));
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__D__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, D),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__D__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__D__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__D__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__D__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__D__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__D__)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__D__ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_int__D__>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_tree_node_std_pair_const_int__D__);
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            (&raw mut (*this).value),
            ((&(*_a0).value).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__D__>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_int__D__);
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            (&raw mut (*this).value),
            ((&mut (*_a0).value).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, D)> {
        let this =
            (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__D___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__D__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__D__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, D) {
        let this =
            (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__D___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__D__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__D__))
            .value as *mut (i32, D));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__D___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__D___false_);
        (*this).__link_ = __cpp2rust_tree_next_9((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__D___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_9((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, D);
    type Pointer = *mut (i32, D);
    type Reference = LvalueRef<(i32, D)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__D___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__D___false_>>,
    ) {
        let other =
            (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__D___false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__D___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__D___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__D___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, D);
    type Pointer = *const (i32, D);
    type Reference = LvalueRef<Const<(i32, D)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_ne_15(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__D___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__D___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__D___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__D___false_);
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<(i32, D)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_4 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__D___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__D___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__D___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__D___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__D___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__D___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__D__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ); __cpp2rust_delete_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ); if ( { let _a: *const CxxAllocator<(i32, D)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, D)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_5 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ = std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__D___false_  = & position ; temporary!(__tmp_0 = std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_15 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) } ) } { 'for_body: { { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__D___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__D___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__D___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_1 = std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__D__  = std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__new_75_struct_std_pair_const_int__struct_D_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, D) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__D_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__D__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__D__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_10 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__D__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__D_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_14 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__D___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__D___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__D___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__D__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__D_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ = std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__D_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__D___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__D__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ); { return { temporary!(__tmp_2: (std___cpp2rust_tree_iterator_std_pair_const_int__D___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_2, std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_2 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__D__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__D__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__new_75_const_struct_std_pair_const_int__struct_D__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__D__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__D__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_int_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__D__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut i32 ); let args_2 = (args_2.as_ptr() as *mut i32 ); return ( { let _args_2: *mut i32  = args_1 ; let _args_3: *mut i32  = args_2 ; __cpp2rust_new_node_0 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( _args_2 ) , RvalueRef ::bind ( _args_3 ) , ) } ) ;
} unsafe fn __new_75_const_struct_std_pair_const_int__struct_D__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, D) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__D__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ); let args = (args.as_ptr() as *const (i32, D) ); return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__struct_D_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, D) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__D__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ); let args = (args.as_ptr() as *mut (i32, D) ); return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(i32, D)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, D)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_8 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(i32, D)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, D)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_6 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(i32, D)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, D)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_7 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__D__value_compare {
    compare_: std_less_int_,
}
impl std_map_int__D__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_> for std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___ { unsafe fn upcast(__p: *mut std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ) } }
impl Downcast<std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___> for std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ ) -> *mut std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___  { (derived_ptr!(__p, std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___, __base) as *mut std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___ ) } }
impl std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::constructor_1(&raw mut (*this).__base) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___);
        std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___);
        std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn emplace_7_int_int_0(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__D___false_,
            bool,
        ),
        key: RvalueRef<i32>,
        value: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___);
        let key = (key.as_ptr() as *mut i32);
        let value = (value.as_ptr() as *mut i32);
        ({
            let _key: *mut i32 = key;
            let _args: *mut i32 = value;
            std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___::__try_emplace_12_int_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( _key ) , RvalueRef ::bind ( _args ) , )
        });
        return;
    }
    unsafe fn __try_emplace_12_int_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__D___false_,
            bool,
        ),
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___);
        let key = (key.as_ptr() as *mut i32);
        let args = (args.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_3: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__D__  = ( { temporary!(__tmp_3 = <std___cpp2rust_mapped >::default() ); let _args_1: *mut i32  = key ; let _args_2: *mut i32  = args ; std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__new_75_struct_std___cpp2rust_mapped_int_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_3 ) , RvalueRef ::bind ( _args_1 ) , RvalueRef ::bind ( _args_2 ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct A {
    pub n: Vec<libc::c_char>,
}
impl A {
    pub unsafe fn constructor_1(this: *mut Self, n: LvalueRef<Const<Vec<libc::c_char>>>) {
        let n = (n.as_ptr() as *const Vec<libc::c_char>);
        (&raw mut (*this).n).write((*n).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
            }
        });
        libc::printf(c"A(%s) ".as_ptr() as *const libc::c_char, ((*n).as_ptr()));
    }
}
impl Destructible for A {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut A);
        libc::printf(
            c"~A(%s) ".as_ptr() as *const libc::c_char,
            (((*this).n).as_ptr()),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct B {
    #[not_assigned]
    pub __vbase_ptr: *mut A,
    pub __vbase: VirtualBase<A>,
}
impl Upcast<A> for B {
    unsafe fn upcast(__p: *mut B) -> *mut A {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut A)
    }
}
impl B {
    pub unsafe fn constructor_1(this: *mut Self, mut t: i32) {
        Self::constructor_1_base(this, true, t)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool, mut t: i32) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            {
                temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
                A::constructor_1(
                    (*this).__vbase_ptr,
                    LvalueRef::bind(temporary!(
                        __tmp_4 = std::slice::from_raw_parts(
                            (c"b".as_ptr()),
                            (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    )),
                )
            };
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        libc::printf(c"B ".as_ptr() as *const libc::c_char);
        if ((t) == (1)) {
            ::libcc2rs::throw_unsafe(
                (Box::leak(Box::new(1)) as *mut i32),
                "int",
                [("i", |__p| Box::new(__p))],
            );
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<B>>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<B>>) {
        let _a0 = (_a0.as_ptr() as *const B);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write((*(*_a0).__vbase_ptr).clone());
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
    }
}
impl Destructible for B {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut B);
        libc::printf(c"~B ".as_ptr() as *const libc::c_char);
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct C {
    #[not_assigned]
    pub __vbase_ptr: *mut A,
    pub __vbase: VirtualBase<A>,
}
impl Upcast<A> for C {
    unsafe fn upcast(__p: *mut C) -> *mut A {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut A)
    }
}
impl C {
    pub unsafe fn constructor_1(this: *mut Self, mut t: i32) {
        Self::constructor_1_base(this, true, t)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool, mut t: i32) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            {
                temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
                A::constructor_1(
                    (*this).__vbase_ptr,
                    LvalueRef::bind(temporary!(
                        __tmp_5 = std::slice::from_raw_parts(
                            (c"c".as_ptr()),
                            (0..).take_while(|&i| *(c"c".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    )),
                )
            };
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        libc::printf(c"C ".as_ptr() as *const libc::c_char);
        if ((t) == (2)) {
            ::libcc2rs::throw_unsafe(
                (Box::leak(Box::new(2)) as *mut i32),
                "int",
                [("i", |__p| Box::new(__p))],
            );
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<C>>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<C>>) {
        let _a0 = (_a0.as_ptr() as *const C);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write((*(*_a0).__vbase_ptr).clone());
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
    }
}
impl Destructible for C {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut C);
        libc::printf(c"~C ".as_ptr() as *const libc::c_char);
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct D {
    #[not_assigned]
    pub __vbase_ptr: *mut A,
    #[not_assigned]
    pub __vbase: VirtualBase<A>,
    pub __base: B,
    pub __base_1: C,
}
impl Upcast<A> for D {
    unsafe fn upcast(__p: *mut D) -> *mut A {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut A)
    }
}
impl Upcast<B> for D {
    unsafe fn upcast(__p: *mut D) -> *mut B {
        (base_ptr!(__p, __base) as *mut B)
    }
}
impl Downcast<D> for B {
    unsafe fn downcast(__p: *mut B) -> *mut D {
        (derived_ptr!(__p, D, __base) as *mut D)
    }
}
impl Upcast<C> for D {
    unsafe fn upcast(__p: *mut D) -> *mut C {
        (base_ptr!(__p, __base_1) as *mut C)
    }
}
impl Downcast<D> for C {
    unsafe fn downcast(__p: *mut C) -> *mut D {
        (derived_ptr!(__p, D, __base_1) as *mut D)
    }
}
impl D {
    pub unsafe fn constructor_1(this: *mut Self, mut t: i32) {
        Self::constructor_1_base(this, true, t)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool, mut t: i32) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            {
                temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
                A::constructor_1(
                    (*this).__vbase_ptr,
                    LvalueRef::bind(temporary!(
                        __tmp_6 = std::slice::from_raw_parts(
                            (c"d".as_ptr()),
                            (0..).take_while(|&i| *(c"d".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    )),
                )
            };
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        B::constructor_1_base(&raw mut (*this).__base, false, t);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        C::constructor_1_base(&raw mut (*this).__base_1, false, t);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        libc::printf(c"D ".as_ptr() as *const libc::c_char);
        if ((t) == (3)) {
            ::libcc2rs::throw_unsafe(
                (Box::leak(Box::new(3)) as *mut i32),
                "int",
                [("i", |__p| Box::new(__p))],
            );
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<D>>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<D>>) {
        let _a0 = (_a0.as_ptr() as *const D);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write((*(*_a0).__vbase_ptr).clone());
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        B::constructor_3_base(
            &raw mut (*this).__base,
            false,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        C::constructor_3_base(
            &raw mut (*this).__base_1,
            false,
            LvalueRef::bind(&(*_a0).__base_1),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
    }
}
impl Destructible for D {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut D);
        libc::printf(c"~D ".as_ptr() as *const libc::c_char);
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct E1 {
    #[not_assigned]
    pub __vbase_ptr: *mut std_exception,
    pub __vbase: VirtualBase<std_exception>,
}
impl E1 {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<E1>(c"2E1"),
        __cast: |__this, __type| unsafe {
            let __p = (VirtualBase::<std_exception>::owner(__this as *mut _) as *mut E1);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<E1>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (VirtualBase::<std_exception>::owner(__this as *mut _) as *mut E1);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (VirtualBase::<std_exception>::owner(__this as *mut _) as *mut E1);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            E1::what(LvalueRef::bind(
                (VirtualBase::<std_exception>::owner(
                    (__this.as_ptr() as *const std_exception) as *mut _,
                ) as *const E1),
            ))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<E1>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (virtual_base_ptr!((this.as_ptr() as *const E1), __vbase_ptr) as *const std_exception),
        ))
    }
}
impl Upcast<std_exception> for E1 {
    unsafe fn upcast(__p: *mut E1) -> *mut std_exception {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut std_exception)
    }
}
impl Polymorphic for E1 {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut E1) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl E1 {
    unsafe fn delete_virtual(__p: *mut E1) {
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl E1 {
    unsafe fn destroy_virtual(this: LvalueRef<E1>) {
        let __p = (this.as_ptr() as *mut E1);
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl E1 {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const E1);
        return c"e1".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<E1>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<E1>>) {
        let _a0 = (_a0.as_ptr() as *const E1);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_exception::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&E1::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<E1>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<E1>) {
        let _a0 = (_a0.as_ptr() as *mut E1);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_exception::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&E1::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_exception::constructor_1((*this).__vbase_ptr);
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&E1::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct E2 {
    #[not_assigned]
    pub __vbase_ptr: *mut std_exception,
    pub __vbase: VirtualBase<std_exception>,
}
impl E2 {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<E2>(c"2E2"),
        __cast: |__this, __type| unsafe {
            let __p = (VirtualBase::<std_exception>::owner(__this as *mut _) as *mut E2);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<E2>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (VirtualBase::<std_exception>::owner(__this as *mut _) as *mut E2);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (VirtualBase::<std_exception>::owner(__this as *mut _) as *mut E2);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_exception::what(LvalueRef::bind(
                (virtual_base_ptr!(
                    (VirtualBase::<std_exception>::owner(
                        (__this.as_ptr() as *const std_exception) as *mut _
                    ) as *const E2),
                    __vbase_ptr
                ) as *const std_exception),
            ))
        },
    };
}
impl Upcast<std_exception> for E2 {
    unsafe fn upcast(__p: *mut E2) -> *mut std_exception {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut std_exception)
    }
}
impl Polymorphic for E2 {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut E2) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl E2 {
    unsafe fn delete_virtual(__p: *mut E2) {
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl E2 {
    unsafe fn destroy_virtual(this: LvalueRef<E2>) {
        let __p = (this.as_ptr() as *mut E2);
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl E2 {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<E2>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<E2>>) {
        let _a0 = (_a0.as_ptr() as *const E2);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_exception::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&E2::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<E2>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<E2>) {
        let _a0 = (_a0.as_ptr() as *mut E2);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_exception::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&E2::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_exception::constructor_1((*this).__vbase_ptr);
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&E2::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct E3 {
    #[not_assigned]
    pub __vbase_ptr: *mut std_exception,
    #[not_assigned]
    pub __vbase: VirtualBase<std_exception>,
    pub __base: E1,
    pub __base_1: E2,
    pub code: i32,
}
impl E3 {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<E3>(c"2E3"),
        __cast: |__this, __type| unsafe {
            let __p = (VirtualBase::<std_exception>::owner(__this as *mut _) as *mut E3);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<E3>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut std_exception).cast();
            }
            if __type == ::std::any::TypeId::of::<E1>() {
                return (base_ptr!(__p, __base) as *mut E1).cast();
            }
            if __type == ::std::any::TypeId::of::<E2>() {
                return (base_ptr!(__p, __base_1) as *mut E2).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (VirtualBase::<std_exception>::owner(__this as *mut _) as *mut E3);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (VirtualBase::<std_exception>::owner(__this as *mut _) as *mut E3);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            E1::what(LvalueRef::bind(
                (base_ptr!(
                    (VirtualBase::<std_exception>::owner(
                        (__this.as_ptr() as *const std_exception) as *mut _
                    ) as *const E3),
                    __base
                ) as *const E1),
            ))
        },
    };
}
impl Upcast<std_exception> for E3 {
    unsafe fn upcast(__p: *mut E3) -> *mut std_exception {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut std_exception)
    }
}
impl Upcast<E1> for E3 {
    unsafe fn upcast(__p: *mut E3) -> *mut E1 {
        (base_ptr!(__p, __base) as *mut E1)
    }
}
impl Downcast<E3> for E1 {
    unsafe fn downcast(__p: *mut E1) -> *mut E3 {
        (derived_ptr!(__p, E3, __base) as *mut E3)
    }
}
impl Upcast<E2> for E3 {
    unsafe fn upcast(__p: *mut E3) -> *mut E2 {
        (base_ptr!(__p, __base_1) as *mut E2)
    }
}
impl Downcast<E3> for E2 {
    unsafe fn downcast(__p: *mut E2) -> *mut E3 {
        (derived_ptr!(__p, E3, __base_1) as *mut E3)
    }
}
impl Polymorphic for E3 {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut E3) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl E3 {
    unsafe fn delete_virtual(__p: *mut E3) {
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl E3 {
    unsafe fn destroy_virtual(this: LvalueRef<E3>) {
        let __p = (this.as_ptr() as *mut E3);
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl E3 {
    pub unsafe fn constructor_1(this: *mut Self, mut c: i32) {
        Self::constructor_1_base(this, true, c)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool, mut c: i32) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_exception::constructor_1((*this).__vbase_ptr);
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        E1::constructor_1_base(&raw mut (*this).__base, false);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        E2::constructor_1_base(&raw mut (*this).__base_1, false);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&E3::__VTABLE_0));
        (&raw mut (*this).code).write(c);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<E3>>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<E3>>) {
        let _a0 = (_a0.as_ptr() as *const E3);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_exception::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        E1::constructor_2_base(
            &raw mut (*this).__base,
            false,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        E2::constructor_2_base(
            &raw mut (*this).__base_1,
            false,
            LvalueRef::bind(&(*_a0).__base_1),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&E3::__VTABLE_0));
        (&raw mut (*this).code).write((*_a0).code);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<E3>) {
        Self::constructor_4_base(this, true, _a0)
    }
    pub unsafe fn constructor_4_base(this: *mut Self, __complete: bool, _a0: RvalueRef<E3>) {
        let _a0 = (_a0.as_ptr() as *mut E3);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_exception::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        E1::constructor_3_base(
            &raw mut (*this).__base,
            false,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        E2::constructor_3_base(
            &raw mut (*this).__base_1,
            false,
            RvalueRef::bind(&mut (*_a0).__base_1),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&E3::__VTABLE_0));
        (&raw mut (*this).code).write((*_a0).code);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct Base_int_ {
    pub __vptr: VPtr<Base_int__VTable>,
    pub v: i32,
}
pub struct Base_int__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Base_int_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Base_int_),
    pub __destroy: unsafe fn(*mut Base_int_),
    pub get: unsafe fn(LvalueRef<Const<Base_int_>>) -> i32,
}
impl Base_int_ {
    const __VTABLE_0: Base_int__VTable = Base_int__VTable {
        __type: TypeInfo::of::<Base_int_>(c"4BaseIiE"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Base_int_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        get: |__this| unsafe {
            Base_int_::get(LvalueRef::bind((__this.as_ptr() as *const Base_int_)))
        },
    };
    pub unsafe fn get_virtual(this: LvalueRef<Const<Base_int_>>) -> i32 {
        let __f = (*(this.as_ptr() as *const Base_int_)).__vptr.get().get;
        __f(this)
    }
}
impl Polymorphic for Base_int_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Base_int_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Base_int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Base_int_ {
    unsafe fn delete_virtual(__p: *mut Base_int_) {
        let __p = (__p as *mut Base_int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Base_int_ {
    unsafe fn destroy_virtual(this: LvalueRef<Base_int_>) {
        let __p = (this.as_ptr() as *mut Base_int_);
        let __p = (__p as *mut Base_int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Base_int_ {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Base_int_::__VTABLE_0));
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Base_int_);
        return (*this).v;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Base_int_>>) {
        let _a0 = (_a0.as_ptr() as *const Base_int_);
        (&raw mut (*this).__vptr).write(VPtr::new(&Base_int_::__VTABLE_0));
        (&raw mut (*this).v).write((*_a0).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct Base_double_ {
    pub __vptr: VPtr<Base_double__VTable>,
    pub v: f64,
}
pub struct Base_double__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Base_double_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Base_double_),
    pub __destroy: unsafe fn(*mut Base_double_),
    pub get: unsafe fn(LvalueRef<Const<Base_double_>>) -> f64,
}
impl Base_double_ {
    const __VTABLE_0: Base_double__VTable = Base_double__VTable {
        __type: TypeInfo::of::<Base_double_>(c"4BaseIdE"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Base_double_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        get: |__this| unsafe {
            Base_double_::get(LvalueRef::bind((__this.as_ptr() as *const Base_double_)))
        },
    };
    pub unsafe fn get_virtual(this: LvalueRef<Const<Base_double_>>) -> f64 {
        let __f = (*(this.as_ptr() as *const Base_double_)).__vptr.get().get;
        __f(this)
    }
}
impl Polymorphic for Base_double_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Base_double_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Base_double_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Base_double_ {
    unsafe fn delete_virtual(__p: *mut Base_double_) {
        let __p = (__p as *mut Base_double_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Base_double_ {
    unsafe fn destroy_virtual(this: LvalueRef<Base_double_>) {
        let __p = (this.as_ptr() as *mut Base_double_);
        let __p = (__p as *mut Base_double_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Base_double_ {
    pub unsafe fn constructor_1(this: *mut Self, mut v: f64) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Base_double_::__VTABLE_0));
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> f64 {
        let this = (this.as_ptr() as *const Base_double_);
        return (*this).v;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Base_double_>>) {
        let _a0 = (_a0.as_ptr() as *const Base_double_);
        (&raw mut (*this).__vptr).write(VPtr::new(&Base_double_::__VTABLE_0));
        (&raw mut (*this).v).write((*_a0).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct L_int_ {
    #[not_assigned]
    pub __vbase_ptr: *mut Base_int_,
    pub __vbase: VirtualBase<Base_int_>,
}
impl L_int_ {
    const __VTABLE_0: Base_int__VTable = Base_int__VTable {
        __type: TypeInfo::of::<L_int_>(c"1LIiE"),
        __cast: |__this, __type| unsafe {
            let __p = (VirtualBase::<Base_int_>::owner(__this as *mut _) as *mut L_int_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<L_int_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Base_int_>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_int_).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (VirtualBase::<Base_int_>::owner(__this as *mut _) as *mut L_int_);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (VirtualBase::<Base_int_>::owner(__this as *mut _) as *mut L_int_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        get: |__this| unsafe {
            Base_int_::get(LvalueRef::bind(
                (virtual_base_ptr!(
                    (VirtualBase::<Base_int_>::owner(
                        (__this.as_ptr() as *const Base_int_) as *mut _
                    ) as *const L_int_),
                    __vbase_ptr
                ) as *const Base_int_),
            ))
        },
    };
}
impl Upcast<Base_int_> for L_int_ {
    unsafe fn upcast(__p: *mut L_int_) -> *mut Base_int_ {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_int_)
    }
}
impl Polymorphic for L_int_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut L_int_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl L_int_ {
    unsafe fn delete_virtual(__p: *mut L_int_) {
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl L_int_ {
    unsafe fn destroy_virtual(this: LvalueRef<L_int_>) {
        let __p = (this.as_ptr() as *mut L_int_);
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl L_int_ {
    pub unsafe fn l(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const L_int_);
        return (((*(*this).__vbase_ptr).v)
            + (Base_int_::get_virtual(LvalueRef::bind(&raw const (*(*this).__vbase_ptr)))));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<L_int_>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(
        this: *mut Self,
        __complete: bool,
        _a0: LvalueRef<Const<L_int_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const L_int_);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Base_int_::constructor_3((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&L_int_::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<L_int_>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<L_int_>) {
        let _a0 = (_a0.as_ptr() as *mut L_int_);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Base_int_::constructor_3((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&L_int_::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Base_int_::constructor_1((*this).__vbase_ptr, 0_i32);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&L_int_::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct L_double_ {
    #[not_assigned]
    pub __vbase_ptr: *mut Base_double_,
    pub __vbase: VirtualBase<Base_double_>,
}
impl L_double_ {
    const __VTABLE_0: Base_double__VTable = Base_double__VTable {
        __type: TypeInfo::of::<L_double_>(c"1LIdE"),
        __cast: |__this, __type| unsafe {
            let __p = (VirtualBase::<Base_double_>::owner(__this as *mut _) as *mut L_double_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<L_double_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Base_double_>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_double_).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (VirtualBase::<Base_double_>::owner(__this as *mut _) as *mut L_double_);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (VirtualBase::<Base_double_>::owner(__this as *mut _) as *mut L_double_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        get: |__this| unsafe {
            Base_double_::get(LvalueRef::bind(
                (virtual_base_ptr!(
                    (VirtualBase::<Base_double_>::owner(
                        (__this.as_ptr() as *const Base_double_) as *mut _
                    ) as *const L_double_),
                    __vbase_ptr
                ) as *const Base_double_),
            ))
        },
    };
}
impl Upcast<Base_double_> for L_double_ {
    unsafe fn upcast(__p: *mut L_double_) -> *mut Base_double_ {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_double_)
    }
}
impl Polymorphic for L_double_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut L_double_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_double_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl L_double_ {
    unsafe fn delete_virtual(__p: *mut L_double_) {
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_double_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl L_double_ {
    unsafe fn destroy_virtual(this: LvalueRef<L_double_>) {
        let __p = (this.as_ptr() as *mut L_double_);
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_double_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl L_double_ {
    pub unsafe fn l(this: LvalueRef<Const<Self>>) -> f64 {
        let this = (this.as_ptr() as *const L_double_);
        return (((*(*this).__vbase_ptr).v)
            + (Base_double_::get_virtual(LvalueRef::bind(&raw const (*(*this).__vbase_ptr)))));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<L_double_>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(
        this: *mut Self,
        __complete: bool,
        _a0: LvalueRef<Const<L_double_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const L_double_);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Base_double_::constructor_3((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&L_double_::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<L_double_>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<L_double_>) {
        let _a0 = (_a0.as_ptr() as *mut L_double_);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Base_double_::constructor_3((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&L_double_::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Base_double_::constructor_1((*this).__vbase_ptr, 0_f64);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&L_double_::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct R_int_ {
    #[not_assigned]
    pub __vbase_ptr: *mut Base_int_,
    pub __vbase: VirtualBase<Base_int_>,
}
impl R_int_ {
    const __VTABLE_0: Base_int__VTable = Base_int__VTable {
        __type: TypeInfo::of::<R_int_>(c"1RIiE"),
        __cast: |__this, __type| unsafe {
            let __p = (VirtualBase::<Base_int_>::owner(__this as *mut _) as *mut R_int_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<R_int_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Base_int_>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_int_).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (VirtualBase::<Base_int_>::owner(__this as *mut _) as *mut R_int_);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (VirtualBase::<Base_int_>::owner(__this as *mut _) as *mut R_int_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        get: |__this| unsafe {
            R_int_::get(LvalueRef::bind(
                (VirtualBase::<Base_int_>::owner((__this.as_ptr() as *const Base_int_) as *mut _)
                    as *const R_int_),
            ))
        },
    };
    pub unsafe fn get_virtual(this: LvalueRef<Const<R_int_>>) -> i32 {
        Base_int_::get_virtual(LvalueRef::bind(
            (virtual_base_ptr!((this.as_ptr() as *const R_int_), __vbase_ptr) as *const Base_int_),
        ))
    }
}
impl Upcast<Base_int_> for R_int_ {
    unsafe fn upcast(__p: *mut R_int_) -> *mut Base_int_ {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_int_)
    }
}
impl Polymorphic for R_int_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut R_int_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl R_int_ {
    unsafe fn delete_virtual(__p: *mut R_int_) {
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl R_int_ {
    unsafe fn destroy_virtual(this: LvalueRef<R_int_>) {
        let __p = (this.as_ptr() as *mut R_int_);
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl R_int_ {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const R_int_);
        return (((*(*this).__vbase_ptr).v) * (3));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<R_int_>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(
        this: *mut Self,
        __complete: bool,
        _a0: LvalueRef<Const<R_int_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const R_int_);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Base_int_::constructor_3((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&R_int_::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<R_int_>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<R_int_>) {
        let _a0 = (_a0.as_ptr() as *mut R_int_);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Base_int_::constructor_3((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&R_int_::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Base_int_::constructor_1((*this).__vbase_ptr, 0_i32);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&R_int_::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct R_double_ {
    #[not_assigned]
    pub __vbase_ptr: *mut Base_double_,
    pub __vbase: VirtualBase<Base_double_>,
}
impl R_double_ {
    const __VTABLE_0: Base_double__VTable = Base_double__VTable {
        __type: TypeInfo::of::<R_double_>(c"1RIdE"),
        __cast: |__this, __type| unsafe {
            let __p = (VirtualBase::<Base_double_>::owner(__this as *mut _) as *mut R_double_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<R_double_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Base_double_>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_double_).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (VirtualBase::<Base_double_>::owner(__this as *mut _) as *mut R_double_);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (VirtualBase::<Base_double_>::owner(__this as *mut _) as *mut R_double_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        get: |__this| unsafe {
            R_double_::get(LvalueRef::bind(
                (VirtualBase::<Base_double_>::owner(
                    (__this.as_ptr() as *const Base_double_) as *mut _,
                ) as *const R_double_),
            ))
        },
    };
    pub unsafe fn get_virtual(this: LvalueRef<Const<R_double_>>) -> f64 {
        Base_double_::get_virtual(LvalueRef::bind(
            (virtual_base_ptr!((this.as_ptr() as *const R_double_), __vbase_ptr)
                as *const Base_double_),
        ))
    }
}
impl Upcast<Base_double_> for R_double_ {
    unsafe fn upcast(__p: *mut R_double_) -> *mut Base_double_ {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_double_)
    }
}
impl Polymorphic for R_double_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut R_double_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_double_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl R_double_ {
    unsafe fn delete_virtual(__p: *mut R_double_) {
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_double_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl R_double_ {
    unsafe fn destroy_virtual(this: LvalueRef<R_double_>) {
        let __p = (this.as_ptr() as *mut R_double_);
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_double_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl R_double_ {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> f64 {
        let this = (this.as_ptr() as *const R_double_);
        return (((*(*this).__vbase_ptr).v) * (3_f64));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<R_double_>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(
        this: *mut Self,
        __complete: bool,
        _a0: LvalueRef<Const<R_double_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const R_double_);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Base_double_::constructor_3((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&R_double_::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<R_double_>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<R_double_>) {
        let _a0 = (_a0.as_ptr() as *mut R_double_);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Base_double_::constructor_3((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&R_double_::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Base_double_::constructor_1((*this).__vbase_ptr, 0_f64);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&R_double_::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct LR_int_ {
    #[not_assigned]
    pub __vbase_ptr: *mut Base_int_,
    #[not_assigned]
    pub __vbase: VirtualBase<Base_int_>,
    pub __base: L_int_,
    pub __base_1: R_int_,
}
impl LR_int_ {
    const __VTABLE_0: Base_int__VTable = Base_int__VTable {
        __type: TypeInfo::of::<LR_int_>(c"2LRIiE"),
        __cast: |__this, __type| unsafe {
            let __p = (VirtualBase::<Base_int_>::owner(__this as *mut _) as *mut LR_int_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<LR_int_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Base_int_>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_int_).cast();
            }
            if __type == ::std::any::TypeId::of::<L_int_>() {
                return (base_ptr!(__p, __base) as *mut L_int_).cast();
            }
            if __type == ::std::any::TypeId::of::<R_int_>() {
                return (base_ptr!(__p, __base_1) as *mut R_int_).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (VirtualBase::<Base_int_>::owner(__this as *mut _) as *mut LR_int_);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (VirtualBase::<Base_int_>::owner(__this as *mut _) as *mut LR_int_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        get: |__this| unsafe {
            R_int_::get(LvalueRef::bind(
                (base_ptr!(
                    (VirtualBase::<Base_int_>::owner(
                        (__this.as_ptr() as *const Base_int_) as *mut _
                    ) as *const LR_int_),
                    __base_1
                ) as *const R_int_),
            ))
        },
    };
}
impl Upcast<Base_int_> for LR_int_ {
    unsafe fn upcast(__p: *mut LR_int_) -> *mut Base_int_ {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_int_)
    }
}
impl Upcast<L_int_> for LR_int_ {
    unsafe fn upcast(__p: *mut LR_int_) -> *mut L_int_ {
        (base_ptr!(__p, __base) as *mut L_int_)
    }
}
impl Downcast<LR_int_> for L_int_ {
    unsafe fn downcast(__p: *mut L_int_) -> *mut LR_int_ {
        (derived_ptr!(__p, LR_int_, __base) as *mut LR_int_)
    }
}
impl Upcast<R_int_> for LR_int_ {
    unsafe fn upcast(__p: *mut LR_int_) -> *mut R_int_ {
        (base_ptr!(__p, __base_1) as *mut R_int_)
    }
}
impl Downcast<LR_int_> for R_int_ {
    unsafe fn downcast(__p: *mut R_int_) -> *mut LR_int_ {
        (derived_ptr!(__p, LR_int_, __base_1) as *mut LR_int_)
    }
}
impl Polymorphic for LR_int_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut LR_int_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl LR_int_ {
    unsafe fn delete_virtual(__p: *mut LR_int_) {
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl LR_int_ {
    unsafe fn destroy_virtual(this: LvalueRef<LR_int_>) {
        let __p = (this.as_ptr() as *mut LR_int_);
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl LR_int_ {
    pub unsafe fn constructor_1(this: *mut Self, mut t: i32) {
        Self::constructor_1_base(this, true, t)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool, mut t: i32) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Base_int_::constructor_1((*this).__vbase_ptr, t);
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        L_int_::constructor_1_base(&raw mut (*this).__base, false);
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        R_int_::constructor_1_base(&raw mut (*this).__base_1, false);
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&LR_int_::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<LR_int_>>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(
        this: *mut Self,
        __complete: bool,
        _a0: LvalueRef<Const<LR_int_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const LR_int_);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Base_int_::constructor_3((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        L_int_::constructor_2_base(
            &raw mut (*this).__base,
            false,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        R_int_::constructor_2_base(
            &raw mut (*this).__base_1,
            false,
            LvalueRef::bind(&(*_a0).__base_1),
        );
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&LR_int_::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<LR_int_>) {
        Self::constructor_4_base(this, true, _a0)
    }
    pub unsafe fn constructor_4_base(this: *mut Self, __complete: bool, _a0: RvalueRef<LR_int_>) {
        let _a0 = (_a0.as_ptr() as *mut LR_int_);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Base_int_::constructor_3((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        L_int_::constructor_3_base(
            &raw mut (*this).__base,
            false,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        R_int_::constructor_3_base(
            &raw mut (*this).__base_1,
            false,
            RvalueRef::bind(&mut (*_a0).__base_1),
        );
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&LR_int_::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct LR_double_ {
    #[not_assigned]
    pub __vbase_ptr: *mut Base_double_,
    #[not_assigned]
    pub __vbase: VirtualBase<Base_double_>,
    pub __base: L_double_,
    pub __base_1: R_double_,
}
impl LR_double_ {
    const __VTABLE_0: Base_double__VTable = Base_double__VTable {
        __type: TypeInfo::of::<LR_double_>(c"2LRIdE"),
        __cast: |__this, __type| unsafe {
            let __p = (VirtualBase::<Base_double_>::owner(__this as *mut _) as *mut LR_double_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<LR_double_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Base_double_>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_double_).cast();
            }
            if __type == ::std::any::TypeId::of::<L_double_>() {
                return (base_ptr!(__p, __base) as *mut L_double_).cast();
            }
            if __type == ::std::any::TypeId::of::<R_double_>() {
                return (base_ptr!(__p, __base_1) as *mut R_double_).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (VirtualBase::<Base_double_>::owner(__this as *mut _) as *mut LR_double_);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (VirtualBase::<Base_double_>::owner(__this as *mut _) as *mut LR_double_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        get: |__this| unsafe {
            R_double_::get(LvalueRef::bind(
                (base_ptr!(
                    (VirtualBase::<Base_double_>::owner(
                        (__this.as_ptr() as *const Base_double_) as *mut _
                    ) as *const LR_double_),
                    __base_1
                ) as *const R_double_),
            ))
        },
    };
}
impl Upcast<Base_double_> for LR_double_ {
    unsafe fn upcast(__p: *mut LR_double_) -> *mut Base_double_ {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_double_)
    }
}
impl Upcast<L_double_> for LR_double_ {
    unsafe fn upcast(__p: *mut LR_double_) -> *mut L_double_ {
        (base_ptr!(__p, __base) as *mut L_double_)
    }
}
impl Downcast<LR_double_> for L_double_ {
    unsafe fn downcast(__p: *mut L_double_) -> *mut LR_double_ {
        (derived_ptr!(__p, LR_double_, __base) as *mut LR_double_)
    }
}
impl Upcast<R_double_> for LR_double_ {
    unsafe fn upcast(__p: *mut LR_double_) -> *mut R_double_ {
        (base_ptr!(__p, __base_1) as *mut R_double_)
    }
}
impl Downcast<LR_double_> for R_double_ {
    unsafe fn downcast(__p: *mut R_double_) -> *mut LR_double_ {
        (derived_ptr!(__p, LR_double_, __base_1) as *mut LR_double_)
    }
}
impl Polymorphic for LR_double_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut LR_double_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_double_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl LR_double_ {
    unsafe fn delete_virtual(__p: *mut LR_double_) {
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_double_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl LR_double_ {
    unsafe fn destroy_virtual(this: LvalueRef<LR_double_>) {
        let __p = (this.as_ptr() as *mut LR_double_);
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut Base_double_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl LR_double_ {
    pub unsafe fn constructor_1(this: *mut Self, mut t: f64) {
        Self::constructor_1_base(this, true, t)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool, mut t: f64) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Base_double_::constructor_1((*this).__vbase_ptr, t);
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        L_double_::constructor_1_base(&raw mut (*this).__base, false);
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        R_double_::constructor_1_base(&raw mut (*this).__base_1, false);
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&LR_double_::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<LR_double_>>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(
        this: *mut Self,
        __complete: bool,
        _a0: LvalueRef<Const<LR_double_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const LR_double_);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Base_double_::constructor_3((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        L_double_::constructor_2_base(
            &raw mut (*this).__base,
            false,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        R_double_::constructor_2_base(
            &raw mut (*this).__base_1,
            false,
            LvalueRef::bind(&(*_a0).__base_1),
        );
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&LR_double_::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<LR_double_>) {
        Self::constructor_4_base(this, true, _a0)
    }
    pub unsafe fn constructor_4_base(
        this: *mut Self,
        __complete: bool,
        _a0: RvalueRef<LR_double_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut LR_double_);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Base_double_::constructor_3((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        L_double_::constructor_3_base(
            &raw mut (*this).__base,
            false,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        R_double_::constructor_3_base(
            &raw mut (*this).__base_1,
            false,
            RvalueRef::bind(&mut (*_a0).__base_1),
        );
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&LR_double_::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Del {
    #[not_assigned]
    pub __vbase_ptr: *mut A,
    pub __vbase: VirtualBase<A>,
    pub k: i32,
}
impl Upcast<A> for Del {
    unsafe fn upcast(__p: *mut Del) -> *mut A {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut A)
    }
}
impl Del {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut k: i32,
        s: ParameterObject<Vec<libc::c_char>>,
    ) {
        Self::constructor_1_base(this, true, k, s)
    }
    pub unsafe fn constructor_1_base(
        this: *mut Self,
        __complete: bool,
        mut k: i32,
        s: ParameterObject<Vec<libc::c_char>>,
    ) {
        let s = (s.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            A::constructor_1((*this).__vbase_ptr, LvalueRef::bind(s));
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        (&raw mut (*this).k).write(k);
    }
    pub unsafe fn constructor_2(this: *mut Self) {
        Self::constructor_2_base(this, true)
    }
    pub unsafe fn constructor_2_base(this: *mut Self, __complete: bool) {
        {
            temporary!(__tmp_7: Vec<libc::c_char> = ZeroInitialization::zero_init());
            Del::constructor_1_base(
                this,
                __complete,
                7,
                ParameterObject::bind(temporary!(
                    __tmp_7 = std::slice::from_raw_parts(
                        (c"del".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"del".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, mut s: *const libc::c_char) {
        Self::constructor_3_base(this, true, s)
    }
    pub unsafe fn constructor_3_base(
        this: *mut Self,
        __complete: bool,
        mut s: *const libc::c_char,
    ) {
        {
            temporary!(__tmp_8: Vec<libc::c_char> = ZeroInitialization::zero_init());
            Del::constructor_1_base(
                this,
                __complete,
                8,
                ParameterObject::bind(temporary!(
                    __tmp_8 = {
                        let mut __tmp2 = (std::slice::from_raw_parts(
                            (s),
                            (0..).take_while(|&i| *(s).add(i) != 0).count() + 1,
                        )
                        .to_vec());
                        __tmp2.pop();
                        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                            (c"!".as_ptr()),
                            (0..).position(|i| *(c"!".as_ptr()).add(i) == 0).unwrap(),
                        ));
                        __tmp2.push(0);
                        __tmp2
                    }
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: LvalueRef<Const<Del>>) {
        Self::constructor_5_base(this, true, _a0)
    }
    pub unsafe fn constructor_5_base(
        this: *mut Self,
        __complete: bool,
        _a0: LvalueRef<Const<Del>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const Del);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write((*(*_a0).__vbase_ptr).clone());
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        (&raw mut (*this).k).write((*_a0).k);
    }
    pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<Del>) {
        Self::constructor_6_base(this, true, _a0)
    }
    pub unsafe fn constructor_6_base(this: *mut Self, __complete: bool, _a0: RvalueRef<Del>) {
        let _a0 = (_a0.as_ptr() as *mut Del);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write((*(*_a0).__vbase_ptr).clone());
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        (&raw mut (*this).k).write((*_a0).k);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Del2 {
    #[not_assigned]
    pub __vbase_ptr: *mut A,
    #[not_assigned]
    pub __vbase: VirtualBase<A>,
    pub __base: Del,
}
impl Upcast<A> for Del2 {
    unsafe fn upcast(__p: *mut Del2) -> *mut A {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut A)
    }
}
impl Upcast<Del> for Del2 {
    unsafe fn upcast(__p: *mut Del2) -> *mut Del {
        (base_ptr!(__p, __base) as *mut Del)
    }
}
impl Downcast<Del2> for Del {
    unsafe fn downcast(__p: *mut Del) -> *mut Del2 {
        (derived_ptr!(__p, Del2, __base) as *mut Del2)
    }
}
impl Del2 {
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            {
                temporary!(__tmp_9: Vec<libc::c_char> = ZeroInitialization::zero_init());
                A::constructor_1(
                    (*this).__vbase_ptr,
                    LvalueRef::bind(temporary!(
                        __tmp_9 = std::slice::from_raw_parts(
                            (c"two".as_ptr()),
                            (0..)
                                .take_while(|&i| *(c"two".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec()
                    )),
                )
            };
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        Del::constructor_3_base(&raw mut (*this).__base, false, c"x".as_ptr());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Del2>>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(
        this: *mut Self,
        __complete: bool,
        _a0: LvalueRef<Const<Del2>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const Del2);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write((*(*_a0).__vbase_ptr).clone());
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        Del::constructor_5_base(
            &raw mut (*this).__base,
            false,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Del2>) {
        Self::constructor_4_base(this, true, _a0)
    }
    pub unsafe fn constructor_4_base(this: *mut Self, __complete: bool, _a0: RvalueRef<Del2>) {
        let _a0 = (_a0.as_ptr() as *mut Del2);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write((*(*_a0).__vbase_ptr).clone());
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        Del::constructor_6_base(
            &raw mut (*this).__base,
            false,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Priv {
    #[not_assigned]
    pub __vbase_ptr: *mut A,
    pub __vbase: VirtualBase<A>,
}
impl Upcast<A> for Priv {
    unsafe fn upcast(__p: *mut Priv) -> *mut A {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut A)
    }
}
impl Priv {
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            {
                temporary!(__tmp_10: Vec<libc::c_char> = ZeroInitialization::zero_init());
                A::constructor_1(
                    (*this).__vbase_ptr,
                    LvalueRef::bind(temporary!(
                        __tmp_10 = std::slice::from_raw_parts(
                            (c"p".as_ptr()),
                            (0..).take_while(|&i| *(c"p".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    )),
                )
            };
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this = (this.as_ptr() as *const Priv);
        return LvalueRef::bind(&(*(*this).__vbase_ptr).n);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Priv>>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(
        this: *mut Self,
        __complete: bool,
        _a0: LvalueRef<Const<Priv>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const Priv);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write((*(*_a0).__vbase_ptr).clone());
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Priv>) {
        Self::constructor_4_base(this, true, _a0)
    }
    pub unsafe fn constructor_4_base(this: *mut Self, __complete: bool, _a0: RvalueRef<Priv>) {
        let _a0 = (_a0.as_ptr() as *mut Priv);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write((*(*_a0).__vbase_ptr).clone());
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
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
        let mut t: i32 = 0;
        'loop_: while ((t) < (4)) {
            'for_body: {
                match ::libcc2rs::catch::<()>(&["i"], || unsafe {
                    object!(d, D::constructor_1(t));
                    libc::printf(c"ok ".as_ptr() as *const libc::c_char);
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                            let mut e: i32 = (*__thrown);
                            libc::printf(c"caught%d".as_ptr() as *const libc::c_char, (e));
                        } else {
                            unreachable!()
                        }
                    }
                    _ => unreachable!(),
                };
                libc::printf(c"\n".as_ptr() as *const libc::c_char);
            }
            t.postfix_inc();
        }
    }
    match ::libcc2rs::catch::<()>(&["St9exception"], || unsafe {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut E3 = Box::leak(Box::new(<E3>::zero_init()));
                E3::constructor_1(__p, 5);
                __p
            },
            "E3",
            [
                ("2E3", |__p| Box::new(__p)),
                ("2E1", |__p| Box::new((base_ptr!(__p, __base) as *mut E1))),
                ("2E2", |__p| Box::new((base_ptr!(__p, __base_1) as *mut E2))),
                ("St9exception", |__p| {
                    Box::new((virtual_base_ptr!(__p, __vbase_ptr) as *mut std_exception))
                }),
                ("St9exception", |__p| {
                    Box::new((virtual_base_ptr!(__p, __vbase_ptr) as *mut std_exception))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let e: *const std_exception = __thrown;
                libc::printf(
                    c"%s\n".as_ptr() as *const libc::c_char,
                    (std_exception::what_virtual(LvalueRef::bind(&raw const (*e)))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["2E2"], || unsafe {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut E3 = Box::leak(Box::new(<E3>::zero_init()));
                E3::constructor_1(__p, 6);
                __p
            },
            "E3",
            [
                ("2E3", |__p| Box::new(__p)),
                ("2E1", |__p| Box::new((base_ptr!(__p, __base) as *mut E1))),
                ("2E2", |__p| Box::new((base_ptr!(__p, __base_1) as *mut E2))),
                ("St9exception", |__p| {
                    Box::new((virtual_base_ptr!(__p, __vbase_ptr) as *mut std_exception))
                }),
                ("St9exception", |__p| {
                    Box::new((virtual_base_ptr!(__p, __vbase_ptr) as *mut std_exception))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut E2>("2E2") {
                let e: *const E2 = __thrown;
                libc::printf(
                    c"%s\n".as_ptr() as *const libc::c_char,
                    (std_exception::what_virtual(LvalueRef::bind(&raw const (*(*e).__vbase_ptr)))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(x, LR_int_::constructor_1(4));
    let bx: *const Base_int_ = &(*x.__vbase_ptr);
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (L_int_::l(LvalueRef::bind(&raw const x.__base))),
        (Base_int_::get_virtual(LvalueRef::bind(&raw const (*bx)))),
    );
    object!(y, LR_double_::constructor_1(1.5_f64));
    libc::printf(
        c"%g\n".as_ptr() as *const libc::c_char,
        (L_double_::l(LvalueRef::bind(&raw const y.__base))),
    );
    object!(a, Del::constructor_2());
    object!(b, Del::constructor_3(c"q".as_ptr()));
    object!(c, Del2::constructor_1());
    libc::printf(
        c"\n%s %d %s %d %s %d\n".as_ptr() as *const libc::c_char,
        (((*a.__vbase_ptr).n).as_ptr()),
        (a.k),
        (((*b.__vbase_ptr).n).as_ptr()),
        (b.k),
        (((*c.__vbase_ptr).n).as_ptr()),
        (c.__base.k),
    );
    object!(p, Priv::constructor_1());
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        ((*((Priv::name(LvalueRef::bind(&raw const p))).as_ptr() as *const Vec<libc::c_char>))
            .as_ptr()),
    );
    object!(
        m,
        std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___::constructor_1()
    );
    {
        temporary!(__tmp_11: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_12: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__D___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_11 = 1);
                temporary!(__tmp_12 = 0);
                std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___::emplace_7_int_int_0 ( LvalueRef::bind(&raw mut m ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_11 ) , RvalueRef ::bind ( & mut __tmp_12 ) , )
            });
        }
    };
    {
        temporary!(__tmp_13: std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ = ZeroInitialization::zero_init());
        libc:: printf ( c"%s\n" .as_ptr() as *const libc::c_char , ( (( * (( * std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_13 = std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::begin_18 ( LvalueRef::bind(&raw mut m . __base ) , ) ) ) ) ) , ) ) ).1 . __vbase_ptr ) . n ).as_ptr() ) , )
    };
    let mut arr: [D; 2] = ZeroInitialization::zero_init();
    {
        let mut _elements = ::libcc2rs::ElementsGuard::new({
            let __first = &raw mut (*&raw mut arr)[0];
            move |__i| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__first.add(__i)));
            }
        });
        D::constructor_1(&raw mut (*&raw mut arr)[0], 0);
        _elements.constructed();
        D::constructor_1(&raw mut (*&raw mut arr)[1], 0);
        _elements.constructed();
    };
    let _dtor_arr = DestroyGuard::new(&raw mut arr);
    {
        let mut __s =
            ::std::slice::from_raw_parts((c"z".as_ptr()), libc::strlen((c"z".as_ptr()))).to_vec();
        __s.push(0);
        ((*arr[(1) as usize].__vbase_ptr).n) = __s;
    };
    {
        let mut __begin1: *mut D = arr.as_mut_ptr();
        let mut __end1: *mut D = arr.as_mut_ptr().offset((2_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let d: *mut D = &mut (*__begin1);
            let r: *mut A = (*d).__vbase_ptr;
            libc::printf(c"%s ".as_ptr() as *const libc::c_char, (((*r).n).as_ptr()));
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    let mut mp: DataMemberPointer =
        DataMemberPointer::from_offset(::std::mem::offset_of!(A, n) as isize);
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        ((*(&mut (*a.__vbase_ptr) as *mut A as *mut A)
            .wrapping_byte_offset((mp).offset())
            .cast::<Vec<libc::c_char>>())
        .as_ptr()),
    );
    0
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__D___false_
{
    type IndirectionResult = LvalueRef<(i32, D)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, D)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, D))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__D___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__D___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for D {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        D::constructor_3(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for D {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        D::constructor_3(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__D___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__D___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
