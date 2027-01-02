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
            std_exception::what(LvalueRef::bind(__this.as_ptr() as *const std_exception))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_exception>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_exception)).__vptr.get().what;
        __f(this)
    }
}
impl std_exception {
    unsafe fn delete_virtual(__p: *mut std_exception) {
        let __p = __p as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_exception {
    unsafe fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = this.as_ptr() as *mut std_exception;
        let __p = __p as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = _a0.as_ptr() as *const std_exception;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_exception;
        return c"std::exception".as_ptr();
    }
}
impl Destructible for std_exception {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_exception;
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
pub struct std_in_place_t {
    __empty: EmptyObject,
}
pub static mut in_place_0: std::cell::LazyCell<std_in_place_t> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_t>::default() });
pub static mut in_place_index_1: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub unsafe fn __cpp2rust_construct_2(
    object: LvalueRef<Obj_1__true_>,
    args: LvalueRef<Const<Obj_1__true_>>,
) {
    let object = object.as_ptr() as *mut Obj_1__true_;
    let args = args.as_ptr() as *const Obj_1__true_;
    construct_at_3(object, LvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_4(
    object: LvalueRef<Obj_2__true_>,
    args: LvalueRef<Const<Obj_2__true_>>,
) {
    let object = object.as_ptr() as *mut Obj_2__true_;
    let args = args.as_ptr() as *const Obj_2__true_;
    construct_at_5(object, LvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_6(
    object: LvalueRef<Obj_1__true_>,
    args: RvalueRef<Obj_1__true_>,
) {
    let object = object.as_ptr() as *mut Obj_1__true_;
    let args = args.as_ptr() as *mut Obj_1__true_;
    construct_at_7(object, RvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_8(
    object: LvalueRef<Obj_2__true_>,
    args: RvalueRef<Obj_2__true_>,
) {
    let object = object.as_ptr() as *mut Obj_2__true_;
    let args = args.as_ptr() as *mut Obj_2__true_;
    construct_at_9(object, RvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_10(
    object: LvalueRef<Obj_1__false_>,
    args: LvalueRef<Const<Obj_1__false_>>,
) {
    let object = object.as_ptr() as *mut Obj_1__false_;
    let args = args.as_ptr() as *const Obj_1__false_;
    construct_at_11(object, LvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_12(
    object: LvalueRef<Obj_1__false_>,
    args: RvalueRef<Obj_1__false_>,
) {
    let object = object.as_ptr() as *mut Obj_1__false_;
    let args = args.as_ptr() as *mut Obj_1__false_;
    construct_at_13(object, RvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_14(
    object: LvalueRef<Obj_2__false_>,
    args: LvalueRef<Const<Obj_2__false_>>,
) {
    let object = object.as_ptr() as *mut Obj_2__false_;
    let args = args.as_ptr() as *const Obj_2__false_;
    construct_at_15(object, LvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_16(
    object: LvalueRef<Obj_2__false_>,
    args: RvalueRef<Obj_2__false_>,
) {
    let object = object.as_ptr() as *mut Obj_2__false_;
    let args = args.as_ptr() as *mut Obj_2__false_;
    construct_at_17(object, RvalueRef::bind(args));
}
pub unsafe fn __invoke_18(
    __return: *mut Obj_1__true_,
    f: RvalueRef<FnPtr<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>>,
    args: RvalueRef<Obj_1__true_>,
) {
    let f = f.as_ptr() as *mut FnPtr<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>;
    let args = args.as_ptr() as *mut Obj_1__true_;
    {
        (*f).call(__return, RvalueRef::bind(args));
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_19(
    __return: *mut Obj_2__true_,
    f: RvalueRef<FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>>,
    args: LvalueRef<Obj_2__true_>,
) {
    let f = f.as_ptr() as *mut FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>;
    let args = args.as_ptr() as *mut Obj_2__true_;
    {
        (*f).call(__return, LvalueRef::bind(args));
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_20(
    __return: *mut Obj_1__false_,
    f: RvalueRef<FnPtr<fn(*mut Obj_1__false_, RvalueRef<Obj_1__false_>)>>,
    args: RvalueRef<Obj_1__false_>,
) {
    let f = f.as_ptr() as *mut FnPtr<fn(*mut Obj_1__false_, RvalueRef<Obj_1__false_>)>;
    let args = args.as_ptr() as *mut Obj_1__false_;
    {
        (*f).call(__return, RvalueRef::bind(args));
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_21(
    __return: *mut Obj_2__true_,
    f: RvalueRef<FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>>,
    args: LvalueRef<Obj_2__true_>,
) {
    let f = f.as_ptr() as *mut FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>;
    let args = args.as_ptr() as *mut Obj_2__true_;
    {
        (*f).call(__return, LvalueRef::bind(args));
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_22(
    __return: *mut Obj_1__true_,
    f: RvalueRef<FnPtr<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>>,
    args: RvalueRef<Obj_1__true_>,
) {
    let f = f.as_ptr() as *mut FnPtr<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>;
    let args = args.as_ptr() as *mut Obj_1__true_;
    {
        (*f).call(__return, RvalueRef::bind(args));
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_23(
    __return: *mut Obj_2__false_,
    f: RvalueRef<FnPtr<fn(*mut Obj_2__false_, LvalueRef<Const<Obj_2__false_>>)>>,
    args: LvalueRef<Obj_2__false_>,
) {
    let f = f.as_ptr() as *mut FnPtr<fn(*mut Obj_2__false_, LvalueRef<Const<Obj_2__false_>>)>;
    let args = args.as_ptr() as *mut Obj_2__false_;
    {
        (*f).call(__return, LvalueRef::bind(args));
        return;
    }
    panic!("ub: non-void function does not return a value")
}
impl std_expected_Obj_1__true___Obj_2__true__ {
    pub unsafe fn constructor_10_1(this: *mut Self, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_expected_Obj_1__true___Obj_2__true__ {
    pub unsafe fn constructor_10_2(
        this: *mut Self,
        mut _a0: std_in_place_t,
        args: LvalueRef<Obj_1__true_>,
    ) {
        let args = args.as_ptr() as *mut Obj_1__true_;
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_::constructor_2_2(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
            LvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_expected_Obj_1__true___Obj_2__true__ {
    pub unsafe fn constructor_12_3(this: *mut Self, mut _a0: std_unexpect_t, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_::constructor_4_3(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_24),
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_expected_Obj_1__true___Obj_2__true__ {
    pub unsafe fn constructor_12_4(
        this: *mut Self,
        mut _a0: std_unexpect_t,
        args: RvalueRef<Obj_2__true_>,
    ) {
        let args = args.as_ptr() as *mut Obj_2__true_;
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_::constructor_4_4(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_24),
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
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
        let f = f.as_ptr() as *mut FnPtr<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>;
        let args = args.as_ptr() as *mut Obj_1__true_;
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_::constructor_3_5(
            &raw mut (*this).__base,
            <std_cpp2rust_invoke_value_t>::default(),
            RvalueRef::bind(f),
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_expected_Obj_1__true___Obj_2__true__ {
    pub unsafe fn constructor_15_6(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_error_t,
        f: RvalueRef<FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>>,
        error: LvalueRef<Obj_2__true_>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>;
        let error = error.as_ptr() as *mut Obj_2__true_;
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_::constructor_5_6(
            &raw mut (*this).__base,
            <std_cpp2rust_invoke_error_t>::default(),
            RvalueRef::bind(f),
            LvalueRef::bind(error),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
static mut trivial__26: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) });
static mut copies__29: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut moves__32: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut copy_assigns__35: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
static mut move_assigns__40: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_expected_Obj_1__true___Obj_2__true__ {
    pub __base: std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_,
}
impl std_expected_Obj_1__true___Obj_2__true__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: LvalueRef<Const<std_expected_Obj_1__true___Obj_2__true__>>,
    ) {
        let other = other.as_ptr() as *const std_expected_Obj_1__true___Obj_2__true__;
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_::constructor_1(
            &raw mut (*this).__base,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        if std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind(&raw const (*other)))
        {
            std_expected_Obj_1__true___Obj_2__true__::construct_value_61_const_struct_Obj_1__true__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & (*(&raw const ( * other ) . __base . anon_25 . value_ ).cast_mut().cast::<Obj_1__true_ >()) ) , ) ;
        } else {
            std_expected_Obj_1__true___Obj_2__true__::construct_error_62_const_struct_Obj_2__true__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & (*(&raw const ( * other ) . __base . anon_25 . error_ ).cast_mut().cast::<Obj_2__true_ >()) ) , ) ;
        }
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_expected_Obj_1__true___Obj_2__true__>,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__;
        let other = other.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__;
        if (std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind(
            (this).cast_const(),
        ))) && (std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind(
            &raw const (*other),
        ))) {
            swap(
                (&raw mut (*(&raw const (*this).__base.anon_25.value_)
                    .cast_mut()
                    .cast::<Obj_1__true_>()))
                    .bind_lvalue(),
                (&raw mut (*(&raw const (*other).__base.anon_25.value_)
                    .cast_mut()
                    .cast::<Obj_1__true_>()))
                    .bind_lvalue(),
            );
        } else if (!(std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind(
            (this).cast_const(),
        )))) && (!(std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind(
            &raw const (*other),
        )))) {
            swap(
                (&raw mut (*(&raw const (*this).__base.anon_25.error_)
                    .cast_mut()
                    .cast::<Obj_2__true_>()))
                    .bind_lvalue(),
                (&raw mut (*(&raw const (*other).__base.anon_25.error_)
                    .cast_mut()
                    .cast::<Obj_2__true_>()))
                    .bind_lvalue(),
            );
        } else if !(std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind(
            (this).cast_const(),
        ))) {
            std_expected_Obj_1__true___Obj_2__true__::swap(
                LvalueRef::bind(&raw mut (*other)),
                LvalueRef::bind(&mut (*this)),
            );
        } else {
            object!(
                error,
                Obj_2__true_::constructor_3(RvalueRef::bind(
                    &mut (*(&raw const (*other).__base.anon_25.error_)
                        .cast_mut()
                        .cast::<Obj_2__true_>())
                ))
            );
            std_expected_Obj_1__true___Obj_2__true__::clear(LvalueRef::bind(&raw mut (*other)));
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                std_expected_Obj_1__true___Obj_2__true__::construct_value_61_struct_Obj_1__true_(
                    LvalueRef::bind(&raw mut (*other)),
                    RvalueRef::bind(
                        &mut (*(&raw const (*this).__base.anon_25.value_)
                            .cast_mut()
                            .cast::<Obj_1__true_>()),
                    ),
                );
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    std_expected_Obj_1__true___Obj_2__true__::construct_error_62_struct_Obj_2__true_ ( LvalueRef::bind(&raw mut ( * other ) ) , RvalueRef ::bind ( & mut error ) , ) ;
                    ::libcc2rs::rethrow();
                }
                _ => unreachable!(),
            };
            std_expected_Obj_1__true___Obj_2__true__::clear(LvalueRef::bind(this));
            std_expected_Obj_1__true___Obj_2__true__::construct_error_62_struct_Obj_2__true_(
                LvalueRef::bind(this),
                RvalueRef::bind(&mut error),
            );
        }
    }
    pub unsafe fn operator_arrow_25(this: LvalueRef<Const<Self>>) -> *const Obj_1__true_ {
        let this = this.as_ptr() as *const std_expected_Obj_1__true___Obj_2__true__;
        return &raw const (*(&raw const (*this).__base.anon_25.value_)
            .cast_mut()
            .cast::<Obj_1__true_>());
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_expected_Obj_1__true___Obj_2__true__;
        return ((*this).__base.state_ as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_expected_Obj_1__true___Obj_2__true__;
        return ((*this).__base.state_ as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub unsafe fn error_37(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Obj_2__true_>> {
        let this = this.as_ptr() as *const std_expected_Obj_1__true___Obj_2__true__;
        return LvalueRef::bind(
            &(*(&raw const (*this).__base.anon_25.error_)
                .cast_mut()
                .cast::<Obj_2__true_>()),
        );
    }
    unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__;
        let mut state: std_cpp2rust_expected_state = (*this).__base.state_;
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_none;
        if (state as i32) == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32) {
            <Obj_1__true_ as Destructible>::destroy(LvalueRef::bind(
                &raw mut (*(&raw const (*this).__base.anon_25.value_)
                    .cast_mut()
                    .cast::<Obj_1__true_>()),
            ));
        } else {
            <Obj_2__true_ as Destructible>::destroy(LvalueRef::bind(
                &raw mut (*(&raw const (*this).__base.anon_25.error_)
                    .cast_mut()
                    .cast::<Obj_2__true_>()),
            ));
        }
    }
    pub unsafe fn transform_error_48_class__lambda_at_expected_exceptions_cpp_102_32_(
        this: LvalueRef<Self>,
        __return: *mut std_expected_Obj_1__true___Obj_2__true__,
        f: RvalueRef<FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__;
        let f = f.as_ptr() as *mut FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>;
        if std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind((this).cast_const()))
        {
            std_expected_Obj_1__true___Obj_2__true__::constructor_10_2(
                __return,
                *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
                LvalueRef::bind(
                    &mut (*(&raw const (*this).__base.anon_25.value_)
                        .cast_mut()
                        .cast::<Obj_1__true_>()),
                ),
            );
            return;
        }
        std_expected_Obj_1__true___Obj_2__true__::constructor_15_6(
            __return,
            <std_cpp2rust_invoke_error_t>::default(),
            RvalueRef::bind(f),
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_25.error_)
                    .cast_mut()
                    .cast::<Obj_2__true_>()),
            ),
        );
        return;
    }
    pub unsafe fn transform_55_class__lambda_at_expected_exceptions_cpp_100_29_(
        this: RvalueRef<Self>,
        __return: *mut std_expected_Obj_1__true___Obj_2__true__,
        f: RvalueRef<FnPtr<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__;
        let f = f.as_ptr() as *mut FnPtr<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>;
        if std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind((this).cast_const()))
        {
            std_expected_Obj_1__true___Obj_2__true__::constructor_14_5(
                __return,
                <std_cpp2rust_invoke_value_t>::default(),
                RvalueRef::bind(f),
                RvalueRef::bind(
                    &mut (*(&raw const (*this).__base.anon_25.value_)
                        .cast_mut()
                        .cast::<Obj_1__true_>()),
                ),
            );
            return;
        }
        std_expected_Obj_1__true___Obj_2__true__::constructor_12_4(
            __return,
            *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_24),
            RvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_25.error_)
                    .cast_mut()
                    .cast::<Obj_2__true_>()),
            ),
        );
        return;
    }
    unsafe fn construct_value_61_const_struct_Obj_1__true__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Obj_1__true_>>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__;
        let args = args.as_ptr() as *const Obj_1__true_;
        __cpp2rust_construct_2(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_25.value_)
                    .cast_mut()
                    .cast::<Obj_1__true_>()),
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_value;
    }
    unsafe fn construct_value_61_struct_Obj_1__true_(
        this: LvalueRef<Self>,
        args: RvalueRef<Obj_1__true_>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__;
        let args = args.as_ptr() as *mut Obj_1__true_;
        __cpp2rust_construct_6(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_25.value_)
                    .cast_mut()
                    .cast::<Obj_1__true_>()),
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_value;
    }
    unsafe fn construct_error_62_const_struct_Obj_2__true__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Obj_2__true_>>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__;
        let args = args.as_ptr() as *const Obj_2__true_;
        __cpp2rust_construct_4(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_25.error_)
                    .cast_mut()
                    .cast::<Obj_2__true_>()),
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_error;
    }
    unsafe fn construct_error_62_struct_Obj_2__true_(
        this: LvalueRef<Self>,
        args: RvalueRef<Obj_2__true_>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__;
        let args = args.as_ptr() as *mut Obj_2__true_;
        __cpp2rust_construct_8(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_25.error_)
                    .cast_mut()
                    .cast::<Obj_2__true_>()),
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_error;
    }
    unsafe fn assign_value_64_const_struct_Obj_1__true__ref(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<Obj_1__true_>>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__;
        let value = value.as_ptr() as *const Obj_1__true_;
        if std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind((this).cast_const()))
        {
            assign!(
                (*(&raw const (*this).__base.anon_25.value_)
                    .cast_mut()
                    .cast::<Obj_1__true_>()) = *value
            );
        } else {
            {
                object!(object, Obj_1__true_::constructor_2(LvalueRef::bind(value)));
                std_expected_Obj_1__true___Obj_2__true__::clear(LvalueRef::bind(this));
                std_expected_Obj_1__true___Obj_2__true__::construct_value_61_struct_Obj_1__true_(
                    LvalueRef::bind(this),
                    RvalueRef::bind(&mut object),
                );
            }
        }
    }
    unsafe fn assign_value_64_struct_Obj_1__true_(
        this: LvalueRef<Self>,
        value: RvalueRef<Obj_1__true_>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__;
        let value = value.as_ptr() as *mut Obj_1__true_;
        if std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind((this).cast_const()))
        {
            assign!(
                (*(&raw const (*this).__base.anon_25.value_)
                    .cast_mut()
                    .cast::<Obj_1__true_>()) = RvalueRef(*value)
            );
        } else {
            std_expected_Obj_1__true___Obj_2__true__::clear(LvalueRef::bind(this));
            std_expected_Obj_1__true___Obj_2__true__::construct_value_61_struct_Obj_1__true_(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
        }
    }
    unsafe fn assign_error_65_const_struct_Obj_2__true__ref(
        this: LvalueRef<Self>,
        error: LvalueRef<Const<Obj_2__true_>>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__;
        let error = error.as_ptr() as *const Obj_2__true_;
        if !(std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind(
            (this).cast_const(),
        ))) {
            assign!(
                (*(&raw const (*this).__base.anon_25.error_)
                    .cast_mut()
                    .cast::<Obj_2__true_>()) = *error
            );
        } else {
            {
                object!(object, Obj_2__true_::constructor_2(LvalueRef::bind(error)));
                std_expected_Obj_1__true___Obj_2__true__::clear(LvalueRef::bind(this));
                std_expected_Obj_1__true___Obj_2__true__::construct_error_62_struct_Obj_2__true_(
                    LvalueRef::bind(this),
                    RvalueRef::bind(&mut object),
                );
            }
        }
    }
    unsafe fn assign_error_65_struct_Obj_2__true_(
        this: LvalueRef<Self>,
        error: RvalueRef<Obj_2__true_>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__;
        let error = error.as_ptr() as *mut Obj_2__true_;
        if !(std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind(
            (this).cast_const(),
        ))) {
            assign!(
                (*(&raw const (*this).__base.anon_25.error_)
                    .cast_mut()
                    .cast::<Obj_2__true_>()) = RvalueRef(*error)
            );
        } else {
            std_expected_Obj_1__true___Obj_2__true__::clear(LvalueRef::bind(this));
            std_expected_Obj_1__true___Obj_2__true__::construct_error_62_struct_Obj_2__true_(
                LvalueRef::bind(this),
                RvalueRef::bind(error),
            );
        }
    }
}
impl CopyAssignable for std_expected_Obj_1__true___Obj_2__true__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_expected_Obj_1__true___Obj_2__true__>>,
    ) -> LvalueRef<std_expected_Obj_1__true___Obj_2__true__> {
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__;
        let other = other.as_ptr() as *const std_expected_Obj_1__true___Obj_2__true__;
        if ((this).cast_const()) == (other) {
            return LvalueRef::bind(&mut (*this));
        }
        if std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind(&raw const (*other)))
        {
            std_expected_Obj_1__true___Obj_2__true__::assign_value_64_const_struct_Obj_1__true__ref(
                LvalueRef::bind(this),
                LvalueRef::bind(
                    &(*(&raw const (*other).__base.anon_25.value_)
                        .cast_mut()
                        .cast::<Obj_1__true_>()),
                ),
            );
        } else {
            std_expected_Obj_1__true___Obj_2__true__::assign_error_65_const_struct_Obj_2__true__ref(
                LvalueRef::bind(this),
                LvalueRef::bind(
                    &(*(&raw const (*other).__base.anon_25.error_)
                        .cast_mut()
                        .cast::<Obj_2__true_>()),
                ),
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
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__;
        let other = other.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__true__;
        if (this) == (other) {
            return LvalueRef::bind(&mut (*this));
        }
        if std_expected_Obj_1__true___Obj_2__true__::has_value(LvalueRef::bind(&raw const (*other)))
        {
            std_expected_Obj_1__true___Obj_2__true__::assign_value_64_struct_Obj_1__true_(
                LvalueRef::bind(this),
                RvalueRef::bind(
                    &mut (*(&raw const (*other).__base.anon_25.value_)
                        .cast_mut()
                        .cast::<Obj_1__true_>()),
                ),
            );
        } else {
            std_expected_Obj_1__true___Obj_2__true__::assign_error_65_struct_Obj_2__true_(
                LvalueRef::bind(this),
                RvalueRef::bind(
                    &mut (*(&raw const (*other).__base.anon_25.error_)
                        .cast_mut()
                        .cast::<Obj_2__true_>()),
                ),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_expected_Obj_1__false___Obj_2__true__ {
    pub unsafe fn constructor_10_1(this: *mut Self, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_expected_Obj_1__false___Obj_2__true__ {
    pub unsafe fn constructor_10_2(
        this: *mut Self,
        mut _a0: std_in_place_t,
        args: LvalueRef<Obj_1__false_>,
    ) {
        let args = args.as_ptr() as *mut Obj_1__false_;
        std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_::constructor_2_2(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
            LvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_expected_Obj_1__false___Obj_2__true__ {
    pub unsafe fn constructor_12_3(this: *mut Self, mut _a0: std_unexpect_t, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_::constructor_4_3(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_24),
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_expected_Obj_1__false___Obj_2__true__ {
    pub unsafe fn constructor_12_4(
        this: *mut Self,
        mut _a0: std_unexpect_t,
        args: RvalueRef<Obj_2__true_>,
    ) {
        let args = args.as_ptr() as *mut Obj_2__true_;
        std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_::constructor_4_4(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_24),
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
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
        let f = f.as_ptr() as *mut FnPtr<fn(*mut Obj_1__false_, RvalueRef<Obj_1__false_>)>;
        let args = args.as_ptr() as *mut Obj_1__false_;
        std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_::constructor_3_5(
            &raw mut (*this).__base,
            <std_cpp2rust_invoke_value_t>::default(),
            RvalueRef::bind(f),
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_expected_Obj_1__false___Obj_2__true__ {
    pub unsafe fn constructor_15_6(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_error_t,
        f: RvalueRef<FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>>,
        error: LvalueRef<Obj_2__true_>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>;
        let error = error.as_ptr() as *mut Obj_2__true_;
        std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_::constructor_5_6(
            &raw mut (*this).__base,
            <std_cpp2rust_invoke_error_t>::default(),
            RvalueRef::bind(f),
            LvalueRef::bind(error),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
static mut trivial__44: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) });
static mut copies__46: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut moves__48: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut copy_assigns__50: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((false) || (true)) });
static mut move_assigns__53: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((false) || (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_expected_Obj_1__false___Obj_2__true__ {
    pub __base: std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_,
}
impl std_expected_Obj_1__false___Obj_2__true__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: LvalueRef<Const<std_expected_Obj_1__false___Obj_2__true__>>,
    ) {
        let other = other.as_ptr() as *const std_expected_Obj_1__false___Obj_2__true__;
        std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_::constructor_1(
            &raw mut (*this).__base,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        if std_expected_Obj_1__false___Obj_2__true__::has_value(LvalueRef::bind(
            &raw const (*other),
        )) {
            std_expected_Obj_1__false___Obj_2__true__::construct_value_61_const_struct_Obj_1__false__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & (*(&raw const ( * other ) . __base . anon_43 . value_ ).cast_mut().cast::<Obj_1__false_ >()) ) , ) ;
        } else {
            std_expected_Obj_1__false___Obj_2__true__::construct_error_62_const_struct_Obj_2__true__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & (*(&raw const ( * other ) . __base . anon_43 . error_ ).cast_mut().cast::<Obj_2__true_ >()) ) , ) ;
        }
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_expected_Obj_1__false___Obj_2__true__>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__;
        let other = other.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__;
        if (std_expected_Obj_1__false___Obj_2__true__::has_value(LvalueRef::bind(
            (this).cast_const(),
        ))) && (std_expected_Obj_1__false___Obj_2__true__::has_value(LvalueRef::bind(
            &raw const (*other),
        ))) {
            swap(
                (&raw mut (*(&raw const (*this).__base.anon_43.value_)
                    .cast_mut()
                    .cast::<Obj_1__false_>()))
                    .bind_lvalue(),
                (&raw mut (*(&raw const (*other).__base.anon_43.value_)
                    .cast_mut()
                    .cast::<Obj_1__false_>()))
                    .bind_lvalue(),
            );
        } else if (!(std_expected_Obj_1__false___Obj_2__true__::has_value(LvalueRef::bind(
            (this).cast_const(),
        )))) && (!(std_expected_Obj_1__false___Obj_2__true__::has_value(
            LvalueRef::bind(&raw const (*other)),
        ))) {
            swap(
                (&raw mut (*(&raw const (*this).__base.anon_43.error_)
                    .cast_mut()
                    .cast::<Obj_2__true_>()))
                    .bind_lvalue(),
                (&raw mut (*(&raw const (*other).__base.anon_43.error_)
                    .cast_mut()
                    .cast::<Obj_2__true_>()))
                    .bind_lvalue(),
            );
        } else if !(std_expected_Obj_1__false___Obj_2__true__::has_value(LvalueRef::bind(
            (this).cast_const(),
        ))) {
            std_expected_Obj_1__false___Obj_2__true__::swap(
                LvalueRef::bind(&raw mut (*other)),
                LvalueRef::bind(&mut (*this)),
            );
        } else {
            object!(
                error,
                Obj_2__true_::constructor_3(RvalueRef::bind(
                    &mut (*(&raw const (*other).__base.anon_43.error_)
                        .cast_mut()
                        .cast::<Obj_2__true_>())
                ))
            );
            std_expected_Obj_1__false___Obj_2__true__::clear(LvalueRef::bind(&raw mut (*other)));
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                std_expected_Obj_1__false___Obj_2__true__::construct_value_61_struct_Obj_1__false_(
                    LvalueRef::bind(&raw mut (*other)),
                    RvalueRef::bind(
                        &mut (*(&raw const (*this).__base.anon_43.value_)
                            .cast_mut()
                            .cast::<Obj_1__false_>()),
                    ),
                );
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    std_expected_Obj_1__false___Obj_2__true__::construct_error_62_struct_Obj_2__true_ ( LvalueRef::bind(&raw mut ( * other ) ) , RvalueRef ::bind ( & mut error ) , ) ;
                    ::libcc2rs::rethrow();
                }
                _ => unreachable!(),
            };
            std_expected_Obj_1__false___Obj_2__true__::clear(LvalueRef::bind(this));
            std_expected_Obj_1__false___Obj_2__true__::construct_error_62_struct_Obj_2__true_(
                LvalueRef::bind(this),
                RvalueRef::bind(&mut error),
            );
        }
    }
    pub unsafe fn operator_arrow_25(this: LvalueRef<Const<Self>>) -> *const Obj_1__false_ {
        let this = this.as_ptr() as *const std_expected_Obj_1__false___Obj_2__true__;
        return &raw const (*(&raw const (*this).__base.anon_43.value_)
            .cast_mut()
            .cast::<Obj_1__false_>());
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_expected_Obj_1__false___Obj_2__true__;
        return ((*this).__base.state_ as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_expected_Obj_1__false___Obj_2__true__;
        return ((*this).__base.state_ as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub unsafe fn error_37(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Obj_2__true_>> {
        let this = this.as_ptr() as *const std_expected_Obj_1__false___Obj_2__true__;
        return LvalueRef::bind(
            &(*(&raw const (*this).__base.anon_43.error_)
                .cast_mut()
                .cast::<Obj_2__true_>()),
        );
    }
    unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__;
        let mut state: std_cpp2rust_expected_state = (*this).__base.state_;
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_none;
        if (state as i32) == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32) {
            <Obj_1__false_ as Destructible>::destroy(LvalueRef::bind(
                &raw mut (*(&raw const (*this).__base.anon_43.value_)
                    .cast_mut()
                    .cast::<Obj_1__false_>()),
            ));
        } else {
            <Obj_2__true_ as Destructible>::destroy(LvalueRef::bind(
                &raw mut (*(&raw const (*this).__base.anon_43.error_)
                    .cast_mut()
                    .cast::<Obj_2__true_>()),
            ));
        }
    }
    pub unsafe fn transform_error_48_class__lambda_at_expected_exceptions_cpp_102_32_(
        this: LvalueRef<Self>,
        __return: *mut std_expected_Obj_1__false___Obj_2__true__,
        f: RvalueRef<FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__;
        let f = f.as_ptr() as *mut FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>;
        if std_expected_Obj_1__false___Obj_2__true__::has_value(LvalueRef::bind(
            (this).cast_const(),
        )) {
            std_expected_Obj_1__false___Obj_2__true__::constructor_10_2(
                __return,
                *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
                LvalueRef::bind(
                    &mut (*(&raw const (*this).__base.anon_43.value_)
                        .cast_mut()
                        .cast::<Obj_1__false_>()),
                ),
            );
            return;
        }
        std_expected_Obj_1__false___Obj_2__true__::constructor_15_6(
            __return,
            <std_cpp2rust_invoke_error_t>::default(),
            RvalueRef::bind(f),
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_43.error_)
                    .cast_mut()
                    .cast::<Obj_2__true_>()),
            ),
        );
        return;
    }
    pub unsafe fn transform_55_class__lambda_at_expected_exceptions_cpp_100_29_(
        this: RvalueRef<Self>,
        __return: *mut std_expected_Obj_1__false___Obj_2__true__,
        f: RvalueRef<FnPtr<fn(*mut Obj_1__false_, RvalueRef<Obj_1__false_>)>>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__;
        let f = f.as_ptr() as *mut FnPtr<fn(*mut Obj_1__false_, RvalueRef<Obj_1__false_>)>;
        if std_expected_Obj_1__false___Obj_2__true__::has_value(LvalueRef::bind(
            (this).cast_const(),
        )) {
            std_expected_Obj_1__false___Obj_2__true__::constructor_14_5(
                __return,
                <std_cpp2rust_invoke_value_t>::default(),
                RvalueRef::bind(f),
                RvalueRef::bind(
                    &mut (*(&raw const (*this).__base.anon_43.value_)
                        .cast_mut()
                        .cast::<Obj_1__false_>()),
                ),
            );
            return;
        }
        std_expected_Obj_1__false___Obj_2__true__::constructor_12_4(
            __return,
            *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_24),
            RvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_43.error_)
                    .cast_mut()
                    .cast::<Obj_2__true_>()),
            ),
        );
        return;
    }
    unsafe fn construct_value_61_const_struct_Obj_1__false__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Obj_1__false_>>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__;
        let args = args.as_ptr() as *const Obj_1__false_;
        __cpp2rust_construct_10(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_43.value_)
                    .cast_mut()
                    .cast::<Obj_1__false_>()),
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_value;
    }
    unsafe fn construct_value_61_struct_Obj_1__false_(
        this: LvalueRef<Self>,
        args: RvalueRef<Obj_1__false_>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__;
        let args = args.as_ptr() as *mut Obj_1__false_;
        __cpp2rust_construct_12(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_43.value_)
                    .cast_mut()
                    .cast::<Obj_1__false_>()),
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_value;
    }
    unsafe fn construct_error_62_const_struct_Obj_2__true__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Obj_2__true_>>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__;
        let args = args.as_ptr() as *const Obj_2__true_;
        __cpp2rust_construct_4(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_43.error_)
                    .cast_mut()
                    .cast::<Obj_2__true_>()),
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_error;
    }
    unsafe fn construct_error_62_struct_Obj_2__true_(
        this: LvalueRef<Self>,
        args: RvalueRef<Obj_2__true_>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__;
        let args = args.as_ptr() as *mut Obj_2__true_;
        __cpp2rust_construct_8(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_43.error_)
                    .cast_mut()
                    .cast::<Obj_2__true_>()),
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_error;
    }
    unsafe fn assign_value_64_const_struct_Obj_1__false__ref(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<Obj_1__false_>>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__;
        let value = value.as_ptr() as *const Obj_1__false_;
        if std_expected_Obj_1__false___Obj_2__true__::has_value(LvalueRef::bind(
            (this).cast_const(),
        )) {
            assign!(
                (*(&raw const (*this).__base.anon_43.value_)
                    .cast_mut()
                    .cast::<Obj_1__false_>()) = *value
            );
        } else {
            {
                object!(
                    saved,
                    Obj_2__true_::constructor_3(RvalueRef::bind(
                        &mut (*(&raw const (*this).__base.anon_43.error_)
                            .cast_mut()
                            .cast::<Obj_2__true_>())
                    ))
                );
                std_expected_Obj_1__false___Obj_2__true__::clear(LvalueRef::bind(this));
                match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                    std_expected_Obj_1__false___Obj_2__true__::construct_value_61_const_struct_Obj_1__false__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( value ) , ) ;
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        std_expected_Obj_1__false___Obj_2__true__::construct_error_62_struct_Obj_2__true_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut saved ) , ) ;
                        ::libcc2rs::rethrow();
                    }
                    _ => unreachable!(),
                };
            }
        }
    }
    unsafe fn assign_value_64_struct_Obj_1__false_(
        this: LvalueRef<Self>,
        value: RvalueRef<Obj_1__false_>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__;
        let value = value.as_ptr() as *mut Obj_1__false_;
        if std_expected_Obj_1__false___Obj_2__true__::has_value(LvalueRef::bind(
            (this).cast_const(),
        )) {
            assign!(
                (*(&raw const (*this).__base.anon_43.value_)
                    .cast_mut()
                    .cast::<Obj_1__false_>()) = RvalueRef(*value)
            );
        } else {
            {
                object!(
                    saved,
                    Obj_2__true_::constructor_3(RvalueRef::bind(
                        &mut (*(&raw const (*this).__base.anon_43.error_)
                            .cast_mut()
                            .cast::<Obj_2__true_>())
                    ))
                );
                std_expected_Obj_1__false___Obj_2__true__::clear(LvalueRef::bind(this));
                match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                    std_expected_Obj_1__false___Obj_2__true__::construct_value_61_struct_Obj_1__false_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( value ) , ) ;
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        std_expected_Obj_1__false___Obj_2__true__::construct_error_62_struct_Obj_2__true_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut saved ) , ) ;
                        ::libcc2rs::rethrow();
                    }
                    _ => unreachable!(),
                };
            }
        }
    }
    unsafe fn assign_error_65_const_struct_Obj_2__true__ref(
        this: LvalueRef<Self>,
        error: LvalueRef<Const<Obj_2__true_>>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__;
        let error = error.as_ptr() as *const Obj_2__true_;
        if !(std_expected_Obj_1__false___Obj_2__true__::has_value(LvalueRef::bind(
            (this).cast_const(),
        ))) {
            assign!(
                (*(&raw const (*this).__base.anon_43.error_)
                    .cast_mut()
                    .cast::<Obj_2__true_>()) = *error
            );
        } else {
            {
                object!(object, Obj_2__true_::constructor_2(LvalueRef::bind(error)));
                std_expected_Obj_1__false___Obj_2__true__::clear(LvalueRef::bind(this));
                std_expected_Obj_1__false___Obj_2__true__::construct_error_62_struct_Obj_2__true_(
                    LvalueRef::bind(this),
                    RvalueRef::bind(&mut object),
                );
            }
        }
    }
    unsafe fn assign_error_65_struct_Obj_2__true_(
        this: LvalueRef<Self>,
        error: RvalueRef<Obj_2__true_>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__;
        let error = error.as_ptr() as *mut Obj_2__true_;
        if !(std_expected_Obj_1__false___Obj_2__true__::has_value(LvalueRef::bind(
            (this).cast_const(),
        ))) {
            assign!(
                (*(&raw const (*this).__base.anon_43.error_)
                    .cast_mut()
                    .cast::<Obj_2__true_>()) = RvalueRef(*error)
            );
        } else {
            std_expected_Obj_1__false___Obj_2__true__::clear(LvalueRef::bind(this));
            std_expected_Obj_1__false___Obj_2__true__::construct_error_62_struct_Obj_2__true_(
                LvalueRef::bind(this),
                RvalueRef::bind(error),
            );
        }
    }
}
impl CopyAssignable for std_expected_Obj_1__false___Obj_2__true__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_expected_Obj_1__false___Obj_2__true__>>,
    ) -> LvalueRef<std_expected_Obj_1__false___Obj_2__true__> {
        let this = this.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__;
        let other = other.as_ptr() as *const std_expected_Obj_1__false___Obj_2__true__;
        if ((this).cast_const()) == (other) {
            return LvalueRef::bind(&mut (*this));
        }
        if std_expected_Obj_1__false___Obj_2__true__::has_value(LvalueRef::bind(
            &raw const (*other),
        )) {
            std_expected_Obj_1__false___Obj_2__true__::assign_value_64_const_struct_Obj_1__false__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & (*(&raw const ( * other ) . __base . anon_43 . value_ ).cast_mut().cast::<Obj_1__false_ >()) ) , ) ;
        } else {
            std_expected_Obj_1__false___Obj_2__true__::assign_error_65_const_struct_Obj_2__true__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & (*(&raw const ( * other ) . __base . anon_43 . error_ ).cast_mut().cast::<Obj_2__true_ >()) ) , ) ;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_expected_Obj_1__false___Obj_2__true__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_expected_Obj_1__false___Obj_2__true__>,
    ) -> LvalueRef<std_expected_Obj_1__false___Obj_2__true__> {
        let this = this.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__;
        let other = other.as_ptr() as *mut std_expected_Obj_1__false___Obj_2__true__;
        if (this) == (other) {
            return LvalueRef::bind(&mut (*this));
        }
        if std_expected_Obj_1__false___Obj_2__true__::has_value(LvalueRef::bind(
            &raw const (*other),
        )) {
            std_expected_Obj_1__false___Obj_2__true__::assign_value_64_struct_Obj_1__false_(
                LvalueRef::bind(this),
                RvalueRef::bind(
                    &mut (*(&raw const (*other).__base.anon_43.value_)
                        .cast_mut()
                        .cast::<Obj_1__false_>()),
                ),
            );
        } else {
            std_expected_Obj_1__false___Obj_2__true__::assign_error_65_struct_Obj_2__true_(
                LvalueRef::bind(this),
                RvalueRef::bind(
                    &mut (*(&raw const (*other).__base.anon_43.error_)
                        .cast_mut()
                        .cast::<Obj_2__true_>()),
                ),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_expected_Obj_1__true___Obj_2__false__ {
    pub unsafe fn constructor_10_1(this: *mut Self, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_expected_Obj_1__true___Obj_2__false__ {
    pub unsafe fn constructor_10_2(
        this: *mut Self,
        mut _a0: std_in_place_t,
        args: LvalueRef<Obj_1__true_>,
    ) {
        let args = args.as_ptr() as *mut Obj_1__true_;
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_::constructor_2_2(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
            LvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_expected_Obj_1__true___Obj_2__false__ {
    pub unsafe fn constructor_12_3(this: *mut Self, mut _a0: std_unexpect_t, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_::constructor_4_3(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_24),
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_expected_Obj_1__true___Obj_2__false__ {
    pub unsafe fn constructor_12_4(
        this: *mut Self,
        mut _a0: std_unexpect_t,
        args: RvalueRef<Obj_2__false_>,
    ) {
        let args = args.as_ptr() as *mut Obj_2__false_;
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_::constructor_4_4(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_24),
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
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
        let f = f.as_ptr() as *mut FnPtr<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>;
        let args = args.as_ptr() as *mut Obj_1__true_;
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_::constructor_3_5(
            &raw mut (*this).__base,
            <std_cpp2rust_invoke_value_t>::default(),
            RvalueRef::bind(f),
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_expected_Obj_1__true___Obj_2__false__ {
    pub unsafe fn constructor_15_6(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_error_t,
        f: RvalueRef<FnPtr<fn(*mut Obj_2__false_, LvalueRef<Const<Obj_2__false_>>)>>,
        error: LvalueRef<Obj_2__false_>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn(*mut Obj_2__false_, LvalueRef<Const<Obj_2__false_>>)>;
        let error = error.as_ptr() as *mut Obj_2__false_;
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_::constructor_5_6(
            &raw mut (*this).__base,
            <std_cpp2rust_invoke_error_t>::default(),
            RvalueRef::bind(f),
            LvalueRef::bind(error),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
static mut trivial__56: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) });
static mut copies__58: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut moves__60: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut copy_assigns__62: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (false)) });
static mut move_assigns__65: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (false)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_expected_Obj_1__true___Obj_2__false__ {
    pub __base: std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_,
}
impl std_expected_Obj_1__true___Obj_2__false__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: LvalueRef<Const<std_expected_Obj_1__true___Obj_2__false__>>,
    ) {
        let other = other.as_ptr() as *const std_expected_Obj_1__true___Obj_2__false__;
        std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_::constructor_1(
            &raw mut (*this).__base,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        if std_expected_Obj_1__true___Obj_2__false__::has_value(LvalueRef::bind(
            &raw const (*other),
        )) {
            std_expected_Obj_1__true___Obj_2__false__::construct_value_61_const_struct_Obj_1__true__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & (*(&raw const ( * other ) . __base . anon_55 . value_ ).cast_mut().cast::<Obj_1__true_ >()) ) , ) ;
        } else {
            std_expected_Obj_1__true___Obj_2__false__::construct_error_62_const_struct_Obj_2__false__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & (*(&raw const ( * other ) . __base . anon_55 . error_ ).cast_mut().cast::<Obj_2__false_ >()) ) , ) ;
        }
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_expected_Obj_1__true___Obj_2__false__>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__;
        let other = other.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__;
        if (std_expected_Obj_1__true___Obj_2__false__::has_value(LvalueRef::bind(
            (this).cast_const(),
        ))) && (std_expected_Obj_1__true___Obj_2__false__::has_value(LvalueRef::bind(
            &raw const (*other),
        ))) {
            swap(
                (&raw mut (*(&raw const (*this).__base.anon_55.value_)
                    .cast_mut()
                    .cast::<Obj_1__true_>()))
                    .bind_lvalue(),
                (&raw mut (*(&raw const (*other).__base.anon_55.value_)
                    .cast_mut()
                    .cast::<Obj_1__true_>()))
                    .bind_lvalue(),
            );
        } else if (!(std_expected_Obj_1__true___Obj_2__false__::has_value(LvalueRef::bind(
            (this).cast_const(),
        )))) && (!(std_expected_Obj_1__true___Obj_2__false__::has_value(
            LvalueRef::bind(&raw const (*other)),
        ))) {
            swap(
                (&raw mut (*(&raw const (*this).__base.anon_55.error_)
                    .cast_mut()
                    .cast::<Obj_2__false_>()))
                    .bind_lvalue(),
                (&raw mut (*(&raw const (*other).__base.anon_55.error_)
                    .cast_mut()
                    .cast::<Obj_2__false_>()))
                    .bind_lvalue(),
            );
        } else if !(std_expected_Obj_1__true___Obj_2__false__::has_value(LvalueRef::bind(
            (this).cast_const(),
        ))) {
            std_expected_Obj_1__true___Obj_2__false__::swap(
                LvalueRef::bind(&raw mut (*other)),
                LvalueRef::bind(&mut (*this)),
            );
        } else {
            object!(
                value,
                Obj_1__true_::constructor_3(RvalueRef::bind(
                    &mut (*(&raw const (*this).__base.anon_55.value_)
                        .cast_mut()
                        .cast::<Obj_1__true_>())
                ))
            );
            std_expected_Obj_1__true___Obj_2__false__::clear(LvalueRef::bind(this));
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                std_expected_Obj_1__true___Obj_2__false__::construct_error_62_struct_Obj_2__false_(
                    LvalueRef::bind(this),
                    RvalueRef::bind(
                        &mut (*(&raw const (*other).__base.anon_55.error_)
                            .cast_mut()
                            .cast::<Obj_2__false_>()),
                    ),
                );
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    std_expected_Obj_1__true___Obj_2__false__::construct_value_61_struct_Obj_1__true_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut value ) , ) ;
                    ::libcc2rs::rethrow();
                }
                _ => unreachable!(),
            };
            std_expected_Obj_1__true___Obj_2__false__::clear(LvalueRef::bind(&raw mut (*other)));
            std_expected_Obj_1__true___Obj_2__false__::construct_value_61_struct_Obj_1__true_(
                LvalueRef::bind(&raw mut (*other)),
                RvalueRef::bind(&mut value),
            );
        }
    }
    pub unsafe fn operator_arrow_25(this: LvalueRef<Const<Self>>) -> *const Obj_1__true_ {
        let this = this.as_ptr() as *const std_expected_Obj_1__true___Obj_2__false__;
        return &raw const (*(&raw const (*this).__base.anon_55.value_)
            .cast_mut()
            .cast::<Obj_1__true_>());
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_expected_Obj_1__true___Obj_2__false__;
        return ((*this).__base.state_ as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_expected_Obj_1__true___Obj_2__false__;
        return ((*this).__base.state_ as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub unsafe fn error_37(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Obj_2__false_>> {
        let this = this.as_ptr() as *const std_expected_Obj_1__true___Obj_2__false__;
        return LvalueRef::bind(
            &(*(&raw const (*this).__base.anon_55.error_)
                .cast_mut()
                .cast::<Obj_2__false_>()),
        );
    }
    unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__;
        let mut state: std_cpp2rust_expected_state = (*this).__base.state_;
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_none;
        if (state as i32) == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32) {
            <Obj_1__true_ as Destructible>::destroy(LvalueRef::bind(
                &raw mut (*(&raw const (*this).__base.anon_55.value_)
                    .cast_mut()
                    .cast::<Obj_1__true_>()),
            ));
        } else {
            <Obj_2__false_ as Destructible>::destroy(LvalueRef::bind(
                &raw mut (*(&raw const (*this).__base.anon_55.error_)
                    .cast_mut()
                    .cast::<Obj_2__false_>()),
            ));
        }
    }
    pub unsafe fn transform_error_48_class__lambda_at_expected_exceptions_cpp_102_32_(
        this: LvalueRef<Self>,
        __return: *mut std_expected_Obj_1__true___Obj_2__false__,
        f: RvalueRef<FnPtr<fn(*mut Obj_2__false_, LvalueRef<Const<Obj_2__false_>>)>>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__;
        let f = f.as_ptr() as *mut FnPtr<fn(*mut Obj_2__false_, LvalueRef<Const<Obj_2__false_>>)>;
        if std_expected_Obj_1__true___Obj_2__false__::has_value(LvalueRef::bind(
            (this).cast_const(),
        )) {
            std_expected_Obj_1__true___Obj_2__false__::constructor_10_2(
                __return,
                *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
                LvalueRef::bind(
                    &mut (*(&raw const (*this).__base.anon_55.value_)
                        .cast_mut()
                        .cast::<Obj_1__true_>()),
                ),
            );
            return;
        }
        std_expected_Obj_1__true___Obj_2__false__::constructor_15_6(
            __return,
            <std_cpp2rust_invoke_error_t>::default(),
            RvalueRef::bind(f),
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_55.error_)
                    .cast_mut()
                    .cast::<Obj_2__false_>()),
            ),
        );
        return;
    }
    pub unsafe fn transform_55_class__lambda_at_expected_exceptions_cpp_100_29_(
        this: RvalueRef<Self>,
        __return: *mut std_expected_Obj_1__true___Obj_2__false__,
        f: RvalueRef<FnPtr<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__;
        let f = f.as_ptr() as *mut FnPtr<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>;
        if std_expected_Obj_1__true___Obj_2__false__::has_value(LvalueRef::bind(
            (this).cast_const(),
        )) {
            std_expected_Obj_1__true___Obj_2__false__::constructor_14_5(
                __return,
                <std_cpp2rust_invoke_value_t>::default(),
                RvalueRef::bind(f),
                RvalueRef::bind(
                    &mut (*(&raw const (*this).__base.anon_55.value_)
                        .cast_mut()
                        .cast::<Obj_1__true_>()),
                ),
            );
            return;
        }
        std_expected_Obj_1__true___Obj_2__false__::constructor_12_4(
            __return,
            *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_24),
            RvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_55.error_)
                    .cast_mut()
                    .cast::<Obj_2__false_>()),
            ),
        );
        return;
    }
    unsafe fn construct_value_61_const_struct_Obj_1__true__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Obj_1__true_>>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__;
        let args = args.as_ptr() as *const Obj_1__true_;
        __cpp2rust_construct_2(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_55.value_)
                    .cast_mut()
                    .cast::<Obj_1__true_>()),
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_value;
    }
    unsafe fn construct_value_61_struct_Obj_1__true_(
        this: LvalueRef<Self>,
        args: RvalueRef<Obj_1__true_>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__;
        let args = args.as_ptr() as *mut Obj_1__true_;
        __cpp2rust_construct_6(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_55.value_)
                    .cast_mut()
                    .cast::<Obj_1__true_>()),
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_value;
    }
    unsafe fn construct_error_62_const_struct_Obj_2__false__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Obj_2__false_>>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__;
        let args = args.as_ptr() as *const Obj_2__false_;
        __cpp2rust_construct_14(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_55.error_)
                    .cast_mut()
                    .cast::<Obj_2__false_>()),
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_error;
    }
    unsafe fn construct_error_62_struct_Obj_2__false_(
        this: LvalueRef<Self>,
        args: RvalueRef<Obj_2__false_>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__;
        let args = args.as_ptr() as *mut Obj_2__false_;
        __cpp2rust_construct_16(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_55.error_)
                    .cast_mut()
                    .cast::<Obj_2__false_>()),
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_error;
    }
    unsafe fn assign_value_64_const_struct_Obj_1__true__ref(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<Obj_1__true_>>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__;
        let value = value.as_ptr() as *const Obj_1__true_;
        if std_expected_Obj_1__true___Obj_2__false__::has_value(LvalueRef::bind(
            (this).cast_const(),
        )) {
            assign!(
                (*(&raw const (*this).__base.anon_55.value_)
                    .cast_mut()
                    .cast::<Obj_1__true_>()) = *value
            );
        } else {
            {
                object!(object, Obj_1__true_::constructor_2(LvalueRef::bind(value)));
                std_expected_Obj_1__true___Obj_2__false__::clear(LvalueRef::bind(this));
                std_expected_Obj_1__true___Obj_2__false__::construct_value_61_struct_Obj_1__true_(
                    LvalueRef::bind(this),
                    RvalueRef::bind(&mut object),
                );
            }
        }
    }
    unsafe fn assign_value_64_struct_Obj_1__true_(
        this: LvalueRef<Self>,
        value: RvalueRef<Obj_1__true_>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__;
        let value = value.as_ptr() as *mut Obj_1__true_;
        if std_expected_Obj_1__true___Obj_2__false__::has_value(LvalueRef::bind(
            (this).cast_const(),
        )) {
            assign!(
                (*(&raw const (*this).__base.anon_55.value_)
                    .cast_mut()
                    .cast::<Obj_1__true_>()) = RvalueRef(*value)
            );
        } else {
            std_expected_Obj_1__true___Obj_2__false__::clear(LvalueRef::bind(this));
            std_expected_Obj_1__true___Obj_2__false__::construct_value_61_struct_Obj_1__true_(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
        }
    }
    unsafe fn assign_error_65_const_struct_Obj_2__false__ref(
        this: LvalueRef<Self>,
        error: LvalueRef<Const<Obj_2__false_>>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__;
        let error = error.as_ptr() as *const Obj_2__false_;
        if !(std_expected_Obj_1__true___Obj_2__false__::has_value(LvalueRef::bind(
            (this).cast_const(),
        ))) {
            assign!(
                (*(&raw const (*this).__base.anon_55.error_)
                    .cast_mut()
                    .cast::<Obj_2__false_>()) = *error
            );
        } else {
            {
                object!(
                    saved,
                    Obj_1__true_::constructor_3(RvalueRef::bind(
                        &mut (*(&raw const (*this).__base.anon_55.value_)
                            .cast_mut()
                            .cast::<Obj_1__true_>())
                    ))
                );
                std_expected_Obj_1__true___Obj_2__false__::clear(LvalueRef::bind(this));
                match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                    std_expected_Obj_1__true___Obj_2__false__::construct_error_62_const_struct_Obj_2__false__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( error ) , ) ;
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        std_expected_Obj_1__true___Obj_2__false__::construct_value_61_struct_Obj_1__true_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut saved ) , ) ;
                        ::libcc2rs::rethrow();
                    }
                    _ => unreachable!(),
                };
            }
        }
    }
    unsafe fn assign_error_65_struct_Obj_2__false_(
        this: LvalueRef<Self>,
        error: RvalueRef<Obj_2__false_>,
    ) {
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__;
        let error = error.as_ptr() as *mut Obj_2__false_;
        if !(std_expected_Obj_1__true___Obj_2__false__::has_value(LvalueRef::bind(
            (this).cast_const(),
        ))) {
            assign!(
                (*(&raw const (*this).__base.anon_55.error_)
                    .cast_mut()
                    .cast::<Obj_2__false_>()) = RvalueRef(*error)
            );
        } else {
            {
                object!(
                    saved,
                    Obj_1__true_::constructor_3(RvalueRef::bind(
                        &mut (*(&raw const (*this).__base.anon_55.value_)
                            .cast_mut()
                            .cast::<Obj_1__true_>())
                    ))
                );
                std_expected_Obj_1__true___Obj_2__false__::clear(LvalueRef::bind(this));
                match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                    std_expected_Obj_1__true___Obj_2__false__::construct_error_62_struct_Obj_2__false_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( error ) , ) ;
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        std_expected_Obj_1__true___Obj_2__false__::construct_value_61_struct_Obj_1__true_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut saved ) , ) ;
                        ::libcc2rs::rethrow();
                    }
                    _ => unreachable!(),
                };
            }
        }
    }
}
impl CopyAssignable for std_expected_Obj_1__true___Obj_2__false__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_expected_Obj_1__true___Obj_2__false__>>,
    ) -> LvalueRef<std_expected_Obj_1__true___Obj_2__false__> {
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__;
        let other = other.as_ptr() as *const std_expected_Obj_1__true___Obj_2__false__;
        if ((this).cast_const()) == (other) {
            return LvalueRef::bind(&mut (*this));
        }
        if std_expected_Obj_1__true___Obj_2__false__::has_value(LvalueRef::bind(
            &raw const (*other),
        )) {
            std_expected_Obj_1__true___Obj_2__false__::assign_value_64_const_struct_Obj_1__true__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & (*(&raw const ( * other ) . __base . anon_55 . value_ ).cast_mut().cast::<Obj_1__true_ >()) ) , ) ;
        } else {
            std_expected_Obj_1__true___Obj_2__false__::assign_error_65_const_struct_Obj_2__false__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & (*(&raw const ( * other ) . __base . anon_55 . error_ ).cast_mut().cast::<Obj_2__false_ >()) ) , ) ;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_expected_Obj_1__true___Obj_2__false__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_expected_Obj_1__true___Obj_2__false__>,
    ) -> LvalueRef<std_expected_Obj_1__true___Obj_2__false__> {
        let this = this.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__;
        let other = other.as_ptr() as *mut std_expected_Obj_1__true___Obj_2__false__;
        if (this) == (other) {
            return LvalueRef::bind(&mut (*this));
        }
        if std_expected_Obj_1__true___Obj_2__false__::has_value(LvalueRef::bind(
            &raw const (*other),
        )) {
            std_expected_Obj_1__true___Obj_2__false__::assign_value_64_struct_Obj_1__true_(
                LvalueRef::bind(this),
                RvalueRef::bind(
                    &mut (*(&raw const (*other).__base.anon_55.value_)
                        .cast_mut()
                        .cast::<Obj_1__true_>()),
                ),
            );
        } else {
            std_expected_Obj_1__true___Obj_2__false__::assign_error_65_struct_Obj_2__false_(
                LvalueRef::bind(this),
                RvalueRef::bind(
                    &mut (*(&raw const (*other).__base.anon_55.error_)
                        .cast_mut()
                        .cast::<Obj_2__false_>()),
                ),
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
    __empty: EmptyObject,
}
pub static mut unexpect_24: std::cell::LazyCell<std_unexpect_t> =
    std::cell::LazyCell::new(|| unsafe { <std_unexpect_t>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_expected_unusable_true_ {
    __empty: EmptyObject,
}
impl std_cpp2rust_expected_unusable_true_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_cpp2rust_invoke_value_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_cpp2rust_invoke_error_t {
    __empty: EmptyObject,
}
pub static mut cpp2rust_is_trivial_in_expected_27: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut cpp2rust_is_trivial_in_expected_28: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut cpp2rust_is_trivial_in_expected_45: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut cpp2rust_is_trivial_in_expected_57: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub type std_cpp2rust_expected_state = u8;
pub const std_cpp2rust_expected_state_cpp2rust_expected_error: std_cpp2rust_expected_state = 0;
pub const std_cpp2rust_expected_state_cpp2rust_expected_value: std_cpp2rust_expected_state = 1;
pub const std_cpp2rust_expected_state_cpp2rust_expected_none: std_cpp2rust_expected_state = 2;
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).anon_25).write(unsafe { std::mem::zeroed() });
        Obj_1__true_::constructor_1(
            (&raw const (*(&raw mut (*this).anon_25)).value_)
                .cast_mut()
                .cast::<Obj_1__true_>(),
            *args,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_25));
            }
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std_in_place_t,
        args: LvalueRef<Obj_1__true_>,
    ) {
        let args = args.as_ptr() as *mut Obj_1__true_;
        (&raw mut (*this).anon_25).write(unsafe { std::mem::zeroed() });
        Obj_1__true_::constructor_2(
            (&raw const (*(&raw mut (*this).anon_25)).value_)
                .cast_mut()
                .cast::<Obj_1__true_>(),
            LvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_25));
            }
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_ {
    pub unsafe fn constructor_3_5(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_value_t,
        f: RvalueRef<FnPtr<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>>,
        args: RvalueRef<Obj_1__true_>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>;
        let args = args.as_ptr() as *mut Obj_1__true_;
        (&raw mut (*this).anon_25).write(unsafe { std::mem::zeroed() });
        __invoke_18(
            (&raw const (*(&raw mut (*this).anon_25)).value_)
                .cast_mut()
                .cast::<Obj_1__true_>(),
            RvalueRef::bind(f),
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_25));
            }
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_ {
    pub unsafe fn constructor_4_3(this: *mut Self, mut _a0: std_unexpect_t, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).anon_25).write(unsafe { std::mem::zeroed() });
        Obj_2__true_::constructor_1(
            (&raw const (*(&raw mut (*this).anon_25)).error_)
                .cast_mut()
                .cast::<Obj_2__true_>(),
            *args,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_25));
            }
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_ {
    pub unsafe fn constructor_4_4(
        this: *mut Self,
        mut _a0: std_unexpect_t,
        args: RvalueRef<Obj_2__true_>,
    ) {
        let args = args.as_ptr() as *mut Obj_2__true_;
        (&raw mut (*this).anon_25).write(unsafe { std::mem::zeroed() });
        Obj_2__true_::constructor_3(
            (&raw const (*(&raw mut (*this).anon_25)).error_)
                .cast_mut()
                .cast::<Obj_2__true_>(),
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_25));
            }
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_ {
    pub unsafe fn constructor_5_6(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_error_t,
        f: RvalueRef<FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>>,
        error: LvalueRef<Obj_2__true_>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>;
        let error = error.as_ptr() as *mut Obj_2__true_;
        (&raw mut (*this).anon_25).write(unsafe { std::mem::zeroed() });
        __invoke_19(
            (&raw const (*(&raw mut (*this).anon_25)).error_)
                .cast_mut()
                .cast::<Obj_2__true_>(),
            RvalueRef::bind(f),
            LvalueRef::bind(error),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_25));
            }
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_25 {
    pub none_: libc::c_char,
    pub value_: ::std::mem::ManuallyDrop<Obj_1__true_>,
    pub error_: ::std::mem::ManuallyDrop<Obj_2__true_>,
}
impl Default for anon_25 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_ {
    pub anon_25: anon_25,
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_25).write(anon_25 {
            none_: (0 as libc::c_char),
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_25));
            }
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_none);
    }
}
impl Destructible for std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std_cpp2rust_expected_storage_Obj_1__true___Obj_2__true___false_;
        if ((*this).state_ as i32) == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32) {
            <Obj_1__true_ as Destructible>::destroy(LvalueRef::bind(
                &raw mut (*(&raw const (*this).anon_25.value_)
                    .cast_mut()
                    .cast::<Obj_1__true_>()),
            ));
        } else if ((*this).state_ as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_error as i32)
        {
            <Obj_2__true_ as Destructible>::destroy(LvalueRef::bind(
                &raw mut (*(&raw const (*this).anon_25.error_)
                    .cast_mut()
                    .cast::<Obj_2__true_>()),
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_25));
    }
}
impl std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).anon_43).write(unsafe { std::mem::zeroed() });
        Obj_1__false_::constructor_1(
            (&raw const (*(&raw mut (*this).anon_43)).value_)
                .cast_mut()
                .cast::<Obj_1__false_>(),
            *args,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_43));
            }
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std_in_place_t,
        args: LvalueRef<Obj_1__false_>,
    ) {
        let args = args.as_ptr() as *mut Obj_1__false_;
        (&raw mut (*this).anon_43).write(unsafe { std::mem::zeroed() });
        Obj_1__false_::constructor_2(
            (&raw const (*(&raw mut (*this).anon_43)).value_)
                .cast_mut()
                .cast::<Obj_1__false_>(),
            LvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_43));
            }
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_ {
    pub unsafe fn constructor_3_5(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_value_t,
        f: RvalueRef<FnPtr<fn(*mut Obj_1__false_, RvalueRef<Obj_1__false_>)>>,
        args: RvalueRef<Obj_1__false_>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn(*mut Obj_1__false_, RvalueRef<Obj_1__false_>)>;
        let args = args.as_ptr() as *mut Obj_1__false_;
        (&raw mut (*this).anon_43).write(unsafe { std::mem::zeroed() });
        __invoke_20(
            (&raw const (*(&raw mut (*this).anon_43)).value_)
                .cast_mut()
                .cast::<Obj_1__false_>(),
            RvalueRef::bind(f),
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_43));
            }
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_ {
    pub unsafe fn constructor_4_3(this: *mut Self, mut _a0: std_unexpect_t, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).anon_43).write(unsafe { std::mem::zeroed() });
        Obj_2__true_::constructor_1(
            (&raw const (*(&raw mut (*this).anon_43)).error_)
                .cast_mut()
                .cast::<Obj_2__true_>(),
            *args,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_43));
            }
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_ {
    pub unsafe fn constructor_4_4(
        this: *mut Self,
        mut _a0: std_unexpect_t,
        args: RvalueRef<Obj_2__true_>,
    ) {
        let args = args.as_ptr() as *mut Obj_2__true_;
        (&raw mut (*this).anon_43).write(unsafe { std::mem::zeroed() });
        Obj_2__true_::constructor_3(
            (&raw const (*(&raw mut (*this).anon_43)).error_)
                .cast_mut()
                .cast::<Obj_2__true_>(),
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_43));
            }
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_ {
    pub unsafe fn constructor_5_6(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_error_t,
        f: RvalueRef<FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>>,
        error: LvalueRef<Obj_2__true_>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>;
        let error = error.as_ptr() as *mut Obj_2__true_;
        (&raw mut (*this).anon_43).write(unsafe { std::mem::zeroed() });
        __invoke_21(
            (&raw const (*(&raw mut (*this).anon_43)).error_)
                .cast_mut()
                .cast::<Obj_2__true_>(),
            RvalueRef::bind(f),
            LvalueRef::bind(error),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_43));
            }
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_43 {
    pub none_: libc::c_char,
    pub value_: ::std::mem::ManuallyDrop<Obj_1__false_>,
    pub error_: ::std::mem::ManuallyDrop<Obj_2__true_>,
}
impl Default for anon_43 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_ {
    pub anon_43: anon_43,
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_43).write(anon_43 {
            none_: (0 as libc::c_char),
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_43));
            }
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_none);
    }
}
impl Destructible for std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std_cpp2rust_expected_storage_Obj_1__false___Obj_2__true___false_;
        if ((*this).state_ as i32) == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32) {
            <Obj_1__false_ as Destructible>::destroy(LvalueRef::bind(
                &raw mut (*(&raw const (*this).anon_43.value_)
                    .cast_mut()
                    .cast::<Obj_1__false_>()),
            ));
        } else if ((*this).state_ as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_error as i32)
        {
            <Obj_2__true_ as Destructible>::destroy(LvalueRef::bind(
                &raw mut (*(&raw const (*this).anon_43.error_)
                    .cast_mut()
                    .cast::<Obj_2__true_>()),
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_43));
    }
}
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).anon_55).write(unsafe { std::mem::zeroed() });
        Obj_1__true_::constructor_1(
            (&raw const (*(&raw mut (*this).anon_55)).value_)
                .cast_mut()
                .cast::<Obj_1__true_>(),
            *args,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_55));
            }
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std_in_place_t,
        args: LvalueRef<Obj_1__true_>,
    ) {
        let args = args.as_ptr() as *mut Obj_1__true_;
        (&raw mut (*this).anon_55).write(unsafe { std::mem::zeroed() });
        Obj_1__true_::constructor_2(
            (&raw const (*(&raw mut (*this).anon_55)).value_)
                .cast_mut()
                .cast::<Obj_1__true_>(),
            LvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_55));
            }
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_ {
    pub unsafe fn constructor_3_5(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_value_t,
        f: RvalueRef<FnPtr<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>>,
        args: RvalueRef<Obj_1__true_>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn(*mut Obj_1__true_, RvalueRef<Obj_1__true_>)>;
        let args = args.as_ptr() as *mut Obj_1__true_;
        (&raw mut (*this).anon_55).write(unsafe { std::mem::zeroed() });
        __invoke_22(
            (&raw const (*(&raw mut (*this).anon_55)).value_)
                .cast_mut()
                .cast::<Obj_1__true_>(),
            RvalueRef::bind(f),
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_55));
            }
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_ {
    pub unsafe fn constructor_4_3(this: *mut Self, mut _a0: std_unexpect_t, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).anon_55).write(unsafe { std::mem::zeroed() });
        Obj_2__false_::constructor_1(
            (&raw const (*(&raw mut (*this).anon_55)).error_)
                .cast_mut()
                .cast::<Obj_2__false_>(),
            *args,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_55));
            }
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_ {
    pub unsafe fn constructor_4_4(
        this: *mut Self,
        mut _a0: std_unexpect_t,
        args: RvalueRef<Obj_2__false_>,
    ) {
        let args = args.as_ptr() as *mut Obj_2__false_;
        (&raw mut (*this).anon_55).write(unsafe { std::mem::zeroed() });
        Obj_2__false_::constructor_3(
            (&raw const (*(&raw mut (*this).anon_55)).error_)
                .cast_mut()
                .cast::<Obj_2__false_>(),
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_55));
            }
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_ {
    pub unsafe fn constructor_5_6(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_error_t,
        f: RvalueRef<FnPtr<fn(*mut Obj_2__false_, LvalueRef<Const<Obj_2__false_>>)>>,
        error: LvalueRef<Obj_2__false_>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn(*mut Obj_2__false_, LvalueRef<Const<Obj_2__false_>>)>;
        let error = error.as_ptr() as *mut Obj_2__false_;
        (&raw mut (*this).anon_55).write(unsafe { std::mem::zeroed() });
        __invoke_23(
            (&raw const (*(&raw mut (*this).anon_55)).error_)
                .cast_mut()
                .cast::<Obj_2__false_>(),
            RvalueRef::bind(f),
            LvalueRef::bind(error),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_55));
            }
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_55 {
    pub none_: libc::c_char,
    pub value_: ::std::mem::ManuallyDrop<Obj_1__true_>,
    pub error_: ::std::mem::ManuallyDrop<Obj_2__false_>,
}
impl Default for anon_55 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_ {
    pub anon_55: anon_55,
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_55).write(anon_55 {
            none_: (0 as libc::c_char),
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_55));
            }
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_none);
    }
}
impl Destructible for std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std_cpp2rust_expected_storage_Obj_1__true___Obj_2__false___false_;
        if ((*this).state_ as i32) == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32) {
            <Obj_1__true_ as Destructible>::destroy(LvalueRef::bind(
                &raw mut (*(&raw const (*this).anon_55.value_)
                    .cast_mut()
                    .cast::<Obj_1__true_>()),
            ));
        } else if ((*this).state_ as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_error as i32)
        {
            <Obj_2__false_ as Destructible>::destroy(LvalueRef::bind(
                &raw mut (*(&raw const (*this).anon_55.error_)
                    .cast_mut()
                    .cast::<Obj_2__false_>()),
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_55));
    }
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
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_runtime_error {
    pub __base: std_exception,
    __what: Vec<libc::c_char>,
}
impl std_runtime_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_runtime_error>(c"St13runtime_error"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_runtime_error,
                __base
            ) as *const std_runtime_error))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_runtime_error>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_runtime_error,
            __base
        ) as *const std_exception))
    }
}
impl std_runtime_error {
    unsafe fn delete_virtual(__p: *mut std_runtime_error) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_runtime_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_runtime_error>) {
        let __p = this.as_ptr() as *mut std_runtime_error;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_runtime_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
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
                what,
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
        let this = this.as_ptr() as *const std_runtime_error;
        return ((*this).__what).as_ptr();
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = _a0.as_ptr() as *const std_runtime_error;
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
        let _a0 = _a0.as_ptr() as *mut std_runtime_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace(&mut (*_a0).__what, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
}
impl Destructible for std_runtime_error {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_runtime_error;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub static mut budget_88: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 100 });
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
                        (*libcc2rs::cout_unsafe()).put(1);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"+".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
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
        let o = o.as_ptr() as *const Obj_1__true_;
        (&raw mut (*this).v).write((*o).v);
        if (*(*std::cell::LazyCell::force_mut(&mut *&raw mut budget_88)).prefix_dec()) < (0) {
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
                        Box::new(base_ptr!(__p, __base) as *mut std_exception)
                    }),
                ],
            );
        }
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(1);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"c".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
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
        let o = o.as_ptr() as *mut Obj_1__true_;
        (&raw mut (*this).v).write((*o).v);
        {}
        (*o).v = 0;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(1);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"m".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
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
        let this = this.as_ptr() as *mut Obj_1__true_;
        let o = o.as_ptr() as *const Obj_1__true_;
        (*this).v = (*o).v;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(1);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"=".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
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
        let this = this.as_ptr() as *mut Obj_1__true_;
        let o = o.as_ptr() as *mut Obj_1__true_;
        (*this).v = (*o).v;
        (*o).v = 0;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(1);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"<".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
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
        let this = this.as_ptr() as *mut Obj_1__true_;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(1);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"-".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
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
                        (*libcc2rs::cout_unsafe()).put(2);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"+".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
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
        let o = o.as_ptr() as *const Obj_2__true_;
        (&raw mut (*this).v).write((*o).v);
        if (*(*std::cell::LazyCell::force_mut(&mut *&raw mut budget_88)).prefix_dec()) < (0) {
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
                        Box::new(base_ptr!(__p, __base) as *mut std_exception)
                    }),
                ],
            );
        }
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(2);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"c".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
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
        let o = o.as_ptr() as *mut Obj_2__true_;
        (&raw mut (*this).v).write((*o).v);
        {}
        (*o).v = 0;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(2);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"m".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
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
        let this = this.as_ptr() as *mut Obj_2__true_;
        let o = o.as_ptr() as *const Obj_2__true_;
        (*this).v = (*o).v;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(2);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"=".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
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
        let this = this.as_ptr() as *mut Obj_2__true_;
        let o = o.as_ptr() as *mut Obj_2__true_;
        (*this).v = (*o).v;
        (*o).v = 0;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(2);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"<".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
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
        let this = this.as_ptr() as *mut Obj_2__true_;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(2);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"-".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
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
                        (*libcc2rs::cout_unsafe()).put(1);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"+".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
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
        let o = o.as_ptr() as *const Obj_1__false_;
        (&raw mut (*this).v).write((*o).v);
        if (*(*std::cell::LazyCell::force_mut(&mut *&raw mut budget_88)).prefix_dec()) < (0) {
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
                        Box::new(base_ptr!(__p, __base) as *mut std_exception)
                    }),
                ],
            );
        }
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(1);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"c".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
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
        let o = o.as_ptr() as *mut Obj_1__false_;
        (&raw mut (*this).v).write((*o).v);
        if (!(false))
            && ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut budget_88)).prefix_dec()) < (0))
        {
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
                        Box::new(base_ptr!(__p, __base) as *mut std_exception)
                    }),
                ],
            );
        }
        (*o).v = 0;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(1);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"m".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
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
        let this = this.as_ptr() as *mut Obj_1__false_;
        let o = o.as_ptr() as *const Obj_1__false_;
        (*this).v = (*o).v;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(1);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"=".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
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
        let this = this.as_ptr() as *mut Obj_1__false_;
        let o = o.as_ptr() as *mut Obj_1__false_;
        (*this).v = (*o).v;
        (*o).v = 0;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(1);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"<".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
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
        let this = this.as_ptr() as *mut Obj_1__false_;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(1);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"-".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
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
                        (*libcc2rs::cout_unsafe()).put(2);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"+".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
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
        let o = o.as_ptr() as *const Obj_2__false_;
        (&raw mut (*this).v).write((*o).v);
        if (*(*std::cell::LazyCell::force_mut(&mut *&raw mut budget_88)).prefix_dec()) < (0) {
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
                        Box::new(base_ptr!(__p, __base) as *mut std_exception)
                    }),
                ],
            );
        }
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(2);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"c".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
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
        let o = o.as_ptr() as *mut Obj_2__false_;
        (&raw mut (*this).v).write((*o).v);
        if (!(false))
            && ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut budget_88)).prefix_dec()) < (0))
        {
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
                        Box::new(base_ptr!(__p, __base) as *mut std_exception)
                    }),
                ],
            );
        }
        (*o).v = 0;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(2);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"m".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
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
        let this = this.as_ptr() as *mut Obj_2__false_;
        let o = o.as_ptr() as *const Obj_2__false_;
        (*this).v = (*o).v;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(2);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"=".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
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
        let this = this.as_ptr() as *mut Obj_2__false_;
        let o = o.as_ptr() as *mut Obj_2__false_;
        (*this).v = (*o).v;
        (*o).v = 0;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(2);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"<".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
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
        let this = this.as_ptr() as *mut Obj_2__false_;
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(2);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"-".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((*this).v);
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
pub unsafe fn show_89(x: LvalueRef<Const<std_expected_Obj_1__true___Obj_2__true__>>) {
    let x = x.as_ptr() as *const std_expected_Obj_1__true___Obj_2__true__;
    if std_expected_Obj_1__true___Obj_2__true__::to_bool(LvalueRef::bind(&raw const (*x))) {
        {
            match ({
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"[v".as_ptr()) as *const libc::c_char).to_bytes(),
                );
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream,)
            {
                (__tmp_0,) => {
                    (*__tmp_0).put(
                        (*std_expected_Obj_1__true___Obj_2__true__::operator_arrow_25(
                            LvalueRef::bind(&raw const (*x)),
                        ))
                        .v,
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
            match ({
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"[e".as_ptr()) as *const libc::c_char).to_bytes(),
                );
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream,)
            {
                (__tmp_1,) => {
                    (*__tmp_1).put(
                        (*((std_expected_Obj_1__true___Obj_2__true__::error_37(LvalueRef::bind(
                            &raw const (*x),
                        )))
                        .as_ptr() as *const Obj_2__true_))
                            .v,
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
pub unsafe fn show_90(x: LvalueRef<Const<std_expected_Obj_1__false___Obj_2__true__>>) {
    let x = x.as_ptr() as *const std_expected_Obj_1__false___Obj_2__true__;
    if std_expected_Obj_1__false___Obj_2__true__::to_bool(LvalueRef::bind(&raw const (*x))) {
        {
            match ({
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"[v".as_ptr()) as *const libc::c_char).to_bytes(),
                );
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream,)
            {
                (__tmp_2,) => {
                    (*__tmp_2).put(
                        (*std_expected_Obj_1__false___Obj_2__true__::operator_arrow_25(
                            LvalueRef::bind(&raw const (*x)),
                        ))
                        .v,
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
            match ({
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"[e".as_ptr()) as *const libc::c_char).to_bytes(),
                );
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream,)
            {
                (__tmp_3,) => {
                    (*__tmp_3).put(
                        (*((std_expected_Obj_1__false___Obj_2__true__::error_37(LvalueRef::bind(
                            &raw const (*x),
                        )))
                        .as_ptr() as *const Obj_2__true_))
                            .v,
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
pub unsafe fn show_91(x: LvalueRef<Const<std_expected_Obj_1__true___Obj_2__false__>>) {
    let x = x.as_ptr() as *const std_expected_Obj_1__true___Obj_2__false__;
    if std_expected_Obj_1__true___Obj_2__false__::to_bool(LvalueRef::bind(&raw const (*x))) {
        {
            match ({
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"[v".as_ptr()) as *const libc::c_char).to_bytes(),
                );
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream,)
            {
                (__tmp_4,) => {
                    (*__tmp_4).put(
                        (*std_expected_Obj_1__true___Obj_2__false__::operator_arrow_25(
                            LvalueRef::bind(&raw const (*x)),
                        ))
                        .v,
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
            match ({
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"[e".as_ptr()) as *const libc::c_char).to_bytes(),
                );
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream,)
            {
                (__tmp_5,) => {
                    (*__tmp_5).put(
                        (*((std_expected_Obj_1__true___Obj_2__false__::error_37(LvalueRef::bind(
                            &raw const (*x),
                        )))
                        .as_ptr() as *const Obj_2__false_))
                            .v,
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
pub unsafe fn run_92() {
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
                    (*libcc2rs::cout_unsafe()).put(true);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(true);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        }
    };
    object!(a, std_expected_Obj_1__true___Obj_2__true__, |a| {
        temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());
        std_expected_Obj_1__true___Obj_2__true__::constructor_10_1(
            a,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
            RvalueRef::bind(temporary!(__tmp_6 = 5)),
        )
    });
    object!(b, std_expected_Obj_1__true___Obj_2__true__, |b| {
        temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());
        std_expected_Obj_1__true___Obj_2__true__::constructor_12_3(
            b,
            *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_24),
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
        show_89(LvalueRef::bind(&c));
        show_89(LvalueRef::bind(&d));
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
        show_89(LvalueRef::bind(&c));
        assign!(c = a);
        show_89(LvalueRef::bind(&c));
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
        show_89(LvalueRef::bind(&c));
        show_89(LvalueRef::bind(&d));
        {
            temporary!(__tmp_9: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_8: std_expected_Obj_1__true___Obj_2__true__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_8,
                    std_expected_Obj_1__true___Obj_2__true__::constructor_10_1(
                        &raw mut __tmp_8,
                        *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
                        RvalueRef::bind(temporary!(__tmp_9 = 8))
                    )
                );
                assign!(c = RvalueRef(__tmp_8))
            }
        };
        show_89(LvalueRef::bind(&c));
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
        show_89(LvalueRef::bind(&c));
        show_89(LvalueRef::bind(&d));
        std_expected_Obj_1__true___Obj_2__true__::swap(
            LvalueRef::bind(&raw mut c),
            LvalueRef::bind(&mut d),
        );
        show_89(LvalueRef::bind(&c));
        show_89(LvalueRef::bind(&d));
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut budget_88)) = 0;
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut budget_88)) = 100;
        show_89(LvalueRef::bind(&c));
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\nfunc ".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
    {
        object!(r, std_expected_Obj_1__true___Obj_2__true__, |r| {
            temporary!(__tmp_11: std_expected_Obj_1__true___Obj_2__true__ = ZeroInitialization::zero_init());
            temporary!(__tmp_12: FnPtr<fn(*mut Obj_1__true_ ,RvalueRef<Obj_1__true_ >,)> = ZeroInitialization::zero_init());
            {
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
                                let t = t.as_ptr() as *mut Obj_1__true_;
                                Obj_1__true_::constructor_1(__return, ((*t).v) + (1));
                                return;
                            }
                        }
                    )
                );
                std_expected_Obj_1__true___Obj_2__true__::transform_55_class__lambda_at_expected_exceptions_cpp_100_29_ ( RvalueRef::bind(__object) , r , RvalueRef ::bind ( & mut __tmp_12 ) , )
            }
        });
        show_89(LvalueRef::bind(&r));
        object!(s, std_expected_Obj_1__true___Obj_2__true__, |s| {
            temporary!(__tmp_13: FnPtr<fn(*mut Obj_2__true_ ,LvalueRef<Const<Obj_2__true_ >>,)> = ZeroInitialization::zero_init());
            {
                let __object = &raw mut b;
                temporary!(
                    __tmp_13 = FnPtr::<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>::new(
                        |__return: *mut Obj_2__true_, e: LvalueRef<Const<Obj_2__true_>>| {
                            unsafe {
                                let e = e.as_ptr() as *const Obj_2__true_;
                                Obj_2__true_::constructor_1(__return, ((*e).v) * (2));
                                return;
                            }
                        }
                    )
                );
                std_expected_Obj_1__true___Obj_2__true__::transform_error_48_class__lambda_at_expected_exceptions_cpp_102_32_ ( LvalueRef::bind(__object) , s , RvalueRef ::bind ( & mut __tmp_13 ) , )
            }
        });
        show_89(LvalueRef::bind(&s));
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\nend ".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
}
pub unsafe fn run_93() {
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
                    (*libcc2rs::cout_unsafe()).put(false);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(true);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        }
    };
    object!(a, std_expected_Obj_1__false___Obj_2__true__, |a| {
        temporary!(__tmp_14: i32 = ZeroInitialization::zero_init());
        std_expected_Obj_1__false___Obj_2__true__::constructor_10_1(
            a,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
            RvalueRef::bind(temporary!(__tmp_14 = 5)),
        )
    });
    object!(b, std_expected_Obj_1__false___Obj_2__true__, |b| {
        temporary!(__tmp_15: i32 = ZeroInitialization::zero_init());
        std_expected_Obj_1__false___Obj_2__true__::constructor_12_3(
            b,
            *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_24),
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
        show_90(LvalueRef::bind(&c));
        show_90(LvalueRef::bind(&d));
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
        show_90(LvalueRef::bind(&c));
        assign!(c = a);
        show_90(LvalueRef::bind(&c));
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
        show_90(LvalueRef::bind(&c));
        show_90(LvalueRef::bind(&d));
        {
            temporary!(__tmp_17: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_16: std_expected_Obj_1__false___Obj_2__true__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_16,
                    std_expected_Obj_1__false___Obj_2__true__::constructor_10_1(
                        &raw mut __tmp_16,
                        *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
                        RvalueRef::bind(temporary!(__tmp_17 = 8))
                    )
                );
                assign!(c = RvalueRef(__tmp_16))
            }
        };
        show_90(LvalueRef::bind(&c));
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
        show_90(LvalueRef::bind(&c));
        show_90(LvalueRef::bind(&d));
        std_expected_Obj_1__false___Obj_2__true__::swap(
            LvalueRef::bind(&raw mut c),
            LvalueRef::bind(&mut d),
        );
        show_90(LvalueRef::bind(&c));
        show_90(LvalueRef::bind(&d));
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut budget_88)) = 0;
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut budget_88)) = 100;
        show_90(LvalueRef::bind(&c));
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\nfunc ".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
    {
        object!(r, std_expected_Obj_1__false___Obj_2__true__, |r| {
            temporary!(__tmp_19: std_expected_Obj_1__false___Obj_2__true__ = ZeroInitialization::zero_init());
            temporary!(__tmp_20: FnPtr<fn(*mut Obj_1__false_ ,RvalueRef<Obj_1__false_ >,)> = ZeroInitialization::zero_init());
            {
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
                                let t = t.as_ptr() as *mut Obj_1__false_;
                                Obj_1__false_::constructor_1(__return, ((*t).v) + (1));
                                return;
                            }
                        }
                    )
                );
                std_expected_Obj_1__false___Obj_2__true__::transform_55_class__lambda_at_expected_exceptions_cpp_100_29_ ( RvalueRef::bind(__object) , r , RvalueRef ::bind ( & mut __tmp_20 ) , )
            }
        });
        show_90(LvalueRef::bind(&r));
        object!(s, std_expected_Obj_1__false___Obj_2__true__, |s| {
            temporary!(__tmp_21: FnPtr<fn(*mut Obj_2__true_ ,LvalueRef<Const<Obj_2__true_ >>,)> = ZeroInitialization::zero_init());
            {
                let __object = &raw mut b;
                temporary!(
                    __tmp_21 = FnPtr::<fn(*mut Obj_2__true_, LvalueRef<Const<Obj_2__true_>>)>::new(
                        |__return: *mut Obj_2__true_, e: LvalueRef<Const<Obj_2__true_>>| {
                            unsafe {
                                let e = e.as_ptr() as *const Obj_2__true_;
                                Obj_2__true_::constructor_1(__return, ((*e).v) * (2));
                                return;
                            }
                        }
                    )
                );
                std_expected_Obj_1__false___Obj_2__true__::transform_error_48_class__lambda_at_expected_exceptions_cpp_102_32_ ( LvalueRef::bind(__object) , s , RvalueRef ::bind ( & mut __tmp_21 ) , )
            }
        });
        show_90(LvalueRef::bind(&s));
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\nend ".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
}
pub unsafe fn run_94() {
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
                    (*libcc2rs::cout_unsafe()).put(true);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(false);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        }
    };
    object!(a, std_expected_Obj_1__true___Obj_2__false__, |a| {
        temporary!(__tmp_22: i32 = ZeroInitialization::zero_init());
        std_expected_Obj_1__true___Obj_2__false__::constructor_10_1(
            a,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
            RvalueRef::bind(temporary!(__tmp_22 = 5)),
        )
    });
    object!(b, std_expected_Obj_1__true___Obj_2__false__, |b| {
        temporary!(__tmp_23: i32 = ZeroInitialization::zero_init());
        std_expected_Obj_1__true___Obj_2__false__::constructor_12_3(
            b,
            *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_24),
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
        show_91(LvalueRef::bind(&c));
        show_91(LvalueRef::bind(&d));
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
        show_91(LvalueRef::bind(&c));
        assign!(c = a);
        show_91(LvalueRef::bind(&c));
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
        show_91(LvalueRef::bind(&c));
        show_91(LvalueRef::bind(&d));
        {
            temporary!(__tmp_25: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_24: std_expected_Obj_1__true___Obj_2__false__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_24,
                    std_expected_Obj_1__true___Obj_2__false__::constructor_10_1(
                        &raw mut __tmp_24,
                        *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
                        RvalueRef::bind(temporary!(__tmp_25 = 8))
                    )
                );
                assign!(c = RvalueRef(__tmp_24))
            }
        };
        show_91(LvalueRef::bind(&c));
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
        show_91(LvalueRef::bind(&c));
        show_91(LvalueRef::bind(&d));
        std_expected_Obj_1__true___Obj_2__false__::swap(
            LvalueRef::bind(&raw mut c),
            LvalueRef::bind(&mut d),
        );
        show_91(LvalueRef::bind(&c));
        show_91(LvalueRef::bind(&d));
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut budget_88)) = 0;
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut budget_88)) = 100;
        show_91(LvalueRef::bind(&c));
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\nfunc ".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
    {
        object!(r, std_expected_Obj_1__true___Obj_2__false__, |r| {
            temporary!(__tmp_27: std_expected_Obj_1__true___Obj_2__false__ = ZeroInitialization::zero_init());
            temporary!(__tmp_28: FnPtr<fn(*mut Obj_1__true_ ,RvalueRef<Obj_1__true_ >,)> = ZeroInitialization::zero_init());
            {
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
                                let t = t.as_ptr() as *mut Obj_1__true_;
                                Obj_1__true_::constructor_1(__return, ((*t).v) + (1));
                                return;
                            }
                        }
                    )
                );
                std_expected_Obj_1__true___Obj_2__false__::transform_55_class__lambda_at_expected_exceptions_cpp_100_29_ ( RvalueRef::bind(__object) , r , RvalueRef ::bind ( & mut __tmp_28 ) , )
            }
        });
        show_91(LvalueRef::bind(&r));
        object!(s, std_expected_Obj_1__true___Obj_2__false__, |s| {
            temporary!(__tmp_29: FnPtr<fn(*mut Obj_2__false_ ,LvalueRef<Const<Obj_2__false_ >>,)> = ZeroInitialization::zero_init());
            {
                let __object = &raw mut b;
                temporary!(
                    __tmp_29 =
                        FnPtr::<fn(*mut Obj_2__false_, LvalueRef<Const<Obj_2__false_>>)>::new(
                            |__return: *mut Obj_2__false_, e: LvalueRef<Const<Obj_2__false_>>| {
                                unsafe {
                                    let e = e.as_ptr() as *const Obj_2__false_;
                                    Obj_2__false_::constructor_1(__return, ((*e).v) * (2));
                                    return;
                                }
                            }
                        )
                );
                std_expected_Obj_1__true___Obj_2__false__::transform_error_48_class__lambda_at_expected_exceptions_cpp_102_32_ ( LvalueRef::bind(__object) , s , RvalueRef ::bind ( & mut __tmp_29 ) , )
            }
        });
        show_91(LvalueRef::bind(&s));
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
    run_92();
    run_93();
    run_94();
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
    0
}
pub unsafe fn raw_address_95(object: LvalueRef<Obj_1__true_>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut Obj_1__true_;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_96(object: LvalueRef<Obj_2__true_>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut Obj_2__true_;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_97(object: LvalueRef<Obj_1__false_>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut Obj_1__false_;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_98(object: LvalueRef<Obj_2__false_>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut Obj_2__false_;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn construct_at_3(
    mut location: *mut Obj_1__true_,
    args: LvalueRef<Const<Obj_1__true_>>,
) -> *mut Obj_1__true_ {
    let args = args.as_ptr() as *const Obj_1__true_;
    {
        return {
            let __p: *mut Obj_1__true_ = (raw_address_95(LvalueRef::bind(&mut (*location)))).cast();
            Obj_1__true_::constructor_2(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_5(
    mut location: *mut Obj_2__true_,
    args: LvalueRef<Const<Obj_2__true_>>,
) -> *mut Obj_2__true_ {
    let args = args.as_ptr() as *const Obj_2__true_;
    {
        return {
            let __p: *mut Obj_2__true_ = (raw_address_96(LvalueRef::bind(&mut (*location)))).cast();
            Obj_2__true_::constructor_2(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_7(
    mut location: *mut Obj_1__true_,
    args: RvalueRef<Obj_1__true_>,
) -> *mut Obj_1__true_ {
    let args = args.as_ptr() as *mut Obj_1__true_;
    {
        return {
            let __p: *mut Obj_1__true_ = (raw_address_95(LvalueRef::bind(&mut (*location)))).cast();
            Obj_1__true_::constructor_3(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_9(
    mut location: *mut Obj_2__true_,
    args: RvalueRef<Obj_2__true_>,
) -> *mut Obj_2__true_ {
    let args = args.as_ptr() as *mut Obj_2__true_;
    {
        return {
            let __p: *mut Obj_2__true_ = (raw_address_96(LvalueRef::bind(&mut (*location)))).cast();
            Obj_2__true_::constructor_3(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_11(
    mut location: *mut Obj_1__false_,
    args: LvalueRef<Const<Obj_1__false_>>,
) -> *mut Obj_1__false_ {
    let args = args.as_ptr() as *const Obj_1__false_;
    {
        return {
            let __p: *mut Obj_1__false_ =
                (raw_address_97(LvalueRef::bind(&mut (*location)))).cast();
            Obj_1__false_::constructor_2(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_13(
    mut location: *mut Obj_1__false_,
    args: RvalueRef<Obj_1__false_>,
) -> *mut Obj_1__false_ {
    let args = args.as_ptr() as *mut Obj_1__false_;
    {
        return {
            let __p: *mut Obj_1__false_ =
                (raw_address_97(LvalueRef::bind(&mut (*location)))).cast();
            Obj_1__false_::constructor_3(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_15(
    mut location: *mut Obj_2__false_,
    args: LvalueRef<Const<Obj_2__false_>>,
) -> *mut Obj_2__false_ {
    let args = args.as_ptr() as *const Obj_2__false_;
    {
        return {
            let __p: *mut Obj_2__false_ =
                (raw_address_98(LvalueRef::bind(&mut (*location)))).cast();
            Obj_2__false_::constructor_2(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_17(
    mut location: *mut Obj_2__false_,
    args: RvalueRef<Obj_2__false_>,
) -> *mut Obj_2__false_ {
    let args = args.as_ptr() as *mut Obj_2__false_;
    {
        return {
            let __p: *mut Obj_2__false_ =
                (raw_address_98(LvalueRef::bind(&mut (*location)))).cast();
            Obj_2__false_::constructor_3(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
impl Constructor<(RvalueRef<Self>,)> for Obj_1__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Obj_1__true_::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Obj_2__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Obj_2__true_::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Obj_1__false_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Obj_1__false_::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Obj_2__false_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Obj_2__false_::constructor_3(__return, RvalueRef::bind(args));
    }
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_0);
    std::cell::LazyCell::force(&*&raw const in_place_index_1);
    std::cell::LazyCell::force(&*&raw const trivial__26);
    std::cell::LazyCell::force(&*&raw const copies__29);
    std::cell::LazyCell::force(&*&raw const moves__32);
    std::cell::LazyCell::force(&*&raw const copy_assigns__35);
    std::cell::LazyCell::force(&*&raw const move_assigns__40);
    std::cell::LazyCell::force(&*&raw const trivial__44);
    std::cell::LazyCell::force(&*&raw const copies__46);
    std::cell::LazyCell::force(&*&raw const moves__48);
    std::cell::LazyCell::force(&*&raw const copy_assigns__50);
    std::cell::LazyCell::force(&*&raw const move_assigns__53);
    std::cell::LazyCell::force(&*&raw const trivial__56);
    std::cell::LazyCell::force(&*&raw const copies__58);
    std::cell::LazyCell::force(&*&raw const moves__60);
    std::cell::LazyCell::force(&*&raw const copy_assigns__62);
    std::cell::LazyCell::force(&*&raw const move_assigns__65);
    std::cell::LazyCell::force(&*&raw const unexpect_24);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_in_expected_27);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_in_expected_28);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_in_expected_45);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_in_expected_57);
    std::cell::LazyCell::force(&*&raw const budget_88);
}
