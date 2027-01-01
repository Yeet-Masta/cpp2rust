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
            std_function_int__int__::make_17_class__lambda_at_order_of_callees_cpp_40_31_(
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
    unsafe fn make_17_class__lambda_at_order_of_callees_cpp_40_31_(
        f: RvalueRef<FnPtr<fn(i32) -> i32>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let f = f.as_ptr() as *mut FnPtr<fn(i32) -> i32>;
        {}
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_::constructor_2(__p, RvalueRef::bind(f )) ;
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
pub struct std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_ {
    pub __base: std___cpp2rust_callable_base_int__int_,
    f_: FnPtr<fn(i32) -> i32>,
}
impl std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_,
            >(c"St19__cpp2rust_callableIZ4mainE3$_0iJiEE"),
            __cast: |__this, __type| unsafe {
                let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_  ;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_,
                    >()
                {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_  ;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_  ;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| unsafe {
                std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_::call(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_  , std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_  ), __a0,)
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_::clone(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_int__int_  , std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_, __base) as *const std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_  ), )
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_::type_(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_int__int_  , std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_, __base) as *const std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_  ), )
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_>,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_  , __base) as *mut std___cpp2rust_callable_base_int__int_  ), __a0,)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_>,
        >,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr()
                as *const std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_,
            __base
        )
            as *const std___cpp2rust_callable_base_int__int_))
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr()
                as *const std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_,
            __base
        )
            as *const std___cpp2rust_callable_base_int__int_))
    }
}
impl std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_>,
    ) {
        let __p = this.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>) {
        let f = f.as_ptr() as *const FnPtr<fn(i32) -> i32>;
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).copy_from());
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_ptr() as *mut FnPtr<fn(i32) -> i32>;
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).move_from());
    }
    pub unsafe fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = this.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_;
        {
            return (*this).f_.call(args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let this = this.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_;
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_;
        return LvalueRef::bind(
            (type_info_of_0(c"Z4mainE3$_0".as_ptr())).as_ptr() as *const std_type_info
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_>,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_;
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_;
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
    }
}
pub static mut in_place_index_1: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub unsafe fn f_2(mut i: i32) -> i32 {
    libc::printf(c"f%d ".as_ptr() as *const libc::c_char, i);
    return i;
}
pub unsafe fn add_3(mut a: i32, mut b: i32) -> i32 {
    return (a) + (b);
}
pub unsafe fn addr_4(a: LvalueRef<Const<i32>>, b: RvalueRef<i32>) -> i32 {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *mut i32;
    return (*a) - (*b);
}
pub unsafe fn get_5(mut i: i32) -> Option<unsafe fn(i32, i32) -> i32> {
    f_2(i);
    return Some(add_3 as unsafe fn(i32, i32) -> i32);
}
pub unsafe fn getr_6(
    mut i: i32,
) -> Option<unsafe fn(LvalueRef<Const<i32>>, RvalueRef<i32>) -> i32> {
    f_2(i);
    return Some(addr_4 as unsafe fn(LvalueRef<Const<i32>>, RvalueRef<i32>) -> i32);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Fn_ {
    __empty: EmptyObject,
}
impl Fn_ {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32) {
        f_2(i);
    }
    pub unsafe fn operator_call(this: LvalueRef<Self>, mut a: i32, mut b: i32) -> i32 {
        let this = this.as_ptr() as *mut Fn_;
        return (a) * (b);
    }
}
pub static mut table_7: std::cell::LazyCell<[Option<unsafe fn(i32, i32) -> i32>; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            Some(add_3 as unsafe fn(i32, i32) -> i32),
            Some(add_3 as unsafe fn(i32, i32) -> i32),
        ]
    });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, {
        let __callee = get_5(1);
        let _arg0: i32 = f_2(2);
        let _arg1: i32 = f_2(3);
        __callee.unwrap()(_arg0, _arg1)
    });
    {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        libc::printf(c"%d\n".as_ptr() as *const libc::c_char, {
            let __callee = getr_6(1);
            temporary!(__tmp_0 = f_2(2,));
            temporary!(__tmp_1 = f_2(3,));
            __callee.unwrap()(LvalueRef::bind(&mut __tmp_0), RvalueRef::bind(&mut __tmp_1))
        })
    };
    {
        temporary!(__tmp_2: Fn_ = ZeroInitialization::zero_init());
        libc::printf(c"%d\n".as_ptr() as *const libc::c_char, {
            let __object = &mut (*(temporary!(__tmp_2, Fn_::constructor_1(&raw mut __tmp_2, 1))));
            let _a: i32 = f_2(2);
            let _b: i32 = f_2(3);
            Fn_::operator_call(LvalueRef::bind(__object), _a, _b)
        })
    };
    let mut i: i32 = 0;
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, {
        let __callee =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut table_7))[(i.postfix_inc()) as usize];
        let _arg0: i32 = i;
        let _arg1: i32 = i.postfix_inc();
        __callee.unwrap()(_arg0, _arg1)
    });
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, {
        let __callee = get_5(4);
        let _arg0: i32 = f_2(5);
        let _arg1: i32 = f_2(6);
        __callee.unwrap()(_arg0, _arg1)
    });
    let mut l: FnPtr<fn(i32) -> FnPtr<fn(i32) -> i32>> =
        FnPtr::<fn(i32) -> FnPtr<fn(i32) -> i32>>::new(|mut x: i32| -> FnPtr<fn(i32) -> i32> {
            unsafe {
                f_2(x);
                return lambda!(
                    {
                        let x: i32 = x;
                    },
                    |mut y: i32| -> i32 {
                        return (x) + (y);
                    }
                );
            }
        });
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        l.call(7).call(f_2(8)),
    );
    object!(g, std_function_int__int__, |g| {
        temporary!(__tmp_3: FnPtr<fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());
        std_function_int__int__::constructor_5_1(
            g,
            RvalueRef::bind(temporary!(
                __tmp_3 = FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
                    unsafe {
                        return x;
                    }
                })
            )),
        )
    });
    let mut gg: FnPtr<fn(i32) -> LvalueRef<std_function_int__int__>> = lambda!(
        {
            let g: *mut std_function_int__int__ = &mut g;
        },
        |mut x: i32| -> LvalueRef<std_function_int__int__> {
            f_2(x);
            return LvalueRef::bind(g);
        }
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        std_function_int__int__::operator_call(
            LvalueRef::bind(&raw const (*((gg.call(9)).as_ptr() as *mut std_function_int__int__))),
            f_2(10),
        ),
    );
    0
}
pub unsafe fn type_info_of_0(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_8 = *std::cell::LazyCell::force_mut(&mut *&raw mut first_9);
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut first_9)) = {
        let __p: *mut Node_8 = Box::leak(Box::new(<Node_8>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write(*std::cell::LazyCell::force_mut(&mut *&raw mut first_9));
        };
        __p
    };
    return LvalueRef::bind(&(*(*std::cell::LazyCell::force_mut(&mut *&raw mut first_9))).info);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_8 {
    pub info: std_type_info,
    pub next: *mut Node_8,
}
static mut first_9: std::cell::LazyCell<*mut Node_8> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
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
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_1);
    std::cell::LazyCell::force(&*&raw const table_7);
}
