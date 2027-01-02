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
impl std_function_int__const_B_ref__int__ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        f: RvalueRef<FnPtr<fn(LvalueRef<Const<B>>, i32) -> i32>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<B>>, i32) -> i32>;
        (&raw mut (*this).callable_).write(std_function_int__const_B_ref__int__::make_17_class__lambda_at_argument_order_cpp_61_10_ ( RvalueRef ::bind ( f ) , ) );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_int__const_B_ref__int__ {
    callable_: *mut std___cpp2rust_callable_base_int__const_B_ref__int_,
}
impl std_function_int__const_B_ref__int__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        args_0: LvalueRef<Const<B>>,
        mut args_1: i32,
    ) -> i32 {
        let this = this.as_ptr() as *const std_function_int__const_B_ref__int__;
        let args_0 = args_0.as_ptr() as *const B;
        if ((*this).callable_).is_null() {
            std::process::abort();
        }
        return std___cpp2rust_callable_base_int__const_B_ref__int_::call_virtual(
            LvalueRef::bind(&raw mut (*(*this).callable_)),
            LvalueRef::bind(args_0),
            args_1,
        );
    }
    unsafe fn make_17_class__lambda_at_argument_order_cpp_61_10_(
        f: RvalueRef<FnPtr<fn(LvalueRef<Const<B>>, i32) -> i32>>,
    ) -> *mut std___cpp2rust_callable_base_int__const_B_ref__int_ {
        let f = f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<B>>, i32) -> i32>;
        {}
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__const_B_ref__int_;
    }
}
impl Destructible for std_function_int__const_B_ref__int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_function_int__const_B_ref__int__;
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = __p as *mut std___cpp2rust_callable_base_int__const_B_ref__int_;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_int__const_B_ref__int_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__const_B_ref__int__VTable>,
}
pub struct std___cpp2rust_callable_base_int__const_B_ref__int__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut std___cpp2rust_callable_base_int__const_B_ref__int_,
        ::std::any::TypeId,
    ) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_int__const_B_ref__int_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_int__const_B_ref__int_),
    pub call: unsafe fn(
        LvalueRef<std___cpp2rust_callable_base_int__const_B_ref__int_>,
        LvalueRef<Const<B>>,
        i32,
    ) -> i32,
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__const_B_ref__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__const_B_ref__int_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__const_B_ref__int_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int__const_B_ref__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__const_B_ref__int__VTable =
        std___cpp2rust_callable_base_int__const_B_ref__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int__const_B_ref__int_>(
                c"St24__cpp2rust_callable_baseIiJRK1BiEE",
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
            call: |__this, __a0, __a1| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_int__const_B_ref__int_>,
        __a0: LvalueRef<Const<B>>,
        __a1: i32,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_int__const_B_ref__int_))
            .__vptr
            .get()
            .call;
        __f(this, __a0, __a1)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__const_B_ref__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__const_B_ref__int_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__const_B_ref__int_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__const_B_ref__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__const_B_ref__int_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_int__const_B_ref__int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_int__const_B_ref__int_) {
        let __p = __p as *mut std___cpp2rust_callable_base_int__const_B_ref__int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__const_B_ref__int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_int__const_B_ref__int_>,
    ) {
        let __p = this.as_ptr() as *mut std___cpp2rust_callable_base_int__const_B_ref__int_;
        let __p = __p as *mut std___cpp2rust_callable_base_int__const_B_ref__int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__const_B_ref__int_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int__const_B_ref__int_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_callable_base_int__const_B_ref__int_;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__const_B_ref__int_::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__const_B_ref__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_int__const_B_ref__int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_callable_base_int__const_B_ref__int_;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__const_B_ref__int_::__VTABLE_0,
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
pub struct std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_ {
    pub __base: std___cpp2rust_callable_base_int__const_B_ref__int_,
    f_: FnPtr<fn(LvalueRef<Const<B>>, i32) -> i32>,
}
impl std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__const_B_ref__int__VTable = std___cpp2rust_callable_base_int__const_B_ref__int__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_>(c"St19__cpp2rust_callableIZL2fniE3$_0iJRK1BiEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_, __base) as *mut std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_, __base) as *mut std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_, __base) as *mut std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,__a1,| unsafe { std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_::call(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_callable_base_int__const_B_ref__int_  , std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_, __base) as *mut std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_  ), __a0,__a1,) },clone: |__this, | unsafe { std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_::clone(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_int__const_B_ref__int_  , std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_, __base) as *const std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_  ), ) },type_: |__this, | unsafe { std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_::type_(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_int__const_B_ref__int_  , std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_, __base) as *const std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_  ), ) },};
    pub unsafe fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_,
        >,
        __a0: LvalueRef<Const<B>>,
        __a1: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__const_B_ref__int_::call_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_  , __base) as *mut std___cpp2rust_callable_base_int__const_B_ref__int_  ), __a0,__a1,)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__const_B_ref__int_ {
        std___cpp2rust_callable_base_int__const_B_ref__int_::clone_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_  , __base) as *const std___cpp2rust_callable_base_int__const_B_ref__int_  ), )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__const_B_ref__int_::type__virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_  , __base) as *const std___cpp2rust_callable_base_int__const_B_ref__int_  ), )
    }
}
impl std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_,
    ) {
        let __p =
            base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__const_B_ref__int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_,
        >,
    ) {
        let __p =  this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_  ;
        let __p =
            base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__const_B_ref__int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        f: LvalueRef<Const<FnPtr<fn(LvalueRef<Const<B>>, i32) -> i32>>>,
    ) {
        let f = f.as_ptr() as *const FnPtr<fn(LvalueRef<Const<B>>, i32) -> i32>;
        std___cpp2rust_callable_base_int__const_B_ref__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).copy_from());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        f: RvalueRef<FnPtr<fn(LvalueRef<Const<B>>, i32) -> i32>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<B>>, i32) -> i32>;
        std___cpp2rust_callable_base_int__const_B_ref__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).move_from());
    }
    pub unsafe fn call(this: LvalueRef<Self>, args_0: LvalueRef<Const<B>>, mut args_1: i32) -> i32 {
        let this =  this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_  ;
        let args_0 = args_0.as_ptr() as *const B;
        {
            return (*this).f_.call(LvalueRef::bind(args_0), args_1);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_int__const_B_ref__int_ {
        let this =  this.as_ptr() as *const std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_  ;
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__const_B_ref__int_;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this =  this.as_ptr() as *const std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_  ;
        return LvalueRef::bind(
            (type_info_of_0(c"ZL2fniE3$_0".as_ptr())).as_ptr() as *const std_type_info
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_ >>,
    ) {
        let _a0 =  _a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_  ;
        std___cpp2rust_callable_base_int__const_B_ref__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_,
        >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_  ;
        std___cpp2rust_callable_base_int__const_B_ref__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_argument_order_cpp_61_10___int__const_B_ref__int_::__VTABLE_0));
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
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_1(
                __p,
                *args_1,
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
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
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_2(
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
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_3(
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
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(i32, i32)>>) {
        let args = args.as_ptr() as *const (i32, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(i32, i32)>) {
        let args = args.as_ptr() as *mut (i32, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
    ) {
        let key = key.as_ptr() as *mut i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write(*key);
            (&raw mut (*&raw mut (*this).value).1).write(0_i32);
        };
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
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, i32) {
        let this =
            this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_;
        return &mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__))
            .value as *mut (i32, i32);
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
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_5 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let key =  key.as_ptr() as *const i32  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_81_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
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
'loop_: while { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = & position ; temporary!(__tmp_0 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_16 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) }   } { 'for_body: { { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_1 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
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
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; { return { temporary!(__tmp_2: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_2, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_2 , node , ) )   ).0 } ;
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
} unsafe fn __new_77_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut i32  ; return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let args =  args.as_ptr() as *const (i32, i32)  ; return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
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
    pub unsafe fn operator_index_5(this: LvalueRef<Self>, key: RvalueRef<i32>) -> LvalueRef<i32> {
        let this = this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___;
        let key = key.as_ptr() as *mut i32;
        return LvalueRef::bind({
            temporary!(__tmp_3: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());
            & mut (  * std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(& ( *temporary!(__tmp_3, std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_11 ( LvalueRef::bind(this ) , &raw mut __tmp_3 , RvalueRef ::bind ( key ) , ) )   ).0 ) , )   ).1
        });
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
    pub unsafe fn try_emplace_11(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this = this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___;
        let key = key.as_ptr() as *mut i32;
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::__try_emplace_18_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
        return;
    }
    unsafe fn __try_emplace_18_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this = this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___;
        let key = key.as_ptr() as *mut i32;
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_4: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  =   { temporary!(__tmp_4 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_4 ) , RvalueRef ::bind ( key ) , ) }   ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_B_ {
    __empty: EmptyObject,
}
impl std_default_delete_B_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut B) {
        let this = this.as_ptr() as *const std_default_delete_B_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<B>()) > (0_usize), "sizeof(T) > 0");;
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_B_ptr__std_default_delete_B___true_ {
    pub pointer_: *mut B,
}
impl std___unique_ptr_data_B_ptr__std_default_delete_B___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut B) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut B) {
        let this = this.as_ptr() as *mut std___unique_ptr_data_B_ptr__std_default_delete_B___true_;
        let mut deleter: std_default_delete_B_ = <std_default_delete_B_>::default();
        std_default_delete_B_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_B__std_default_delete_B__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut B) {
        std___unique_ptr_data_B_ptr__std_default_delete_B___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_B__std_default_delete_B__ {
    data_: std___unique_ptr_data_B_ptr__std_default_delete_B___true_,
}
impl std_unique_ptr_B__std_default_delete_B__ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<B> {
        let this = this.as_ptr() as *const std_unique_ptr_B__std_default_delete_B__;
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut B {
        let this = this.as_ptr() as *const std_unique_ptr_B__std_default_delete_B__;
        return (*this).data_.pointer_;
    }
}
impl Destructible for std_unique_ptr_B__std_default_delete_B__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_ptr_B__std_default_delete_B__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut B = (*this).data_.pointer_;
                std___unique_ptr_data_B_ptr__std_default_delete_B___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_17(
    __return: *mut std_unique_ptr_B__std_default_delete_B__,
    args: RvalueRef<i32>,
) {
    let args = args.as_ptr() as *mut i32;
    std_unique_ptr_B__std_default_delete_B__::constructor_3_1(__return, {
        let __p: *mut B = Box::leak(Box::new(<B>::zero_init()));
        B::constructor_1(__p, *args);
        __p
    });
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct B {
    pub k: i32,
}
impl B {
    pub unsafe fn constructor_1(this: *mut Self, mut k: i32) {
        (&raw mut (*this).k).write(k);
        libc::printf(c"+B%d ".as_ptr() as *const libc::c_char, k);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<B>>) {
        let o = o.as_ptr() as *const B;
        (&raw mut (*this).k).write((*o).k);
        libc::printf(c"cB%d ".as_ptr() as *const libc::c_char, (*this).k);
    }
}
impl Destructible for B {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut B;
        libc::printf(c"-B%d ".as_ptr() as *const libc::c_char, (*this).k);
    }
}
pub unsafe fn g_18(mut x: i32) -> i32 {
    libc::printf(c"g%d ".as_ptr() as *const libc::c_char, x);
    return x;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct P {
    pub a: i32,
    pub b: *const B,
    pub c: i32,
}
impl P {
    pub unsafe fn constructor_1(this: *mut Self, mut a: i32, b: LvalueRef<Const<B>>, mut c: i32) {
        let b = b.as_ptr() as *const B;
        (&raw mut (*this).a).write(a);
        (&raw mut (*this).b).write(b);
        (&raw mut (*this).c).write(c);
        libc::printf(c"P ".as_ptr() as *const libc::c_char);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct Ag {
    pub a: i32,
    pub b: B,
    pub c: i32,
}
impl Ag {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Ag>>) {
        let _a0 = _a0.as_ptr() as *const Ag;
        (&raw mut (*this).a).write((*_a0).a);
        B::constructor_2(&raw mut (*this).b, LvalueRef::bind(&(*_a0).b));
        (&raw mut (*this).c).write((*_a0).c);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Ag>) {
        let _a0 = _a0.as_ptr() as *mut Ag;
        (&raw mut (*this).a).write((*_a0).a);
        B::constructor_2(&raw mut (*this).b, LvalueRef::bind(&(*_a0).b));
        (&raw mut (*this).c).write((*_a0).c);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct V_int__B__int_ {
    __empty: EmptyObject,
}
impl V_int__B__int_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut t_0: i32,
        t_1: ParameterObject<B>,
        mut t_2: i32,
    ) {
        let t_1 = t_1.as_ptr() as *mut B;
        libc::printf(c"V%d ".as_ptr() as *const libc::c_char, 3 as i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct F {
    __empty: EmptyObject,
}
impl F {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut x: i32,
        b: LvalueRef<Const<B>>,
    ) -> LvalueRef<Const<F>> {
        let this = this.as_ptr() as *const F;
        let b = b.as_ptr() as *const B;
        libc::printf(c"call%d,%d ".as_ptr() as *const libc::c_char, x, (*b).k);
        return LvalueRef::bind(&(*this));
    }
    pub unsafe fn operator_shl(this: LvalueRef<Const<Self>>, b: LvalueRef<Const<B>>) -> F {
        let this = this.as_ptr() as *const F;
        let b = b.as_ptr() as *const B;
        libc::printf(c"<<%d ".as_ptr() as *const libc::c_char, (*b).k);
        return *this;
    }
    pub unsafe fn operator_index(this: LvalueRef<Const<Self>>, b: LvalueRef<Const<B>>) -> i32 {
        let this = this.as_ptr() as *const F;
        let b = b.as_ptr() as *const B;
        libc::printf(c"[%d] ".as_ptr() as *const libc::c_char, (*b).k);
        return (*b).k;
    }
    pub unsafe fn operator_comma(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<B>>) -> F {
        let this = this.as_ptr() as *const F;
        let _a0 = _a0.as_ptr() as *const B;
        libc::printf(c", ".as_ptr() as *const libc::c_char);
        return *this;
    }
}
pub unsafe fn f_19(mut k: i32) -> F {
    libc::printf(c"f%d ".as_ptr() as *const libc::c_char, k);
    return <F>::default();
}
pub unsafe fn fn_20(__return: *mut std_function_int__const_B_ref__int__, mut k: i32) {
    libc::printf(c"fn%d ".as_ptr() as *const libc::c_char, k);
    {
        temporary!(__tmp_5: FnPtr<fn(LvalueRef<Const<B >>,i32 ,) -> i32 > = ZeroInitialization::zero_init());
        std_function_int__const_B_ref__int__::constructor_5_1(
            __return,
            RvalueRef::bind(temporary!(
                __tmp_5 = FnPtr::<fn(LvalueRef<Const<B>>, i32) -> i32>::new(
                    |b: LvalueRef<Const<B>>, mut x: i32| -> i32 {
                        unsafe {
                            let b = b.as_ptr() as *const B;
                            libc::printf(c"lam ".as_ptr() as *const libc::c_char);
                            return ((*b).k) + (x);
                        }
                    }
                )
            )),
        )
    };
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_6: B = ZeroInitialization::zero_init());
        {
            let mut __v: P = ZeroInitialization::zero_init();
            P::constructor_1(
                &raw mut __v,
                g_18(1),
                LvalueRef::bind(temporary!(__tmp_6, B::constructor_1(&raw mut __tmp_6, 2))),
                g_18(3),
            );
        }
    };
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    object!(a, Ag, |a| {
        (&raw mut (*a).a).write(g_18(1));
        B::constructor_1(&raw mut (*a).b, 2);
        (&raw mut (*a).c).write(g_18(3));
    });
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        temporary!(__tmp_7: B = ZeroInitialization::zero_init());
        {
            let mut __v: V_int__B__int_ = ZeroInitialization::zero_init();
            V_int__B__int_::constructor_1(
                &raw mut __v,
                g_18(1),
                ParameterObject::bind(temporary!(__tmp_7, B::constructor_1(&raw mut __tmp_7, 2))),
                g_18(3),
            );
        }
    };
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        temporary!(__tmp_8: F = ZeroInitialization::zero_init());
        temporary!(__tmp_9: B = ZeroInitialization::zero_init());
        temporary!(__tmp_10: B = ZeroInitialization::zero_init());
        {
            let __object = &raw const (*(({
                let __object = &(*(temporary!(__tmp_8 = f_19(1,))));
                let _x: i32 = g_18(2);
                temporary!(__tmp_9, B::constructor_1(&raw mut __tmp_9, 3));
                F::operator_call(LvalueRef::bind(__object), _x, LvalueRef::bind(&mut __tmp_9))
            })
            .as_ptr() as *const F));
            let _x: i32 = g_18(4);
            temporary!(__tmp_10, B::constructor_1(&raw mut __tmp_10, 5));
            F::operator_call(
                LvalueRef::bind(__object),
                _x,
                LvalueRef::bind(&mut __tmp_10),
            )
        }
    };
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        temporary!(__tmp_12: F = ZeroInitialization::zero_init());
        temporary!(__tmp_13: B = ZeroInitialization::zero_init());
        temporary!(__tmp_11: F = ZeroInitialization::zero_init());
        temporary!(__tmp_14: B = ZeroInitialization::zero_init());
        {
            let __object = &(*(temporary!(
                __tmp_11 = {
                    let __object = &(*(temporary!(__tmp_12 = f_19(1,))));
                    temporary!(__tmp_13, B::constructor_1(&raw mut __tmp_13, g_18(2,)));
                    F::operator_shl(LvalueRef::bind(__object), LvalueRef::bind(&mut __tmp_13))
                }
            )));
            temporary!(__tmp_14, B::constructor_1(&raw mut __tmp_14, g_18(3,)));
            F::operator_shl(LvalueRef::bind(__object), LvalueRef::bind(&mut __tmp_14))
        }
    };
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        temporary!(__tmp_15: F = ZeroInitialization::zero_init());
        temporary!(__tmp_16: B = ZeroInitialization::zero_init());
        {
            let __object = &(*(temporary!(__tmp_15 = f_19(1,))));
            temporary!(__tmp_16, B::constructor_1(&raw mut __tmp_16, g_18(2,)));
            F::operator_index(LvalueRef::bind(__object), LvalueRef::bind(&mut __tmp_16))
        }
    };
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        temporary!(__tmp_17: F = ZeroInitialization::zero_init());
        temporary!(__tmp_18: B = ZeroInitialization::zero_init());
        {
            let __object = &(*(temporary!(__tmp_17 = f_19(1,))));
            temporary!(__tmp_18, B::constructor_1(&raw mut __tmp_18, 2));
            F::operator_comma(LvalueRef::bind(__object), LvalueRef::bind(&mut __tmp_18))
        }
    };
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        temporary!(__tmp_19: std_function_int__const_B_ref__int__ = ZeroInitialization::zero_init());
        temporary!(__tmp_20: B = ZeroInitialization::zero_init());
        {
            let __object = &(*(temporary!(__tmp_19, fn_20(&raw mut __tmp_19, 1,))));
            temporary!(__tmp_20, B::constructor_1(&raw mut __tmp_20, 2));
            std_function_int__const_B_ref__int__::operator_call(
                LvalueRef::bind(__object),
                LvalueRef::bind(&mut __tmp_20),
                g_18(3),
            )
        }
    };
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    object!(
        m,
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1()
    );
    {
        temporary!(__tmp_21: i32 = ZeroInitialization::zero_init());
        ( * ((  { let __object = &raw mut m ; temporary!(__tmp_21 = g_18 ( 2 , ) ); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_5 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_21 ) , ) }   ).as_ptr() as *mut i32 ) ) = g_18 ( 1 , )
    };
    {
        temporary!(__tmp_22: i32 = ZeroInitialization::zero_init());
        ( * ((  { let __object = &raw mut m ; temporary!(__tmp_22 = g_18 ( 4 , ) ); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_5 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_22 ) , ) }   ).as_ptr() as *mut i32 ) ) += g_18 ( 3 , )
    };
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    object!(v, CxxVector<i32>, |v| Constructor::construct(v, (3_usize,)));
    let mut i: i32 = 0;
    (*(v).element(i as usize)) = i.postfix_inc();
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        *(v).element(0_usize),
        *(v).element(1_usize),
        i,
    );
    i = 0;
    (*(v).element(i.postfix_inc() as usize)) += i;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        *(v).element(0_usize),
        i,
    );
    let mut arr: [i32; 3] = [0_i32; 3];
    i = 0;
    arr[(i) as usize] = *i.prefix_inc();
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        arr[(0) as usize],
        arr[(1) as usize],
        i,
    );
    arr[(g_18(2)) as usize] = g_18(7);
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, arr[(2) as usize]);
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"but I have heard it works even if you don\'t believe in it".as_ptr(),
        (0..)
            .take_while(|&i| {
                *(c"but I have heard it works even if you don\'t believe in it".as_ptr()).add(i)
                    != 0
            })
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    {
        let _self_: *mut Vec<libc::c_char> = ({
            let _self_: *mut Vec<libc::c_char> =
                (basic_string_replace_21(LvalueRef::bind(&mut s), 0_usize, 4_usize, c"".as_ptr()))
                    .as_ptr() as *mut Vec<libc::c_char>;
            let _pos: usize = (s).find_chars(
                ::std::slice::from_raw_parts(c"even".as_ptr(), libc::strlen(c"even".as_ptr())),
                0_usize,
            );
            basic_string_replace_21(LvalueRef::bind(_self_), _pos, 4_usize, c"only".as_ptr())
        })
        .as_ptr() as *mut Vec<libc::c_char>;
        let _pos: usize = (s).find_chars(
            ::std::slice::from_raw_parts(c" don\'t".as_ptr(), libc::strlen(c" don\'t".as_ptr())),
            0_usize,
        );
        basic_string_replace_21(LvalueRef::bind(_self_), _pos, 6_usize, c"".as_ptr())
    };
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, (s).as_ptr());
    object!(p, std_unique_ptr_B__std_default_delete_B__, |p| {
        temporary!(__tmp_23: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_23 = 1);
            make_unique_17(p, RvalueRef::bind(&mut __tmp_23))
        }
    });
    (*((std_unique_ptr_B__std_default_delete_B__::operator_deref(LvalueRef::bind(&raw const p)))
        .as_ptr() as *mut B))
        .k = g_18(8);
    let mut q: i32 = {
        g_18(1);
        g_18(2)
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*std_unique_ptr_B__std_default_delete_B__::operator_arrow(LvalueRef::bind(&raw const p)))
            .k,
        q,
    );
    let mut arrp: *mut B = libcc2rs::leak_array(Box::leak(Box::new({
        let mut __v: [B; 2] = ZeroInitialization::zero_init();
        {
            B::constructor_1(&raw mut (*&raw mut __v)[0], g_18(1));
            B::constructor_1(&raw mut (*&raw mut __v)[1], g_18(2));
        };
        __v
    })));
    {
        let __p = arrp;
        if !__p.is_null() {
            let __n = libcc2rs::take_array_length(__p);
            for __i in (0..__n).rev() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(__i)));
            }
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(__p, __n)))
        }
    };
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    let mut w: i32 = 1;
    w = (w.postfix_inc()) + (1);
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, w);
    0
}
pub unsafe fn allocator_allocate_22(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_23(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_24(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_i32);
        __p
    };
}
pub unsafe fn allocator_destroy_25(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn type_info_of_0(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_26 = *std::cell::LazyCell::force_mut(&mut *&raw mut first_27);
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut first_27)) = {
        let __p: *mut Node_26 = Box::leak(Box::new(<Node_26>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write(*std::cell::LazyCell::force_mut(&mut *&raw mut first_27));
        };
        __p
    };
    return LvalueRef::bind(&(*(*std::cell::LazyCell::force_mut(&mut *&raw mut first_27))).info);
}
pub unsafe fn basic_string_replace_21(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut pos: usize,
    mut count: usize,
    mut chars: *const libc::c_char,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let mut copy: Vec<libc::c_char> = std::slice::from_raw_parts(
        chars,
        (0..).take_while(|&i| *(chars).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_copy = DestroyGuard::new(&raw mut copy);
    return LvalueRef::bind({
        let mut __tmp_24 = { ((copy).as_mut_ptr()).cast_const() };
        {
            let __s = ::std::slice::from_raw_parts(__tmp_24, (copy).len() - 1).to_vec();
            (*self_).replace_chars(pos, count, &__s);
            &raw mut (*self_)
        }
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_26 {
    pub info: std_type_info,
    pub next: *mut Node_26,
}
static mut first_27: std::cell::LazyCell<*mut Node_26> =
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
impl CopyAssignable for std_function_int__const_B_ref__int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_int__const_B_ref__int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_int__const_B_ref__int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_int__const_B_ref__int__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_B__std_default_delete_B__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_B__std_default_delete_B__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
