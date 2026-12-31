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
pub struct std_plus_int_ {
    __empty: u8,
}
impl std_plus_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_plus_int_);
        let a = (a.as_ptr() as *const i32);
        let b = (b.as_ptr() as *const i32);
        return ((*a) + (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_greater_int_ {
    __empty: u8,
}
impl std_greater_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_greater_int_);
        let a = (a.as_ptr() as *const i32);
        let b = (b.as_ptr() as *const i32);
        return ((*a) > (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_void_ {
    __empty: u8,
}
impl std_less_void_ {
    pub unsafe fn operator_call_1_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i32>,
        b: LvalueRef<i32>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_void_);
        let a = (a.as_ptr() as *mut i32);
        let b = (b.as_ptr() as *mut i32);
        return ((*a) < (*b));
    }
    pub unsafe fn operator_call_1_int_ref_const_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i32>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_void_);
        let a = (a.as_ptr() as *mut i32);
        let b = (b.as_ptr() as *const i32);
        return ((*a) < (*b));
    }
    pub unsafe fn operator_call_1_const_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<i32>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_void_);
        let a = (a.as_ptr() as *const i32);
        let b = (b.as_ptr() as *mut i32);
        return ((*a) < (*b));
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
impl std_function_int__int__ {
    pub unsafe fn constructor_5_1(this: *mut Self, f: LvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
        (&raw mut (*this).callable_).write(
            std_function_int__int__::make_17_class__lambda_at_std_function_cpp_21_14__ref(
                LvalueRef::bind(f),
            ),
        );
    }
}
impl std_function_int__int__ {
    pub unsafe fn constructor_5_2(this: *mut Self, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
        (&raw mut (*this).callable_).write(
            std_function_int__int__::make_17_class__lambda_at_std_function_cpp_23_34_(
                RvalueRef::bind(f),
            ),
        );
    }
}
impl std_function_int__int__ {
    pub unsafe fn constructor_5_3(this: *mut Self, f: Option<unsafe fn(i32) -> i32>) {
        (&raw mut (*this).callable_).write(std_function_int__int__::make_17_int__ref__int_(f));
    }
}
impl std_function_int__int__ {
    pub unsafe fn constructor_5_4(this: *mut Self, f: RvalueRef<Add>) {
        let f = (f.as_ptr() as *mut Add);
        (&raw mut (*this).callable_).write(std_function_int__int__::make_17_struct_Add(
            RvalueRef::bind(f),
        ));
    }
}
impl std_function_int__int__ {
    pub unsafe fn constructor_5_5(this: *mut Self, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
        (&raw mut (*this).callable_).write(
            std_function_int__int__::make_17_class__lambda_at_std_function_cpp_28_42_(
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
    pub unsafe fn constructor_3(this: *mut Self, other: LvalueRef<Const<std_function_int__int__>>) {
        let other = (other.as_ptr() as *const std_function_int__int__);
        (&raw mut (*this).callable_).write(std::ptr::null_mut());
        if !(((*other).callable_).is_null()) {
            (*this).callable_ = std___cpp2rust_callable_base_int__int_::clone_virtual(
                LvalueRef::bind(&raw const (*((*other).callable_).cast_const())),
            );
        }
    }
    pub unsafe fn constructor_4(this: *mut Self, other: RvalueRef<std_function_int__int__>) {
        let other = (other.as_ptr() as *mut std_function_int__int__);
        (&raw mut (*this).callable_).write((*other).callable_);
        (*other).callable_ = std::ptr::null_mut();
    }
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut args: i32) -> i32 {
        let this = (this.as_ptr() as *const std_function_int__int__);
        if ((*this).callable_).is_null() {
            std::process::abort();
        }
        return std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind(&raw mut (*(*this).callable_)),
            args,
        );
    }
    unsafe fn make_17_class__lambda_at_std_function_cpp_21_14__ref(
        f: LvalueRef<FnPtr<fn(i32) -> i32>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
        {}
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_::constructor_1(__p, LvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_);
    }
    unsafe fn make_17_class__lambda_at_std_function_cpp_23_34_(
        f: RvalueRef<FnPtr<fn(i32) -> i32>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
        {}
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_);
    }
    unsafe fn make_17_int__ref__int_(
        f: Option<unsafe fn(i32) -> i32>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        {}
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_int__ptr__int___int__int_ = Box::leak(
                    Box::new(<std___cpp2rust_callable_int__ptr__int___int__int_>::zero_init()),
                );
                {
                    temporary!(__tmp_0: Option<unsafe fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());
                    std___cpp2rust_callable_int__ptr__int___int__int_::constructor_2(
                        __p,
                        RvalueRef::bind(temporary!(__tmp_0 = f)),
                    )
                };
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_);
    }
    unsafe fn make_17_struct_Add(f: RvalueRef<Add>) -> *mut std___cpp2rust_callable_base_int__int_ {
        let f = (f.as_ptr() as *mut Add);
        {}
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_Add__int__int_ = Box::leak(Box::new(
                    <std___cpp2rust_callable_Add__int__int_>::zero_init(),
                ));
                std___cpp2rust_callable_Add__int__int_::constructor_2(__p, RvalueRef::bind(f));
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_);
    }
    unsafe fn make_17_class__lambda_at_std_function_cpp_28_42_(
        f: RvalueRef<FnPtr<fn(i32) -> i32>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
        {}
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_);
    }
}
impl Destructible for std_function_int__int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_function_int__int__);
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_callable_base_int__int_);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_void__const_std_basic_string_char__ref__ {
    callable_: *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_,
}
impl std_function_void__const_std_basic_string_char__ref__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: LvalueRef<Const<std_function_void__const_std_basic_string_char__ref__>>,
    ) {
        let other =
            (other.as_ptr() as *const std_function_void__const_std_basic_string_char__ref__);
        (&raw mut (*this).callable_).write(std::ptr::null_mut());
        if !(((*other).callable_).is_null()) {
            (*this).callable_ =
                std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_::clone_virtual(
                    LvalueRef::bind(&raw const (*((*other).callable_).cast_const())),
                );
        }
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: RvalueRef<std_function_void__const_std_basic_string_char__ref__>,
    ) {
        let other = (other.as_ptr() as *mut std_function_void__const_std_basic_string_char__ref__);
        (&raw mut (*this).callable_).write((*other).callable_);
        (*other).callable_ = std::ptr::null_mut();
    }
    pub unsafe fn operator_assign_9(
        this: LvalueRef<Self>,
        mut _a0: *mut ::libc::c_void,
    ) -> LvalueRef<std_function_void__const_std_basic_string_char__ref__> {
        let this = (this.as_ptr() as *mut std_function_void__const_std_basic_string_char__ref__);
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = (__p
                    as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
        (*this).callable_ = std::ptr::null_mut();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_function_void__const_std_basic_string_char__ref__);
        return !(((*this).callable_).is_null());
    }
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        args: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let this = (this.as_ptr() as *const std_function_void__const_std_basic_string_char__ref__);
        let args = (args.as_ptr() as *const Vec<libc::c_char>);
        if ((*this).callable_).is_null() {
            std::process::abort();
        }
        std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_::call_virtual(
            LvalueRef::bind(&raw mut (*(*this).callable_)),
            LvalueRef::bind(args),
        );
        return;
    }
    pub unsafe fn operator_assign_10_class__lambda_at_std_function_cpp_35_10__0(
        this: LvalueRef<Self>,
        f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>)>>,
    ) -> LvalueRef<std_function_void__const_std_basic_string_char__ref__> {
        let this = (this.as_ptr() as *mut std_function_void__const_std_basic_string_char__ref__);
        let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>)>);
        let mut callable : *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ = std_function_void__const_std_basic_string_char__ref__::make_17_class__lambda_at_std_function_cpp_35_10_ ( RvalueRef ::bind ( f ) , ) ;
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = (__p
                    as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
        (*this).callable_ = callable;
        return LvalueRef::bind(&mut (*this));
    }
    unsafe fn make_17_class__lambda_at_std_function_cpp_35_10_(
        f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>)>>,
    ) -> *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ {
        let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>)>);
        {}
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        )
            as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_);
    }
}
impl Destructible for std_function_void__const_std_basic_string_char__ref__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_function_void__const_std_basic_string_char__ref__);
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = (__p
                    as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
impl CopyAssignable for std_function_void__const_std_basic_string_char__ref__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_function_void__const_std_basic_string_char__ref__>>,
    ) -> LvalueRef<std_function_void__const_std_basic_string_char__ref__> {
        let this = (this.as_ptr() as *mut std_function_void__const_std_basic_string_char__ref__);
        let other =
            (other.as_ptr() as *const std_function_void__const_std_basic_string_char__ref__);
        if (((this).cast_const()) != (other)) {
            {
                let __p = (*this).callable_;
                if !__p.is_null() {
                    let __p = (__p as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ );
                    let __f = (*__p).__vptr.get().__delete;
                    __f(__p);
                }
            };
            (*this).callable_ = std::ptr::null_mut();
            if !(((*other).callable_).is_null()) {
                ( * this ) . callable_ = std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_::clone_virtual ( LvalueRef::bind(&raw const ( * ( ( * other ) . callable_ ) .cast_const() ) ) , ) ;
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_function_void__const_std_basic_string_char__ref__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_function_void__const_std_basic_string_char__ref__>,
    ) -> LvalueRef<std_function_void__const_std_basic_string_char__ref__> {
        let this = (this.as_ptr() as *mut std_function_void__const_std_basic_string_char__ref__);
        let other = (other.as_ptr() as *mut std_function_void__const_std_basic_string_char__ref__);
        if ((this) != (other)) {
            {
                let __p = (*this).callable_;
                if !__p.is_null() {
                    let __p = (__p as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ );
                    let __f = (*__p).__vptr.get().__delete;
                    __f(__p);
                }
            };
            (*this).callable_ = (*other).callable_;
            (*other).callable_ = std::ptr::null_mut();
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_function_void__const_std_basic_string_char__ref__ {
    fn default() -> Self {
        unsafe {
            std_function_void__const_std_basic_string_char__ref__ {
                callable_: std::ptr::null_mut(),
            }
        }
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
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__int_>() {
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
impl Polymorphic for std___cpp2rust_callable_base_int__int_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable_base_int__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_int__int_) {
        let __p = (__p as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__int_>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_);
        let __p = (__p as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable_base_int__int_);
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
        let this = (this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref__VTable>,
}
pub struct std___cpp2rust_callable_base_void__const_std_basic_string_char__ref__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_,
        ::std::any::TypeId,
    ) -> *mut (),
    pub __delete:
        unsafe fn(*mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_),
    pub __destroy:
        unsafe fn(*mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_),
    pub call: unsafe fn(
        LvalueRef<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>,
        LvalueRef<Const<Vec<libc::c_char>>>,
    ),
    pub clone:
        unsafe fn(
            LvalueRef<Const<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>>,
        )
            -> *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__const_std_basic_string_char__ref__VTable = std___cpp2rust_callable_base_void__const_std_basic_string_char__ref__VTable {__type: TypeInfo::of::<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>(c"St24__cpp2rust_callable_baseIvJRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEEE"),__cast: |__this, __type| unsafe { let __p = __this; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |_| pure_virtual_call(),__destroy: |_| pure_virtual_call(),call: |__this, __a0,| pure_virtual_call(),clone: |__this, | pure_virtual_call(),type_: |__this, | pure_virtual_call(),};
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>,
        __a0: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let __f = (*(this.as_ptr()
            as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_))
            .__vptr
            .get()
            .call;
        __f(this, __a0)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>,
        >,
    ) -> *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ {
        let __f = (*(this.as_ptr()
            as *const std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr()
            as *const std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p =
            (__p as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_,
    ) {
        let __p =
            (__p as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>,
    ) {
        let __p = (this.as_ptr()
            as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_);
        let __p =
            (__p as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_::__VTABLE_0,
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
pub struct std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_ {
    pub __base: std___cpp2rust_callable_base_int__int_,
    f_: FnPtr<fn(i32) -> i32>,
}
impl std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_,
            >(c"St19__cpp2rust_callableIZ4mainE3$_0iJiEE"),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_);
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_,
                    >()
                {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__int_>() {
                    return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_)
                        .cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| unsafe {
                std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_ ), std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_ )), __a0,)
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_int__int_ ), std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_, __base) as *const std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_ )), )
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_int__int_ ), std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_, __base) as *const std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_ )), )
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_>,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_ ), __base) as *mut std___cpp2rust_callable_base_int__int_ )), __a0,)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_>,
        >,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_ ), __base) as *const std___cpp2rust_callable_base_int__int_ )), )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_ ), __base) as *const std___cpp2rust_callable_base_int__int_ )), )
    }
}
impl Upcast<std___cpp2rust_callable_base_int__int_>
    for std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_)
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_>
    for std___cpp2rust_callable_base_int__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_callable_base_int__int_,
    ) -> *mut std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_,
            __base
        ) as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_)
    }
}
impl Polymorphic for std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_>,
    ) {
        let __p = (this.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>) {
        let f = (f.as_ptr() as *const FnPtr<fn(i32) -> i32>);
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).copy_from());
    }
    pub unsafe fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_);
        {
            return (*this).f_.call(args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let this = (this.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_);
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_);
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_);
        return LvalueRef::bind(
            ((type_info_of_0(c"Z4mainE3$_0".as_ptr())).as_ptr() as *const std_type_info),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_);
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_);
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_ {
    pub __base: std___cpp2rust_callable_base_int__int_,
    f_: FnPtr<fn(i32) -> i32>,
}
impl std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_,
            >(c"St19__cpp2rust_callableIZ4mainE3$_0iJiEE"),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_);
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_,
                    >()
                {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__int_>() {
                    return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_)
                        .cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| unsafe {
                std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_ ), std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_ )), __a0,)
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_int__int_ ), std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_, __base) as *const std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_ )), )
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_int__int_ ), std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_, __base) as *const std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_ )), )
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_>,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_ ), __base) as *mut std___cpp2rust_callable_base_int__int_ )), __a0,)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_>,
        >,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_ ), __base) as *const std___cpp2rust_callable_base_int__int_ )), )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_ ), __base) as *const std___cpp2rust_callable_base_int__int_ )), )
    }
}
impl Upcast<std___cpp2rust_callable_base_int__int_>
    for std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_)
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_>
    for std___cpp2rust_callable_base_int__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_callable_base_int__int_,
    ) -> *mut std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_,
            __base
        ) as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_)
    }
}
impl Polymorphic for std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_>,
    ) {
        let __p = (this.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>) {
        let f = (f.as_ptr() as *const FnPtr<fn(i32) -> i32>);
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).copy_from());
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).move_from());
    }
    pub unsafe fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_);
        {
            return (*this).f_.call(args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let this = (this.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_);
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_);
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_);
        return LvalueRef::bind(
            ((type_info_of_0(c"Z4mainE3$_0".as_ptr())).as_ptr() as *const std_type_info),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_);
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_);
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_callable_int__ptr__int___int__int_ {
    pub __base: std___cpp2rust_callable_base_int__int_,
    f_: Option<unsafe fn(i32) -> i32>,
}
impl std___cpp2rust_callable_int__ptr__int___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_int__ptr__int___int__int_>(
                c"St19__cpp2rust_callableIPFiiEiJiEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_callable_int__ptr__int___int__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_int__ptr__int___int__int_);
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_callable_int__ptr__int___int__int_>()
                {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__int_>() {
                    return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_)
                        .cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_callable_int__ptr__int___int__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_int__ptr__int___int__int_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_callable_int__ptr__int___int__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_int__ptr__int___int__int_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| unsafe {
                std___cpp2rust_callable_int__ptr__int___int__int_::call(
                    LvalueRef::bind(
                        (derived_ptr!(
                            (__this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_),
                            std___cpp2rust_callable_int__ptr__int___int__int_,
                            __base
                        )
                            as *mut std___cpp2rust_callable_int__ptr__int___int__int_),
                    ),
                    __a0,
                )
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable_int__ptr__int___int__int_::clone(LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const std___cpp2rust_callable_base_int__int_),
                        std___cpp2rust_callable_int__ptr__int___int__int_,
                        __base
                    )
                        as *const std___cpp2rust_callable_int__ptr__int___int__int_),
                ))
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable_int__ptr__int___int__int_::type_(LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const std___cpp2rust_callable_base_int__int_),
                        std___cpp2rust_callable_int__ptr__int___int__int_,
                        __base
                    )
                        as *const std___cpp2rust_callable_int__ptr__int___int__int_),
                ))
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_int__ptr__int___int__int_>,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *mut std___cpp2rust_callable_int__ptr__int___int__int_),
                    __base
                ) as *mut std___cpp2rust_callable_base_int__int_),
            ),
            __a0,
        )
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_int__ptr__int___int__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *const std___cpp2rust_callable_int__ptr__int___int__int_),
                __base
            ) as *const std___cpp2rust_callable_base_int__int_),
        ))
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_int__ptr__int___int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *const std___cpp2rust_callable_int__ptr__int___int__int_),
                __base
            ) as *const std___cpp2rust_callable_base_int__int_),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_int__int_>
    for std___cpp2rust_callable_int__ptr__int___int__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_callable_int__ptr__int___int__int_,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_)
    }
}
impl Downcast<std___cpp2rust_callable_int__ptr__int___int__int_>
    for std___cpp2rust_callable_base_int__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_callable_base_int__int_,
    ) -> *mut std___cpp2rust_callable_int__ptr__int___int__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_callable_int__ptr__int___int__int_,
            __base
        ) as *mut std___cpp2rust_callable_int__ptr__int___int__int_)
    }
}
impl Polymorphic for std___cpp2rust_callable_int__ptr__int___int__int_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable_int__ptr__int___int__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable_int__ptr__int___int__int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_int__ptr__int___int__int_) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int__ptr__int___int__int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_int__ptr__int___int__int_>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable_int__ptr__int___int__int_);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int__ptr__int___int__int_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        f: LvalueRef<Const<Option<unsafe fn(i32) -> i32>>>,
    ) {
        let f = (f.as_ptr() as *const Option<unsafe fn(i32) -> i32>);
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__int___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f));
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<Option<unsafe fn(i32) -> i32>>) {
        let f = (f.as_ptr() as *mut Option<unsafe fn(i32) -> i32>);
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__int___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f));
    }
    pub unsafe fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable_int__ptr__int___int__int_);
        {
            return ((*this).f_).unwrap()(args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let this = (this.as_ptr() as *const std___cpp2rust_callable_int__ptr__int___int__int_);
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_int__ptr__int___int__int_ = Box::leak(
                    Box::new(<std___cpp2rust_callable_int__ptr__int___int__int_>::zero_init()),
                );
                std___cpp2rust_callable_int__ptr__int___int__int_::constructor_1(
                    __p,
                    LvalueRef::bind(&((*this).f_)),
                );
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_);
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = (this.as_ptr() as *const std___cpp2rust_callable_int__ptr__int___int__int_);
        return LvalueRef::bind(
            ((type_info_of_0(c"PFiiE".as_ptr())).as_ptr() as *const std_type_info),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_int__ptr__int___int__int_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable_int__ptr__int___int__int_);
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__int___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write(((*_a0).f_));
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_callable_int__ptr__int___int__int_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_callable_int__ptr__int___int__int_);
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__int___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write(((*_a0).f_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_callable_Add__int__int_ {
    pub __base: std___cpp2rust_callable_base_int__int_,
    f_: Add,
}
impl std___cpp2rust_callable_Add__int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_Add__int__int_>(
                c"St19__cpp2rust_callableI3AddiJiEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(__this, std___cpp2rust_callable_Add__int__int_, __base)
                    as *mut std___cpp2rust_callable_Add__int__int_);
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_Add__int__int_>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__int_>() {
                    return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_)
                        .cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = (derived_ptr!(__this, std___cpp2rust_callable_Add__int__int_, __base)
                    as *mut std___cpp2rust_callable_Add__int__int_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = (derived_ptr!(__this, std___cpp2rust_callable_Add__int__int_, __base)
                    as *mut std___cpp2rust_callable_Add__int__int_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| unsafe {
                std___cpp2rust_callable_Add__int__int_::call(
                    LvalueRef::bind(
                        (derived_ptr!(
                            (__this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_),
                            std___cpp2rust_callable_Add__int__int_,
                            __base
                        ) as *mut std___cpp2rust_callable_Add__int__int_),
                    ),
                    __a0,
                )
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable_Add__int__int_::clone(LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const std___cpp2rust_callable_base_int__int_),
                        std___cpp2rust_callable_Add__int__int_,
                        __base
                    ) as *const std___cpp2rust_callable_Add__int__int_),
                ))
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable_Add__int__int_::type_(LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const std___cpp2rust_callable_base_int__int_),
                        std___cpp2rust_callable_Add__int__int_,
                        __base
                    ) as *const std___cpp2rust_callable_Add__int__int_),
                ))
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_Add__int__int_>,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *mut std___cpp2rust_callable_Add__int__int_),
                    __base
                ) as *mut std___cpp2rust_callable_base_int__int_),
            ),
            __a0,
        )
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_Add__int__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *const std___cpp2rust_callable_Add__int__int_),
                __base
            ) as *const std___cpp2rust_callable_base_int__int_),
        ))
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_Add__int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *const std___cpp2rust_callable_Add__int__int_),
                __base
            ) as *const std___cpp2rust_callable_base_int__int_),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_int__int_> for std___cpp2rust_callable_Add__int__int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_callable_Add__int__int_,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_)
    }
}
impl Downcast<std___cpp2rust_callable_Add__int__int_> for std___cpp2rust_callable_base_int__int_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_callable_base_int__int_,
    ) -> *mut std___cpp2rust_callable_Add__int__int_ {
        (derived_ptr!(__p, std___cpp2rust_callable_Add__int__int_, __base)
            as *mut std___cpp2rust_callable_Add__int__int_)
    }
}
impl Polymorphic for std___cpp2rust_callable_Add__int__int_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable_Add__int__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable_Add__int__int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_Add__int__int_) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_Add__int__int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_Add__int__int_>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable_Add__int__int_);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_Add__int__int_ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<Add>>) {
        let f = (f.as_ptr() as *const Add);
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_Add__int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f));
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<Add>) {
        let f = (f.as_ptr() as *mut Add);
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_Add__int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f));
    }
    pub unsafe fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable_Add__int__int_);
        {
            return Add::operator_call(LvalueRef::bind(&raw const (*this).f_), args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let this = (this.as_ptr() as *const std___cpp2rust_callable_Add__int__int_);
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_Add__int__int_ = Box::leak(Box::new(
                    <std___cpp2rust_callable_Add__int__int_>::zero_init(),
                ));
                std___cpp2rust_callable_Add__int__int_::constructor_1(
                    __p,
                    LvalueRef::bind(&(*this).f_),
                );
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_);
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = (this.as_ptr() as *const std___cpp2rust_callable_Add__int__int_);
        return LvalueRef::bind(
            ((type_info_of_0(c"3Add".as_ptr())).as_ptr() as *const std_type_info),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_Add__int__int_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable_Add__int__int_);
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_Add__int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_callable_Add__int__int_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_callable_Add__int__int_);
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_Add__int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_ {
    pub __base: std___cpp2rust_callable_base_int__int_,
    f_: FnPtr<fn(i32) -> i32>,
}
impl std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_,
            >(c"St19__cpp2rust_callableIZ4mainE3$_0iJiEE"),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_);
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_,
                    >()
                {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__int_>() {
                    return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_)
                        .cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| unsafe {
                std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_ ), std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_ )), __a0,)
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_int__int_ ), std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_, __base) as *const std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_ )), )
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_int__int_ ), std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_, __base) as *const std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_ )), )
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_>,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_ ), __base) as *mut std___cpp2rust_callable_base_int__int_ )), __a0,)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_>,
        >,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_ ), __base) as *const std___cpp2rust_callable_base_int__int_ )), )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_ ), __base) as *const std___cpp2rust_callable_base_int__int_ )), )
    }
}
impl Upcast<std___cpp2rust_callable_base_int__int_>
    for std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_)
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_>
    for std___cpp2rust_callable_base_int__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_callable_base_int__int_,
    ) -> *mut std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_,
            __base
        ) as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_)
    }
}
impl Polymorphic for std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_>,
    ) {
        let __p = (this.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>) {
        let f = (f.as_ptr() as *const FnPtr<fn(i32) -> i32>);
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).copy_from());
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).move_from());
    }
    pub unsafe fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_);
        {
            return (*this).f_.call(args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let this = (this.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_);
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_);
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_);
        return LvalueRef::bind(
            ((type_info_of_0(c"Z4mainE3$_0".as_ptr())).as_ptr() as *const std_type_info),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_);
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_);
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_
{
    pub __base: std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_,
    f_: FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>)>,
}
impl std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ { const __VTABLE_0: std___cpp2rust_callable_base_void__const_std_basic_string_char__ref__VTable = std___cpp2rust_callable_base_void__const_std_basic_string_char__ref__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_>(c"St19__cpp2rust_callableIZ4mainE3$_0vJRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_, __base) as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_, __base) as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_, __base) as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,| unsafe { std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ ), std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_, __base) as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ )), __a0,) },clone: |__this, | unsafe { std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ ), std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_, __base) as *const std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ )), ) },type_: |__this, | unsafe { std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ ), std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_, __base) as *const std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ )), ) },}; pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_>, __a0: LvalueRef<Const<Vec<libc::c_char> >>,) { std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ ), __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ )), __a0,) } pub unsafe fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_>>, )  -> *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ { std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ ), __base) as *const std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ )), ) } pub unsafe fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ ), __base) as *const std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ )), ) } }
impl Upcast<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_> for std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ { unsafe fn upcast(__p: *mut std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ ) -> *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ ) } }
impl Downcast<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_> for std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ { unsafe fn downcast(__p: *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ ) -> *mut std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_  { (derived_ptr!(__p, std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_, __base) as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ ) } }
impl Polymorphic for std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ ) { let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_>) { let __p = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ ); let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ { pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> >>, ) { let f = (f.as_ptr() as *const FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> ); std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .copy_from() ); } pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> >, ) { let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> ); std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .move_from() ); } pub unsafe fn call ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ ); let args = (args.as_ptr() as *const Vec<libc::c_char> ); { ( * this ) . f_ .call ( LvalueRef ::bind ( args ) , ) ;
return ;
;
} } pub unsafe fn clone ( this: LvalueRef<Const<Self>> , ) -> *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ { let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ ); return (base_ptr!({ let __p: *mut std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ >::zero_init())); std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ ) ;
} pub unsafe fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ ); return LvalueRef ::bind ( ((type_info_of_0 ( c"Z4mainE3$_0" .as_ptr() , ) ).as_ptr() as *const std_type_info ) ) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ ); std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .copy_from() ); } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ ); std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .move_from() ); } }
pub unsafe fn operator_eq_1(
    f: LvalueRef<Const<std_function_void__const_std_basic_string_char__ref__>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let f = (f.as_ptr() as *const std_function_void__const_std_basic_string_char__ref__);
    return !(std_function_void__const_std_basic_string_char__ref__::to_bool(LvalueRef::bind(
        &raw const (*f),
    )));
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
pub unsafe fn ap_2(f: LvalueRef<Const<std_function_int__int__>>, mut x: i32) -> i32 {
    let f = (f.as_ptr() as *const std_function_int__int__);
    return std_function_int__int__::operator_call(LvalueRef::bind(&raw const (*f)), x);
}
pub unsafe fn twice_3(mut x: i32) -> i32 {
    return ((2) * (x));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Add {
    pub k: i32,
}
impl Add {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *const Add);
        return ((x) + ((*this).k));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Btn {
    pub cb: std_function_void__const_std_basic_string_char__ref__,
}
impl Btn {
    pub unsafe fn press(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Btn);
        if std_function_void__const_std_basic_string_char__ref__::to_bool(LvalueRef::bind(
            &raw const (*this).cb,
        )) {
            {
                temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_1 = std::slice::from_raw_parts(
                            (c"pressed".as_ptr()),
                            (0..)
                                .take_while(|&i| *(c"pressed".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec()
                    );
                    std_function_void__const_std_basic_string_char__ref__::operator_call(
                        LvalueRef::bind(&raw const (*this).cb),
                        LvalueRef::bind(&mut __tmp_1),
                    )
                })
            };
        }
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Btn>>) {
        let _a0 = (_a0.as_ptr() as *const Btn);
        std_function_void__const_std_basic_string_char__ref__::constructor_3(
            &raw mut (*this).cb,
            LvalueRef::bind(&(*_a0).cb),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Btn>) {
        let _a0 = (_a0.as_ptr() as *mut Btn);
        std_function_void__const_std_basic_string_char__ref__::constructor_4(
            &raw mut (*this).cb,
            RvalueRef::bind(&mut (*_a0).cb),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Btn {
    fn default() -> Self {
        unsafe {
            Btn {
                cb: <std_function_void__const_std_basic_string_char__ref__>::default(),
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
    let mut k: i32 = 3;
    let mut add: FnPtr<fn(i32) -> i32> = lambda!(
        {
            let k: i32 = k;
        },
        |mut x: i32| -> i32 {
            return ((x) + (k));
        }
    );
    {
        temporary!(__tmp_2: std_function_int__int__ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(
                    __tmp_2,
                    std_function_int__int__::constructor_5_1(
                        &raw mut __tmp_2,
                        LvalueRef::bind(&mut add)
                    )
                );
                ap_2(LvalueRef::bind(&mut __tmp_2), 9)
            }),
        )
    };
    object!(fact, (std_function_int__int__), |__object| {
        temporary!(__tmp_3: FnPtr<fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());
        std_function_int__int__::constructor_5_2(
            __object,
            RvalueRef::bind(temporary!(
                __tmp_3 = lambda!(
                    {
                        let fact: *mut std_function_int__int__ = &mut fact;
                    },
                    |mut n: i32| -> i32 {
                        return if ((n) < (2)) {
                            1
                        } else {
                            ((n) * (std_function_int__int__::operator_call(
                                LvalueRef::bind(&raw const (*fact)),
                                ((n) - (1)),
                            )))
                        };
                    }
                )
            )),
        )
    });
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (std_function_int__int__::operator_call(LvalueRef::bind(&raw const fact), 6)),
    );
    object!(v, (CxxVector<std_function_int__int__>), |v| {
        temporary!(__tmp_5: Add = ZeroInitialization::zero_init());
        temporary!(__tmp_6: FnPtr<fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());
        temporary!(__tmp_4: [ std_function_int__int__ ; 4] = ZeroInitialization::zero_init());
        Constructor::construct(
            (v),
            ((&mut (CxxInitializerList::new(
                (temporary!(__tmp_4, {
                    std_function_int__int__::constructor_5_1(
                        &raw mut (*&raw mut __tmp_4)[0],
                        LvalueRef::bind(&mut add),
                    );
                    std_function_int__int__::constructor_5_3(
                        &raw mut (*&raw mut __tmp_4)[1],
                        Some(twice_3 as unsafe fn(i32) -> i32),
                    );
                    std_function_int__int__::constructor_5_4(
                        &raw mut (*&raw mut __tmp_4)[2],
                        RvalueRef::bind(temporary!(__tmp_5 = Add { k: 5 })),
                    );
                    std_function_int__int__::constructor_5_5(
                        &raw mut (*&raw mut __tmp_4)[3],
                        RvalueRef::bind(temporary!(
                            __tmp_6 = FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
                                unsafe {
                                    return -x;
                                }
                            })
                        )),
                    );
                }) as *const std_function_int__int__),
                4,
            )))
                .bind_parameter_object(),),
        )
    });
    {
        let mut __begin1: RandomAccessIterator<std_function_int__int__> = (v).begin();
        let mut __end1: RandomAccessIterator<std_function_int__int__> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let f: *mut std_function_int__int__ =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut std_function_int__int__));
            libc::printf(
                c"%d ".as_ptr() as *const libc::c_char,
                (std_function_int__int__::operator_call(LvalueRef::bind(&raw const (*f)), 2)),
            );
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    let mut b: Btn = <Btn>::default();
    let _dtor_b = DestroyGuard::new(&raw mut b);
    Btn::press(LvalueRef::bind(&raw mut b));
    let mut n: i32 = 0;
    {
        temporary!(__tmp_7: FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_7 = lambda!(
                    {
                        let n: *mut i32 = &mut n;
                    },
                    |s: LvalueRef<Const<Vec<libc::c_char>>>| {
                        let s = (s.as_ptr() as *const Vec<libc::c_char>);
                        (*n) += (((*s).len() - 1) as i32);
                        libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((*s).as_ptr()));
                    }
                )
            );
            std_function_void__const_std_basic_string_char__ref__ :: operator_assign_10_class__lambda_at_std_function_cpp_35_10__0 ( LvalueRef::bind(&raw mut b . cb ) , RvalueRef ::bind ( & mut __tmp_7 ) , )
        })
    };
    Btn::press(LvalueRef::bind(&raw mut b));
    object!(c, Btn::constructor_2(LvalueRef::bind(&b)));
    Btn::press(LvalueRef::bind(&raw mut c));
    std_function_void__const_std_basic_string_char__ref__::operator_assign_9(
        LvalueRef::bind(&raw mut b.cb),
        std::ptr::null_mut(),
    );
    Btn::press(LvalueRef::bind(&raw mut b));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (n),
        (({
            let _f: *const std_function_void__const_std_basic_string_char__ref__ = &b.cb;
            operator_eq_1(LvalueRef::bind(_f), std::ptr::null_mut())
        }) as i32),
    );
    object!(a, (CxxVector<i32>), |a| Constructor::construct(
        (a),
        (
            (&mut (CxxInitializerList::new((&mut ([3, 1, 2,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_8: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_8 = (a).begin());
            temporary!(__tmp_9 = (a).end());
            sort_4(
                ParameterObject::bind(&mut __tmp_8),
                ParameterObject::bind(&mut __tmp_9),
                <std_greater_int_>::default(),
            )
        })
    };
    libc::printf(
        c"%d%d%d\n".as_ptr() as *const libc::c_char,
        (*(a).element((0_usize))),
        (*(a).element((1_usize))),
        (*(a).element((2_usize))),
    );
    {
        temporary!(__tmp_10: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_10 = (a).begin());
            temporary!(__tmp_11 = (a).end());
            sort_5(
                ParameterObject::bind(&mut __tmp_10),
                ParameterObject::bind(&mut __tmp_11),
                <std_less_void_>::default(),
            )
        })
    };
    {
        temporary!(__tmp_12: std_plus_int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_13: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_14: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d%d%d %d\n".as_ptr() as *const libc::c_char,
            (*(a).element((0_usize))),
            (*(a).element((1_usize))),
            (*(a).element((2_usize))),
            ({
                temporary!(__tmp_13 = 2);
                temporary!(__tmp_14 = 3);
                std_plus_int_::operator_call(
                    LvalueRef::bind(&(*(temporary!(__tmp_12 = <std_plus_int_>::default())))),
                    LvalueRef::bind(&mut __tmp_13),
                    LvalueRef::bind(&mut __tmp_14),
                )
            }),
        )
    };
    return 0;
}
pub unsafe fn sort_4(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: std_greater_int_,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    {
        temporary!(__tmp_15: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_16: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: std_greater_int_ = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_15,
                Constructor::construct((&raw mut __tmp_15), ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_16,
                Constructor::construct((&raw mut __tmp_16), ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(__tmp_17 = comp)).bind_parameter_object(),
        )
    };
}
pub unsafe fn sort_5(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: std_less_void_,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    {
        temporary!(__tmp_18: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_19: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_20: std_less_void_ = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_18,
                Constructor::construct((&raw mut __tmp_18), ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_19,
                Constructor::construct((&raw mut __tmp_19), ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(__tmp_20 = comp)).bind_parameter_object(),
        )
    };
}
pub unsafe fn type_info_of_0(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_6 = (*libcc2rs::LazyStatic::get(&raw mut first_7));
        'loop_: while !((node).is_null()) {
            'for_body: {
                if ((libc::strcmp(
                    (std_type_info::name(LvalueRef::bind(&raw const (*node).info))),
                    (name),
                )) == (0))
                {
                    return LvalueRef::bind(&(*node).info);
                }
            }
            node = (*node).next;
        }
    }
    (*libcc2rs::LazyStatic::get(&raw mut first_7)) = {
        let __p: *mut Node_6 = Box::leak(Box::new(<Node_6>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write((*libcc2rs::LazyStatic::get(&raw mut first_7)));
        };
        __p
    };
    return LvalueRef::bind(&(*(*libcc2rs::LazyStatic::get(&raw mut first_7))).info);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_6 {
    pub info: std_type_info,
    pub next: *mut Node_6,
}
static mut first_7: libcc2rs::LazyStatic<*mut Node_6> =
    libcc2rs::LazyStatic::new(|| unsafe { std::ptr::null_mut() });
impl Invocable<(LvalueRef<i32>, LvalueRef<i32>)> for std_greater_int_ {
    type InvocableResult = bool;
    unsafe fn invoke(f: LvalueRef<Self>, __args: (LvalueRef<i32>, LvalueRef<i32>)) -> bool {
        let (args_1, args_2) = __args;
        let f = (f.as_ptr() as *mut Self);
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        Self::operator_call(
            LvalueRef::bind(&raw const (*f)),
            LvalueRef::bind(args_1),
            LvalueRef::bind(args_2),
        )
    }
}
impl Invocable<(LvalueRef<i32>, LvalueRef<i32>)> for std_less_void_ {
    type InvocableResult = bool;
    unsafe fn invoke(f: LvalueRef<Self>, __args: (LvalueRef<i32>, LvalueRef<i32>)) -> bool {
        let (args_1, args_2) = __args;
        let f = (f.as_ptr() as *mut Self);
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        Self::operator_call_1_int_ref_int_ref(
            LvalueRef::bind(&raw const (*f)),
            LvalueRef::bind(args_1),
            LvalueRef::bind(args_2),
        )
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_function_int__int__ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        std_function_int__int__::constructor_3(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_function_int__int__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_function_int__int__::constructor_4(__return, RvalueRef::bind(args));
    }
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
pub unsafe fn __cpp2rust_init_globals() {}
