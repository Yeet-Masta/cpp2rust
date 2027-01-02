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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_type_info {
    name_: *const libc::c_char,
}
impl std_type_info {
    pub unsafe fn constructor_1(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).name_).write(name);
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_type_info;
        return (*this).name_;
    }
    pub unsafe fn before(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) < (0);
    }
    pub unsafe fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_type_info;
        let mut hash: usize = 14695981039346656037_u64 as usize;
        {
            let mut c: *const libc::c_char = (*this).name_;
            'loop_: while ((*c) as i32) != (0) {
                'for_body: {
                    hash = (((hash) ^ (((*c) as u8) as usize)) as u64)
                        .wrapping_mul(1099511628211_u64 as u64) as usize;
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
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) == (0);
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) != (0);
    }
    unsafe fn __compare(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        let mut a: *const libc::c_char = (*this).name_;
        let mut b: *const libc::c_char = (*other).name_;
        'loop_: while (((*a) as i32) != (0)) && (((*a) as i32) == ((*b) as i32)) {
            a.prefix_inc();
            b.prefix_inc();
        }
        return (((*a) as u8) as i32) - (((*b) as u8) as i32);
    }
}
impl std_function_int__int__ {
    pub unsafe fn constructor_5_1(this: *mut Self, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_ptr() as *mut FnPtr<fn(i32) -> i32>;
        (&raw mut (*this).callable_).write(
            std_function_int__int__::make_17_class__lambda_at_library_objects_in_buffers_cpp_93_10_(
                RvalueRef::bind(f),
            ),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_int__int__ {
    callable_: *mut std___cpp2rust_callable_base_int__int_,
}
impl std_function_int__int__ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut args: i32) -> i32 {
        let this = this.as_ptr() as *const std_function_int__int__;
        if ((*this).callable_).is_null() {
            std::process::abort();
        }
        return std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind(&raw mut (*(*this).callable_)),
            args,
        );
    }
    unsafe fn make_17_class__lambda_at_library_objects_in_buffers_cpp_93_10_(
        f: RvalueRef<FnPtr<fn(i32) -> i32>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let f = f.as_ptr() as *mut FnPtr<fn(i32) -> i32>;
        {}
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_;
    }
}
impl Destructible for std_function_int__int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_function_int__int__;
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = __p as *mut std___cpp2rust_callable_base_int__int_;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_int__int_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__int__VTable>,
}
pub struct std___cpp2rust_callable_base_int__int__VTable {
    pub __type: TypeInfo,
    pub __cast:
        unsafe fn(*mut std___cpp2rust_callable_base_int__int_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_int__int_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_int__int_),
    pub call: unsafe fn(LvalueRef<std___cpp2rust_callable_base_int__int_>, i32) -> i32,
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int__int_>(
                c"St24__cpp2rust_callable_baseIiJiEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this, __a0| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_int__int_>,
        __a0: i32,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_))
            .__vptr
            .get()
            .call;
        __f(this, __a0)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__int_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__int_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_int__int_) {
        let __p = __p as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__int_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_;
        let __p = __p as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_callable_base_int__int_;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_int__int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_ {
    pub __base: std___cpp2rust_callable_base_int__int_,
    f_: FnPtr<fn(i32) -> i32>,
}
impl std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_,
            >(c"St19__cpp2rust_callableIZ4mainE3$_0iJiEE"),
            __cast: |__this, __type| unsafe {
                let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_  ;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_>() { return __p.cast(); }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_  ;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_  ;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| unsafe {
                std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_::call(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_  , std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_  ), __a0,)
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_::clone(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_int__int_  , std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_, __base) as *const std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_  ), )
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_::type_(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_int__int_  , std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_, __base) as *const std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_  ), )
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_,
        >,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_  , __base) as *mut std___cpp2rust_callable_base_int__int_  ), __a0,)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_,
            >,
        >,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_  , __base) as *const std___cpp2rust_callable_base_int__int_  ), )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_,
            >,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_  , __base) as *const std___cpp2rust_callable_base_int__int_  ), )
    }
}
impl std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_,
        >,
    ) {
        let __p =  this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_  ;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>) {
        let f = f.as_ptr() as *const FnPtr<fn(i32) -> i32>;
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).copy_from());
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_ptr() as *mut FnPtr<fn(i32) -> i32>;
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).move_from());
    }
    pub unsafe fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this =  this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_  ;
        {
            return (*this).f_.call(args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let this =  this.as_ptr() as *const std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_  ;
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this =  this.as_ptr() as *const std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_  ;
        return LvalueRef::bind(
            (type_info_of_0(c"Z4mainE3$_0".as_ptr())).as_ptr() as *const std_type_info
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<
                std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_,
            >,
        >,
    ) {
        let _a0 =  _a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_  ;
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_,
        >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_  ;
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_library_objects_in_buffers_cpp_93_10___int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__
{
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *mut (i32, i32);
    type Reference = LvalueRef<(i32, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_t {
    __empty: EmptyObject,
}
pub static mut in_place_1: std::cell::LazyCell<std_in_place_t> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_t>::default() });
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
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args: LvalueRef<Const<(i32, i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let args = args.as_ptr() as *const (i32, i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args: RvalueRef<(i32, i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let args = args.as_ptr() as *mut (i32, i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_2(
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
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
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
pub unsafe fn __cpp2rust_copied_5(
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
pub unsafe fn __cpp2rust_same_allocator_6(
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
pub unsafe fn __cpp2rust_takes_memory_7(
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
pub unsafe fn __cpp2rust_move_allocator_8(
    allocator: LvalueRef<CxxAllocator<(i32, i32)>>,
    other: LvalueRef<CxxAllocator<(i32, i32)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    let other = other.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_9(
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
pub struct std___cpp2rust_key_of_map_int__int_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_int__int_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, i32)>>) -> LvalueRef<Const<i32>> {
        let value = value.as_ptr() as *const (i32, i32);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
    pub __allocator_: *mut CxxAllocator<(i32, i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = ( * this ) . __node_ ;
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
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(i32, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( * this ) . __node_ ; __cpp2rust_delete_4 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(i32, i32)>>) {
        let args = args.as_ptr() as *const (i32, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<(i32, i32)>) {
        let args = args.as_ptr() as *mut (i32, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, i32),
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i32)> {
        let this =
            this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__int__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_;
        (*this).__link_ = __cpp2rust_tree_next_10((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
        let this =
            this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_;
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = *this;
        (*this).__link_ = __cpp2rust_tree_next_10((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *mut (i32, i32);
    type Reference = LvalueRef<(i32, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    ) {
        let other =
            other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *const (i32, i32);
    type Reference = LvalueRef<Const<(i32, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_ne_16(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<(i32, i32)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<(i32, i32)> >, ) { let values =  values.as_ptr() as *mut CxxInitializerList<(i32, i32)>  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
  { let _first: *const (i32, i32)  = (  * values   ).begin() ; let _last: *const (i32, i32)  = (  * values   ).end() ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::insert_43_const_struct_std_pair_const_int__int__ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) }   ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_5 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_37 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) , value: LvalueRef<Const<(i32, i32) >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let value =  value.as_ptr() as *const (i32, i32)  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_77_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , value: LvalueRef<Const<(i32, i32) >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let value =  value.as_ptr() as *const (i32, i32)  ; { return { temporary!(__tmp_0: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_0, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::insert_37 ( LvalueRef::bind(this ) , &raw mut __tmp_0 , LvalueRef ::bind ( value ) , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let key =  key.as_ptr() as *const i32  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_81_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; __cpp2rust_delete_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; if   { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_6 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = & position ; temporary!(__tmp_1 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_16 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_1 ) , ) }   } { 'for_body: { { temporary!(__tmp_2: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_2 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std_pair_const_int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, i32) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__int__ ) ) . value ) , ) ).as_ptr() as *const i32   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let key =  key.as_ptr() as *const i32  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_11 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) ;
;
;
__cpp2rust_tree_insert_15 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; { return { temporary!(__tmp_3: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_3, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_3 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_77_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_43_const_struct_std_pair_const_int__int__ptr_0 ( this: LvalueRef<Self> , mut first : *const (i32, i32) , mut last : *const (i32, i32) , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; 'loop_: while   ( first ) != ( last )   { { { temporary!(__tmp_4: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_4 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::insert_40 ( LvalueRef::bind(__object) , _hint , LvalueRef ::bind ( & ( * first ) ) , ) }   } ;
} first .prefix_inc() ;
} } unsafe fn __new_77_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let args =  args.as_ptr() as *const (i32, i32)  ; return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let args =  args.as_ptr() as *mut (i32, i32)  ; return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let key =  key.as_ptr() as *const i32  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_9 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_7 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_8 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__int__value_compare {
    compare_: std_less_int_,
}
impl std_map_int__int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ , }
impl std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___;
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___;
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        __a0: ParameterObject<CxxInitializerList<(i32, i32)>>,
    ) {
        let __a0 = __a0.as_ptr() as *mut CxxInitializerList<(i32, i32)>;
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(__a0) ) ;
    }
}
impl std_shared_ptr_int_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_int_::__new_block_39_int(p, FalseType));
        std_shared_ptr_int_::__share_this_43_int(LvalueRef::bind(this), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_int_ {
    pointer_: *mut i32,
    block_: *mut std___control_block,
}
impl std_shared_ptr_int_ {
    pub unsafe fn constructor_9(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_int_>>) {
        let other = other.as_ptr() as *const std_shared_ptr_int_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_shared_ptr_int_;
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    pub unsafe fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_shared_ptr_int_;
        return if ((*this).block_).is_null() {
            0_i64
        } else {
            ::libcc2rs::atomic_load_unsafe(&mut (*(*this).block_).uses as *mut i64)
        };
    }
    unsafe fn __new_block_39_int(mut p: *mut i32, mut _a1: FalseType) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((::std::mem::size_of::<i32>()) > (0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_int_ =
                        Box::leak(Box::new(<std___pointer_block_int_>::zero_init()));
                    std___pointer_block_int_::constructor_1(__p, p);
                    __p
                },
                __base
            ) as *mut std___control_block);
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
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_42_int_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut i32,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
    }
    unsafe fn __share_this_43_int(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
        std_shared_ptr_int_::__share_42_int_struct_std_integral_constant__Bool__false_(
            LvalueRef::bind(this),
            p,
            FalseType,
            0_i64,
        );
    }
}
impl Destructible for std_shared_ptr_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
        std___control_block::release((*this).block_);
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
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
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
impl std___control_block {
    unsafe fn delete_virtual(__p: *mut std___control_block) {
        let __p = __p as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___control_block {
    unsafe fn destroy_virtual(this: LvalueRef<std___control_block>) {
        let __p = this.as_ptr() as *mut std___control_block;
        let __p = __p as *mut std___control_block;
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
        let this = this.as_ptr() as *mut std___control_block;
        let _a0 = _a0.as_ptr() as *const std_type_info;
        return std::ptr::null_mut();
    }
    pub unsafe fn acquire(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            {
                let __p = &mut (*block).uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub unsafe fn acquire_used(mut block: *mut std___control_block) -> bool {
        if (block).is_null() {
            return false;
        }
        let mut uses: i64 = ::libcc2rs::atomic_load_unsafe(&mut (*block).uses as *mut i64);
        'loop_: while (uses) != (0_i64) {
            if ::libcc2rs::atomic_compare_exchange_unsafe(
                &mut (*block).uses as *mut i64,
                &mut uses as *mut i64,
                (uses) + (1_i64),
            ) {
                return true;
            }
        }
        return false;
    }
    pub unsafe fn release(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            if ({
                let __p = &mut (*block).uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_sub(__a)).1
            }) == (0_i64)
            {
                std___control_block::dispose_virtual(LvalueRef::bind(&raw mut (*block)));
                std___control_block::release_weak(block);
            }
        }
    }
    pub unsafe fn acquire_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            {
                let __p = &mut (*block).weak_uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub unsafe fn release_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            if ({
                let __p = &mut (*block).weak_uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_sub(__a)).1
            }) == (0_i64)
            {
                {
                    let __p = block;
                    if !__p.is_null() {
                        let __p = __p as *mut std___control_block;
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = _a0.as_ptr() as *const std___control_block;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write((*_a0).uses);
        (&raw mut (*this).weak_uses).write((*_a0).weak_uses);
    }
}
impl Destructible for std___control_block {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___control_block;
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
pub struct std___pointer_block_int_ {
    pub __base: std___control_block,
    pointer_: *mut i32,
}
impl std___pointer_block_int_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_int_>(c"St15__pointer_blockIiE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_int_, __base)
                as *mut std___pointer_block_int_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_int_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_int_, __base)
                as *mut std___pointer_block_int_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_int_, __base)
                as *mut std___pointer_block_int_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_int_::dispose(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *mut std___control_block,
                std___pointer_block_int_,
                __base
            )
                as *mut std___pointer_block_int_))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_int_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_int_,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_int_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_int_) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_int_>) {
        let __p = this.as_ptr() as *mut std___pointer_block_int_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_int_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut i32) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_int_::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___pointer_block_int_;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_int_>>) {
        let _a0 = _a0.as_ptr() as *const std___pointer_block_int_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_int_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_int_>) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_int_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_int_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
impl std_shared_ptr_int_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_nullopt_t {
    __empty: EmptyObject,
}
impl std_nullopt_t {
    pub unsafe fn constructor_1(this: *mut Self, mut _a0: i32) {}
}
impl std_optional_std_basic_string_char__ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: *const [libc::c_char; 5]) {
        std_cpp2rust_optional_storage_std_basic_string_char___false_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_1),
            value,
        );
    }
}
static mut trivial__19: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_optional_std_basic_string_char__ {
    pub __base: std_cpp2rust_optional_storage_std_basic_string_char___false_,
}
impl std_optional_std_basic_string_char__ {
    pub unsafe fn operator_arrow_23(this: LvalueRef<Self>) -> *mut Vec<libc::c_char> {
        let this = this.as_ptr() as *mut std_optional_std_basic_string_char__;
        return &raw mut (*(&raw const (*this).__base.anon_17.value_)
            .cast_mut()
            .cast::<Vec<libc::c_char>>());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_unusable_true_ {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_unusable_true_ {}
pub static mut cpp2rust_is_trivial_optional_20: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_cpp2rust_invoke_t {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_storage_std_basic_string_char___false_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std_in_place_t,
        args: *const [libc::c_char; 5],
    ) {
        (&raw mut (*this).anon_17).write(anon_17 {
            value_: ::std::mem::ManuallyDrop::new({
                let mut __tmp_5 = { (*args).as_ptr() };
                std::slice::from_raw_parts(
                    __tmp_5,
                    (0..).take_while(|&i| *(__tmp_5).add(i) != 0).count() + 1,
                )
                .to_vec()
            }),
        });
        (&raw mut (*this).has_value_).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_17 {
    pub none_: libc::c_char,
    pub value_: ::std::mem::ManuallyDrop<Vec<libc::c_char>>,
}
impl Default for anon_17 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_optional_storage_std_basic_string_char___false_ {
    pub anon_17: anon_17,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_basic_string_char___false_ {}
impl Destructible for std_cpp2rust_optional_storage_std_basic_string_char___false_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std_cpp2rust_optional_storage_std_basic_string_char___false_;
        if (*this).has_value_ {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &raw mut (*(&raw const (*this).anon_17.value_)
                    .cast_mut()
                    .cast::<Vec<libc::c_char>>()),
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_17));
    }
}
impl std_optional_std_basic_string_char__ {}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Raw_std_vector_int__std_allocator_int___ {
    pub buf: [u8; 24],
}
impl Raw_std_vector_int__std_allocator_int___ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<CxxVector<i32>> {
        let this = this.as_ptr() as *mut Raw_std_vector_int__std_allocator_int___;
        return LvalueRef::bind(&mut (*((*this).buf.as_mut_ptr() as *mut CxxVector<i32>)));
    }
    pub unsafe fn make_1_int_int(
        this: LvalueRef<Self>,
        a_0: RvalueRef<i32>,
        a_1: RvalueRef<i32>,
    ) -> LvalueRef<CxxVector<i32>> {
        let this = this.as_ptr() as *mut Raw_std_vector_int__std_allocator_int___;
        let a_0 = a_0.as_ptr() as *mut i32;
        let a_1 = a_1.as_ptr() as *mut i32;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut CxxVector<i32> =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                Constructor::construct(__p, ((*a_0) as usize, (a_1).bind_lvalue_const()));
                __p
            }),
        );
    }
    pub unsafe fn make_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___(
        this: LvalueRef<Self>,
        a_0: RvalueRef<RandomAccessIterator<i32>>,
        a_1: RvalueRef<RandomAccessIterator<i32>>,
    ) -> LvalueRef<CxxVector<i32>> {
        let this = this.as_ptr() as *mut Raw_std_vector_int__std_allocator_int___;
        let a_0 = a_0.as_ptr() as *mut RandomAccessIterator<i32>;
        let a_1 = a_1.as_ptr() as *mut RandomAccessIterator<i32>;
        return LvalueRef::bind({
            temporary!(__tmp_6: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_7: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            &mut (*{
                let __p: *mut CxxVector<i32> =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                {
                    Constructor::construct(__p, ());
                    let mut __pos = (*(__p)).end();
                    CxxVector::<i32, CxxAllocator<i32>>::insert_iterators(
                        (__p).bind_lvalue(),
                        ParameterObject::bind(&raw mut __pos),
                        (temporary!(
                            __tmp_6,
                            Constructor::construct(&raw mut __tmp_6, ((a_0).bind_rvalue(),))
                        ))
                        .bind_parameter_object(),
                        (temporary!(
                            __tmp_7,
                            Constructor::construct(&raw mut __tmp_7, ((a_1).bind_rvalue(),))
                        ))
                        .bind_parameter_object(),
                    );
                };
                __p
            })
        });
    }
    pub unsafe fn make_1(this: LvalueRef<Self>) -> LvalueRef<CxxVector<i32>> {
        let this = this.as_ptr() as *mut Raw_std_vector_int__std_allocator_int___;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut CxxVector<i32> =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                Constructor::construct(__p, ());
                __p
            }),
        );
    }
    pub unsafe fn make_1_const_class_std_vector_int__ref(
        this: LvalueRef<Self>,
        a: LvalueRef<Const<CxxVector<i32>>>,
    ) -> LvalueRef<CxxVector<i32>> {
        let this = this.as_ptr() as *mut Raw_std_vector_int__std_allocator_int___;
        let a = a.as_ptr() as *const CxxVector<i32>;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut CxxVector<i32> =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                Constructor::construct(__p, ((a).bind_lvalue_const(),));
                __p
            }),
        );
    }
    pub unsafe fn make_1_class_std_vector_int_(
        this: LvalueRef<Self>,
        a: RvalueRef<CxxVector<i32>>,
    ) -> LvalueRef<CxxVector<i32>> {
        let this = this.as_ptr() as *mut Raw_std_vector_int__std_allocator_int___;
        let a = a.as_ptr() as *mut CxxVector<i32>;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut CxxVector<i32> =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                Constructor::construct(__p, ((a).bind_rvalue(),));
                __p
            }),
        );
    }
    pub unsafe fn make_1_class_std_vector_int__ref(
        this: LvalueRef<Self>,
        a: LvalueRef<CxxVector<i32>>,
    ) -> LvalueRef<CxxVector<i32>> {
        let this = this.as_ptr() as *mut Raw_std_vector_int__std_allocator_int___;
        let a = a.as_ptr() as *mut CxxVector<i32>;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut CxxVector<i32> =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                Constructor::construct(__p, ((a).bind_lvalue_const(),));
                __p
            }),
        );
    }
}
impl Destructible for Raw_std_vector_int__std_allocator_int___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Raw_std_vector_int__std_allocator_int___;
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            (Raw_std_vector_int__std_allocator_int___::get(LvalueRef::bind(this))).as_ptr()
                as *mut CxxVector<i32>,
        ));
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Raw_std_vector_double__std_allocator_double___ {
    pub buf: [u8; 24],
}
impl Raw_std_vector_double__std_allocator_double___ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<CxxVector<f64>> {
        let this = this.as_ptr() as *mut Raw_std_vector_double__std_allocator_double___;
        return LvalueRef::bind(&mut (*((*this).buf.as_mut_ptr() as *mut CxxVector<f64>)));
    }
    pub unsafe fn make_1_unsigned_long(
        this: LvalueRef<Self>,
        a: RvalueRef<u64>,
    ) -> LvalueRef<CxxVector<f64>> {
        let this = this.as_ptr() as *mut Raw_std_vector_double__std_allocator_double___;
        let a = a.as_ptr() as *mut u64;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut CxxVector<f64> =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                Constructor::construct(__p, ((*a) as usize,));
                __p
            }),
        );
    }
}
impl Destructible for Raw_std_vector_double__std_allocator_double___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Raw_std_vector_double__std_allocator_double___;
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            (Raw_std_vector_double__std_allocator_double___::get(LvalueRef::bind(this))).as_ptr()
                as *mut CxxVector<f64>,
        ));
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Raw_std_function_int__int___ {
    pub buf: [u8; 8],
}
impl Raw_std_function_int__int___ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<std_function_int__int__> {
        let this = this.as_ptr() as *mut Raw_std_function_int__int___;
        return LvalueRef::bind(&mut (*((*this).buf.as_mut_ptr() as *mut std_function_int__int__)));
    }
    pub unsafe fn make_1_class__lambda_at_library_objects_in_buffers_cpp_93_10_(
        this: LvalueRef<Self>,
        a: RvalueRef<FnPtr<fn(i32) -> i32>>,
    ) -> LvalueRef<std_function_int__int__> {
        let this = this.as_ptr() as *mut Raw_std_function_int__int___;
        let a = a.as_ptr() as *mut FnPtr<fn(i32) -> i32>;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_function_int__int__ =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                std_function_int__int__::constructor_5_1(__p, RvalueRef::bind(a));
                __p
            }),
        );
    }
}
impl Destructible for Raw_std_function_int__int___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Raw_std_function_int__int___;
        <std_function_int__int__ as Destructible>::destroy(LvalueRef::bind(
            &raw mut (*((Raw_std_function_int__int___::get(LvalueRef::bind(this))).as_ptr()
                as *mut std_function_int__int__)),
        ));
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Raw_std_shared_ptr_int__ {
    pub buf: [u8; 16],
}
impl Raw_std_shared_ptr_int__ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_ptr() as *mut Raw_std_shared_ptr_int__;
        return LvalueRef::bind(&mut (*((*this).buf.as_mut_ptr() as *mut std_shared_ptr_int_)));
    }
    pub unsafe fn make_1_int_ptr(
        this: LvalueRef<Self>,
        a: RvalueRef<*mut i32>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_ptr() as *mut Raw_std_shared_ptr_int__;
        let a = a.as_ptr() as *mut *mut i32;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_shared_ptr_int_ =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                std_shared_ptr_int_::constructor_3_1(__p, *a);
                __p
            }),
        );
    }
}
impl Destructible for Raw_std_shared_ptr_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Raw_std_shared_ptr_int__;
        <std_shared_ptr_int_ as Destructible>::destroy(LvalueRef::bind(
            &raw mut (*((Raw_std_shared_ptr_int__::get(LvalueRef::bind(this))).as_ptr()
                as *mut std_shared_ptr_int_)),
        ));
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Raw_std_optional_std_basic_string_char___ {
    pub buf: [u8; 40],
}
impl Raw_std_optional_std_basic_string_char___ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<std_optional_std_basic_string_char__> {
        let this = this.as_ptr() as *mut Raw_std_optional_std_basic_string_char___;
        return LvalueRef::bind(
            &mut (*((*this).buf.as_mut_ptr() as *mut std_optional_std_basic_string_char__)),
        );
    }
    pub unsafe fn make_1_const_char__ref_arr5arr(
        this: LvalueRef<Self>,
        a: *const [libc::c_char; 5],
    ) -> LvalueRef<std_optional_std_basic_string_char__> {
        let this = this.as_ptr() as *mut Raw_std_optional_std_basic_string_char___;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_optional_std_basic_string_char__ =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                std_optional_std_basic_string_char__::constructor_6_1(__p, a);
                __p
            }),
        );
    }
}
impl Destructible for Raw_std_optional_std_basic_string_char___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Raw_std_optional_std_basic_string_char___;
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            (Raw_std_optional_std_basic_string_char___::get(LvalueRef::bind(this))).as_ptr()
                as *mut std_optional_std_basic_string_char__,
        ));
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Raw_std_basic_string_char__ {
    pub buf: [u8; 32],
}
impl Raw_std_basic_string_char__ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr() as *mut Raw_std_basic_string_char__;
        return LvalueRef::bind(&mut (*((*this).buf.as_mut_ptr() as *mut Vec<libc::c_char>)));
    }
    pub unsafe fn make_1(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr() as *mut Raw_std_basic_string_char__;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut Vec<libc::c_char> =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                (__p).write(vec![0]);
                __p
            }),
        );
    }
    pub unsafe fn make_1_const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr() as *mut Raw_std_basic_string_char__;
        let a = a.as_ptr() as *const Vec<libc::c_char>;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut Vec<libc::c_char> =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                (__p).write((*a).clone());
                __p
            }),
        );
    }
    pub unsafe fn make_1_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        a: RvalueRef<Vec<libc::c_char>>,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr() as *mut Raw_std_basic_string_char__;
        let a = a.as_ptr() as *mut Vec<libc::c_char>;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut Vec<libc::c_char> =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                (__p).write(std::mem::replace(&mut (*a), vec![0]));
                __p
            }),
        );
    }
    pub unsafe fn make_1_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        a: LvalueRef<Vec<libc::c_char>>,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr() as *mut Raw_std_basic_string_char__;
        let a = a.as_ptr() as *mut Vec<libc::c_char>;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut Vec<libc::c_char> =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                (__p).write((*a).clone());
                __p
            }),
        );
    }
}
impl Destructible for Raw_std_basic_string_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Raw_std_basic_string_char__;
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            (Raw_std_basic_string_char__::get(LvalueRef::bind(this))).as_ptr()
                as *mut Vec<libc::c_char>,
        ));
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ {
    pub buf: [u8; 24],
}
impl Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<CxxVector<Vec<libc::c_char>>> {
        let this = this.as_ptr()
            as *mut Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____;
        return LvalueRef::bind(
            &mut (*((*this).buf.as_mut_ptr() as *mut CxxVector<Vec<libc::c_char>>)),
        );
    }
    pub unsafe fn make_1(this: LvalueRef<Self>) -> LvalueRef<CxxVector<Vec<libc::c_char>>> {
        let this = this.as_ptr()
            as *mut Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut CxxVector<Vec<libc::c_char>> =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                Constructor::construct(__p, ());
                __p
            }),
        );
    }
    pub unsafe fn make_1_const_class_std_vector_class_std_basic_string_char____ref(
        this: LvalueRef<Self>,
        a: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>,
    ) -> LvalueRef<CxxVector<Vec<libc::c_char>>> {
        let this = this.as_ptr()
            as *mut Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____;
        let a = a.as_ptr() as *const CxxVector<Vec<libc::c_char>>;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut CxxVector<Vec<libc::c_char>> =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                Constructor::construct(__p, ((a).bind_lvalue_const(),));
                __p
            }),
        );
    }
    pub unsafe fn make_1_class_std_vector_class_std_basic_string_char___(
        this: LvalueRef<Self>,
        a: RvalueRef<CxxVector<Vec<libc::c_char>>>,
    ) -> LvalueRef<CxxVector<Vec<libc::c_char>>> {
        let this = this.as_ptr()
            as *mut Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____;
        let a = a.as_ptr() as *mut CxxVector<Vec<libc::c_char>>;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut CxxVector<Vec<libc::c_char>> =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                Constructor::construct(__p, ((a).bind_rvalue(),));
                __p
            }),
        );
    }
    pub unsafe fn make_1_class_std_vector_class_std_basic_string_char____ref(
        this: LvalueRef<Self>,
        a: LvalueRef<CxxVector<Vec<libc::c_char>>>,
    ) -> LvalueRef<CxxVector<Vec<libc::c_char>>> {
        let this = this.as_ptr()
            as *mut Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____;
        let a = a.as_ptr() as *mut CxxVector<Vec<libc::c_char>>;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut CxxVector<Vec<libc::c_char>> =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                Constructor::construct(__p, ((a).bind_lvalue_const(),));
                __p
            }),
        );
    }
}
impl Destructible
    for Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____;
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            (Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____::get(
                LvalueRef::bind(this),
            ))
            .as_ptr() as *mut CxxVector<Vec<libc::c_char>>,
        ));
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____ {
    pub buf: [u8; 24],
}
impl Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____ {
    pub unsafe fn get(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___> {
        let this = this.as_ptr()
            as *mut Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____;
        return LvalueRef::bind(
            &mut (*((*this).buf.as_mut_ptr()
                as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___)),
        );
    }
    pub unsafe fn make_1(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___> {
        let this = this.as_ptr()
            as *mut Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___  = (  ( * this ) . buf .as_mut_ptr() as *mut ::libc::c_void   ).cast();
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1(__p) ;
                __p
            }),
        );
    }
    pub unsafe fn make_1_const_class_std_map_int__int__ref(
        this: LvalueRef<Self>,
        a: LvalueRef<
            Const<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
        >,
    ) -> LvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___> {
        let this = this.as_ptr()
            as *mut Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____;
        let a = a.as_ptr()
            as *const std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___  = (  ( * this ) . buf .as_mut_ptr() as *mut ::libc::c_void   ).cast();
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_3(__p, LvalueRef::bind(a )) ;
                __p
            }),
        );
    }
    pub unsafe fn make_1_class_std_map_int__int_(
        this: LvalueRef<Self>,
        a: RvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
    ) -> LvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___> {
        let this = this.as_ptr()
            as *mut Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____;
        let a = a.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___  = (  ( * this ) . buf .as_mut_ptr() as *mut ::libc::c_void   ).cast();
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_4(__p, RvalueRef::bind(a )) ;
                __p
            }),
        );
    }
    pub unsafe fn make_1_class_std_map_int__int__ref(
        this: LvalueRef<Self>,
        a: LvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
    ) -> LvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___> {
        let this = this.as_ptr()
            as *mut Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____;
        let a = a.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___  = (  ( * this ) . buf .as_mut_ptr() as *mut ::libc::c_void   ).cast();
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_3(__p, LvalueRef::bind(a )) ;
                __p
            }),
        );
    }
}
impl Destructible
    for Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____;
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            (Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____::get(
                LvalueRef::bind(this),
            ))
            .as_ptr()
                as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___,
        ));
    }
}
pub unsafe fn all_26(v: LvalueRef<Const<CxxVector<i32>>>) -> usize {
    let v = v.as_ptr() as *const CxxVector<i32>;
    let mut a: Raw_std_vector_int__std_allocator_int___ =
        <Raw_std_vector_int__std_allocator_int___>::default();
    let _dtor_a = DestroyGuard::new(&raw mut a);
    let mut b: Raw_std_vector_int__std_allocator_int___ =
        <Raw_std_vector_int__std_allocator_int___>::default();
    let _dtor_b = DestroyGuard::new(&raw mut b);
    let mut c: Raw_std_vector_int__std_allocator_int___ =
        <Raw_std_vector_int__std_allocator_int___>::default();
    let _dtor_c = DestroyGuard::new(&raw mut c);
    let mut d: Raw_std_vector_int__std_allocator_int___ =
        <Raw_std_vector_int__std_allocator_int___>::default();
    let _dtor_d = DestroyGuard::new(&raw mut d);
    Raw_std_vector_int__std_allocator_int___::make_1(LvalueRef::bind(&raw mut a));
    Raw_std_vector_int__std_allocator_int___::make_1_const_class_std_vector_int__ref(
        LvalueRef::bind(&raw mut b),
        LvalueRef::bind(v),
    );
    Raw_std_vector_int__std_allocator_int___::make_1_class_std_vector_int_(
        LvalueRef::bind(&raw mut c),
        RvalueRef::bind(
            (Raw_std_vector_int__std_allocator_int___::get(LvalueRef::bind(&raw mut b))).as_ptr()
                as *mut CxxVector<i32>,
        ),
    );
    Raw_std_vector_int__std_allocator_int___::make_1_class_std_vector_int__ref(
        LvalueRef::bind(&raw mut d),
        LvalueRef::bind(
            (Raw_std_vector_int__std_allocator_int___::get(LvalueRef::bind(&raw mut c))).as_ptr()
                as *mut CxxVector<i32>,
        ),
    );
    match (
        ((Raw_std_vector_int__std_allocator_int___::get(LvalueRef::bind(&raw mut d))).as_ptr()
            as *mut CxxVector<i32>) as *const CxxVector<i32>,
    ) {
        (__tmp_8,) => CopyAssignable::copy_assign(
            ((Raw_std_vector_int__std_allocator_int___::get(LvalueRef::bind(&raw mut a))).as_ptr()
                as *mut CxxVector<i32>)
                .bind_lvalue(),
            (__tmp_8).bind_lvalue_const(),
        )
        .as_ptr(),
    };
    let mut n: usize = ((((*((Raw_std_vector_int__std_allocator_int___::get(LvalueRef::bind(
        &raw mut a,
    )))
    .as_ptr() as *mut CxxVector<i32>))
        .size())
    .wrapping_mul(100_usize))
    .wrapping_add(
        ((*((Raw_std_vector_int__std_allocator_int___::get(LvalueRef::bind(&raw mut c))).as_ptr()
            as *mut CxxVector<i32>))
            .size())
        .wrapping_mul(10_usize),
    ))
    .wrapping_add(
        (*((Raw_std_vector_int__std_allocator_int___::get(LvalueRef::bind(&raw mut d))).as_ptr()
            as *mut CxxVector<i32>))
            .size(),
    );
    match (
        ((Raw_std_vector_int__std_allocator_int___::get(LvalueRef::bind(&raw mut a))).as_ptr()
            as *mut CxxVector<i32>) as *mut CxxVector<i32>,
    ) {
        (__tmp_9,) => MoveAssignable::move_assign(
            ((Raw_std_vector_int__std_allocator_int___::get(LvalueRef::bind(&raw mut b))).as_ptr()
                as *mut CxxVector<i32>)
                .bind_lvalue(),
            (__tmp_9).bind_rvalue(),
        )
        .as_ptr(),
    };
    return (n as u64).wrapping_add(
        ((*((Raw_std_vector_int__std_allocator_int___::get(LvalueRef::bind(&raw mut b))).as_ptr()
            as *mut CxxVector<i32>))
            .size())
        .wrapping_mul(1000_usize) as u64,
    ) as usize;
}
pub unsafe fn all_27(v: LvalueRef<Const<Vec<libc::c_char>>>) -> usize {
    let v = v.as_ptr() as *const Vec<libc::c_char>;
    let mut a: Raw_std_basic_string_char__ = <Raw_std_basic_string_char__>::default();
    let _dtor_a = DestroyGuard::new(&raw mut a);
    let mut b: Raw_std_basic_string_char__ = <Raw_std_basic_string_char__>::default();
    let _dtor_b = DestroyGuard::new(&raw mut b);
    let mut c: Raw_std_basic_string_char__ = <Raw_std_basic_string_char__>::default();
    let _dtor_c = DestroyGuard::new(&raw mut c);
    let mut d: Raw_std_basic_string_char__ = <Raw_std_basic_string_char__>::default();
    let _dtor_d = DestroyGuard::new(&raw mut d);
    Raw_std_basic_string_char__::make_1(LvalueRef::bind(&raw mut a));
    Raw_std_basic_string_char__::make_1_const_class_std_basic_string_char__ref(
        LvalueRef::bind(&raw mut b),
        LvalueRef::bind(v),
    );
    Raw_std_basic_string_char__::make_1_class_std_basic_string_char_(
        LvalueRef::bind(&raw mut c),
        RvalueRef::bind(
            (Raw_std_basic_string_char__::get(LvalueRef::bind(&raw mut b))).as_ptr()
                as *mut Vec<libc::c_char>,
        ),
    );
    Raw_std_basic_string_char__::make_1_class_std_basic_string_char__ref(
        LvalueRef::bind(&raw mut d),
        LvalueRef::bind(
            (Raw_std_basic_string_char__::get(LvalueRef::bind(&raw mut c))).as_ptr()
                as *mut Vec<libc::c_char>,
        ),
    );
    match (
        ((Raw_std_basic_string_char__::get(LvalueRef::bind(&raw mut d))).as_ptr()
            as *mut Vec<libc::c_char>) as *const Vec<libc::c_char>,
        ((Raw_std_basic_string_char__::get(LvalueRef::bind(&raw mut a))).as_ptr()
            as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>,
    ) {
        (__tmp_10, __tmp_11) => {
            (*__tmp_11) = (*__tmp_10).clone();
        }
    };
    let mut n: usize = ((((*((Raw_std_basic_string_char__::get(LvalueRef::bind(&raw mut a)))
        .as_ptr() as *mut Vec<libc::c_char>))
        .len()
        - 1)
    .wrapping_mul(100_usize))
    .wrapping_add(
        ((*((Raw_std_basic_string_char__::get(LvalueRef::bind(&raw mut c))).as_ptr()
            as *mut Vec<libc::c_char>))
            .len()
            - 1)
        .wrapping_mul(10_usize),
    ))
    .wrapping_add(
        (*((Raw_std_basic_string_char__::get(LvalueRef::bind(&raw mut d))).as_ptr()
            as *mut Vec<libc::c_char>))
            .len()
            - 1,
    );
    match (
        ((Raw_std_basic_string_char__::get(LvalueRef::bind(&raw mut a))).as_ptr()
            as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>,
        ((Raw_std_basic_string_char__::get(LvalueRef::bind(&raw mut b))).as_ptr()
            as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>,
    ) {
        (__tmp_12, __tmp_13) => {
            (*__tmp_13) = std::mem::replace(&mut (*__tmp_12), vec![0]);
        }
    };
    return (n as u64).wrapping_add(
        ((*((Raw_std_basic_string_char__::get(LvalueRef::bind(&raw mut b))).as_ptr()
            as *mut Vec<libc::c_char>))
            .len()
            - 1)
        .wrapping_mul(1000_usize) as u64,
    ) as usize;
}
pub unsafe fn all_28(v: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>) -> usize {
    let v = v.as_ptr() as *const CxxVector<Vec<libc::c_char>>;
    let mut a: Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ =
        <Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____>::default();
    let _dtor_a = DestroyGuard::new(&raw mut a);
    let mut b: Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ =
        <Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____>::default();
    let _dtor_b = DestroyGuard::new(&raw mut b);
    let mut c: Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ =
        <Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____>::default();
    let _dtor_c = DestroyGuard::new(&raw mut c);
    let mut d: Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ =
        <Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____>::default();
    let _dtor_d = DestroyGuard::new(&raw mut d);
    Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____::make_1(
        LvalueRef::bind(&raw mut a),
    );
    Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____::make_1_const_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(&raw mut b ) , LvalueRef ::bind ( v ) , ) ;
    Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____::make_1_class_std_vector_class_std_basic_string_char___ ( LvalueRef::bind(&raw mut c ) , RvalueRef ::bind (  (Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____::get ( LvalueRef::bind(&raw mut b ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>>   ) , ) ;
    Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____::make_1_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind (  (Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____::get ( LvalueRef::bind(&raw mut c ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>>   ) , ) ;
    match (
        ((Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____::get(
            LvalueRef::bind(&raw mut d),
        ))
        .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
            as *const CxxVector<Vec<libc::c_char>>,
    ) {
        (__tmp_14,) => CopyAssignable::copy_assign(
            ((Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____::get(
                LvalueRef::bind(&raw mut a),
            ))
            .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                .bind_lvalue(),
            (__tmp_14).bind_lvalue_const(),
        )
        .as_ptr(),
    };
    let mut n : usize = ( ( ( (  * ((Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____::get ( LvalueRef::bind(&raw mut a ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> )   ).size() ) . wrapping_mul ( 100_usize ) ) . wrapping_add ( ( (  * ((Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____::get ( LvalueRef::bind(&raw mut c ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> )   ).size() ) . wrapping_mul ( 10_usize ) ) ) . wrapping_add ( (  * ((Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____::get ( LvalueRef::bind(&raw mut d ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> )   ).size() ) ;
    match (
        ((Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____::get(
            LvalueRef::bind(&raw mut a),
        ))
        .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
            as *mut CxxVector<Vec<libc::c_char>>,
    ) {
        (__tmp_15,) => MoveAssignable::move_assign(
            ((Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____::get(
                LvalueRef::bind(&raw mut b),
            ))
            .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                .bind_lvalue(),
            (__tmp_15).bind_rvalue(),
        )
        .as_ptr(),
    };
    return (n as u64).wrapping_add(
        ((*((Raw_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____::get(
            LvalueRef::bind(&raw mut b),
        ))
        .as_ptr() as *mut CxxVector<Vec<libc::c_char>>))
            .size())
        .wrapping_mul(1000_usize) as u64,
    ) as usize;
}
pub unsafe fn all_29(
    v: LvalueRef<Const<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>>,
) -> usize {
    let v = v.as_ptr()
        as *const std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___;
    let mut a: Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____ =
        <Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____>::default();
    let _dtor_a = DestroyGuard::new(&raw mut a);
    let mut b: Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____ =
        <Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____>::default();
    let _dtor_b = DestroyGuard::new(&raw mut b);
    let mut c: Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____ =
        <Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____>::default();
    let _dtor_c = DestroyGuard::new(&raw mut c);
    let mut d: Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____ =
        <Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____>::default();
    let _dtor_d = DestroyGuard::new(&raw mut d);
    Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____::make_1(
        LvalueRef::bind(&raw mut a),
    );
    Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____::make_1_const_class_std_map_int__int__ref ( LvalueRef::bind(&raw mut b ) , LvalueRef ::bind ( v ) , ) ;
    Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____::make_1_class_std_map_int__int_ ( LvalueRef::bind(&raw mut c ) , RvalueRef ::bind (  (Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____::get ( LvalueRef::bind(&raw mut b ) , ) ).as_ptr() as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___   ) , ) ;
    Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____::make_1_class_std_map_int__int__ref ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind (  (Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____::get ( LvalueRef::bind(&raw mut c ) , ) ).as_ptr() as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___   ) , ) ;
    {
        let _arg0: *const std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___  =  (Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____::get ( LvalueRef::bind(&raw mut d ) , ) ).as_ptr() as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___   ;
        assign!(( * ((Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____::get ( LvalueRef::bind(&raw mut a ) , ) ).as_ptr() as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ ) )  = *_arg0)
    };
    let mut n : usize = ( ( ( std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::size ( LvalueRef::bind(&raw const ( * ((Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____::get ( LvalueRef::bind(&raw mut a ) , ) ).as_ptr() as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ ) ) . __base ) , ) ) . wrapping_mul ( 100_usize ) ) . wrapping_add ( ( std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::size ( LvalueRef::bind(&raw const ( * ((Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____::get ( LvalueRef::bind(&raw mut c ) , ) ).as_ptr() as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ ) ) . __base ) , ) ) . wrapping_mul ( 10_usize ) ) ) . wrapping_add ( std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::size ( LvalueRef::bind(&raw const ( * ((Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____::get ( LvalueRef::bind(&raw mut d ) , ) ).as_ptr() as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ ) ) . __base ) , ) ) ;
    {
        let _arg0: *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ =
            (Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____::get(
                LvalueRef::bind(&raw mut a),
            ))
            .as_ptr()
                as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___;
        assign!(( * ((Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____::get ( LvalueRef::bind(&raw mut b ) , ) ).as_ptr() as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ ) )  = RvalueRef(*_arg0))
    };
    return   (   n as u64   ) . wrapping_add (   ( std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::size ( LvalueRef::bind(&raw const ( * ((Raw_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____::get ( LvalueRef::bind(&raw mut b ) , ) ).as_ptr() as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ ) ) . __base ) , ) ) . wrapping_mul ( 1000_usize ) as u64   ) as usize   ;
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_30 {
    pub dummy: libc::c_char,
    pub v: ::std::mem::ManuallyDrop<CxxVector<i32>>,
}
impl Default for anon_30 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct Opt_std_vector_int__std_allocator_int___ {
    pub anon_30: anon_30,
    pub has: bool,
}
impl Opt_std_vector_int__std_allocator_int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_30).write(anon_30 {
            dummy: (0 as libc::c_char),
        });
        (&raw mut (*this).has).write(false);
    }
    pub unsafe fn constructor_2(this: *mut Self, t: LvalueRef<Const<CxxVector<i32>>>) {
        let t = t.as_ptr() as *const CxxVector<i32>;
        (&raw mut (*this).anon_30).write(unsafe { std::mem::zeroed() });
        Constructor::construct(
            (&raw const (*(&raw mut (*this).anon_30)).v)
                .cast_mut()
                .cast::<CxxVector<i32>>(),
            ((t).bind_lvalue_const(),),
        );
        (&raw mut (*this).has).write(true);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        o: LvalueRef<Const<Opt_std_vector_int__std_allocator_int___>>,
    ) {
        let o = o.as_ptr() as *const Opt_std_vector_int__std_allocator_int___;
        (&raw mut (*this).anon_30).write(anon_30 {
            dummy: (0 as libc::c_char),
        });
        (&raw mut (*this).has).write(false);
        if (*o).has {
            {
                let __p: *mut CxxVector<i32> = ((&mut (*(&raw const (*this).anon_30.v)
                    .cast_mut()
                    .cast::<CxxVector<i32>>())
                    as *mut CxxVector<i32>)
                    as *mut ::libc::c_void)
                    .cast();
                Constructor::construct(
                    __p,
                    ((&raw const (*(&raw const (*o).anon_30.v)
                        .cast_mut()
                        .cast::<CxxVector<i32>>()))
                        .bind_lvalue_const(),),
                );
                __p
            };
            (*this).has = true;
        }
    }
}
impl Destructible for Opt_std_vector_int__std_allocator_int___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Opt_std_vector_int__std_allocator_int___;
        if (*this).has {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &raw mut (*(&raw const (*this).anon_30.v)
                    .cast_mut()
                    .cast::<CxxVector<i32>>()),
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_30));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Static_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____3_ {
    pub mem: [libc::c_char; 72],
    pub n: usize,
}
impl Static_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____3_ {
    pub unsafe fn data(this: LvalueRef<Self>) -> *mut CxxVector<Vec<libc::c_char>> {
        let this =  this.as_ptr() as *mut Static_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____3_  ;
        return (*this).mem.as_mut_ptr() as *mut CxxVector<Vec<libc::c_char>>;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn add_1(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut Static_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____3_  ;
        {
            let __p: *mut CxxVector<Vec<libc::c_char>> = ((*this).mem.as_mut_ptr().offset(
                (((*this).n.postfix_inc() as u64)
                    .wrapping_mul(::std::mem::size_of::<CxxVector<Vec<libc::c_char>>>() as u64))
                    as isize,
            ) as *mut ::libc::c_void)
                .cast();
            Constructor::construct(__p, ());
            __p
        };
    }
    pub unsafe fn add_1_int_const_char__ref_arr2arr(
        this: LvalueRef<Self>,
        a_0: RvalueRef<i32>,
        a_1: *const [libc::c_char; 2],
    ) {
        let this =  this.as_ptr() as *mut Static_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____3_  ;
        let a_0 = a_0.as_ptr() as *mut i32;
        {
            temporary!(__tmp_16: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                let __p: *mut CxxVector<Vec<libc::c_char>> = ((*this).mem.as_mut_ptr().offset(
                    (((*this).n.postfix_inc() as u64)
                        .wrapping_mul(::std::mem::size_of::<CxxVector<Vec<libc::c_char>>>() as u64))
                        as isize,
                )
                    as *mut ::libc::c_void)
                    .cast();
                Constructor::construct(
                    __p,
                    (
                        (*a_0) as usize,
                        (temporary!(
                            __tmp_16 = {
                                let mut __tmp_17 = { (*a_1).as_ptr() };
                                std::slice::from_raw_parts(
                                    __tmp_17,
                                    (0..).take_while(|&i| *(__tmp_17).add(i) != 0).count() + 1,
                                )
                                .to_vec()
                            }
                        ))
                        .bind_lvalue_const(),
                    ),
                );
                __p
            }
        };
    }
    pub unsafe fn add_1_class_std_vector_class_std_basic_string_char____ref(
        this: LvalueRef<Self>,
        a: LvalueRef<CxxVector<Vec<libc::c_char>>>,
    ) {
        let this =  this.as_ptr() as *mut Static_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____3_  ;
        let a = a.as_ptr() as *mut CxxVector<Vec<libc::c_char>>;
        {
            let __p: *mut CxxVector<Vec<libc::c_char>> = ((*this).mem.as_mut_ptr().offset(
                (((*this).n.postfix_inc() as u64)
                    .wrapping_mul(::std::mem::size_of::<CxxVector<Vec<libc::c_char>>>() as u64))
                    as isize,
            ) as *mut ::libc::c_void)
                .cast();
            Constructor::construct(__p, ((a).bind_lvalue_const(),));
            __p
        };
    }
}
impl Destructible
    for Static_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____3_
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut Static_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____3_  ;
        'loop_: while (*this).n != 0 {
            Destructible::destroy(ReferenceBinding::bind_lvalue(Static_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____3_::data ( LvalueRef::bind(this ) , ) . offset ( (   * ( * this ) . n .prefix_dec()   ) as isize ) )) ;
        }
    }
}
impl Default
    for Static_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____3_
{
    fn default() -> Self {
        unsafe {
            Static_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____3_ {
                mem: [0 as libc::c_char; 72],
                n: 0_usize,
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
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([1, 2, 3,]) as *const i32, 3)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_18: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_20: [ Vec<libc::c_char> ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_19: CxxVector<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_23: [ (i32, i32) ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_22: CxxInitializerList<(i32, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ = ZeroInitialization::zero_init());
        libc::printf(
            c"%zu %zu %zu %zu\n".as_ptr() as *const libc::c_char,
            all_26(LvalueRef::bind(&v)),
            {
                temporary!(
                    __tmp_18 = std::slice::from_raw_parts(
                        c"ab".as_ptr(),
                        (0..).take_while(|&i| *(c"ab".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                );
                all_27(LvalueRef::bind(&mut __tmp_18))
            },
            {
                temporary!(
                    __tmp_19,
                    Constructor::construct(
                        &raw mut __tmp_19,
                        ((&mut (CxxInitializerList::new(
                            temporary!(
                                __tmp_20 = [
                                    std::slice::from_raw_parts(
                                        c"x".as_ptr(),
                                        (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec(),
                                    std::slice::from_raw_parts(
                                        c"y".as_ptr(),
                                        (0..).take_while(|&i| *(c"y".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec(),
                                ]
                            ) as *const Vec<libc::c_char>,
                            2
                        )))
                            .bind_parameter_object(),)
                    )
                );
                all_28(LvalueRef::bind(&mut __tmp_19))
            },
            {
                temporary!(__tmp_21, std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_11(&raw mut __tmp_21, ParameterObject::bind(temporary!(__tmp_22 = CxxInitializerList::new(  temporary!(__tmp_23 = [ ( 1  ,  2  ) , ] )  as *const (i32, i32)   , 1) )) ) );
                all_29(LvalueRef::bind(&mut __tmp_21))
            },
        )
    };
    let mut r: Raw_std_vector_int__std_allocator_int___ =
        <Raw_std_vector_int__std_allocator_int___>::default();
    let _dtor_r = DestroyGuard::new(&raw mut r);
    {
        temporary!(__tmp_24: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_25: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_24 = 4);
            temporary!(__tmp_25 = 9);
            Raw_std_vector_int__std_allocator_int___::make_1_int_int(
                LvalueRef::bind(&raw mut r),
                RvalueRef::bind(&mut __tmp_24),
                RvalueRef::bind(&mut __tmp_25),
            )
        }
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *(*((Raw_std_vector_int__std_allocator_int___::get(LvalueRef::bind(&raw mut r))).as_ptr()
            as *mut CxxVector<i32>))
            .element(3_usize),
    );
    {
        let mut q: Raw_std_vector_int__std_allocator_int___ =
            <Raw_std_vector_int__std_allocator_int___>::default();
        let _dtor_q = DestroyGuard::new(&raw mut q);
        {
            temporary!(__tmp_26: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_27: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                let __object = &raw mut q;
                temporary!(__tmp_26 = (v).begin());
                temporary!(__tmp_27 = (v).end());
                Raw_std_vector_int__std_allocator_int___::make_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_26 ) , RvalueRef ::bind ( & mut __tmp_27 ) , )
            }
        };
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            *(*((Raw_std_vector_int__std_allocator_int___::get(LvalueRef::bind(&raw mut q)))
                .as_ptr() as *mut CxxVector<i32>))
                .element(2_usize),
        );
    }
    {
        let mut q: Raw_std_vector_double__std_allocator_double___ =
            <Raw_std_vector_double__std_allocator_double___>::default();
        let _dtor_q = DestroyGuard::new(&raw mut q);
        {
            temporary!(__tmp_28: u64 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_28 = 5_usize as u64);
                Raw_std_vector_double__std_allocator_double___::make_1_unsigned_long(
                    LvalueRef::bind(&raw mut q),
                    RvalueRef::bind(&mut __tmp_28),
                )
            }
        };
        CxxVector::resize_value(
            ((Raw_std_vector_double__std_allocator_double___::get(LvalueRef::bind(&raw mut q)))
                .as_ptr() as *mut CxxVector<f64>)
                .bind_lvalue(),
            7_usize,
            (&mut (1.5_f64)).bind_lvalue_const(),
        );
        libc::printf(
            c"%g %g\n".as_ptr() as *const libc::c_char,
            *(*((Raw_std_vector_double__std_allocator_double___::get(LvalueRef::bind(&raw mut q)))
                .as_ptr() as *mut CxxVector<f64>))
                .element(4_usize),
            *(*((Raw_std_vector_double__std_allocator_double___::get(LvalueRef::bind(&raw mut q)))
                .as_ptr() as *mut CxxVector<f64>))
                .element(6_usize),
        );
    }
    object!(
        o,
        Opt_std_vector_int__std_allocator_int___::constructor_2(LvalueRef::bind(&v))
    );
    object!(e, Opt_std_vector_int__std_allocator_int___::constructor_1());
    object!(
        p,
        Opt_std_vector_int__std_allocator_int___::constructor_3(LvalueRef::bind(&o))
    );
    libc::printf(
        c"%d %zu\n".as_ptr() as *const libc::c_char,
        e.has as i32,
        (*(&raw const p.anon_30.v).cast_mut().cast::<CxxVector<i32>>()).size(),
    );
    let mut s : Static_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____3_ = <Static_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____3_ >::default() ;
    let _dtor_s = DestroyGuard::new(&raw mut s);
    Static_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____3_::add_1(
        LvalueRef::bind(&raw mut s),
    );
    {
        temporary!(__tmp_29: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_29 = 2);
            Static_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____3_::add_1_int_const_char__ref_arr2arr ( LvalueRef::bind(&raw mut s ) , RvalueRef ::bind ( & mut __tmp_29 ) , & std::mem::transmute(*b"q\0") , )
        }
    };
    {
        let __object = &raw mut s;
        let _a: *mut CxxVector<Vec<libc::c_char>>  = & mut ( * Static_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____3_::data ( LvalueRef::bind(&raw mut s ) , ) . offset ( ( 1 ) as isize ) ) ;
        Static_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____3_::add_1_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(__object) , LvalueRef ::bind ( _a ) , )
    };
    {
        temporary!(__tmp_30: Vec<libc::c_char> = ZeroInitialization::zero_init());
        CxxVector::push_back((Static_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____3_::data ( LvalueRef::bind(&raw mut s ) , ) . offset ( ( 0 ) as isize ) ).bind_lvalue(), (temporary!(__tmp_30 = std::slice::from_raw_parts( c"z" .as_ptr()  , (0..).take_while(|&i| *(c"z" .as_ptr() ).add(i) != 0).count() + 1).to_vec() )).bind_rvalue())
    };
    libc:: printf ( c"%s %s %zu\n" .as_ptr() as *const libc::c_char ,   ( *(  * Static_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____3_::data ( LvalueRef::bind(&raw mut s ) , ) . offset ( ( 0 ) as isize )   ).element( 0_usize  )  ).as_ptr()   ,   ( *(  * Static_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____3_::data ( LvalueRef::bind(&raw mut s ) , ) . offset ( ( 2 ) as isize )   ).element( 1_usize  )  ).as_ptr()   ,   s . n   , ) ;
    let mut f: Raw_std_function_int__int___ = <Raw_std_function_int__int___>::default();
    let _dtor_f = DestroyGuard::new(&raw mut f);
    let mut k: i32 = 2;
    {
        temporary!(__tmp_31: FnPtr<fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_31 = lambda!(
                    {
                        let k: i32 = k;
                    },
                    |mut x: i32| -> i32 {
                        return (x) * (k);
                    }
                )
            );
            Raw_std_function_int__int___::make_1_class__lambda_at_library_objects_in_buffers_cpp_93_10_ ( LvalueRef::bind(&raw mut f ) , RvalueRef ::bind ( & mut __tmp_31 ) , )
        }
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        std_function_int__int__::operator_call(
            LvalueRef::bind(
                &raw const (*((Raw_std_function_int__int___::get(LvalueRef::bind(&raw mut f)))
                    .as_ptr() as *mut std_function_int__int__)),
            ),
            4,
        ),
    );
    let mut sp: Raw_std_shared_ptr_int__ = <Raw_std_shared_ptr_int__>::default();
    let _dtor_sp = DestroyGuard::new(&raw mut sp);
    {
        temporary!(__tmp_32: *mut i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_32 = Box::leak(Box::new(6)) as *mut i32);
            Raw_std_shared_ptr_int__::make_1_int_ptr(
                LvalueRef::bind(&raw mut sp),
                RvalueRef::bind(&mut __tmp_32),
            )
        }
    };
    object!(
        other,
        std_shared_ptr_int_::constructor_9(LvalueRef::bind(
            (Raw_std_shared_ptr_int__::get(LvalueRef::bind(&raw mut sp),)).as_ptr()
                as *mut std_shared_ptr_int_
        ))
    );
    libc::printf(
        c"%d %ld\n".as_ptr() as *const libc::c_char,
        *((std_shared_ptr_int_::operator_deref(LvalueRef::bind(&raw const other))).as_ptr()
            as *mut i32),
        std_shared_ptr_int_::use_count(LvalueRef::bind(&raw const other)),
    );
    let mut os: Raw_std_optional_std_basic_string_char___ =
        <Raw_std_optional_std_basic_string_char___>::default();
    let _dtor_os = DestroyGuard::new(&raw mut os);
    Raw_std_optional_std_basic_string_char___::make_1_const_char__ref_arr5arr(
        LvalueRef::bind(&raw mut os),
        &std::mem::transmute(*b"text\0"),
    );
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        (*(std_optional_std_basic_string_char__::operator_arrow_23(LvalueRef::bind(
            &raw mut (*((Raw_std_optional_std_basic_string_char___::get(LvalueRef::bind(
                &raw mut os,
            )))
            .as_ptr() as *mut std_optional_std_basic_string_char__)),
        )))
        .cast_const())
        .as_ptr(),
    );
    let mut m: *mut CxxVector<i32> =
        (c_malloc((2_usize).wrapping_mul(::std::mem::size_of::<CxxVector<i32>>() as usize)))
            as *mut CxxVector<i32>;
    {
        let __p: *mut CxxVector<i32> = (m as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ());
        __p
    };
    {
        let __p: *mut CxxVector<i32> = (m.offset((1) as isize) as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((m.offset((0) as isize)).bind_lvalue_const(),));
        __p
    };
    CxxVector::push_back((m.offset((1) as isize)).bind_lvalue(), 4);
    libc::printf(
        c"%zu %zu\n".as_ptr() as *const libc::c_char,
        (*m.offset((0) as isize)).size(),
        (*m.offset((1) as isize)).size(),
    );
    Destructible::destroy(ReferenceBinding::bind_lvalue(m.offset((0) as isize)));
    Destructible::destroy(ReferenceBinding::bind_lvalue(m.offset((1) as isize)));
    c_free(m as *mut ::libc::c_void);
    0
}
pub unsafe fn allocator_allocate_31(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_32(
    self_: LvalueRef<CxxAllocator<f64>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut f64 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<f64>;
    return <CxxAllocator<f64> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_33(
    self_: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Vec<libc::c_char> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_34(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_35(_a0: LvalueRef<Const<CxxAllocator<f64>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<f64>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<f64>() as u64) as usize;
}
pub unsafe fn allocator_max_size_36(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize;
}
pub unsafe fn allocator_construct_37(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_38(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_39(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_40(_a0: LvalueRef<CxxAllocator<f64>>, mut object: *mut f64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
    {
        let __p: *mut f64 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_f64);
        __p
    };
}
pub unsafe fn allocator_construct_41(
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
pub unsafe fn allocator_construct_42(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: *mut f64,
    args: LvalueRef<Const<f64>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
    let args = args.as_ptr() as *const f64;
    {
        let __p: *mut f64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_43(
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
pub unsafe fn allocator_construct_44(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: *mut f64,
    args: RvalueRef<f64>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
    let args = args.as_ptr() as *mut f64;
    {
        let __p: *mut f64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_45(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_46(_a0: LvalueRef<CxxAllocator<f64>>, mut object: *mut f64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
}
pub unsafe fn allocator_destroy_47(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn type_info_of_0(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_48 = *std::cell::LazyCell::force_mut(&mut *&raw mut first_49);
        'loop_: while !((node).is_null()) {
            'for_body: {
                if (libc::strcmp(
                    std_type_info::name(LvalueRef::bind(&raw const (*node).info)),
                    name,
                )) == (0)
                {
                    return LvalueRef::bind(&(*node).info);
                }
            }
            node = (*node).next;
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut first_49)) = {
        let __p: *mut Node_48 = Box::leak(Box::new(<Node_48>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write(*std::cell::LazyCell::force_mut(&mut *&raw mut first_49));
        };
        __p
    };
    return LvalueRef::bind(&(*(*std::cell::LazyCell::force_mut(&mut *&raw mut first_49))).info);
}
pub unsafe fn allocator_operator_EqualEqual_50(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i32>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_51(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    _a1: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return true;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_48 {
    pub info: std_type_info,
    pub next: *mut Node_48,
}
static mut first_49: std::cell::LazyCell<*mut Node_48> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(i32, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i32)> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_int_ {
    __empty: EmptyObject,
}
impl CopyAssignable for std_function_int__int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_int__int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_int__int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_int__int__::move_assign is never defined")
    }
}
impl CopyAssignable for std_optional_std_basic_string_char__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_std_basic_string_char__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_std_basic_string_char__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_std_basic_string_char__::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_int_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_1);
    std::cell::LazyCell::force(&*&raw const trivial__19);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_20);
}
