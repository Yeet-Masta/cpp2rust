#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn __invoke_0(
    __return: *mut Obj_1__true_,
    f: RvalueRef<FnPtr<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>>,
    args: RvalueRef<Obj_1__true_>,
) {
    let f = (f.as_ptr() as *mut FnPtr<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>);
    let args = (args.as_ptr() as *mut Obj_1__true_);
    {
        (*f).call(__return, RvalueRef::bind(args));
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_1(
    __return: *mut Obj_2__true_,
    f: RvalueRef<FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>>,
    args: LvalueRef<Obj_2__true_>,
) {
    let f = (f.as_ptr() as *mut FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>);
    let args = (args.as_ptr() as *mut Obj_2__true_);
    {
        (*f).call(__return, LvalueRef::bind(args));
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_2(
    __return: *mut Obj_1__false_,
    f: RvalueRef<FnPtr<fn(*mut Obj_1__false_, RvalueRef<Obj_1__false_>)>>,
    args: RvalueRef<Obj_1__false_>,
) {
    let f = (f.as_ptr() as *mut FnPtr<fn(*mut Obj_1__false_, RvalueRef<Obj_1__false_>)>);
    let args = (args.as_ptr() as *mut Obj_1__false_);
    {
        (*f).call(__return, RvalueRef::bind(args));
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_3(
    __return: *mut Obj_2__true_,
    f: RvalueRef<FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>>,
    args: LvalueRef<Obj_2__true_>,
) {
    let f = (f.as_ptr() as *mut FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>);
    let args = (args.as_ptr() as *mut Obj_2__true_);
    {
        (*f).call(__return, LvalueRef::bind(args));
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_4(
    __return: *mut Obj_1__true_,
    f: RvalueRef<FnPtr<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>>,
    args: RvalueRef<Obj_1__true_>,
) {
    let f = (f.as_ptr() as *mut FnPtr<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>);
    let args = (args.as_ptr() as *mut Obj_1__true_);
    {
        (*f).call(__return, RvalueRef::bind(args));
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_5(
    __return: *mut Obj_2__false_,
    f: RvalueRef<FnPtr<fn(*mut Obj_2__false_, LvalueRef<Const<Obj_2__false_>>)>>,
    args: LvalueRef<Obj_2__false_>,
) {
    let f = (f.as_ptr() as *mut FnPtr<fn(*mut Obj_2__false_, LvalueRef<Const<Obj_2__false_>>)>);
    let args = (args.as_ptr() as *mut Obj_2__false_);
    {
        (*f).call(__return, LvalueRef::bind(args));
        return;
    }
    panic!("ub: non-void function does not return a value")
}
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
impl std_expected_Obj_1__true___Obj_2__true__ {
    pub unsafe fn constructor_10_1(this: *mut Self, mut _a0: Tag<()>, args: RvalueRef<i32>) {
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).value_).write({
            let __p: *mut Obj_1__true_ = Box::leak(Box::new(<Obj_1__true_>::zero_init()));
            Obj_1__true_::constructor_1(__p, (*args));
            __p
        });
        (&raw mut (*this).error_).write(std::ptr::null_mut());
    }
}
impl std_expected_Obj_1__true___Obj_2__true__ {
    pub unsafe fn constructor_10_2(
        this: *mut Self,
        mut _a0: Tag<()>,
        args: LvalueRef<Obj_1__true_>,
    ) {
        let args = (args.as_ptr() as *mut Obj_1__true_);
        (&raw mut (*this).value_).write({
            let __p: *mut Obj_1__true_ = Box::leak(Box::new(<Obj_1__true_>::zero_init()));
            Obj_1__true_::constructor_2(__p, LvalueRef::bind(args));
            __p
        });
        (&raw mut (*this).error_).write(std::ptr::null_mut());
    }
}
impl std_expected_Obj_1__true___Obj_2__true__ {
    pub unsafe fn constructor_12_3(this: *mut Self, mut _a0: std_unexpect_t, args: RvalueRef<i32>) {
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        (&raw mut (*this).error_).write({
            let __p: *mut Obj_2__true_ = Box::leak(Box::new(<Obj_2__true_>::zero_init()));
            Obj_2__true_::constructor_1(__p, (*args));
            __p
        });
    }
}
impl std_expected_Obj_1__true___Obj_2__true__ {
    pub unsafe fn constructor_12_4(
        this: *mut Self,
        mut _a0: std_unexpect_t,
        args: RvalueRef<Obj_2__true_>,
    ) {
        let args = (args.as_ptr() as *mut Obj_2__true_);
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        (&raw mut (*this).error_).write({
            let __p: *mut Obj_2__true_ = Box::leak(Box::new(<Obj_2__true_>::zero_init()));
            Obj_2__true_::constructor_3(__p, RvalueRef::bind(args));
            __p
        });
    }
}
impl std_expected_Obj_1__true___Obj_2__true__ {
    pub unsafe fn constructor_14_5(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_value_t,
        f: RvalueRef<FnPtr<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>>,
        args: RvalueRef<Obj_1__true_>,
    ) {
        let f = (f.as_ptr() as *mut FnPtr<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>);
        let args = (args.as_ptr() as *mut Obj_1__true_);
        (&raw mut (*this).value_).write({
            let __p: *mut Obj_1__true_ = Box::leak(Box::new(<Obj_1__true_>::zero_init()));
            __invoke_0(__p, RvalueRef::bind(f), RvalueRef::bind(args));
            __p
        });
        (&raw mut (*this).error_).write(std::ptr::null_mut());
    }
}
impl std_expected_Obj_1__true___Obj_2__true__ {
    pub unsafe fn constructor_15_6(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_error_t,
        f: RvalueRef<FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>>,
        error: LvalueRef<Obj_2__true_>,
    ) {
        let f = (f.as_ptr() as *mut FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>);
        let error = (error.as_ptr() as *mut Obj_2__true_);
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        (&raw mut (*this).error_).write({
            let __p: *mut Obj_2__true_ = Box::leak(Box::new(<Obj_2__true_>::zero_init()));
            __invoke_1(__p, RvalueRef::bind(f), LvalueRef::bind(error));
            __p
        });
    }
}
static mut copies__6: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut moves__9: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut copy_assigns__12: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
static mut move_assigns__17: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_expected_Obj_1__true___Obj_2__true__ {
    value_: *mut Obj_1__true_,
    error_: *mut Obj_2__true_,
}
impl std_expected_Obj_1__true___Obj_2__true__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: LvalueRef<Const<std_expected_Obj_1__true___Obj_2__true__>>,
    ) {
        let other = (other.as_ptr() as *const std_expected_Obj_1__true___Obj_2__true__);
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        (&raw mut (*this).error_).write(std::ptr::null_mut());
        if !(((*other).value_).is_null()) {
            (*this).value_ = {
                let __p: *mut Obj_1__true_ = Box::leak(Box::new(<Obj_1__true_>::zero_init()));
                Obj_1__true_::constructor_2(__p, LvalueRef::bind(&(*(*other).value_)));
                __p
            };
        } else {
            (*this).error_ = {
                let __p: *mut Obj_2__true_ = Box::leak(Box::new(<Obj_2__true_>::zero_init()));
                Obj_2__true_::constructor_2(__p, LvalueRef::bind(&(*(*other).error_)));
                __p
            };
        }
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_expected_Obj_1__true___Obj_2__true__>,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__);
        let other = (other.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__);
        if (!(((*this).value_).is_null())) && (!(((*other).value_).is_null())) {
            swap(
                ((*this).value_).bind_lvalue(),
                ((*other).value_).bind_lvalue(),
            );
        } else if (!(((*this).error_).is_null())) && (!(((*other).error_).is_null())) {
            swap(
                ((*this).error_).bind_lvalue(),
                ((*other).error_).bind_lvalue(),
            );
        } else if ((*this).value_).is_null() {
            std_expected_Obj_1__true___Obj_2__true__::swap(
                LvalueRef::bind(&raw mut (*other)),
                LvalueRef::bind(&mut (*this)),
            );
        } else {
            object!(
                error,
                Obj_2__true_::constructor_3(RvalueRef::bind(&mut (*(*other).error_)))
            );
            {
                let __p = (*other).error_;
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*other).error_ = std::ptr::null_mut();
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                (*other).value_ = {
                    let __p: *mut Obj_1__true_ = Box::leak(Box::new(<Obj_1__true_>::zero_init()));
                    Obj_1__true_::constructor_3(__p, RvalueRef::bind(&mut (*(*this).value_)));
                    __p
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    (*other).error_ = {
                        let __p: *mut Obj_2__true_ =
                            Box::leak(Box::new(<Obj_2__true_>::zero_init()));
                        Obj_2__true_::constructor_3(__p, RvalueRef::bind(&mut error));
                        __p
                    };
                    ::libcc2rs::rethrow();
                }
                _ => unreachable!(),
            };
            {
                let __p = (*this).value_;
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).value_ = std::ptr::null_mut();
            (*this).error_ = {
                let __p: *mut Obj_2__true_ = Box::leak(Box::new(<Obj_2__true_>::zero_init()));
                Obj_2__true_::constructor_3(__p, RvalueRef::bind(&mut error));
                __p
            };
        }
    }
    pub unsafe fn operator_arrow_26(this: LvalueRef<Const<Self>>) -> *const Obj_1__true_ {
        let this = (this.as_ptr() as *const std_expected_Obj_1__true___Obj_2__true__);
        return ((*this).value_).cast_const();
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_expected_Obj_1__true___Obj_2__true__);
        return !(((*this).value_).is_null());
    }
    pub unsafe fn error_38(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Obj_2__true_>> {
        let this = (this.as_ptr() as *const std_expected_Obj_1__true___Obj_2__true__);
        return LvalueRef::bind(&(*(*this).error_));
    }
    pub unsafe fn transform_error_49_class__lambda_at_expected_exceptions_cpp_102_32_(
        this: LvalueRef<Self>,
        __return: *mut std_expected_Obj_1__true___Obj_2__true__,
        f: RvalueRef<FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__);
        let f = (f.as_ptr() as *mut FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>);
        if !(((*this).value_).is_null()) {
            std_expected_Obj_1__true___Obj_2__true__::constructor_10_2(
                __return,
                Tag::new(),
                LvalueRef::bind(&mut (*(*this).value_)),
            );
            return;
        }
        std_expected_Obj_1__true___Obj_2__true__::constructor_15_6(
            __return,
            <std_cpp2rust_invoke_error_t>::default(),
            RvalueRef::bind(f),
            LvalueRef::bind(&mut (*(*this).error_)),
        );
        return;
    }
    pub unsafe fn transform_56_class__lambda_at_expected_exceptions_cpp_100_29_(
        this: RvalueRef<Self>,
        __return: *mut std_expected_Obj_1__true___Obj_2__true__,
        f: RvalueRef<FnPtr<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__);
        let f = (f.as_ptr() as *mut FnPtr<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>);
        if !(((*this).value_).is_null()) {
            std_expected_Obj_1__true___Obj_2__true__::constructor_14_5(
                __return,
                <std_cpp2rust_invoke_value_t>::default(),
                RvalueRef::bind(f),
                RvalueRef::bind(&mut (*(*this).value_)),
            );
            return;
        }
        std_expected_Obj_1__true___Obj_2__true__::constructor_12_4(
            __return,
            (*libcc2rs::LazyStatic::get(&raw mut unexpect_20)),
            RvalueRef::bind(&mut (*(*this).error_)),
        );
        return;
    }
    unsafe fn assign_value_63_struct_Obj_1__true__ref(
        this: LvalueRef<Self>,
        value: LvalueRef<Obj_1__true_>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__);
        let value = (value.as_ptr() as *mut Obj_1__true_);
        if !(((*this).value_).is_null()) {
            assign!((*(*this).value_) = (*value));
            return;
        }
        ({
            let _to: *mut *mut Obj_1__true_ = &mut (*this).value_;
            let _from: *mut *mut Obj_2__true_ = &mut (*this).error_;
            cpp2rust_reinit_expected_21(
                LvalueRef::bind(_to),
                LvalueRef::bind(_from),
                LvalueRef::bind(value),
            )
        });
    }
    unsafe fn assign_value_63_struct_Obj_1__true_(
        this: LvalueRef<Self>,
        value: RvalueRef<Obj_1__true_>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__);
        let value = (value.as_ptr() as *mut Obj_1__true_);
        if !(((*this).value_).is_null()) {
            assign!((*(*this).value_) = RvalueRef((*value)));
            return;
        }
        ({
            let _to: *mut *mut Obj_1__true_ = &mut (*this).value_;
            let _from: *mut *mut Obj_2__true_ = &mut (*this).error_;
            cpp2rust_reinit_expected_22(
                LvalueRef::bind(_to),
                LvalueRef::bind(_from),
                RvalueRef::bind(value),
            )
        });
    }
    unsafe fn assign_error_64_struct_Obj_2__true__ref(
        this: LvalueRef<Self>,
        error: LvalueRef<Obj_2__true_>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__);
        let error = (error.as_ptr() as *mut Obj_2__true_);
        if !(((*this).error_).is_null()) {
            assign!((*(*this).error_) = (*error));
            return;
        }
        ({
            let _to: *mut *mut Obj_2__true_ = &mut (*this).error_;
            let _from: *mut *mut Obj_1__true_ = &mut (*this).value_;
            cpp2rust_reinit_expected_23(
                LvalueRef::bind(_to),
                LvalueRef::bind(_from),
                LvalueRef::bind(error),
            )
        });
    }
    unsafe fn assign_error_64_struct_Obj_2__true_(
        this: LvalueRef<Self>,
        error: RvalueRef<Obj_2__true_>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__);
        let error = (error.as_ptr() as *mut Obj_2__true_);
        if !(((*this).error_).is_null()) {
            assign!((*(*this).error_) = RvalueRef((*error)));
            return;
        }
        ({
            let _to: *mut *mut Obj_2__true_ = &mut (*this).error_;
            let _from: *mut *mut Obj_1__true_ = &mut (*this).value_;
            cpp2rust_reinit_expected_24(
                LvalueRef::bind(_to),
                LvalueRef::bind(_from),
                RvalueRef::bind(error),
            )
        });
    }
}
impl Destructible for std_expected_Obj_1__true___Obj_2__true__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__);
        {
            let __p = (*this).value_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        {
            let __p = (*this).error_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl CopyAssignable for std_expected_Obj_1__true___Obj_2__true__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_expected_Obj_1__true___Obj_2__true__>>,
    ) -> LvalueRef<std_expected_Obj_1__true___Obj_2__true__> {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__);
        let other = (other.as_ptr() as *const std_expected_Obj_1__true___Obj_2__true__);
        if (((this).cast_const()) == (other)) {
            return LvalueRef::bind(&mut (*this));
        }
        if !(((*other).value_).is_null()) {
            std_expected_Obj_1__true___Obj_2__true__::assign_value_63_struct_Obj_1__true__ref(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut (*(*other).value_)),
            );
        } else {
            std_expected_Obj_1__true___Obj_2__true__::assign_error_64_struct_Obj_2__true__ref(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut (*(*other).error_)),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_expected_Obj_1__true___Obj_2__true__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_expected_Obj_1__true___Obj_2__true__>,
    ) -> LvalueRef<std_expected_Obj_1__true___Obj_2__true__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__);
        let other = (other.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__);
        if ((this) == (other)) {
            return LvalueRef::bind(&mut (*this));
        }
        if !(((*other).value_).is_null()) {
            std_expected_Obj_1__true___Obj_2__true__::assign_value_63_struct_Obj_1__true_(
                LvalueRef::bind(this),
                RvalueRef::bind(&mut (*(*other).value_)),
            );
        } else {
            std_expected_Obj_1__true___Obj_2__true__::assign_error_64_struct_Obj_2__true_(
                LvalueRef::bind(this),
                RvalueRef::bind(&mut (*(*other).error_)),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_expected_Obj_1__false___Obj_2__true__ {
    pub unsafe fn constructor_10_1(this: *mut Self, mut _a0: Tag<()>, args: RvalueRef<i32>) {
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).value_).write({
            let __p: *mut Obj_1__false_ = Box::leak(Box::new(<Obj_1__false_>::zero_init()));
            Obj_1__false_::constructor_1(__p, (*args));
            __p
        });
        (&raw mut (*this).error_).write(std::ptr::null_mut());
    }
}
impl std_expected_Obj_1__false___Obj_2__true__ {
    pub unsafe fn constructor_10_2(
        this: *mut Self,
        mut _a0: Tag<()>,
        args: LvalueRef<Obj_1__false_>,
    ) {
        let args = (args.as_ptr() as *mut Obj_1__false_);
        (&raw mut (*this).value_).write({
            let __p: *mut Obj_1__false_ = Box::leak(Box::new(<Obj_1__false_>::zero_init()));
            Obj_1__false_::constructor_2(__p, LvalueRef::bind(args));
            __p
        });
        (&raw mut (*this).error_).write(std::ptr::null_mut());
    }
}
impl std_expected_Obj_1__false___Obj_2__true__ {
    pub unsafe fn constructor_12_3(this: *mut Self, mut _a0: std_unexpect_t, args: RvalueRef<i32>) {
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        (&raw mut (*this).error_).write({
            let __p: *mut Obj_2__true_ = Box::leak(Box::new(<Obj_2__true_>::zero_init()));
            Obj_2__true_::constructor_1(__p, (*args));
            __p
        });
    }
}
impl std_expected_Obj_1__false___Obj_2__true__ {
    pub unsafe fn constructor_12_4(
        this: *mut Self,
        mut _a0: std_unexpect_t,
        args: RvalueRef<Obj_2__true_>,
    ) {
        let args = (args.as_ptr() as *mut Obj_2__true_);
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        (&raw mut (*this).error_).write({
            let __p: *mut Obj_2__true_ = Box::leak(Box::new(<Obj_2__true_>::zero_init()));
            Obj_2__true_::constructor_3(__p, RvalueRef::bind(args));
            __p
        });
    }
}
impl std_expected_Obj_1__false___Obj_2__true__ {
    pub unsafe fn constructor_14_5(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_value_t,
        f: RvalueRef<FnPtr<fn(*mut Obj_1__false_, RvalueRef<Obj_1__false_>)>>,
        args: RvalueRef<Obj_1__false_>,
    ) {
        let f = (f.as_ptr() as *mut FnPtr<fn(*mut Obj_1__false_, RvalueRef<Obj_1__false_>)>);
        let args = (args.as_ptr() as *mut Obj_1__false_);
        (&raw mut (*this).value_).write({
            let __p: *mut Obj_1__false_ = Box::leak(Box::new(<Obj_1__false_>::zero_init()));
            __invoke_2(__p, RvalueRef::bind(f), RvalueRef::bind(args));
            __p
        });
        (&raw mut (*this).error_).write(std::ptr::null_mut());
    }
}
impl std_expected_Obj_1__false___Obj_2__true__ {
    pub unsafe fn constructor_15_6(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_error_t,
        f: RvalueRef<FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>>,
        error: LvalueRef<Obj_2__true_>,
    ) {
        let f = (f.as_ptr() as *mut FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>);
        let error = (error.as_ptr() as *mut Obj_2__true_);
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        (&raw mut (*this).error_).write({
            let __p: *mut Obj_2__true_ = Box::leak(Box::new(<Obj_2__true_>::zero_init()));
            __invoke_3(__p, RvalueRef::bind(f), LvalueRef::bind(error));
            __p
        });
    }
}
static mut copies__25: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut moves__27: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut copy_assigns__29: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && ((false) || (true)) });
static mut move_assigns__32: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && ((false) || (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_expected_Obj_1__false___Obj_2__true__ {
    value_: *mut Obj_1__false_,
    error_: *mut Obj_2__true_,
}
impl std_expected_Obj_1__false___Obj_2__true__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: LvalueRef<Const<std_expected_Obj_1__false___Obj_2__true__>>,
    ) {
        let other = (other.as_ptr() as *const std_expected_Obj_1__false___Obj_2__true__);
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        (&raw mut (*this).error_).write(std::ptr::null_mut());
        if !(((*other).value_).is_null()) {
            (*this).value_ = {
                let __p: *mut Obj_1__false_ = Box::leak(Box::new(<Obj_1__false_>::zero_init()));
                Obj_1__false_::constructor_2(__p, LvalueRef::bind(&(*(*other).value_)));
                __p
            };
        } else {
            (*this).error_ = {
                let __p: *mut Obj_2__true_ = Box::leak(Box::new(<Obj_2__true_>::zero_init()));
                Obj_2__true_::constructor_2(__p, LvalueRef::bind(&(*(*other).error_)));
                __p
            };
        }
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_expected_Obj_1__false___Obj_2__true__>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__);
        let other = (other.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__);
        if (!(((*this).value_).is_null())) && (!(((*other).value_).is_null())) {
            swap(
                ((*this).value_).bind_lvalue(),
                ((*other).value_).bind_lvalue(),
            );
        } else if (!(((*this).error_).is_null())) && (!(((*other).error_).is_null())) {
            swap(
                ((*this).error_).bind_lvalue(),
                ((*other).error_).bind_lvalue(),
            );
        } else if ((*this).value_).is_null() {
            std_expected_Obj_1__false___Obj_2__true__::swap(
                LvalueRef::bind(&raw mut (*other)),
                LvalueRef::bind(&mut (*this)),
            );
        } else {
            object!(
                error,
                Obj_2__true_::constructor_3(RvalueRef::bind(&mut (*(*other).error_)))
            );
            {
                let __p = (*other).error_;
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*other).error_ = std::ptr::null_mut();
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                (*other).value_ = {
                    let __p: *mut Obj_1__false_ = Box::leak(Box::new(<Obj_1__false_>::zero_init()));
                    Obj_1__false_::constructor_3(__p, RvalueRef::bind(&mut (*(*this).value_)));
                    __p
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    (*other).error_ = {
                        let __p: *mut Obj_2__true_ =
                            Box::leak(Box::new(<Obj_2__true_>::zero_init()));
                        Obj_2__true_::constructor_3(__p, RvalueRef::bind(&mut error));
                        __p
                    };
                    ::libcc2rs::rethrow();
                }
                _ => unreachable!(),
            };
            {
                let __p = (*this).value_;
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).value_ = std::ptr::null_mut();
            (*this).error_ = {
                let __p: *mut Obj_2__true_ = Box::leak(Box::new(<Obj_2__true_>::zero_init()));
                Obj_2__true_::constructor_3(__p, RvalueRef::bind(&mut error));
                __p
            };
        }
    }
    pub unsafe fn operator_arrow_26(this: LvalueRef<Const<Self>>) -> *const Obj_1__false_ {
        let this = (this.as_ptr() as *const std_expected_Obj_1__false___Obj_2__true__);
        return ((*this).value_).cast_const();
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_expected_Obj_1__false___Obj_2__true__);
        return !(((*this).value_).is_null());
    }
    pub unsafe fn error_38(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Obj_2__true_>> {
        let this = (this.as_ptr() as *const std_expected_Obj_1__false___Obj_2__true__);
        return LvalueRef::bind(&(*(*this).error_));
    }
    pub unsafe fn transform_error_49_class__lambda_at_expected_exceptions_cpp_102_32_(
        this: LvalueRef<Self>,
        __return: *mut std_expected_Obj_1__false___Obj_2__true__,
        f: RvalueRef<FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__);
        let f = (f.as_ptr() as *mut FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>);
        if !(((*this).value_).is_null()) {
            std_expected_Obj_1__false___Obj_2__true__::constructor_10_2(
                __return,
                Tag::new(),
                LvalueRef::bind(&mut (*(*this).value_)),
            );
            return;
        }
        std_expected_Obj_1__false___Obj_2__true__::constructor_15_6(
            __return,
            <std_cpp2rust_invoke_error_t>::default(),
            RvalueRef::bind(f),
            LvalueRef::bind(&mut (*(*this).error_)),
        );
        return;
    }
    pub unsafe fn transform_56_class__lambda_at_expected_exceptions_cpp_100_29_(
        this: RvalueRef<Self>,
        __return: *mut std_expected_Obj_1__false___Obj_2__true__,
        f: RvalueRef<FnPtr<fn(*mut Obj_1__false_, RvalueRef<Obj_1__false_>)>>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__);
        let f = (f.as_ptr() as *mut FnPtr<fn(*mut Obj_1__false_, RvalueRef<Obj_1__false_>)>);
        if !(((*this).value_).is_null()) {
            std_expected_Obj_1__false___Obj_2__true__::constructor_14_5(
                __return,
                <std_cpp2rust_invoke_value_t>::default(),
                RvalueRef::bind(f),
                RvalueRef::bind(&mut (*(*this).value_)),
            );
            return;
        }
        std_expected_Obj_1__false___Obj_2__true__::constructor_12_4(
            __return,
            (*libcc2rs::LazyStatic::get(&raw mut unexpect_20)),
            RvalueRef::bind(&mut (*(*this).error_)),
        );
        return;
    }
    unsafe fn assign_value_63_struct_Obj_1__false__ref(
        this: LvalueRef<Self>,
        value: LvalueRef<Obj_1__false_>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__);
        let value = (value.as_ptr() as *mut Obj_1__false_);
        if !(((*this).value_).is_null()) {
            assign!((*(*this).value_) = (*value));
            return;
        }
        ({
            let _to: *mut *mut Obj_1__false_ = &mut (*this).value_;
            let _from: *mut *mut Obj_2__true_ = &mut (*this).error_;
            cpp2rust_reinit_expected_34(
                LvalueRef::bind(_to),
                LvalueRef::bind(_from),
                LvalueRef::bind(value),
            )
        });
    }
    unsafe fn assign_value_63_struct_Obj_1__false_(
        this: LvalueRef<Self>,
        value: RvalueRef<Obj_1__false_>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__);
        let value = (value.as_ptr() as *mut Obj_1__false_);
        if !(((*this).value_).is_null()) {
            assign!((*(*this).value_) = RvalueRef((*value)));
            return;
        }
        ({
            let _to: *mut *mut Obj_1__false_ = &mut (*this).value_;
            let _from: *mut *mut Obj_2__true_ = &mut (*this).error_;
            cpp2rust_reinit_expected_35(
                LvalueRef::bind(_to),
                LvalueRef::bind(_from),
                RvalueRef::bind(value),
            )
        });
    }
    unsafe fn assign_error_64_struct_Obj_2__true__ref(
        this: LvalueRef<Self>,
        error: LvalueRef<Obj_2__true_>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__);
        let error = (error.as_ptr() as *mut Obj_2__true_);
        if !(((*this).error_).is_null()) {
            assign!((*(*this).error_) = (*error));
            return;
        }
        ({
            let _to: *mut *mut Obj_2__true_ = &mut (*this).error_;
            let _from: *mut *mut Obj_1__false_ = &mut (*this).value_;
            cpp2rust_reinit_expected_36(
                LvalueRef::bind(_to),
                LvalueRef::bind(_from),
                LvalueRef::bind(error),
            )
        });
    }
    unsafe fn assign_error_64_struct_Obj_2__true_(
        this: LvalueRef<Self>,
        error: RvalueRef<Obj_2__true_>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__);
        let error = (error.as_ptr() as *mut Obj_2__true_);
        if !(((*this).error_).is_null()) {
            assign!((*(*this).error_) = RvalueRef((*error)));
            return;
        }
        ({
            let _to: *mut *mut Obj_2__true_ = &mut (*this).error_;
            let _from: *mut *mut Obj_1__false_ = &mut (*this).value_;
            cpp2rust_reinit_expected_37(
                LvalueRef::bind(_to),
                LvalueRef::bind(_from),
                RvalueRef::bind(error),
            )
        });
    }
}
impl Destructible for std_expected_Obj_1__false___Obj_2__true__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__);
        {
            let __p = (*this).value_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        {
            let __p = (*this).error_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl CopyAssignable for std_expected_Obj_1__false___Obj_2__true__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_expected_Obj_1__false___Obj_2__true__>>,
    ) -> LvalueRef<std_expected_Obj_1__false___Obj_2__true__> {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__);
        let other = (other.as_ptr() as *const std_expected_Obj_1__false___Obj_2__true__);
        if (((this).cast_const()) == (other)) {
            return LvalueRef::bind(&mut (*this));
        }
        if !(((*other).value_).is_null()) {
            std_expected_Obj_1__false___Obj_2__true__::assign_value_63_struct_Obj_1__false__ref(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut (*(*other).value_)),
            );
        } else {
            std_expected_Obj_1__false___Obj_2__true__::assign_error_64_struct_Obj_2__true__ref(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut (*(*other).error_)),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_expected_Obj_1__false___Obj_2__true__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_expected_Obj_1__false___Obj_2__true__>,
    ) -> LvalueRef<std_expected_Obj_1__false___Obj_2__true__> {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__);
        let other = (other.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__);
        if ((this) == (other)) {
            return LvalueRef::bind(&mut (*this));
        }
        if !(((*other).value_).is_null()) {
            std_expected_Obj_1__false___Obj_2__true__::assign_value_63_struct_Obj_1__false_(
                LvalueRef::bind(this),
                RvalueRef::bind(&mut (*(*other).value_)),
            );
        } else {
            std_expected_Obj_1__false___Obj_2__true__::assign_error_64_struct_Obj_2__true_(
                LvalueRef::bind(this),
                RvalueRef::bind(&mut (*(*other).error_)),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_expected_Obj_1__true___Obj_2__false__ {
    pub unsafe fn constructor_10_1(this: *mut Self, mut _a0: Tag<()>, args: RvalueRef<i32>) {
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).value_).write({
            let __p: *mut Obj_1__true_ = Box::leak(Box::new(<Obj_1__true_>::zero_init()));
            Obj_1__true_::constructor_1(__p, (*args));
            __p
        });
        (&raw mut (*this).error_).write(std::ptr::null_mut());
    }
}
impl std_expected_Obj_1__true___Obj_2__false__ {
    pub unsafe fn constructor_10_2(
        this: *mut Self,
        mut _a0: Tag<()>,
        args: LvalueRef<Obj_1__true_>,
    ) {
        let args = (args.as_ptr() as *mut Obj_1__true_);
        (&raw mut (*this).value_).write({
            let __p: *mut Obj_1__true_ = Box::leak(Box::new(<Obj_1__true_>::zero_init()));
            Obj_1__true_::constructor_2(__p, LvalueRef::bind(args));
            __p
        });
        (&raw mut (*this).error_).write(std::ptr::null_mut());
    }
}
impl std_expected_Obj_1__true___Obj_2__false__ {
    pub unsafe fn constructor_12_3(this: *mut Self, mut _a0: std_unexpect_t, args: RvalueRef<i32>) {
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        (&raw mut (*this).error_).write({
            let __p: *mut Obj_2__false_ = Box::leak(Box::new(<Obj_2__false_>::zero_init()));
            Obj_2__false_::constructor_1(__p, (*args));
            __p
        });
    }
}
impl std_expected_Obj_1__true___Obj_2__false__ {
    pub unsafe fn constructor_12_4(
        this: *mut Self,
        mut _a0: std_unexpect_t,
        args: RvalueRef<Obj_2__false_>,
    ) {
        let args = (args.as_ptr() as *mut Obj_2__false_);
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        (&raw mut (*this).error_).write({
            let __p: *mut Obj_2__false_ = Box::leak(Box::new(<Obj_2__false_>::zero_init()));
            Obj_2__false_::constructor_3(__p, RvalueRef::bind(args));
            __p
        });
    }
}
impl std_expected_Obj_1__true___Obj_2__false__ {
    pub unsafe fn constructor_14_5(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_value_t,
        f: RvalueRef<FnPtr<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>>,
        args: RvalueRef<Obj_1__true_>,
    ) {
        let f = (f.as_ptr() as *mut FnPtr<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>);
        let args = (args.as_ptr() as *mut Obj_1__true_);
        (&raw mut (*this).value_).write({
            let __p: *mut Obj_1__true_ = Box::leak(Box::new(<Obj_1__true_>::zero_init()));
            __invoke_4(__p, RvalueRef::bind(f), RvalueRef::bind(args));
            __p
        });
        (&raw mut (*this).error_).write(std::ptr::null_mut());
    }
}
impl std_expected_Obj_1__true___Obj_2__false__ {
    pub unsafe fn constructor_15_6(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_error_t,
        f: RvalueRef<FnPtr<fn(*mut Obj_2__false_, LvalueRef<Const<Obj_2__false_>>)>>,
        error: LvalueRef<Obj_2__false_>,
    ) {
        let f = (f.as_ptr() as *mut FnPtr<fn(*mut Obj_2__false_, LvalueRef<Const<Obj_2__false_>>)>);
        let error = (error.as_ptr() as *mut Obj_2__false_);
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        (&raw mut (*this).error_).write({
            let __p: *mut Obj_2__false_ = Box::leak(Box::new(<Obj_2__false_>::zero_init()));
            __invoke_5(__p, RvalueRef::bind(f), LvalueRef::bind(error));
            __p
        });
    }
}
static mut copies__38: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut moves__40: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut copy_assigns__42: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && ((true) || (false)) });
static mut move_assigns__45: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && ((true) || (false)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_expected_Obj_1__true___Obj_2__false__ {
    value_: *mut Obj_1__true_,
    error_: *mut Obj_2__false_,
}
impl std_expected_Obj_1__true___Obj_2__false__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: LvalueRef<Const<std_expected_Obj_1__true___Obj_2__false__>>,
    ) {
        let other = (other.as_ptr() as *const std_expected_Obj_1__true___Obj_2__false__);
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        (&raw mut (*this).error_).write(std::ptr::null_mut());
        if !(((*other).value_).is_null()) {
            (*this).value_ = {
                let __p: *mut Obj_1__true_ = Box::leak(Box::new(<Obj_1__true_>::zero_init()));
                Obj_1__true_::constructor_2(__p, LvalueRef::bind(&(*(*other).value_)));
                __p
            };
        } else {
            (*this).error_ = {
                let __p: *mut Obj_2__false_ = Box::leak(Box::new(<Obj_2__false_>::zero_init()));
                Obj_2__false_::constructor_2(__p, LvalueRef::bind(&(*(*other).error_)));
                __p
            };
        }
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_expected_Obj_1__true___Obj_2__false__>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__);
        let other = (other.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__);
        if (!(((*this).value_).is_null())) && (!(((*other).value_).is_null())) {
            swap(
                ((*this).value_).bind_lvalue(),
                ((*other).value_).bind_lvalue(),
            );
        } else if (!(((*this).error_).is_null())) && (!(((*other).error_).is_null())) {
            swap(
                ((*this).error_).bind_lvalue(),
                ((*other).error_).bind_lvalue(),
            );
        } else if ((*this).value_).is_null() {
            std_expected_Obj_1__true___Obj_2__false__::swap(
                LvalueRef::bind(&raw mut (*other)),
                LvalueRef::bind(&mut (*this)),
            );
        } else {
            object!(
                value,
                Obj_1__true_::constructor_3(RvalueRef::bind(&mut (*(*this).value_)))
            );
            {
                let __p = (*this).value_;
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).value_ = std::ptr::null_mut();
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                (*this).error_ = {
                    let __p: *mut Obj_2__false_ = Box::leak(Box::new(<Obj_2__false_>::zero_init()));
                    Obj_2__false_::constructor_3(__p, RvalueRef::bind(&mut (*(*other).error_)));
                    __p
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    (*this).value_ = {
                        let __p: *mut Obj_1__true_ =
                            Box::leak(Box::new(<Obj_1__true_>::zero_init()));
                        Obj_1__true_::constructor_3(__p, RvalueRef::bind(&mut value));
                        __p
                    };
                    ::libcc2rs::rethrow();
                }
                _ => unreachable!(),
            };
            {
                let __p = (*other).error_;
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*other).error_ = std::ptr::null_mut();
            (*other).value_ = {
                let __p: *mut Obj_1__true_ = Box::leak(Box::new(<Obj_1__true_>::zero_init()));
                Obj_1__true_::constructor_3(__p, RvalueRef::bind(&mut value));
                __p
            };
        }
    }
    pub unsafe fn operator_arrow_26(this: LvalueRef<Const<Self>>) -> *const Obj_1__true_ {
        let this = (this.as_ptr() as *const std_expected_Obj_1__true___Obj_2__false__);
        return ((*this).value_).cast_const();
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_expected_Obj_1__true___Obj_2__false__);
        return !(((*this).value_).is_null());
    }
    pub unsafe fn error_38(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Obj_2__false_>> {
        let this = (this.as_ptr() as *const std_expected_Obj_1__true___Obj_2__false__);
        return LvalueRef::bind(&(*(*this).error_));
    }
    pub unsafe fn transform_error_49_class__lambda_at_expected_exceptions_cpp_102_32_(
        this: LvalueRef<Self>,
        __return: *mut std_expected_Obj_1__true___Obj_2__false__,
        f: RvalueRef<FnPtr<fn(*mut Obj_2__false_, LvalueRef<Const<Obj_2__false_>>)>>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__);
        let f = (f.as_ptr() as *mut FnPtr<fn(*mut Obj_2__false_, LvalueRef<Const<Obj_2__false_>>)>);
        if !(((*this).value_).is_null()) {
            std_expected_Obj_1__true___Obj_2__false__::constructor_10_2(
                __return,
                Tag::new(),
                LvalueRef::bind(&mut (*(*this).value_)),
            );
            return;
        }
        std_expected_Obj_1__true___Obj_2__false__::constructor_15_6(
            __return,
            <std_cpp2rust_invoke_error_t>::default(),
            RvalueRef::bind(f),
            LvalueRef::bind(&mut (*(*this).error_)),
        );
        return;
    }
    pub unsafe fn transform_56_class__lambda_at_expected_exceptions_cpp_100_29_(
        this: RvalueRef<Self>,
        __return: *mut std_expected_Obj_1__true___Obj_2__false__,
        f: RvalueRef<FnPtr<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__);
        let f = (f.as_ptr() as *mut FnPtr<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>);
        if !(((*this).value_).is_null()) {
            std_expected_Obj_1__true___Obj_2__false__::constructor_14_5(
                __return,
                <std_cpp2rust_invoke_value_t>::default(),
                RvalueRef::bind(f),
                RvalueRef::bind(&mut (*(*this).value_)),
            );
            return;
        }
        std_expected_Obj_1__true___Obj_2__false__::constructor_12_4(
            __return,
            (*libcc2rs::LazyStatic::get(&raw mut unexpect_20)),
            RvalueRef::bind(&mut (*(*this).error_)),
        );
        return;
    }
    unsafe fn assign_value_63_struct_Obj_1__true__ref(
        this: LvalueRef<Self>,
        value: LvalueRef<Obj_1__true_>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__);
        let value = (value.as_ptr() as *mut Obj_1__true_);
        if !(((*this).value_).is_null()) {
            assign!((*(*this).value_) = (*value));
            return;
        }
        ({
            let _to: *mut *mut Obj_1__true_ = &mut (*this).value_;
            let _from: *mut *mut Obj_2__false_ = &mut (*this).error_;
            cpp2rust_reinit_expected_47(
                LvalueRef::bind(_to),
                LvalueRef::bind(_from),
                LvalueRef::bind(value),
            )
        });
    }
    unsafe fn assign_value_63_struct_Obj_1__true_(
        this: LvalueRef<Self>,
        value: RvalueRef<Obj_1__true_>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__);
        let value = (value.as_ptr() as *mut Obj_1__true_);
        if !(((*this).value_).is_null()) {
            assign!((*(*this).value_) = RvalueRef((*value)));
            return;
        }
        ({
            let _to: *mut *mut Obj_1__true_ = &mut (*this).value_;
            let _from: *mut *mut Obj_2__false_ = &mut (*this).error_;
            cpp2rust_reinit_expected_48(
                LvalueRef::bind(_to),
                LvalueRef::bind(_from),
                RvalueRef::bind(value),
            )
        });
    }
    unsafe fn assign_error_64_struct_Obj_2__false__ref(
        this: LvalueRef<Self>,
        error: LvalueRef<Obj_2__false_>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__);
        let error = (error.as_ptr() as *mut Obj_2__false_);
        if !(((*this).error_).is_null()) {
            assign!((*(*this).error_) = (*error));
            return;
        }
        ({
            let _to: *mut *mut Obj_2__false_ = &mut (*this).error_;
            let _from: *mut *mut Obj_1__true_ = &mut (*this).value_;
            cpp2rust_reinit_expected_49(
                LvalueRef::bind(_to),
                LvalueRef::bind(_from),
                LvalueRef::bind(error),
            )
        });
    }
    unsafe fn assign_error_64_struct_Obj_2__false_(
        this: LvalueRef<Self>,
        error: RvalueRef<Obj_2__false_>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__);
        let error = (error.as_ptr() as *mut Obj_2__false_);
        if !(((*this).error_).is_null()) {
            assign!((*(*this).error_) = RvalueRef((*error)));
            return;
        }
        ({
            let _to: *mut *mut Obj_2__false_ = &mut (*this).error_;
            let _from: *mut *mut Obj_1__true_ = &mut (*this).value_;
            cpp2rust_reinit_expected_50(
                LvalueRef::bind(_to),
                LvalueRef::bind(_from),
                RvalueRef::bind(error),
            )
        });
    }
}
impl Destructible for std_expected_Obj_1__true___Obj_2__false__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__);
        {
            let __p = (*this).value_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        {
            let __p = (*this).error_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl CopyAssignable for std_expected_Obj_1__true___Obj_2__false__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_expected_Obj_1__true___Obj_2__false__>>,
    ) -> LvalueRef<std_expected_Obj_1__true___Obj_2__false__> {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__);
        let other = (other.as_ptr() as *const std_expected_Obj_1__true___Obj_2__false__);
        if (((this).cast_const()) == (other)) {
            return LvalueRef::bind(&mut (*this));
        }
        if !(((*other).value_).is_null()) {
            std_expected_Obj_1__true___Obj_2__false__::assign_value_63_struct_Obj_1__true__ref(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut (*(*other).value_)),
            );
        } else {
            std_expected_Obj_1__true___Obj_2__false__::assign_error_64_struct_Obj_2__false__ref(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut (*(*other).error_)),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_expected_Obj_1__true___Obj_2__false__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_expected_Obj_1__true___Obj_2__false__>,
    ) -> LvalueRef<std_expected_Obj_1__true___Obj_2__false__> {
        let this = (this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__);
        let other = (other.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__);
        if ((this) == (other)) {
            return LvalueRef::bind(&mut (*this));
        }
        if !(((*other).value_).is_null()) {
            std_expected_Obj_1__true___Obj_2__false__::assign_value_63_struct_Obj_1__true_(
                LvalueRef::bind(this),
                RvalueRef::bind(&mut (*(*other).value_)),
            );
        } else {
            std_expected_Obj_1__true___Obj_2__false__::assign_error_64_struct_Obj_2__false_(
                LvalueRef::bind(this),
                RvalueRef::bind(&mut (*(*other).error_)),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_unexpect_t {
    __empty: u8,
}
pub static mut unexpect_20: libcc2rs::LazyStatic<std_unexpect_t> =
    libcc2rs::LazyStatic::new(|| unsafe { <std_unexpect_t>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_expected_unusable {
    __empty: u8,
}
impl std_cpp2rust_expected_unusable {}
pub unsafe fn cpp2rust_reinit_expected_21(
    to: LvalueRef<*mut Obj_1__true_>,
    from: LvalueRef<*mut Obj_2__true_>,
    arg: LvalueRef<Obj_1__true_>,
) {
    let to = (to.as_ptr() as *mut *mut Obj_1__true_);
    let from = (from.as_ptr() as *mut *mut Obj_2__true_);
    let arg = (arg.as_ptr() as *mut Obj_1__true_);
    {
        {
            object!(object, Obj_1__true_::constructor_2(LvalueRef::bind(arg)));
            {
                let __p = (*from);
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*from) = std::ptr::null_mut();
            (*to) = {
                let __p: *mut Obj_1__true_ = Box::leak(Box::new(<Obj_1__true_>::zero_init()));
                Obj_1__true_::constructor_3(__p, RvalueRef::bind(&mut object));
                __p
            };
        }
    }
}
pub unsafe fn cpp2rust_reinit_expected_23(
    to: LvalueRef<*mut Obj_2__true_>,
    from: LvalueRef<*mut Obj_1__true_>,
    arg: LvalueRef<Obj_2__true_>,
) {
    let to = (to.as_ptr() as *mut *mut Obj_2__true_);
    let from = (from.as_ptr() as *mut *mut Obj_1__true_);
    let arg = (arg.as_ptr() as *mut Obj_2__true_);
    {
        {
            object!(object, Obj_2__true_::constructor_2(LvalueRef::bind(arg)));
            {
                let __p = (*from);
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*from) = std::ptr::null_mut();
            (*to) = {
                let __p: *mut Obj_2__true_ = Box::leak(Box::new(<Obj_2__true_>::zero_init()));
                Obj_2__true_::constructor_3(__p, RvalueRef::bind(&mut object));
                __p
            };
        }
    }
}
pub unsafe fn cpp2rust_reinit_expected_22(
    to: LvalueRef<*mut Obj_1__true_>,
    from: LvalueRef<*mut Obj_2__true_>,
    arg: RvalueRef<Obj_1__true_>,
) {
    let to = (to.as_ptr() as *mut *mut Obj_1__true_);
    let from = (from.as_ptr() as *mut *mut Obj_2__true_);
    let arg = (arg.as_ptr() as *mut Obj_1__true_);
    {
        {
            let __p = (*from);
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*from) = std::ptr::null_mut();
        (*to) = {
            let __p: *mut Obj_1__true_ = Box::leak(Box::new(<Obj_1__true_>::zero_init()));
            Obj_1__true_::constructor_3(__p, RvalueRef::bind(arg));
            __p
        };
    }
}
pub unsafe fn cpp2rust_reinit_expected_24(
    to: LvalueRef<*mut Obj_2__true_>,
    from: LvalueRef<*mut Obj_1__true_>,
    arg: RvalueRef<Obj_2__true_>,
) {
    let to = (to.as_ptr() as *mut *mut Obj_2__true_);
    let from = (from.as_ptr() as *mut *mut Obj_1__true_);
    let arg = (arg.as_ptr() as *mut Obj_2__true_);
    {
        {
            let __p = (*from);
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*from) = std::ptr::null_mut();
        (*to) = {
            let __p: *mut Obj_2__true_ = Box::leak(Box::new(<Obj_2__true_>::zero_init()));
            Obj_2__true_::constructor_3(__p, RvalueRef::bind(arg));
            __p
        };
    }
}
pub unsafe fn cpp2rust_reinit_expected_34(
    to: LvalueRef<*mut Obj_1__false_>,
    from: LvalueRef<*mut Obj_2__true_>,
    arg: LvalueRef<Obj_1__false_>,
) {
    let to = (to.as_ptr() as *mut *mut Obj_1__false_);
    let from = (from.as_ptr() as *mut *mut Obj_2__true_);
    let arg = (arg.as_ptr() as *mut Obj_1__false_);
    {
        {
            object!(
                saved,
                Obj_2__true_::constructor_3(RvalueRef::bind(&mut (*(*from))))
            );
            {
                let __p = (*from);
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*from) = std::ptr::null_mut();
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                (*to) = {
                    let __p: *mut Obj_1__false_ = Box::leak(Box::new(<Obj_1__false_>::zero_init()));
                    Obj_1__false_::constructor_2(__p, LvalueRef::bind(arg));
                    __p
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    (*from) = {
                        let __p: *mut Obj_2__true_ =
                            Box::leak(Box::new(<Obj_2__true_>::zero_init()));
                        Obj_2__true_::constructor_3(__p, RvalueRef::bind(&mut saved));
                        __p
                    };
                    ::libcc2rs::rethrow();
                }
                _ => unreachable!(),
            };
        }
    }
}
pub unsafe fn cpp2rust_reinit_expected_36(
    to: LvalueRef<*mut Obj_2__true_>,
    from: LvalueRef<*mut Obj_1__false_>,
    arg: LvalueRef<Obj_2__true_>,
) {
    let to = (to.as_ptr() as *mut *mut Obj_2__true_);
    let from = (from.as_ptr() as *mut *mut Obj_1__false_);
    let arg = (arg.as_ptr() as *mut Obj_2__true_);
    {
        {
            object!(object, Obj_2__true_::constructor_2(LvalueRef::bind(arg)));
            {
                let __p = (*from);
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*from) = std::ptr::null_mut();
            (*to) = {
                let __p: *mut Obj_2__true_ = Box::leak(Box::new(<Obj_2__true_>::zero_init()));
                Obj_2__true_::constructor_3(__p, RvalueRef::bind(&mut object));
                __p
            };
        }
    }
}
pub unsafe fn cpp2rust_reinit_expected_35(
    to: LvalueRef<*mut Obj_1__false_>,
    from: LvalueRef<*mut Obj_2__true_>,
    arg: RvalueRef<Obj_1__false_>,
) {
    let to = (to.as_ptr() as *mut *mut Obj_1__false_);
    let from = (from.as_ptr() as *mut *mut Obj_2__true_);
    let arg = (arg.as_ptr() as *mut Obj_1__false_);
    {
        {
            object!(
                saved,
                Obj_2__true_::constructor_3(RvalueRef::bind(&mut (*(*from))))
            );
            {
                let __p = (*from);
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*from) = std::ptr::null_mut();
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                (*to) = {
                    let __p: *mut Obj_1__false_ = Box::leak(Box::new(<Obj_1__false_>::zero_init()));
                    Obj_1__false_::constructor_3(__p, RvalueRef::bind(arg));
                    __p
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    (*from) = {
                        let __p: *mut Obj_2__true_ =
                            Box::leak(Box::new(<Obj_2__true_>::zero_init()));
                        Obj_2__true_::constructor_3(__p, RvalueRef::bind(&mut saved));
                        __p
                    };
                    ::libcc2rs::rethrow();
                }
                _ => unreachable!(),
            };
        }
    }
}
pub unsafe fn cpp2rust_reinit_expected_37(
    to: LvalueRef<*mut Obj_2__true_>,
    from: LvalueRef<*mut Obj_1__false_>,
    arg: RvalueRef<Obj_2__true_>,
) {
    let to = (to.as_ptr() as *mut *mut Obj_2__true_);
    let from = (from.as_ptr() as *mut *mut Obj_1__false_);
    let arg = (arg.as_ptr() as *mut Obj_2__true_);
    {
        {
            let __p = (*from);
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*from) = std::ptr::null_mut();
        (*to) = {
            let __p: *mut Obj_2__true_ = Box::leak(Box::new(<Obj_2__true_>::zero_init()));
            Obj_2__true_::constructor_3(__p, RvalueRef::bind(arg));
            __p
        };
    }
}
pub unsafe fn cpp2rust_reinit_expected_47(
    to: LvalueRef<*mut Obj_1__true_>,
    from: LvalueRef<*mut Obj_2__false_>,
    arg: LvalueRef<Obj_1__true_>,
) {
    let to = (to.as_ptr() as *mut *mut Obj_1__true_);
    let from = (from.as_ptr() as *mut *mut Obj_2__false_);
    let arg = (arg.as_ptr() as *mut Obj_1__true_);
    {
        {
            object!(object, Obj_1__true_::constructor_2(LvalueRef::bind(arg)));
            {
                let __p = (*from);
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*from) = std::ptr::null_mut();
            (*to) = {
                let __p: *mut Obj_1__true_ = Box::leak(Box::new(<Obj_1__true_>::zero_init()));
                Obj_1__true_::constructor_3(__p, RvalueRef::bind(&mut object));
                __p
            };
        }
    }
}
pub unsafe fn cpp2rust_reinit_expected_49(
    to: LvalueRef<*mut Obj_2__false_>,
    from: LvalueRef<*mut Obj_1__true_>,
    arg: LvalueRef<Obj_2__false_>,
) {
    let to = (to.as_ptr() as *mut *mut Obj_2__false_);
    let from = (from.as_ptr() as *mut *mut Obj_1__true_);
    let arg = (arg.as_ptr() as *mut Obj_2__false_);
    {
        {
            object!(
                saved,
                Obj_1__true_::constructor_3(RvalueRef::bind(&mut (*(*from))))
            );
            {
                let __p = (*from);
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*from) = std::ptr::null_mut();
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                (*to) = {
                    let __p: *mut Obj_2__false_ = Box::leak(Box::new(<Obj_2__false_>::zero_init()));
                    Obj_2__false_::constructor_2(__p, LvalueRef::bind(arg));
                    __p
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    (*from) = {
                        let __p: *mut Obj_1__true_ =
                            Box::leak(Box::new(<Obj_1__true_>::zero_init()));
                        Obj_1__true_::constructor_3(__p, RvalueRef::bind(&mut saved));
                        __p
                    };
                    ::libcc2rs::rethrow();
                }
                _ => unreachable!(),
            };
        }
    }
}
pub unsafe fn cpp2rust_reinit_expected_48(
    to: LvalueRef<*mut Obj_1__true_>,
    from: LvalueRef<*mut Obj_2__false_>,
    arg: RvalueRef<Obj_1__true_>,
) {
    let to = (to.as_ptr() as *mut *mut Obj_1__true_);
    let from = (from.as_ptr() as *mut *mut Obj_2__false_);
    let arg = (arg.as_ptr() as *mut Obj_1__true_);
    {
        {
            let __p = (*from);
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*from) = std::ptr::null_mut();
        (*to) = {
            let __p: *mut Obj_1__true_ = Box::leak(Box::new(<Obj_1__true_>::zero_init()));
            Obj_1__true_::constructor_3(__p, RvalueRef::bind(arg));
            __p
        };
    }
}
pub unsafe fn cpp2rust_reinit_expected_50(
    to: LvalueRef<*mut Obj_2__false_>,
    from: LvalueRef<*mut Obj_1__true_>,
    arg: RvalueRef<Obj_2__false_>,
) {
    let to = (to.as_ptr() as *mut *mut Obj_2__false_);
    let from = (from.as_ptr() as *mut *mut Obj_1__true_);
    let arg = (arg.as_ptr() as *mut Obj_2__false_);
    {
        {
            object!(
                saved,
                Obj_1__true_::constructor_3(RvalueRef::bind(&mut (*(*from))))
            );
            {
                let __p = (*from);
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*from) = std::ptr::null_mut();
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                (*to) = {
                    let __p: *mut Obj_2__false_ = Box::leak(Box::new(<Obj_2__false_>::zero_init()));
                    Obj_2__false_::constructor_3(__p, RvalueRef::bind(arg));
                    __p
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    (*from) = {
                        let __p: *mut Obj_1__true_ =
                            Box::leak(Box::new(<Obj_1__true_>::zero_init()));
                        Obj_1__true_::constructor_3(__p, RvalueRef::bind(&mut saved));
                        __p
                    };
                    ::libcc2rs::rethrow();
                }
                _ => unreachable!(),
            };
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_cpp2rust_invoke_value_t {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_cpp2rust_invoke_error_t {
    __empty: u8,
}
impl std_expected_Obj_1__true___Obj_2__true__ {}
impl std_expected_Obj_1__true___Obj_2__true__ {}
impl std_expected_Obj_1__true___Obj_2__true__ {}
impl std_expected_Obj_1__true___Obj_2__true__ {}
impl std_expected_Obj_1__true___Obj_2__true__ {}
impl std_expected_Obj_1__true___Obj_2__true__ {}
impl std_expected_Obj_1__false___Obj_2__true__ {}
impl std_expected_Obj_1__false___Obj_2__true__ {}
impl std_expected_Obj_1__false___Obj_2__true__ {}
impl std_expected_Obj_1__false___Obj_2__true__ {}
impl std_expected_Obj_1__false___Obj_2__true__ {}
impl std_expected_Obj_1__false___Obj_2__true__ {}
impl std_expected_Obj_1__true___Obj_2__false__ {}
impl std_expected_Obj_1__true___Obj_2__false__ {}
impl std_expected_Obj_1__true___Obj_2__false__ {}
impl std_expected_Obj_1__true___Obj_2__false__ {}
impl std_expected_Obj_1__true___Obj_2__false__ {}
impl std_expected_Obj_1__true___Obj_2__false__ {}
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
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_runtime_error {
    pub __base: std_exception,
    __what: Vec<libc::c_char>,
}
impl std_runtime_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_runtime_error>(c"St13runtime_error"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_runtime_error,
                    __base
                ) as *const std_runtime_error),
            ))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_runtime_error>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std_runtime_error), __base)
                as *const std_exception),
        ))
    }
}
impl Upcast<std_exception> for std_runtime_error {
    unsafe fn upcast(__p: *mut std_runtime_error) -> *mut std_exception {
        (base_ptr!(__p, __base) as *mut std_exception)
    }
}
impl Downcast<std_runtime_error> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_runtime_error {
        (derived_ptr!(__p, std_runtime_error, __base) as *mut std_runtime_error)
    }
}
impl Polymorphic for std_runtime_error {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_runtime_error) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_runtime_error {
    unsafe fn delete_virtual(__p: *mut std_runtime_error) {
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_runtime_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_runtime_error>) {
        let __p = (this.as_ptr() as *mut std_runtime_error);
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_runtime_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write((*what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(
            std::slice::from_raw_parts(
                (what),
                (0..).take_while(|&i| *(what).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_runtime_error);
        return ((*this).__what).as_ptr();
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = (_a0.as_ptr() as *const std_runtime_error);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(((*_a0).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = (_a0.as_ptr() as *mut std_runtime_error);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace((&mut (*_a0).__what), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
}
pub static mut budget_51: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 100 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct Obj_1__true_ {
    pub v: i32,
}
impl Obj_1__true_ {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32) {
        (&raw mut (*this).v).write(x);
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((1));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"+".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).v));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Obj_1__true_>>) {
        let o = (o.as_ptr() as *const Obj_1__true_);
        (&raw mut (*this).v).write((*o).v);
        if ((*(*libcc2rs::LazyStatic::get(&raw mut budget_51)).prefix_dec()) < (0)) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_runtime_error =
                        Box::leak(Box::new(<std_runtime_error>::zero_init()));
                    std_runtime_error::constructor_2(__p, c"copy".as_ptr());
                    __p
                },
                "std::runtime_error",
                [
                    ("St13runtime_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_exception))
                    }),
                ],
            );
        }
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((1));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"c".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).v));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Obj_1__true_>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let o = (o.as_ptr() as *mut Obj_1__true_);
        (&raw mut (*this).v).write((*o).v);
        {}
        (*o).v = 0;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((1));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"m".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).v));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    }
}
impl CopyAssignable for Obj_1__true_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<Obj_1__true_>>,
    ) -> LvalueRef<Obj_1__true_> {
        let this = (this.as_ptr() as *mut Obj_1__true_);
        let o = (o.as_ptr() as *const Obj_1__true_);
        (*this).v = (*o).v;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((1));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"=".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).v));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for Obj_1__true_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        o: RvalueRef<Obj_1__true_>,
    ) -> LvalueRef<Obj_1__true_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut Obj_1__true_);
        let o = (o.as_ptr() as *mut Obj_1__true_);
        (*this).v = (*o).v;
        (*o).v = 0;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((1));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"<".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).v));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for Obj_1__true_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut Obj_1__true_);
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((1));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"-".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).v));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct Obj_2__true_ {
    pub v: i32,
}
impl Obj_2__true_ {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32) {
        (&raw mut (*this).v).write(x);
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((2));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"+".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).v));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Obj_2__true_>>) {
        let o = (o.as_ptr() as *const Obj_2__true_);
        (&raw mut (*this).v).write((*o).v);
        if ((*(*libcc2rs::LazyStatic::get(&raw mut budget_51)).prefix_dec()) < (0)) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_runtime_error =
                        Box::leak(Box::new(<std_runtime_error>::zero_init()));
                    std_runtime_error::constructor_2(__p, c"copy".as_ptr());
                    __p
                },
                "std::runtime_error",
                [
                    ("St13runtime_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_exception))
                    }),
                ],
            );
        }
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((2));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"c".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).v));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Obj_2__true_>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let o = (o.as_ptr() as *mut Obj_2__true_);
        (&raw mut (*this).v).write((*o).v);
        {}
        (*o).v = 0;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((2));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"m".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).v));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    }
}
impl CopyAssignable for Obj_2__true_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<Obj_2__true_>>,
    ) -> LvalueRef<Obj_2__true_> {
        let this = (this.as_ptr() as *mut Obj_2__true_);
        let o = (o.as_ptr() as *const Obj_2__true_);
        (*this).v = (*o).v;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((2));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"=".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).v));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for Obj_2__true_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        o: RvalueRef<Obj_2__true_>,
    ) -> LvalueRef<Obj_2__true_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut Obj_2__true_);
        let o = (o.as_ptr() as *mut Obj_2__true_);
        (*this).v = (*o).v;
        (*o).v = 0;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((2));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"<".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).v));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for Obj_2__true_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut Obj_2__true_);
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((2));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"-".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).v));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct Obj_1__false_ {
    pub v: i32,
}
impl Obj_1__false_ {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32) {
        (&raw mut (*this).v).write(x);
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((1));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"+".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).v));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Obj_1__false_>>) {
        let o = (o.as_ptr() as *const Obj_1__false_);
        (&raw mut (*this).v).write((*o).v);
        if ((*(*libcc2rs::LazyStatic::get(&raw mut budget_51)).prefix_dec()) < (0)) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_runtime_error =
                        Box::leak(Box::new(<std_runtime_error>::zero_init()));
                    std_runtime_error::constructor_2(__p, c"copy".as_ptr());
                    __p
                },
                "std::runtime_error",
                [
                    ("St13runtime_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_exception))
                    }),
                ],
            );
        }
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((1));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"c".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).v));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Obj_1__false_>) {
        let o = (o.as_ptr() as *mut Obj_1__false_);
        (&raw mut (*this).v).write((*o).v);
        if (!(false)) && ((*(*libcc2rs::LazyStatic::get(&raw mut budget_51)).prefix_dec()) < (0)) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_runtime_error =
                        Box::leak(Box::new(<std_runtime_error>::zero_init()));
                    std_runtime_error::constructor_2(__p, c"move".as_ptr());
                    __p
                },
                "std::runtime_error",
                [
                    ("St13runtime_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_exception))
                    }),
                ],
            );
        }
        (*o).v = 0;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((1));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"m".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).v));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    }
}
impl CopyAssignable for Obj_1__false_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<Obj_1__false_>>,
    ) -> LvalueRef<Obj_1__false_> {
        let this = (this.as_ptr() as *mut Obj_1__false_);
        let o = (o.as_ptr() as *const Obj_1__false_);
        (*this).v = (*o).v;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((1));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"=".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).v));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for Obj_1__false_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        o: RvalueRef<Obj_1__false_>,
    ) -> LvalueRef<Obj_1__false_> {
        let this = (this.as_ptr() as *mut Obj_1__false_);
        let o = (o.as_ptr() as *mut Obj_1__false_);
        (*this).v = (*o).v;
        (*o).v = 0;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((1));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"<".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).v));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for Obj_1__false_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut Obj_1__false_);
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((1));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"-".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).v));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct Obj_2__false_ {
    pub v: i32,
}
impl Obj_2__false_ {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32) {
        (&raw mut (*this).v).write(x);
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((2));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"+".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).v));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Obj_2__false_>>) {
        let o = (o.as_ptr() as *const Obj_2__false_);
        (&raw mut (*this).v).write((*o).v);
        if ((*(*libcc2rs::LazyStatic::get(&raw mut budget_51)).prefix_dec()) < (0)) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_runtime_error =
                        Box::leak(Box::new(<std_runtime_error>::zero_init()));
                    std_runtime_error::constructor_2(__p, c"copy".as_ptr());
                    __p
                },
                "std::runtime_error",
                [
                    ("St13runtime_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_exception))
                    }),
                ],
            );
        }
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((2));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"c".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).v));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Obj_2__false_>) {
        let o = (o.as_ptr() as *mut Obj_2__false_);
        (&raw mut (*this).v).write((*o).v);
        if (!(false)) && ((*(*libcc2rs::LazyStatic::get(&raw mut budget_51)).prefix_dec()) < (0)) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_runtime_error =
                        Box::leak(Box::new(<std_runtime_error>::zero_init()));
                    std_runtime_error::constructor_2(__p, c"move".as_ptr());
                    __p
                },
                "std::runtime_error",
                [
                    ("St13runtime_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_exception))
                    }),
                ],
            );
        }
        (*o).v = 0;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((2));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"m".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).v));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    }
}
impl CopyAssignable for Obj_2__false_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<Obj_2__false_>>,
    ) -> LvalueRef<Obj_2__false_> {
        let this = (this.as_ptr() as *mut Obj_2__false_);
        let o = (o.as_ptr() as *const Obj_2__false_);
        (*this).v = (*o).v;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((2));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"=".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).v));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for Obj_2__false_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        o: RvalueRef<Obj_2__false_>,
    ) -> LvalueRef<Obj_2__false_> {
        let this = (this.as_ptr() as *mut Obj_2__false_);
        let o = (o.as_ptr() as *mut Obj_2__false_);
        (*this).v = (*o).v;
        (*o).v = 0;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((2));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"<".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).v));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for Obj_2__false_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut Obj_2__false_);
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((2));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"-".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).v));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    }
}
pub unsafe fn show_52(x: LvalueRef<Const<std_expected_Obj_1__true___Obj_2__true__>>) {
    let x = (x.as_ptr() as *const std_expected_Obj_1__true___Obj_2__true__);
    if std_expected_Obj_1__true___Obj_2__true__::to_bool(LvalueRef::bind(&raw const (*x))) {
        {
            match (({
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"[v".as_ptr()) as *const libc::c_char).to_bytes(),
                );
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_0,) => {
                    (*__tmp_0).put(
                        ((*std_expected_Obj_1__true___Obj_2__true__::operator_arrow_26(
                            LvalueRef::bind(&raw const (*x)),
                        ))
                        .v),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"] ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    } else {
        {
            match (({
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"[e".as_ptr()) as *const libc::c_char).to_bytes(),
                );
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_1,) => {
                    (*__tmp_1).put(
                        ((*((std_expected_Obj_1__true___Obj_2__true__::error_38(LvalueRef::bind(
                            &raw const (*x),
                        )))
                        .as_ptr() as *const Obj_2__true_))
                            .v),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"] ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    }
}
pub unsafe fn show_53(x: LvalueRef<Const<std_expected_Obj_1__false___Obj_2__true__>>) {
    let x = (x.as_ptr() as *const std_expected_Obj_1__false___Obj_2__true__);
    if std_expected_Obj_1__false___Obj_2__true__::to_bool(LvalueRef::bind(&raw const (*x))) {
        {
            match (({
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"[v".as_ptr()) as *const libc::c_char).to_bytes(),
                );
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_2,) => {
                    (*__tmp_2).put(
                        ((*std_expected_Obj_1__false___Obj_2__true__::operator_arrow_26(
                            LvalueRef::bind(&raw const (*x)),
                        ))
                        .v),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"] ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    } else {
        {
            match (({
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"[e".as_ptr()) as *const libc::c_char).to_bytes(),
                );
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_3,) => {
                    (*__tmp_3).put(
                        ((*((std_expected_Obj_1__false___Obj_2__true__::error_38(LvalueRef::bind(
                            &raw const (*x),
                        )))
                        .as_ptr() as *const Obj_2__true_))
                            .v),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"] ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    }
}
pub unsafe fn show_54(x: LvalueRef<Const<std_expected_Obj_1__true___Obj_2__false__>>) {
    let x = (x.as_ptr() as *const std_expected_Obj_1__true___Obj_2__false__);
    if std_expected_Obj_1__true___Obj_2__false__::to_bool(LvalueRef::bind(&raw const (*x))) {
        {
            match (({
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"[v".as_ptr()) as *const libc::c_char).to_bytes(),
                );
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_4,) => {
                    (*__tmp_4).put(
                        ((*std_expected_Obj_1__true___Obj_2__false__::operator_arrow_26(
                            LvalueRef::bind(&raw const (*x)),
                        ))
                        .v),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"] ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    } else {
        {
            match (({
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"[e".as_ptr()) as *const libc::c_char).to_bytes(),
                );
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_5,) => {
                    (*__tmp_5).put(
                        ((*((std_expected_Obj_1__true___Obj_2__false__::error_38(LvalueRef::bind(
                            &raw const (*x),
                        )))
                        .as_ptr() as *const Obj_2__false_))
                            .v),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"] ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    }
}
pub unsafe fn run_55() {
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"== ".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                };
                {
                    (*libcc2rs::cout_unsafe()).put((true));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((true));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        }
    };
    object!(a, (std_expected_Obj_1__true___Obj_2__true__), |a| {
        temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());
        std_expected_Obj_1__true___Obj_2__true__::constructor_10_1(
            a,
            Tag::new(),
            RvalueRef::bind(temporary!(__tmp_6 = 5)),
        )
    });
    object!(b, (std_expected_Obj_1__true___Obj_2__true__), |b| {
        temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());
        std_expected_Obj_1__true___Obj_2__true__::constructor_12_3(
            b,
            (*libcc2rs::LazyStatic::get(&raw mut unexpect_20)),
            RvalueRef::bind(temporary!(__tmp_7 = 6)),
        )
    });
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\ncopy ".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
    {
        object!(
            c,
            std_expected_Obj_1__true___Obj_2__true__::constructor_3(LvalueRef::bind(&a))
        );
        object!(
            d,
            std_expected_Obj_1__true___Obj_2__true__::constructor_3(LvalueRef::bind(&b))
        );
        show_52(LvalueRef::bind(&c));
        show_52(LvalueRef::bind(&d));
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\nassign ".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
    {
        object!(
            c,
            std_expected_Obj_1__true___Obj_2__true__::constructor_3(LvalueRef::bind(&a))
        );
        assign!(c = b);
        show_52(LvalueRef::bind(&c));
        assign!(c = a);
        show_52(LvalueRef::bind(&c));
        assign!(c = a);
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\nmove ".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
    {
        object!(
            c,
            std_expected_Obj_1__true___Obj_2__true__::constructor_3(LvalueRef::bind(&a))
        );
        object!(
            d,
            std_expected_Obj_1__true___Obj_2__true__::constructor_3(LvalueRef::bind(&b))
        );
        assign!(c = RvalueRef(d));
        show_52(LvalueRef::bind(&c));
        show_52(LvalueRef::bind(&d));
        {
            temporary!(__tmp_9: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_8: std_expected_Obj_1__true___Obj_2__true__ = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_8,
                    std_expected_Obj_1__true___Obj_2__true__::constructor_10_1(
                        &raw mut __tmp_8,
                        Tag::new(),
                        RvalueRef::bind(temporary!(__tmp_9 = 8))
                    )
                );
                assign!(c = RvalueRef(__tmp_8))
            })
        };
        show_52(LvalueRef::bind(&c));
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\nswap ".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
    {
        object!(
            c,
            std_expected_Obj_1__true___Obj_2__true__::constructor_3(LvalueRef::bind(&a))
        );
        object!(
            d,
            std_expected_Obj_1__true___Obj_2__true__::constructor_3(LvalueRef::bind(&b))
        );
        std_expected_Obj_1__true___Obj_2__true__::swap(
            LvalueRef::bind(&raw mut c),
            LvalueRef::bind(&mut d),
        );
        show_52(LvalueRef::bind(&c));
        show_52(LvalueRef::bind(&d));
        std_expected_Obj_1__true___Obj_2__true__::swap(
            LvalueRef::bind(&raw mut c),
            LvalueRef::bind(&mut d),
        );
        show_52(LvalueRef::bind(&c));
        show_52(LvalueRef::bind(&d));
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\nthrow ".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
    {
        object!(
            c,
            std_expected_Obj_1__true___Obj_2__true__::constructor_3(LvalueRef::bind(&a))
        );
        (*libcc2rs::LazyStatic::get(&raw mut budget_51)) = 0;
        match ::libcc2rs::catch::<()>(&["St9exception"], || unsafe {
            assign!(c = b);
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"ok ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            };
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                    let e: *const std_exception = __thrown;
                    {
                        {
                            let mut __tmp_10 =
                                { std_exception::what_virtual(LvalueRef::bind(&raw const (*e))) };
                            (*libcc2rs::cout_unsafe()).put_str(
                                ::std::ffi::CStr::from_ptr((__tmp_10) as *const libc::c_char)
                                    .to_bytes(),
                            );
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put_str(
                                ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char)
                                    .to_bytes(),
                            );
                        }
                    };
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
        (*libcc2rs::LazyStatic::get(&raw mut budget_51)) = 100;
        show_52(LvalueRef::bind(&c));
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\nfunc ".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
    {
        object!(r, (std_expected_Obj_1__true___Obj_2__true__), |r| {
            temporary!(__tmp_11: std_expected_Obj_1__true___Obj_2__true__ = ZeroInitialization::zero_init());
            temporary!(__tmp_12: FnPtr<fn(*mut Obj_1__true_ ,RvalueRef<Obj_1__true_ >,)> = ZeroInitialization::zero_init());
            ({
                let __object = &mut (*(temporary!(
                    __tmp_11,
                    std_expected_Obj_1__true___Obj_2__true__::constructor_3(
                        &raw mut __tmp_11,
                        LvalueRef::bind(&a)
                    )
                )));
                temporary!(
                    __tmp_12 = FnPtr::<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>::new(
                        |__return: *mut Obj_1__true_, t: RvalueRef<Obj_1__true_>| {
                            unsafe {
                                let t = (t.as_ptr() as *mut Obj_1__true_);
                                Obj_1__true_::constructor_1(__return, (((*t).v) + (1)));
                                return;
                            }
                        }
                    )
                );
                std_expected_Obj_1__true___Obj_2__true__::transform_56_class__lambda_at_expected_exceptions_cpp_100_29_ ( RvalueRef::bind(__object) , r , RvalueRef ::bind ( & mut __tmp_12 ) , )
            })
        });
        show_52(LvalueRef::bind(&r));
        object!(s, (std_expected_Obj_1__true___Obj_2__true__), |s| {
            temporary!(__tmp_13: FnPtr<fn(*mut Obj_2__true_ ,LvalueRef<Const<Obj_2__true_ >>,)> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_13 = FnPtr::<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>::new(
                        |__return: *mut Obj_2__true_, e: LvalueRef<Const<Obj_2__true_>>| {
                            unsafe {
                                let e = (e.as_ptr() as *const Obj_2__true_);
                                Obj_2__true_::constructor_1(__return, (((*e).v) * (2)));
                                return;
                            }
                        }
                    )
                );
                std_expected_Obj_1__true___Obj_2__true__::transform_error_49_class__lambda_at_expected_exceptions_cpp_102_32_ ( LvalueRef::bind(&raw mut b ) , s , RvalueRef ::bind ( & mut __tmp_13 ) , )
            })
        });
        show_52(LvalueRef::bind(&s));
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\nend ".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
}
pub unsafe fn run_56() {
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"== ".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                };
                {
                    (*libcc2rs::cout_unsafe()).put((false));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((true));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        }
    };
    object!(a, (std_expected_Obj_1__false___Obj_2__true__), |a| {
        temporary!(__tmp_14: i32 = ZeroInitialization::zero_init());
        std_expected_Obj_1__false___Obj_2__true__::constructor_10_1(
            a,
            Tag::new(),
            RvalueRef::bind(temporary!(__tmp_14 = 5)),
        )
    });
    object!(b, (std_expected_Obj_1__false___Obj_2__true__), |b| {
        temporary!(__tmp_15: i32 = ZeroInitialization::zero_init());
        std_expected_Obj_1__false___Obj_2__true__::constructor_12_3(
            b,
            (*libcc2rs::LazyStatic::get(&raw mut unexpect_20)),
            RvalueRef::bind(temporary!(__tmp_15 = 6)),
        )
    });
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\ncopy ".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
    {
        object!(
            c,
            std_expected_Obj_1__false___Obj_2__true__::constructor_3(LvalueRef::bind(&a))
        );
        object!(
            d,
            std_expected_Obj_1__false___Obj_2__true__::constructor_3(LvalueRef::bind(&b))
        );
        show_53(LvalueRef::bind(&c));
        show_53(LvalueRef::bind(&d));
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\nassign ".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
    {
        object!(
            c,
            std_expected_Obj_1__false___Obj_2__true__::constructor_3(LvalueRef::bind(&a))
        );
        assign!(c = b);
        show_53(LvalueRef::bind(&c));
        assign!(c = a);
        show_53(LvalueRef::bind(&c));
        assign!(c = a);
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\nmove ".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
    {
        object!(
            c,
            std_expected_Obj_1__false___Obj_2__true__::constructor_3(LvalueRef::bind(&a))
        );
        object!(
            d,
            std_expected_Obj_1__false___Obj_2__true__::constructor_3(LvalueRef::bind(&b))
        );
        assign!(c = RvalueRef(d));
        show_53(LvalueRef::bind(&c));
        show_53(LvalueRef::bind(&d));
        {
            temporary!(__tmp_17: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_16: std_expected_Obj_1__false___Obj_2__true__ = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_16,
                    std_expected_Obj_1__false___Obj_2__true__::constructor_10_1(
                        &raw mut __tmp_16,
                        Tag::new(),
                        RvalueRef::bind(temporary!(__tmp_17 = 8))
                    )
                );
                assign!(c = RvalueRef(__tmp_16))
            })
        };
        show_53(LvalueRef::bind(&c));
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\nswap ".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
    {
        object!(
            c,
            std_expected_Obj_1__false___Obj_2__true__::constructor_3(LvalueRef::bind(&a))
        );
        object!(
            d,
            std_expected_Obj_1__false___Obj_2__true__::constructor_3(LvalueRef::bind(&b))
        );
        std_expected_Obj_1__false___Obj_2__true__::swap(
            LvalueRef::bind(&raw mut c),
            LvalueRef::bind(&mut d),
        );
        show_53(LvalueRef::bind(&c));
        show_53(LvalueRef::bind(&d));
        std_expected_Obj_1__false___Obj_2__true__::swap(
            LvalueRef::bind(&raw mut c),
            LvalueRef::bind(&mut d),
        );
        show_53(LvalueRef::bind(&c));
        show_53(LvalueRef::bind(&d));
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\nthrow ".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
    {
        object!(
            c,
            std_expected_Obj_1__false___Obj_2__true__::constructor_3(LvalueRef::bind(&a))
        );
        (*libcc2rs::LazyStatic::get(&raw mut budget_51)) = 0;
        match ::libcc2rs::catch::<()>(&["St9exception"], || unsafe {
            assign!(c = b);
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"ok ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            };
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                    let e: *const std_exception = __thrown;
                    {
                        {
                            let mut __tmp_18 =
                                { std_exception::what_virtual(LvalueRef::bind(&raw const (*e))) };
                            (*libcc2rs::cout_unsafe()).put_str(
                                ::std::ffi::CStr::from_ptr((__tmp_18) as *const libc::c_char)
                                    .to_bytes(),
                            );
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put_str(
                                ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char)
                                    .to_bytes(),
                            );
                        }
                    };
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
        (*libcc2rs::LazyStatic::get(&raw mut budget_51)) = 100;
        show_53(LvalueRef::bind(&c));
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\nfunc ".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
    {
        object!(r, (std_expected_Obj_1__false___Obj_2__true__), |r| {
            temporary!(__tmp_19: std_expected_Obj_1__false___Obj_2__true__ = ZeroInitialization::zero_init());
            temporary!(__tmp_20: FnPtr<fn(*mut Obj_1__false_ ,RvalueRef<Obj_1__false_ >,)> = ZeroInitialization::zero_init());
            ({
                let __object = &mut (*(temporary!(
                    __tmp_19,
                    std_expected_Obj_1__false___Obj_2__true__::constructor_3(
                        &raw mut __tmp_19,
                        LvalueRef::bind(&a)
                    )
                )));
                temporary!(
                    __tmp_20 = FnPtr::<fn(*mut Obj_1__false_, RvalueRef<Obj_1__false_>)>::new(
                        |__return: *mut Obj_1__false_, t: RvalueRef<Obj_1__false_>| {
                            unsafe {
                                let t = (t.as_ptr() as *mut Obj_1__false_);
                                Obj_1__false_::constructor_1(__return, (((*t).v) + (1)));
                                return;
                            }
                        }
                    )
                );
                std_expected_Obj_1__false___Obj_2__true__::transform_56_class__lambda_at_expected_exceptions_cpp_100_29_ ( RvalueRef::bind(__object) , r , RvalueRef ::bind ( & mut __tmp_20 ) , )
            })
        });
        show_53(LvalueRef::bind(&r));
        object!(s, (std_expected_Obj_1__false___Obj_2__true__), |s| {
            temporary!(__tmp_21: FnPtr<fn(*mut Obj_2__true_ ,LvalueRef<Const<Obj_2__true_ >>,)> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_21 = FnPtr::<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>::new(
                        |__return: *mut Obj_2__true_, e: LvalueRef<Const<Obj_2__true_>>| {
                            unsafe {
                                let e = (e.as_ptr() as *const Obj_2__true_);
                                Obj_2__true_::constructor_1(__return, (((*e).v) * (2)));
                                return;
                            }
                        }
                    )
                );
                std_expected_Obj_1__false___Obj_2__true__::transform_error_49_class__lambda_at_expected_exceptions_cpp_102_32_ ( LvalueRef::bind(&raw mut b ) , s , RvalueRef ::bind ( & mut __tmp_21 ) , )
            })
        });
        show_53(LvalueRef::bind(&s));
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\nend ".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
}
pub unsafe fn run_57() {
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"== ".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                };
                {
                    (*libcc2rs::cout_unsafe()).put((true));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((false));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        }
    };
    object!(a, (std_expected_Obj_1__true___Obj_2__false__), |a| {
        temporary!(__tmp_22: i32 = ZeroInitialization::zero_init());
        std_expected_Obj_1__true___Obj_2__false__::constructor_10_1(
            a,
            Tag::new(),
            RvalueRef::bind(temporary!(__tmp_22 = 5)),
        )
    });
    object!(b, (std_expected_Obj_1__true___Obj_2__false__), |b| {
        temporary!(__tmp_23: i32 = ZeroInitialization::zero_init());
        std_expected_Obj_1__true___Obj_2__false__::constructor_12_3(
            b,
            (*libcc2rs::LazyStatic::get(&raw mut unexpect_20)),
            RvalueRef::bind(temporary!(__tmp_23 = 6)),
        )
    });
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\ncopy ".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
    {
        object!(
            c,
            std_expected_Obj_1__true___Obj_2__false__::constructor_3(LvalueRef::bind(&a))
        );
        object!(
            d,
            std_expected_Obj_1__true___Obj_2__false__::constructor_3(LvalueRef::bind(&b))
        );
        show_54(LvalueRef::bind(&c));
        show_54(LvalueRef::bind(&d));
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\nassign ".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
    {
        object!(
            c,
            std_expected_Obj_1__true___Obj_2__false__::constructor_3(LvalueRef::bind(&a))
        );
        assign!(c = b);
        show_54(LvalueRef::bind(&c));
        assign!(c = a);
        show_54(LvalueRef::bind(&c));
        assign!(c = a);
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\nmove ".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
    {
        object!(
            c,
            std_expected_Obj_1__true___Obj_2__false__::constructor_3(LvalueRef::bind(&a))
        );
        object!(
            d,
            std_expected_Obj_1__true___Obj_2__false__::constructor_3(LvalueRef::bind(&b))
        );
        assign!(c = RvalueRef(d));
        show_54(LvalueRef::bind(&c));
        show_54(LvalueRef::bind(&d));
        {
            temporary!(__tmp_25: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_24: std_expected_Obj_1__true___Obj_2__false__ = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_24,
                    std_expected_Obj_1__true___Obj_2__false__::constructor_10_1(
                        &raw mut __tmp_24,
                        Tag::new(),
                        RvalueRef::bind(temporary!(__tmp_25 = 8))
                    )
                );
                assign!(c = RvalueRef(__tmp_24))
            })
        };
        show_54(LvalueRef::bind(&c));
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\nswap ".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
    {
        object!(
            c,
            std_expected_Obj_1__true___Obj_2__false__::constructor_3(LvalueRef::bind(&a))
        );
        object!(
            d,
            std_expected_Obj_1__true___Obj_2__false__::constructor_3(LvalueRef::bind(&b))
        );
        std_expected_Obj_1__true___Obj_2__false__::swap(
            LvalueRef::bind(&raw mut c),
            LvalueRef::bind(&mut d),
        );
        show_54(LvalueRef::bind(&c));
        show_54(LvalueRef::bind(&d));
        std_expected_Obj_1__true___Obj_2__false__::swap(
            LvalueRef::bind(&raw mut c),
            LvalueRef::bind(&mut d),
        );
        show_54(LvalueRef::bind(&c));
        show_54(LvalueRef::bind(&d));
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\nthrow ".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
    {
        object!(
            c,
            std_expected_Obj_1__true___Obj_2__false__::constructor_3(LvalueRef::bind(&a))
        );
        (*libcc2rs::LazyStatic::get(&raw mut budget_51)) = 0;
        match ::libcc2rs::catch::<()>(&["St9exception"], || unsafe {
            assign!(c = b);
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"ok ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            };
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                    let e: *const std_exception = __thrown;
                    {
                        {
                            let mut __tmp_26 =
                                { std_exception::what_virtual(LvalueRef::bind(&raw const (*e))) };
                            (*libcc2rs::cout_unsafe()).put_str(
                                ::std::ffi::CStr::from_ptr((__tmp_26) as *const libc::c_char)
                                    .to_bytes(),
                            );
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put_str(
                                ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char)
                                    .to_bytes(),
                            );
                        }
                    };
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
        (*libcc2rs::LazyStatic::get(&raw mut budget_51)) = 100;
        show_54(LvalueRef::bind(&c));
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\nfunc ".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
    {
        object!(r, (std_expected_Obj_1__true___Obj_2__false__), |r| {
            temporary!(__tmp_27: std_expected_Obj_1__true___Obj_2__false__ = ZeroInitialization::zero_init());
            temporary!(__tmp_28: FnPtr<fn(*mut Obj_1__true_ ,RvalueRef<Obj_1__true_ >,)> = ZeroInitialization::zero_init());
            ({
                let __object = &mut (*(temporary!(
                    __tmp_27,
                    std_expected_Obj_1__true___Obj_2__false__::constructor_3(
                        &raw mut __tmp_27,
                        LvalueRef::bind(&a)
                    )
                )));
                temporary!(
                    __tmp_28 = FnPtr::<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>::new(
                        |__return: *mut Obj_1__true_, t: RvalueRef<Obj_1__true_>| {
                            unsafe {
                                let t = (t.as_ptr() as *mut Obj_1__true_);
                                Obj_1__true_::constructor_1(__return, (((*t).v) + (1)));
                                return;
                            }
                        }
                    )
                );
                std_expected_Obj_1__true___Obj_2__false__::transform_56_class__lambda_at_expected_exceptions_cpp_100_29_ ( RvalueRef::bind(__object) , r , RvalueRef ::bind ( & mut __tmp_28 ) , )
            })
        });
        show_54(LvalueRef::bind(&r));
        object!(s, (std_expected_Obj_1__true___Obj_2__false__), |s| {
            temporary!(__tmp_29: FnPtr<fn(*mut Obj_2__false_ ,LvalueRef<Const<Obj_2__false_ >>,)> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_29 =
                        FnPtr::<fn(*mut Obj_2__false_, LvalueRef<Const<Obj_2__false_>>)>::new(
                            |__return: *mut Obj_2__false_, e: LvalueRef<Const<Obj_2__false_>>| {
                                unsafe {
                                    let e = (e.as_ptr() as *const Obj_2__false_);
                                    Obj_2__false_::constructor_1(__return, (((*e).v) * (2)));
                                    return;
                                }
                            }
                        )
                );
                std_expected_Obj_1__true___Obj_2__false__::transform_error_49_class__lambda_at_expected_exceptions_cpp_102_32_ ( LvalueRef::bind(&raw mut b ) , s , RvalueRef ::bind ( & mut __tmp_29 ) , )
            })
        });
        show_54(LvalueRef::bind(&s));
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\nend ".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    run_55();
    run_56();
    run_57();
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
    0
}
impl Constructor<(RvalueRef<Self>,)> for Obj_1__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Obj_1__true_::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Obj_2__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Obj_2__true_::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Obj_1__false_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Obj_1__false_::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Obj_2__false_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Obj_2__false_::constructor_3(__return, RvalueRef::bind(args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut copies__6);
    libcc2rs::LazyStatic::get(&raw mut moves__9);
    libcc2rs::LazyStatic::get(&raw mut copy_assigns__12);
    libcc2rs::LazyStatic::get(&raw mut move_assigns__17);
    libcc2rs::LazyStatic::get(&raw mut copies__25);
    libcc2rs::LazyStatic::get(&raw mut moves__27);
    libcc2rs::LazyStatic::get(&raw mut copy_assigns__29);
    libcc2rs::LazyStatic::get(&raw mut move_assigns__32);
    libcc2rs::LazyStatic::get(&raw mut copies__38);
    libcc2rs::LazyStatic::get(&raw mut moves__40);
    libcc2rs::LazyStatic::get(&raw mut copy_assigns__42);
    libcc2rs::LazyStatic::get(&raw mut move_assigns__45);
    libcc2rs::LazyStatic::get(&raw mut unexpect_20);
    libcc2rs::LazyStatic::get(&raw mut budget_51);
}
