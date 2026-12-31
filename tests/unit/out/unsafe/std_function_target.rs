#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn __cpp2rust_invoke_memobj_ref_0(
    f: LvalueRef<DataMemberPointer>,
    object: LvalueRef<Const<Add>>,
) -> LvalueRef<Const<i32>> {
    let f = (f.as_ptr() as *mut DataMemberPointer);
    let object = (object.as_ptr() as *const Add);
    return LvalueRef::bind(&(*(object).wrapping_byte_offset((*f).offset()).cast::<i32>()));
}
pub unsafe fn __invoke_1(f: LvalueRef<std_function_int__int__>, args: RvalueRef<i32>) -> i32 {
    let f = (f.as_ptr() as *mut std_function_int__int__);
    let args = (args.as_ptr() as *mut i32);
    {
        return std_function_int__int__::operator_call(LvalueRef::bind(&raw const (*f)), (*args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_2(
    f: LvalueRef<DataMemberPointer>,
    args: LvalueRef<Const<Add>>,
) -> LvalueRef<Const<i32>> {
    let f = (f.as_ptr() as *mut DataMemberPointer);
    let args = (args.as_ptr() as *const Add);
    {
        {
            {
                {
                    return LvalueRef::bind(
                        ((__cpp2rust_invoke_memobj_ref_0(LvalueRef::bind(f), LvalueRef::bind(args)))
                            .as_ptr() as *const i32),
                    );
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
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
    pub unsafe fn constructor_5_1(this: *mut Self, f: Option<unsafe fn(i32) -> i32>) {
        (&raw mut (*this).callable_).write(std_function_int__int__::make_17_int__ref__int_(f));
    }
}
impl std_function_int__int__ {
    pub unsafe fn constructor_5_2(this: *mut Self, f: RvalueRef<Add>) {
        let f = (f.as_ptr() as *mut Add);
        (&raw mut (*this).callable_).write(std_function_int__int__::make_17_struct_Add(
            RvalueRef::bind(f),
        ));
    }
}
impl std_function_int__int__ {
    pub unsafe fn constructor_5_3(this: *mut Self, f: RvalueRef<*mut std_function_int__int__>) {
        let f = (f.as_ptr() as *mut *mut std_function_int__int__);
        (&raw mut (*this).callable_).write(std_function_int__int__::make_17_class_std_reference_wrapper_class_std_function_int__int____ ( RvalueRef ::bind ( f ) , ) );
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
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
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
    pub unsafe fn target_type(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = (this.as_ptr() as *const std_function_int__int__);
        return LvalueRef::bind(if ((*this).callable_).is_null() {
            ((type_info_of_3(c"v".as_ptr())).as_ptr() as *const std_type_info)
        } else {
            ((std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind(
                &raw const (*((*this).callable_).cast_const()),
            )))
            .as_ptr() as *const std_type_info)
        });
    }
    pub unsafe fn operator_assign_10_class__lambda_at_std_function_target_cpp_24_12__ref_0(
        this: LvalueRef<Self>,
        f: LvalueRef<FnPtr<fn(i32) -> i32>>,
    ) -> LvalueRef<std_function_int__int__> {
        let this = (this.as_ptr() as *mut std_function_int__int__);
        let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
        let mut callable: *mut std___cpp2rust_callable_base_int__int_ =
            std_function_int__int__::make_17_class__lambda_at_std_function_target_cpp_24_12__ref(
                LvalueRef::bind(f),
            );
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_callable_base_int__int_);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
        (*this).callable_ = callable;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_10_int__ref__int__0(
        this: LvalueRef<Self>,
        f: Option<unsafe fn(i32) -> i32>,
    ) -> LvalueRef<std_function_int__int__> {
        let this = (this.as_ptr() as *mut std_function_int__int__);
        let mut callable: *mut std___cpp2rust_callable_base_int__int_ =
            std_function_int__int__::make_17_int__ref__int_(f);
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_callable_base_int__int_);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
        (*this).callable_ = callable;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn target_15_int__ptr__int_(
        this: LvalueRef<Self>,
    ) -> *mut Option<unsafe fn(i32) -> i32> {
        let this = (this.as_ptr() as *mut std_function_int__int__);
        {
            let mut found: *mut std___cpp2rust_callable_int__ptr__int___int__int_ = {
                let __p = (*this).callable_;
                if __p.is_null() {
                    std::ptr::null_mut()
                } else {
                    let __p = (__p as *mut std___cpp2rust_callable_base_int__int_);
                    let __f = (*__p).__vptr.get().__cast;
                    (__f(
                        __p,
                        ::std::any::TypeId::of::<std___cpp2rust_callable_int__ptr__int___int__int_>(
                        ),
                    )
                        as *mut std___cpp2rust_callable_int__ptr__int___int__int_)
                }
            };
            if !(found).is_null() {
                return std___cpp2rust_callable_int__ptr__int___int__int_::object(LvalueRef::bind(
                    &raw mut (*found),
                ));
            }
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn target_15_struct_Add(this: LvalueRef<Self>) -> *mut Add {
        let this = (this.as_ptr() as *mut std_function_int__int__);
        {
            let mut found: *mut std___cpp2rust_callable_Add__int__int_ = {
                let __p = (*this).callable_;
                if __p.is_null() {
                    std::ptr::null_mut()
                } else {
                    let __p = (__p as *mut std___cpp2rust_callable_base_int__int_);
                    let __f = (*__p).__vptr.get().__cast;
                    (__f(
                        __p,
                        ::std::any::TypeId::of::<std___cpp2rust_callable_Add__int__int_>(),
                    ) as *mut std___cpp2rust_callable_Add__int__int_)
                }
            };
            if !(found).is_null() {
                return std___cpp2rust_callable_Add__int__int_::object(LvalueRef::bind(
                    &raw mut (*found),
                ));
            }
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn target_15_class__lambda_at_std_function_target_cpp_24_12_(
        this: LvalueRef<Self>,
    ) -> *mut FnPtr<fn(i32) -> i32> {
        let this = (this.as_ptr() as *mut std_function_int__int__);
        {
            let mut found : *mut std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_ = { let __p = ( * this ) . callable_ ; if __p.is_null() { std::ptr::null_mut() } else { let __p = (__p as *mut std___cpp2rust_callable_base_int__int_ ); let __f = (*__p).__vptr.get().__cast; (__f(__p, ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_>()) as *mut std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_ ) } } ;
            if !(found).is_null() {
                return std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_::object ( LvalueRef::bind(&raw mut ( * found ) ) , ) ;
            }
        }
        return std::ptr::null_mut();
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
    unsafe fn make_17_class__lambda_at_std_function_target_cpp_24_12__ref(
        f: LvalueRef<FnPtr<fn(i32) -> i32>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
        {}
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_::constructor_1(__p, LvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_);
    }
    unsafe fn make_17_class_std_reference_wrapper_class_std_function_int__int____(
        f: RvalueRef<*mut std_function_int__int__>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let f = (f.as_ptr() as *mut *mut std_function_int__int__);
        {}
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_  = Box::leak(Box::new(<std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ >::zero_init()));
                std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_::constructor_2(__p, RvalueRef::bind(f )) ;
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
impl Default for std_function_int__int__ {
    fn default() -> Self {
        unsafe {
            std_function_int__int__ {
                callable_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_function_int__const_Add_ref__ {
    pub unsafe fn constructor_5_1(this: *mut Self, f: RvalueRef<DataMemberPointer>) {
        let f = (f.as_ptr() as *mut DataMemberPointer);
        (&raw mut (*this).callable_).write(std_function_int__const_Add_ref__::make_17_int_Add_ptr(
            RvalueRef::bind(f),
        ));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_int__const_Add_ref__ {
    callable_: *mut std___cpp2rust_callable_base_int__const_Add_ref_,
}
impl std_function_int__const_Add_ref__ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, args: LvalueRef<Const<Add>>) -> i32 {
        let this = (this.as_ptr() as *const std_function_int__const_Add_ref__);
        let args = (args.as_ptr() as *const Add);
        if ((*this).callable_).is_null() {
            std::process::abort();
        }
        return std___cpp2rust_callable_base_int__const_Add_ref_::call_virtual(
            LvalueRef::bind(&raw mut (*(*this).callable_)),
            LvalueRef::bind(args),
        );
    }
    pub unsafe fn target_type(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = (this.as_ptr() as *const std_function_int__const_Add_ref__);
        return LvalueRef::bind(if ((*this).callable_).is_null() {
            ((type_info_of_3(c"v".as_ptr())).as_ptr() as *const std_type_info)
        } else {
            ((std___cpp2rust_callable_base_int__const_Add_ref_::type__virtual(LvalueRef::bind(
                &raw const (*((*this).callable_).cast_const()),
            )))
            .as_ptr() as *const std_type_info)
        });
    }
    unsafe fn make_17_int_Add_ptr(
        f: RvalueRef<DataMemberPointer>,
    ) -> *mut std___cpp2rust_callable_base_int__const_Add_ref_ {
        let f = (f.as_ptr() as *mut DataMemberPointer);
        {
            if (*f).is_null() {
                return std::ptr::null_mut();
            }
        }
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_ =
                    Box::leak(Box::new(
                        <std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>::zero_init(),
                    ));
                std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_::constructor_2(
                    __p,
                    RvalueRef::bind(f),
                );
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__const_Add_ref_);
    }
}
impl Destructible for std_function_int__const_Add_ref__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_function_int__const_Add_ref__);
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_callable_base_int__const_Add_ref_);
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
pub struct std___cpp2rust_callable_base_int__const_Add_ref_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__const_Add_ref__VTable>,
}
pub struct std___cpp2rust_callable_base_int__const_Add_ref__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut std___cpp2rust_callable_base_int__const_Add_ref_,
        ::std::any::TypeId,
    ) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_int__const_Add_ref_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_int__const_Add_ref_),
    pub call: unsafe fn(
        LvalueRef<std___cpp2rust_callable_base_int__const_Add_ref_>,
        LvalueRef<Const<Add>>,
    ) -> i32,
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__const_Add_ref_>>,
    ) -> *mut std___cpp2rust_callable_base_int__const_Add_ref_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__const_Add_ref_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int__const_Add_ref_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__const_Add_ref__VTable =
        std___cpp2rust_callable_base_int__const_Add_ref__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int__const_Add_ref_>(
                c"St24__cpp2rust_callable_baseIiJRK3AddEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__const_Add_ref_>()
                {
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
        this: LvalueRef<std___cpp2rust_callable_base_int__const_Add_ref_>,
        __a0: LvalueRef<Const<Add>>,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_int__const_Add_ref_))
            .__vptr
            .get()
            .call;
        __f(this, __a0)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__const_Add_ref_>>,
    ) -> *mut std___cpp2rust_callable_base_int__const_Add_ref_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__const_Add_ref_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__const_Add_ref_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__const_Add_ref_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_int__const_Add_ref_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable_base_int__const_Add_ref_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___cpp2rust_callable_base_int__const_Add_ref_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable_base_int__const_Add_ref_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_int__const_Add_ref_) {
        let __p = (__p as *mut std___cpp2rust_callable_base_int__const_Add_ref_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__const_Add_ref_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__const_Add_ref_>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable_base_int__const_Add_ref_);
        let __p = (__p as *mut std___cpp2rust_callable_base_int__const_Add_ref_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__const_Add_ref_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int__const_Add_ref_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable_base_int__const_Add_ref_);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__const_Add_ref_::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__const_Add_ref_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_int__const_Add_ref_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable_base_int__const_Add_ref_);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__const_Add_ref_::__VTABLE_0,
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
            ((type_info_of_3(c"PFiiE".as_ptr())).as_ptr() as *const std_type_info),
        );
    }
    pub unsafe fn object(this: LvalueRef<Self>) -> *mut Option<unsafe fn(i32) -> i32> {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable_int__ptr__int___int__int_);
        return (&mut ((*this).f_) as *mut Option<unsafe fn(i32) -> i32>);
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
            ((type_info_of_3(c"3Add".as_ptr())).as_ptr() as *const std_type_info),
        );
    }
    pub unsafe fn object(this: LvalueRef<Self>) -> *mut Add {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable_Add__int__int_);
        return (&mut (*this).f_ as *mut Add);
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
pub struct std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_ {
    pub __base: std___cpp2rust_callable_base_int__int_,
    f_: FnPtr<fn(i32) -> i32>,
}
impl std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_,
            >(c"St19__cpp2rust_callableIZ4mainE3$_0iJiEE"),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_ );
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_>() { return __p.cast(); }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__int_>() {
                    return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_)
                        .cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_ );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_ );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| unsafe {
                std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_ ), std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_ )), __a0,)
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_int__int_ ), std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_, __base) as *const std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_ )), )
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_int__int_ ), std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_, __base) as *const std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_ )), )
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_,
        >,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_ ), __base) as *mut std___cpp2rust_callable_base_int__int_ )), __a0,)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_>,
        >,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_ ), __base) as *const std___cpp2rust_callable_base_int__int_ )), )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_ ), __base) as *const std___cpp2rust_callable_base_int__int_ )), )
    }
}
impl Upcast<std___cpp2rust_callable_base_int__int_>
    for std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_)
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_>
    for std___cpp2rust_callable_base_int__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_callable_base_int__int_,
    ) -> *mut std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_,
            __base
        )
            as *mut std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_)
    }
}
impl Polymorphic for std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_,
        >,
    ) {
        let __p = (this.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>) {
        let f = (f.as_ptr() as *const FnPtr<fn(i32) -> i32>);
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).copy_from());
    }
    pub unsafe fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_);
        {
            return (*this).f_.call(args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let this = (this.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_);
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_);
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_);
        return LvalueRef::bind(
            ((type_info_of_3(c"Z4mainE3$_0".as_ptr())).as_ptr() as *const std_type_info),
        );
    }
    pub unsafe fn object(this: LvalueRef<Self>) -> *mut FnPtr<fn(i32) -> i32> {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_);
        return (&mut (*this).f_ as *mut FnPtr<fn(i32) -> i32>);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_);
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_);
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_std_function_target_cpp_24_12___int__int_::__VTABLE_0));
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
pub struct std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ {
    pub __base: std___cpp2rust_callable_base_int__int_,
    f_: *mut std_function_int__int__,
}
impl std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_,
            >(
                c"St19__cpp2rust_callableISt17reference_wrapperISt8functionIFiiEEEiJiEE"
            ),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(__this, std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_, __base) as *mut std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ );
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_>() { return __p.cast(); }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__int_>() {
                    return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_)
                        .cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = (derived_ptr!(__this, std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_, __base) as *mut std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = (derived_ptr!(__this, std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_, __base) as *mut std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| unsafe {
                std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_ ), std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_, __base) as *mut std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ )), __a0,)
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_int__int_ ), std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_, __base) as *const std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ )), )
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_int__int_ ), std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_, __base) as *const std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ )), )
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_,
        >,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ ), __base) as *mut std___cpp2rust_callable_base_int__int_ )), __a0,)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_,
            >,
        >,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ ), __base) as *const std___cpp2rust_callable_base_int__int_ )), )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_,
            >,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ ), __base) as *const std___cpp2rust_callable_base_int__int_ )), )
    }
}
impl Upcast<std___cpp2rust_callable_base_int__int_>
    for std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_)
    }
}
impl Downcast<std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_>
    for std___cpp2rust_callable_base_int__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_callable_base_int__int_,
    ) -> *mut std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_
    {
        (derived_ptr!(__p, std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_, __base) as *mut std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ )
    }
}
impl Polymorphic
    for std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_
{
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_,
        >,
    ) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ );
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        f: LvalueRef<Const<*mut std_function_int__int__>>,
    ) {
        let f = (f.as_ptr() as *const *mut std_function_int__int__);
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write(unsafe { copy_constructed(f) });
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<*mut std_function_int__int__>) {
        let f = (f.as_ptr() as *mut *mut std_function_int__int__);
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write(unsafe { copy_constructed(f) });
    }
    pub unsafe fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ );
        {
            return reference_wrapper_operator_Call_4(
                LvalueRef::bind(&(*this).f_),
                RvalueRef::bind(&mut args),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let this = (this.as_ptr() as *const std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ );
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_  = Box::leak(Box::new(<std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ >::zero_init()));
                std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_);
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = (this.as_ptr() as *const std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ );
        return LvalueRef::bind(
            ((type_info_of_3(c"St17reference_wrapperISt8functionIFiiEEE".as_ptr())).as_ptr()
                as *const std_type_info),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<
                std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_,
            >,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ );
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write(unsafe { copy_constructed(&(*_a0).f_) });
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_ );
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_std_reference_wrapper_std_function_int__int_____int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write(unsafe { copy_constructed(&mut (*_a0).f_) });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_ {
    pub __base: std___cpp2rust_callable_base_int__const_Add_ref_,
    f_: DataMemberPointer,
}
impl std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__const_Add_ref__VTable =
        std___cpp2rust_callable_base_int__const_Add_ref__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>(
                c"St19__cpp2rust_callableIM3AddiiJRKS0_EE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_,
                    __base
                )
                    as *mut std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_);
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_,
                    >()
                {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__const_Add_ref_>()
                {
                    return (base_ptr!(__p, __base)
                        as *mut std___cpp2rust_callable_base_int__const_Add_ref_)
                        .cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_,
                    __base
                )
                    as *mut std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_,
                    __base
                )
                    as *mut std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| unsafe {
                std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_::call(
                    LvalueRef::bind(
                        (derived_ptr!(
                            (__this.as_ptr()
                                as *mut std___cpp2rust_callable_base_int__const_Add_ref_),
                            std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_,
                            __base
                        )
                            as *mut std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_),
                    ),
                    __a0,
                )
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_::clone(LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr()
                            as *const std___cpp2rust_callable_base_int__const_Add_ref_),
                        std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_,
                        __base
                    )
                        as *const std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_),
                ))
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_::type_(LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr()
                            as *const std___cpp2rust_callable_base_int__const_Add_ref_),
                        std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_,
                        __base
                    )
                        as *const std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_),
                ))
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>,
        __a0: LvalueRef<Const<Add>>,
    ) -> i32 {
        std___cpp2rust_callable_base_int__const_Add_ref_::call_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr()
                        as *mut std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_),
                    __base
                ) as *mut std___cpp2rust_callable_base_int__const_Add_ref_),
            ),
            __a0,
        )
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>>,
    ) -> *mut std___cpp2rust_callable_base_int__const_Add_ref_ {
        std___cpp2rust_callable_base_int__const_Add_ref_::clone_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *const std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_),
                __base
            ) as *const std___cpp2rust_callable_base_int__const_Add_ref_),
        ))
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__const_Add_ref_::type__virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *const std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_),
                __base
            ) as *const std___cpp2rust_callable_base_int__const_Add_ref_),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_int__const_Add_ref_>
    for std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_,
    ) -> *mut std___cpp2rust_callable_base_int__const_Add_ref_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__const_Add_ref_)
    }
}
impl Downcast<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>
    for std___cpp2rust_callable_base_int__const_Add_ref_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_callable_base_int__const_Add_ref_,
    ) -> *mut std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_,
            __base
        ) as *mut std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_)
    }
}
impl Polymorphic for std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__const_Add_ref_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__const_Add_ref_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>,
    ) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__const_Add_ref_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<DataMemberPointer>>) {
        let f = (f.as_ptr() as *const DataMemberPointer);
        std___cpp2rust_callable_base_int__const_Add_ref_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f));
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<DataMemberPointer>) {
        let f = (f.as_ptr() as *mut DataMemberPointer);
        std___cpp2rust_callable_base_int__const_Add_ref_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f));
    }
    pub unsafe fn call(this: LvalueRef<Self>, args: LvalueRef<Const<Add>>) -> i32 {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_);
        let args = (args.as_ptr() as *const Add);
        {
            return (*((__invoke_2(LvalueRef::bind(&mut (*this).f_), LvalueRef::bind(args))).as_ptr()
                as *const i32));
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_int__const_Add_ref_ {
        let this =
            (this.as_ptr() as *const std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_);
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_ =
                    Box::leak(Box::new(
                        <std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>::zero_init(),
                    ));
                std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_::constructor_1(
                    __p,
                    LvalueRef::bind(&(*this).f_),
                );
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__const_Add_ref_);
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this =
            (this.as_ptr() as *const std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_);
        return LvalueRef::bind(
            ((type_info_of_3(c"M3Addi".as_ptr())).as_ptr() as *const std_type_info),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_);
        std___cpp2rust_callable_base_int__const_Add_ref_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_);
        std___cpp2rust_callable_base_int__const_Add_ref_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int_Add_ptr__int__const_Add_ref_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_);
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
pub unsafe fn inc_5(mut x: i32) -> i32 {
    return ((x) + (1));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Add {
    pub n: i32,
}
impl Add {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *const Add);
        return ((x) + ((*this).n));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(
        g,
        std_function_int__int__::constructor_5_1(Some(inc_5 as unsafe fn(i32) -> i32))
    );
    object!(h, (std_function_int__int__), |h| {
        temporary!(__tmp_1: Add = ZeroInitialization::zero_init());
        std_function_int__int__::constructor_5_2(
            h,
            RvalueRef::bind(temporary!(__tmp_1 = Add { n: 5 })),
        )
    });
    let mut e: std_function_int__int__ = <std_function_int__int__>::default();
    let _dtor_e = DestroyGuard::new(&raw mut e);
    {
        match ((match ((match (({
            let mut __tmp_5 = {
                (std_type_info::operator_eq(
                    LvalueRef::bind(
                        &raw const (*((std_function_int__int__::target_type(LvalueRef::bind(
                            &raw const g,
                        )))
                        .as_ptr() as *const std_type_info)),
                    ),
                    LvalueRef::bind(
                        ((type_info_of_3(c"PFiiE".as_ptr())).as_ptr() as *const std_type_info),
                    ),
                ))
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_5));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_4,) => {
                (*__tmp_4).put(
                    (std_type_info::operator_eq(
                        LvalueRef::bind(
                            &raw const (*((std_function_int__int__::target_type(LvalueRef::bind(
                                &raw const h,
                            )))
                            .as_ptr()
                                as *const std_type_info)),
                        ),
                        LvalueRef::bind(
                            ((type_info_of_3(c"3Add".as_ptr())).as_ptr() as *const std_type_info),
                        ),
                    )),
                );
                &raw mut (*__tmp_4)
            }
        } as *mut Stream),)
        {
            (__tmp_3,) => {
                (*__tmp_3).put(
                    (std_type_info::operator_eq(
                        LvalueRef::bind(
                            &raw const (*((std_function_int__int__::target_type(LvalueRef::bind(
                                &raw const e,
                            )))
                            .as_ptr()
                                as *const std_type_info)),
                        ),
                        LvalueRef::bind(
                            ((type_info_of_3(c"v".as_ptr())).as_ptr() as *const std_type_info),
                        ),
                    )),
                );
                &raw mut (*__tmp_3)
            }
        } as *mut Stream),)
        {
            (__tmp_2,) => {
                (*__tmp_2).put(
                    ({
                        let __object = &raw const (*((std_function_int__int__::target_type(
                            LvalueRef::bind(&raw const h),
                        ))
                        .as_ptr()
                            as *const std_type_info));
                        let _other: *const std_type_info =
                            ((std_function_int__int__::target_type(LvalueRef::bind(&raw const g)))
                                .as_ptr() as *const std_type_info);
                        std_type_info::operator_eq(
                            LvalueRef::bind(__object),
                            LvalueRef::bind(_other),
                        )
                    }),
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        match ((match ((match (({
            let mut __tmp_9 = {
                (*std_function_int__int__::target_15_int__ptr__int_(LvalueRef::bind(&raw mut g)))
                    .unwrap()(2)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_9));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_8,) => {
                (*__tmp_8).put(
                    ((*std_function_int__int__::target_15_int__ptr__int_(LvalueRef::bind(
                        &raw mut g,
                    ))) == (Some(inc_5 as unsafe fn(i32) -> i32))),
                );
                &raw mut (*__tmp_8)
            }
        } as *mut Stream),)
        {
            (__tmp_7,) => {
                (*__tmp_7).put(
                    ((std_function_int__int__::target_15_struct_Add(LvalueRef::bind(&raw mut g)))
                        .is_null()),
                );
                &raw mut (*__tmp_7)
            }
        } as *mut Stream),)
        {
            (__tmp_6,) => {
                (*__tmp_6).put(
                    ((*std_function_int__int__::target_15_struct_Add(LvalueRef::bind(&raw mut h)))
                        .n),
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    (*std_function_int__int__::target_15_struct_Add(LvalueRef::bind(&raw mut h))).n = 7;
    {
        {
            let mut __tmp_10 =
                { std_function_int__int__::operator_call(LvalueRef::bind(&raw const h), 1) };
            (*libcc2rs::cout_unsafe()).put((__tmp_10));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut l: FnPtr<fn(i32) -> i32> = FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
        unsafe {
            return ((x) * (3));
        }
    });
    std_function_int__int__ :: operator_assign_10_class__lambda_at_std_function_target_cpp_24_12__ref_0 ( LvalueRef::bind(&raw mut g ) , LvalueRef ::bind ( & mut l ) , ) ;
    {
        match (({
            let mut __tmp_12 = {
                (std_type_info::operator_eq(
                    LvalueRef::bind(
                        &raw const (*((std_function_int__int__::target_type(LvalueRef::bind(
                            &raw const g,
                        )))
                        .as_ptr() as *const std_type_info)),
                    ),
                    LvalueRef::bind(
                        ((type_info_of_3(c"Z4mainE3$_0".as_ptr())).as_ptr()
                            as *const std_type_info),
                    ),
                ))
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_12));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_11,) => {
                (( * __tmp_11 ) ).put((( ! ( ( std_function_int__int__::target_15_class__lambda_at_std_function_target_cpp_24_12_ ( LvalueRef::bind(&raw mut g ) , ) ).is_null() ) ) ));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(r, (std_function_int__int__), |r| {
        temporary!(__tmp_13: *mut std_function_int__int__ = ZeroInitialization::zero_init());
        std_function_int__int__::constructor_5_3(
            r,
            RvalueRef::bind(temporary!(__tmp_13 = ref_6(LvalueRef::bind(&mut h),))),
        )
    });
    std_function_int__int__::operator_assign_10_int__ref__int__0(
        LvalueRef::bind(&raw mut h),
        Some(inc_5 as unsafe fn(i32) -> i32),
    );
    {
        {
            let mut __tmp_14 =
                { std_function_int__int__::operator_call(LvalueRef::bind(&raw const r), 1) };
            (*libcc2rs::cout_unsafe()).put((__tmp_14));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(m, (std_function_int__const_Add_ref__), |m| {
        temporary!(__tmp_15: DataMemberPointer = ZeroInitialization::zero_init());
        std_function_int__const_Add_ref__::constructor_5_1(
            m,
            RvalueRef::bind(temporary!(
                __tmp_15 = DataMemberPointer::from_offset(::std::mem::offset_of!(Add, n) as isize)
            )),
        )
    });
    {
        temporary!(__tmp_18: Add = ZeroInitialization::zero_init());
        {
            match (({
                let mut __tmp_17 = {
                    ({
                        temporary!(__tmp_18 = Add { n: 4 });
                        std_function_int__const_Add_ref__::operator_call(
                            LvalueRef::bind(&raw const m),
                            LvalueRef::bind(&mut __tmp_18),
                        )
                    })
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_17));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_16,) => {
                    (*__tmp_16).put(
                        (std_type_info::operator_eq(
                            LvalueRef::bind(
                                &raw const (*((std_function_int__const_Add_ref__::target_type(
                                    LvalueRef::bind(&raw const m),
                                ))
                                .as_ptr()
                                    as *const std_type_info)),
                            ),
                            LvalueRef::bind(
                                ((type_info_of_3(c"M3Addi".as_ptr())).as_ptr()
                                    as *const std_type_info),
                            ),
                        )),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    0
}
pub unsafe fn ref_6(object: LvalueRef<std_function_int__int__>) -> *mut std_function_int__int__ {
    let object = (object.as_ptr() as *mut std_function_int__int__);
    return (object).bind_lvalue().as_ptr();
}
pub unsafe fn reference_wrapper_operator_Call_4(
    wrapper: LvalueRef<Const<*mut std_function_int__int__>>,
    args: RvalueRef<i32>,
) -> i32 {
    let wrapper = (wrapper.as_ptr() as *const *mut std_function_int__int__);
    let args = (args.as_ptr() as *mut i32);
    return __invoke_1(LvalueRef::bind((*wrapper)), RvalueRef::bind(args));
}
pub unsafe fn type_info_of_3(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_7 = (*libcc2rs::LazyStatic::get(&raw mut first_8));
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
    (*libcc2rs::LazyStatic::get(&raw mut first_8)) = {
        let __p: *mut Node_7 = Box::leak(Box::new(<Node_7>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write((*libcc2rs::LazyStatic::get(&raw mut first_8)));
        };
        __p
    };
    return LvalueRef::bind(&(*(*libcc2rs::LazyStatic::get(&raw mut first_8))).info);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_7 {
    pub info: std_type_info,
    pub next: *mut Node_7,
}
static mut first_8: libcc2rs::LazyStatic<*mut Node_7> =
    libcc2rs::LazyStatic::new(|| unsafe { std::ptr::null_mut() });
impl CopyAssignable for std_function_int__const_Add_ref__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_int__const_Add_ref__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_int__const_Add_ref__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_int__const_Add_ref__::move_assign is never defined")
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
