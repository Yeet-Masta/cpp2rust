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
    __return: *mut std_expected_double__ParseError_,
    f: RvalueRef<FnPtr<fn(*mut std_expected_double__ParseError_, f64)>>,
    args: RvalueRef<f64>,
) {
    let f = (f.as_ptr() as *mut FnPtr<fn(*mut std_expected_double__ParseError_, f64)>);
    let args = (args.as_ptr() as *mut f64);
    {
        (*f).call(__return, (*args));
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_1(f: RvalueRef<FnPtr<fn(f64) -> f64>>, args: RvalueRef<f64>) -> f64 {
    let f = (f.as_ptr() as *mut FnPtr<fn(f64) -> f64>);
    let args = (args.as_ptr() as *mut f64);
    {
        return (*f).call((*args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_2(
    __return: *mut Vec<libc::c_char>,
    f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, ParameterObject<ParseError>)>>,
    args: RvalueRef<ParseError>,
) {
    let f = (f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>, ParameterObject<ParseError>)>);
    let args = (args.as_ptr() as *mut ParseError);
    {
        {
            temporary!(__tmp_0: ParseError = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_0,
                    ParseError::constructor_3(&raw mut __tmp_0, RvalueRef::bind(args))
                );
                (*f).call(__return, ParameterObject::bind(&mut __tmp_0))
            })
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_3(
    __return: *mut std_expected_double__int_,
    f: RvalueRef<FnPtr<fn(*mut std_expected_double__int_, LvalueRef<Const<ParseError>>)>>,
    args: RvalueRef<ParseError>,
) {
    let f = (f.as_ptr()
        as *mut FnPtr<fn(*mut std_expected_double__int_, LvalueRef<Const<ParseError>>)>);
    let args = (args.as_ptr() as *mut ParseError);
    {
        (*f).call(__return, LvalueRef::bind(args));
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_4(
    __return: *mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    f: RvalueRef<FnPtr<fn(*mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ ,)> >,
) {
    let f = (f.as_ptr() as *mut FnPtr<fn(*mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ ,)> );
    {
        (*f).call(__return);
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_5(f: RvalueRef<FnPtr<fn(i32)>>, args: RvalueRef<i32>) {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32)>);
    let args = (args.as_ptr() as *mut i32);
    {
        (*f).call((*args));
        return;
    }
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
impl std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_3_1(this: *mut Self, error: RvalueRef<Vec<libc::c_char>>) {
        let error = (error.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).error_).write(std::mem::replace((&mut (*error)), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).error_));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    error_: Vec<libc::c_char>,
}
impl std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: RvalueRef<
            std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        (&raw mut (*this).error_).write(std::mem::replace((&mut (*_a0).error_), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).error_));
            }
        });
    }
    pub unsafe fn error_8(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this = (this.as_ptr() as *const std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        return LvalueRef::bind(&(*this).error_);
    }
}
impl std_unexpected_const_char_ptr_ {
    pub unsafe fn constructor_3_1(this: *mut Self, error: *const [libc::c_char; 9]) {
        (&raw mut (*this).error_).write((*error).as_ptr());
    }
}
impl std_unexpected_const_char_ptr_ {
    pub unsafe fn constructor_3_2(this: *mut Self, error: *const [libc::c_char; 5]) {
        (&raw mut (*this).error_).write((*error).as_ptr());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_unexpected_const_char_ptr_ {
    error_: *const libc::c_char,
}
impl std_unexpected_const_char_ptr_ {
    pub unsafe fn error_11(this: RvalueRef<Self>) -> RvalueRef<*const libc::c_char> {
        let this = (this.as_ptr() as *mut std_unexpected_const_char_ptr_);
        return RvalueRef::bind(&mut (*this).error_);
    }
}
impl std_unexpected_ParseError_ {
    pub unsafe fn constructor_3_1(this: *mut Self, error: RvalueRef<ParseError>) {
        let error = (error.as_ptr() as *mut ParseError);
        ParseError::constructor_3(&raw mut (*this).error_, RvalueRef::bind(error));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).error_));
            }
        });
    }
}
impl std_unexpected_ParseError_ {
    pub unsafe fn constructor_4_2(
        this: *mut Self,
        mut _a0: Tag<()>,
        args_1: RvalueRef<i32>,
        args_2: *const [libc::c_char; 13],
    ) {
        let args_1 = (args_1.as_ptr() as *mut i32);
        (&raw mut (*this).error_).write(ParseError {
            pos: (*args_1),
            what: {
                let mut __tmp_1 = { (*args_2).as_ptr() };
                std::slice::from_raw_parts(
                    (__tmp_1),
                    (0..).take_while(|&i| *(__tmp_1).add(i) != 0).count() + 1,
                )
                .to_vec()
            },
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).error_));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unexpected_ParseError_ {
    error_: ParseError,
}
impl std_unexpected_ParseError_ {
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<std_unexpected_ParseError_>) {
        let _a0 = (_a0.as_ptr() as *mut std_unexpected_ParseError_);
        ParseError::constructor_3(&raw mut (*this).error_, RvalueRef::bind(&mut (*_a0).error_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).error_));
            }
        });
    }
    pub unsafe fn error_11(this: RvalueRef<Self>) -> RvalueRef<ParseError> {
        let this = (this.as_ptr() as *mut std_unexpected_ParseError_);
        return RvalueRef::bind(&mut (*this).error_);
    }
}
impl std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_9_1(
        this: *mut Self,
        other: RvalueRef<std_unexpected_const_char_ptr_>,
    ) {
        let other = (other.as_ptr() as *mut std_unexpected_const_char_ptr_);
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        (&raw mut (*this).error_).write(
            (Box::leak(Box::new({
                let mut __tmp_2 = {
                    (*((std_unexpected_const_char_ptr_::error_11(RvalueRef::bind(
                        &raw mut (*other),
                    )))
                    .as_ptr() as *mut *const libc::c_char))
                };
                std::slice::from_raw_parts(
                    (__tmp_2),
                    (0..).take_while(|&i| *(__tmp_2).add(i) != 0).count() + 1,
                )
                .to_vec()
            })) as *mut Vec<libc::c_char>),
        );
    }
}
impl std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_10_2(
        this: *mut Self,
        mut _a0: Tag<()>,
        args: RvalueRef<Vec<libc::c_char>>,
    ) {
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).value_).write({
            let __p: *mut Noisy = Box::leak(Box::new(<Noisy>::zero_init()));
            {
                temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
                Noisy::constructor_1(
                    __p,
                    ParameterObject::bind(temporary!(
                        __tmp_3 = std::mem::replace((&mut (*args)), vec![0])
                    )),
                )
            };
            __p
        });
        (&raw mut (*this).error_).write(std::ptr::null_mut());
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
pub struct std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    value_: *mut Noisy,
    error_: *mut Vec<libc::c_char>,
}
impl std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let other = (other.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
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
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::swap ( LvalueRef::bind(&raw mut ( * other ) ) , LvalueRef ::bind ( & mut ( * this ) ) , ) ;
        } else {
            let mut error: Vec<libc::c_char> =
                std::mem::replace((&mut (*(*other).error_)), vec![0]);
            let _dtor_error = DestroyGuard::new(&raw mut error);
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
                    let __p: *mut Noisy = Box::leak(Box::new(<Noisy>::zero_init()));
                    Noisy::constructor_3(__p, RvalueRef::bind(&mut (*(*this).value_)));
                    __p
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    (*other).error_ = (Box::leak(Box::new(std::mem::replace((&mut error), vec![0])))
                        as *mut Vec<libc::c_char>);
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
            (*this).error_ = (Box::leak(Box::new(std::mem::replace((&mut error), vec![0])))
                as *mut Vec<libc::c_char>);
        }
    }
    pub unsafe fn operator_arrow_27(this: LvalueRef<Self>) -> *mut Noisy {
        let this = (this.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        return (*this).value_;
    }
    pub unsafe fn operator_deref_29(this: LvalueRef<Self>) -> LvalueRef<Noisy> {
        let this = (this.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        return LvalueRef::bind(&mut (*(*this).value_));
    }
    pub unsafe fn error_39(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this = (this.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        return LvalueRef::bind(&mut (*(*this).error_));
    }
    pub unsafe fn operator_assign_20_struct_Noisy(
        this: LvalueRef<Self>,
        value: RvalueRef<Noisy>,
    ) -> LvalueRef<
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > {
        let this = (this.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let value = (value.as_ptr() as *mut Noisy);
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_value_63_struct_Noisy ( LvalueRef::bind(this ) , RvalueRef ::bind ( value ) , ) ;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_22_const_char_ptr(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unexpected_const_char_ptr_>,
    ) -> LvalueRef<
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > {
        let this = (this.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let other = (other.as_ptr() as *mut std_unexpected_const_char_ptr_);
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_error_64_const_char_ptr ( LvalueRef::bind(this ) , RvalueRef ::bind ( ((std_unexpected_const_char_ptr_::error_11 ( RvalueRef::bind(&raw mut ( * other ) ) , ) ).as_ptr() as *mut *const libc::c_char ) ) , ) ;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn error_or_44_const_char__ref_arr5arr(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        other: *const [libc::c_char; 5],
    ) {
        let this = (this.as_ptr() as *const std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        if !(((*this).error_).is_null()) {
            __return.write((*(*this).error_).clone());
            return;
        }
        __return.write({
            let mut __tmp_4 = { (*other).as_ptr() };
            std::slice::from_raw_parts(
                (__tmp_4),
                (0..).take_while(|&i| *(__tmp_4).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
    unsafe fn assign_value_63_struct_Noisy_ref(this: LvalueRef<Self>, value: LvalueRef<Noisy>) {
        let this = (this.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let value = (value.as_ptr() as *mut Noisy);
        if !(((*this).value_).is_null()) {
            assign!((*(*this).value_) = (*value));
            return;
        }
        ({
            let _to: *mut *mut Noisy = &mut (*this).value_;
            let _from: *mut *mut Vec<libc::c_char> = &mut (*this).error_;
            cpp2rust_reinit_expected_20(
                LvalueRef::bind(_to),
                LvalueRef::bind(_from),
                LvalueRef::bind(value),
            )
        });
    }
    unsafe fn assign_value_63_struct_Noisy(this: LvalueRef<Self>, value: RvalueRef<Noisy>) {
        let this = (this.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let value = (value.as_ptr() as *mut Noisy);
        if !(((*this).value_).is_null()) {
            assign!((*(*this).value_) = RvalueRef((*value)));
            return;
        }
        ({
            let _to: *mut *mut Noisy = &mut (*this).value_;
            let _from: *mut *mut Vec<libc::c_char> = &mut (*this).error_;
            cpp2rust_reinit_expected_21(
                LvalueRef::bind(_to),
                LvalueRef::bind(_from),
                RvalueRef::bind(value),
            )
        });
    }
    unsafe fn assign_error_64_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        error: LvalueRef<Vec<libc::c_char>>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let error = (error.as_ptr() as *mut Vec<libc::c_char>);
        if !(((*this).error_).is_null()) {
            {
                (*(*this).error_) = ((*error).clone());
            };
            return;
        }
        ({
            let _to: *mut *mut Vec<libc::c_char> = &mut (*this).error_;
            let _from: *mut *mut Noisy = &mut (*this).value_;
            cpp2rust_reinit_expected_22(
                LvalueRef::bind(_to),
                LvalueRef::bind(_from),
                LvalueRef::bind(error),
            )
        });
    }
    unsafe fn assign_error_64_const_char_ptr(
        this: LvalueRef<Self>,
        error: RvalueRef<*const libc::c_char>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let error = (error.as_ptr() as *mut *const libc::c_char);
        if !(((*this).error_).is_null()) {
            {
                let mut __tmp_5 = { (*error) };
                let mut __s =
                    ::std::slice::from_raw_parts((__tmp_5), libc::strlen((__tmp_5))).to_vec();
                __s.push(0);
                (*(*this).error_) = __s;
            };
            return;
        }
        ({
            let _to: *mut *mut Vec<libc::c_char> = &mut (*this).error_;
            let _from: *mut *mut Noisy = &mut (*this).value_;
            cpp2rust_reinit_expected_23(
                LvalueRef::bind(_to),
                LvalueRef::bind(_from),
                RvalueRef::bind(error),
            )
        });
    }
}
impl Destructible
    for std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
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
impl CopyAssignable
    for std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    ) -> LvalueRef<
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > {
        let this = (this.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let other = (other.as_ptr() as *const std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        if (((this).cast_const()) == (other)) {
            return LvalueRef::bind(&mut (*this));
        }
        if !(((*other).value_).is_null()) {
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_value_63_struct_Noisy_ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut ( * ( * other ) . value_ ) ) , ) ;
        } else {
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_error_64_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut ( * ( * other ) . error_ ) ) , ) ;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_expected_double__ParseError_ {
    pub unsafe fn constructor_7_1(this: *mut Self, value: RvalueRef<f64>) {
        let value = (value.as_ptr() as *mut f64);
        (&raw mut (*this).value_).write((Box::leak(Box::new((*value))) as *mut f64));
        (&raw mut (*this).error_).write(std::ptr::null_mut());
    }
}
impl std_expected_double__ParseError_ {
    pub unsafe fn constructor_9_2(this: *mut Self, other: RvalueRef<std_unexpected_ParseError_>) {
        let other = (other.as_ptr() as *mut std_unexpected_ParseError_);
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        (&raw mut (*this).error_).write({
            let __p: *mut ParseError = Box::leak(Box::new(<ParseError>::zero_init()));
            ParseError::constructor_3(
                __p,
                RvalueRef::bind(
                    ((std_unexpected_ParseError_::error_11(RvalueRef::bind(&raw mut (*other))))
                        .as_ptr() as *mut ParseError),
                ),
            );
            __p
        });
    }
}
impl std_expected_double__ParseError_ {
    pub unsafe fn constructor_12_3(
        this: *mut Self,
        mut _a0: std_unexpect_t,
        args: RvalueRef<ParseError>,
    ) {
        let args = (args.as_ptr() as *mut ParseError);
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        (&raw mut (*this).error_).write({
            let __p: *mut ParseError = Box::leak(Box::new(<ParseError>::zero_init()));
            ParseError::constructor_3(__p, RvalueRef::bind(args));
            __p
        });
    }
}
impl std_expected_double__ParseError_ {
    pub unsafe fn constructor_14_4(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_value_t,
        f: RvalueRef<FnPtr<fn(f64) -> f64>>,
        args: RvalueRef<f64>,
    ) {
        let f = (f.as_ptr() as *mut FnPtr<fn(f64) -> f64>);
        let args = (args.as_ptr() as *mut f64);
        (&raw mut (*this).value_).write(
            (Box::leak(Box::new(__invoke_1(
                RvalueRef::bind(f),
                RvalueRef::bind(args),
            ))) as *mut f64),
        );
        (&raw mut (*this).error_).write(std::ptr::null_mut());
    }
}
static mut copies__24: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut moves__27: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut copy_assigns__30: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
static mut move_assigns__35: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_expected_double__ParseError_ {
    value_: *mut f64,
    error_: *mut ParseError,
}
impl std_expected_double__ParseError_ {
    pub unsafe fn value_37(this: RvalueRef<Self>) -> RvalueRef<f64> {
        let this = (this.as_ptr() as *mut std_expected_double__ParseError_);
        if ((*this).value_).is_null() {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_bad_expected_access_ParseError_ =
                        Box::leak(Box::new(<std_bad_expected_access_ParseError_>::zero_init()));
                    {
                        temporary!(__tmp_6: ParseError = ZeroInitialization::zero_init());
                        std_bad_expected_access_ParseError_::constructor_1(
                            __p,
                            ParameterObject::bind(temporary!(
                                __tmp_6,
                                ParseError::constructor_3(
                                    &raw mut __tmp_6,
                                    RvalueRef::bind(&mut (*(*this).error_))
                                )
                            )),
                        )
                    };
                    __p
                },
                "bad_expected_access<ParseError>",
                [
                    ("St19bad_expected_accessI10ParseErrorE", |__p| Box::new(__p)),
                    ("St19bad_expected_accessIvE", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_bad_expected_access_void_))
                    }),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                    }),
                ],
            );
        }
        return RvalueRef::bind(&mut (*(*this).value_));
    }
    pub unsafe fn and_then_54_class__lambda_at_expected_values_cpp_67_28_(
        this: RvalueRef<Self>,
        __return: *mut std_expected_double__ParseError_,
        f: RvalueRef<FnPtr<fn(*mut std_expected_double__ParseError_, f64)>>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_double__ParseError_);
        let f = (f.as_ptr() as *mut FnPtr<fn(*mut std_expected_double__ParseError_, f64)>);
        const _: () = assert!(
            true,
            "cpp2rust_is_expected<Result>::value &&\n                  is_same_v<typename Result::error_type, E>"
        );;
        if !(((*this).value_).is_null()) {
            __invoke_0(
                __return,
                RvalueRef::bind(f),
                RvalueRef::bind(&mut (*(*this).value_)),
            );
            return;
        }
        std_expected_double__ParseError_::constructor_12_3(
            __return,
            (*libcc2rs::LazyStatic::get(&raw mut unexpect_38)),
            RvalueRef::bind(&mut (*(*this).error_)),
        );
        return;
    }
    pub unsafe fn or_else_55_class__lambda_at_expected_values_cpp_78_7_(
        this: RvalueRef<Self>,
        __return: *mut std_expected_double__int_,
        f: RvalueRef<FnPtr<fn(*mut std_expected_double__int_, LvalueRef<Const<ParseError>>)>>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_double__ParseError_);
        let f = (f.as_ptr()
            as *mut FnPtr<fn(*mut std_expected_double__int_, LvalueRef<Const<ParseError>>)>);
        const _: () = assert!(
            true,
            "cpp2rust_is_expected<Result>::value &&\n                  is_same_v<typename Result::value_type, T>"
        );;
        if !(((*this).value_).is_null()) {
            std_expected_double__int_::constructor_10_1(
                __return,
                Tag::new(),
                RvalueRef::bind(&mut (*(*this).value_)),
            );
            return;
        }
        __invoke_3(
            __return,
            RvalueRef::bind(f),
            RvalueRef::bind(&mut (*(*this).error_)),
        );
        return;
    }
    pub unsafe fn transform_56_class__lambda_at_expected_values_cpp_68_29_(
        this: RvalueRef<Self>,
        __return: *mut std_expected_double__ParseError_,
        f: RvalueRef<FnPtr<fn(f64) -> f64>>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_double__ParseError_);
        let f = (f.as_ptr() as *mut FnPtr<fn(f64) -> f64>);
        if !(((*this).value_).is_null()) {
            std_expected_double__ParseError_::constructor_14_4(
                __return,
                <std_cpp2rust_invoke_value_t>::default(),
                RvalueRef::bind(f),
                RvalueRef::bind(&mut (*(*this).value_)),
            );
            return;
        }
        std_expected_double__ParseError_::constructor_12_3(
            __return,
            (*libcc2rs::LazyStatic::get(&raw mut unexpect_38)),
            RvalueRef::bind(&mut (*(*this).error_)),
        );
        return;
    }
    pub unsafe fn transform_error_57_class__lambda_at_expected_values_cpp_69_35_(
        this: RvalueRef<Self>,
        __return: *mut std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, ParameterObject<ParseError>)>>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_double__ParseError_);
        let f = (f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>, ParameterObject<ParseError>)>);
        if !(((*this).value_).is_null()) {
            std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_10_1(__return, Tag::new() , RvalueRef::bind(& mut ( * ( * this ) . value_ ) )) ;
            return;
        }
        std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_15_2(__return, <std_cpp2rust_invoke_error_t >::default() , RvalueRef::bind(f ), RvalueRef::bind(& mut ( * ( * this ) . error_ ) )) ;
        return;
    }
}
impl Destructible for std_expected_double__ParseError_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_expected_double__ParseError_);
        {
            let __p = (*this).value_;
            if !__p.is_null() {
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
impl std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_10_1(this: *mut Self, mut _a0: Tag<()>, args: RvalueRef<f64>) {
        let args = (args.as_ptr() as *mut f64);
        (&raw mut (*this).value_).write((Box::leak(Box::new((*args))) as *mut f64));
        (&raw mut (*this).error_).write(std::ptr::null_mut());
    }
}
impl std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_15_2(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_error_t,
        f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, ParameterObject<ParseError>)>>,
        error: RvalueRef<ParseError>,
    ) {
        let f = (f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>, ParameterObject<ParseError>)>);
        let error = (error.as_ptr() as *mut ParseError);
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        (&raw mut (*this).error_).write({
            let __p: *mut Vec<libc::c_char> = Box::leak(Box::new(<Vec<libc::c_char>>::zero_init()));
            __invoke_2(__p, RvalueRef::bind(f), RvalueRef::bind(error));
            __p
        });
    }
}
static mut copies__39: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut moves__40: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut copy_assigns__41: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
static mut move_assigns__42: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    value_: *mut f64,
    error_: *mut Vec<libc::c_char>,
}
impl std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn operator_deref_29(this: LvalueRef<Self>) -> LvalueRef<f64> {
        let this = (this.as_ptr() as *mut std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        return LvalueRef::bind(&mut (*(*this).value_));
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        return !(((*this).value_).is_null());
    }
    pub unsafe fn error_39(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this = (this.as_ptr() as *mut std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        return LvalueRef::bind(&mut (*(*this).error_));
    }
}
impl Destructible
    for std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        {
            let __p = (*this).value_;
            if !__p.is_null() {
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
impl std_expected_double__int_ {
    pub unsafe fn constructor_7_2(this: *mut Self, value: RvalueRef<f64>) {
        let value = (value.as_ptr() as *mut f64);
        (&raw mut (*this).value_).write((Box::leak(Box::new((*value))) as *mut f64));
        (&raw mut (*this).error_).write(std::ptr::null_mut());
    }
}
impl std_expected_double__int_ {
    pub unsafe fn constructor_10_1(this: *mut Self, mut _a0: Tag<()>, args: RvalueRef<f64>) {
        let args = (args.as_ptr() as *mut f64);
        (&raw mut (*this).value_).write((Box::leak(Box::new((*args))) as *mut f64));
        (&raw mut (*this).error_).write(std::ptr::null_mut());
    }
}
static mut copies__43: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut moves__45: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut copy_assigns__47: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
static mut move_assigns__50: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_expected_double__int_ {
    value_: *mut f64,
    error_: *mut i32,
}
impl std_expected_double__int_ {
    pub unsafe fn value_35(this: LvalueRef<Self>) -> LvalueRef<f64> {
        let this = (this.as_ptr() as *mut std_expected_double__int_);
        if ((*this).value_).is_null() {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_bad_expected_access_int_ =
                        Box::leak(Box::new(<std_bad_expected_access_int_>::zero_init()));
                    std_bad_expected_access_int_::constructor_1(__p, (*(*this).error_));
                    __p
                },
                "bad_expected_access<int>",
                [
                    ("St19bad_expected_accessIiE", |__p| Box::new(__p)),
                    ("St19bad_expected_accessIvE", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_bad_expected_access_void_))
                    }),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                    }),
                ],
            );
        }
        return LvalueRef::bind(&mut (*(*this).value_));
    }
}
impl Destructible for std_expected_double__int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_expected_double__int_);
        {
            let __p = (*this).value_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        {
            let __p = (*this).error_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std_expected_std_unique_ptr_int__std_default_delete_int____int_ {
    pub unsafe fn constructor_7_1(
        this: *mut Self,
        value: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let value = (value.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        (&raw mut (*this).value_).write({
            let __p: *mut std_unique_ptr_int__std_default_delete_int__ = Box::leak(Box::new(
                <std_unique_ptr_int__std_default_delete_int__>::zero_init(),
            ));
            std_unique_ptr_int__std_default_delete_int__::constructor_6(
                __p,
                RvalueRef::bind(value),
            );
            __p
        });
        (&raw mut (*this).error_).write(std::ptr::null_mut());
    }
}
static mut copies__52: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (false) && (true) });
static mut moves__54: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut copy_assigns__56: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (false) && (false) && (true) && ((true) || (true)) });
static mut move_assigns__59: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_expected_std_unique_ptr_int__std_default_delete_int____int_ {
    value_: *mut std_unique_ptr_int__std_default_delete_int__,
    error_: *mut i32,
}
impl std_expected_std_unique_ptr_int__std_default_delete_int____int_ {
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: RvalueRef<std_expected_std_unique_ptr_int__std_default_delete_int____int_>,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = (other.as_ptr()
            as *mut std_expected_std_unique_ptr_int__std_default_delete_int____int_);
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        (&raw mut (*this).error_).write(std::ptr::null_mut());
        if !(((*other).value_).is_null()) {
            (*this).value_ = {
                let __p: *mut std_unique_ptr_int__std_default_delete_int__ = Box::leak(Box::new(
                    <std_unique_ptr_int__std_default_delete_int__>::zero_init(),
                ));
                std_unique_ptr_int__std_default_delete_int__::constructor_6(
                    __p,
                    RvalueRef::bind(&mut (*(*other).value_)),
                );
                __p
            };
        } else {
            (*this).error_ = (Box::leak(Box::new((*(*other).error_))) as *mut i32);
        }
    }
    pub unsafe fn operator_deref_29(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this =
            (this.as_ptr() as *mut std_expected_std_unique_ptr_int__std_default_delete_int____int_);
        return LvalueRef::bind(&mut (*(*this).value_));
    }
    pub unsafe fn value_35(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this =
            (this.as_ptr() as *mut std_expected_std_unique_ptr_int__std_default_delete_int____int_);
        if ((*this).value_).is_null() {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_bad_expected_access_int_ =
                        Box::leak(Box::new(<std_bad_expected_access_int_>::zero_init()));
                    std_bad_expected_access_int_::constructor_1(__p, (*(*this).error_));
                    __p
                },
                "bad_expected_access<int>",
                [
                    ("St19bad_expected_accessIiE", |__p| Box::new(__p)),
                    ("St19bad_expected_accessIvE", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_bad_expected_access_void_))
                    }),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                    }),
                ],
            );
        }
        return LvalueRef::bind(&mut (*(*this).value_));
    }
    pub unsafe fn value_37(
        this: RvalueRef<Self>,
    ) -> RvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this =
            (this.as_ptr() as *mut std_expected_std_unique_ptr_int__std_default_delete_int____int_);
        if ((*this).value_).is_null() {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_bad_expected_access_int_ =
                        Box::leak(Box::new(<std_bad_expected_access_int_>::zero_init()));
                    std_bad_expected_access_int_::constructor_1(__p, (*(*this).error_));
                    __p
                },
                "bad_expected_access<int>",
                [
                    ("St19bad_expected_accessIiE", |__p| Box::new(__p)),
                    ("St19bad_expected_accessIvE", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_bad_expected_access_void_))
                    }),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                    }),
                ],
            );
        }
        return RvalueRef::bind(&mut (*(*this).value_));
    }
}
impl Destructible for std_expected_std_unique_ptr_int__std_default_delete_int____int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut std_expected_std_unique_ptr_int__std_default_delete_int____int_);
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
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_10_1(
        this: *mut Self,
        mut _a0: std_unexpect_t,
        args: RvalueRef<Vec<libc::c_char>>,
    ) {
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).error_).write(
            (Box::leak(Box::new(std::mem::replace((&mut (*args)), vec![0])))
                as *mut Vec<libc::c_char>),
        );
    }
}
impl std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_12_2(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_value_t,
        f: RvalueRef<FnPtr<fn(i32)>>,
        args: RvalueRef<i32>,
    ) {
        let f = (f.as_ptr() as *mut FnPtr<fn(i32)>);
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).error_).write(std::ptr::null_mut());
        __invoke_5(RvalueRef::bind(f), RvalueRef::bind(args));
    }
}
static mut copy_assigns__61: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut move_assigns__62: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    error_: *mut Vec<libc::c_char>,
}
impl std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn emplace(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        {
            let __p = (*this).error_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this).error_ = std::ptr::null_mut();
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        return ((*this).error_).is_null();
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        return ((*this).error_).is_null();
    }
    pub unsafe fn error_27(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this = (this.as_ptr() as *const std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        return LvalueRef::bind(&(*(*this).error_));
    }
    pub unsafe fn error_28(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this = (this.as_ptr() as *mut std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        return LvalueRef::bind(&mut (*(*this).error_));
    }
    pub unsafe fn operator_assign_19_const_char_ptr(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unexpected_const_char_ptr_>,
    ) -> LvalueRef<
        std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > {
        let this = (this.as_ptr() as *mut std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let other = (other.as_ptr() as *mut std_unexpected_const_char_ptr_);
        std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_error_49_const_char_ptr ( LvalueRef::bind(this ) , RvalueRef ::bind ( ((std_unexpected_const_char_ptr_::error_11 ( RvalueRef::bind(&raw mut ( * other ) ) , ) ).as_ptr() as *mut *const libc::c_char ) ) , ) ;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn and_then_33_class__lambda_at_expected_values_cpp_95_23_(
        this: LvalueRef<Self>,
        __return: *mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        f: RvalueRef<FnPtr<fn(*mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ ,)> >,
    ) {
        let this = (this.as_ptr() as *mut std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let f = (f.as_ptr() as *mut FnPtr<fn(*mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ ,)> );
        const _: () = assert!(
            true,
            "cpp2rust_is_expected<Result>::value &&\n                  is_same_v<typename Result::error_type, E>"
        );;
        if ((*this).error_).is_null() {
            __invoke_4(__return, RvalueRef::bind(f));
            return;
        }
        std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_12_1(__return, (*libcc2rs::LazyStatic::get(&raw mut unexpect_38)) , LvalueRef::bind(& mut ( * ( * this ) . error_ ) )) ;
        return;
    }
    unsafe fn assign_error_49_const_char_ptr(
        this: LvalueRef<Self>,
        error: RvalueRef<*const libc::c_char>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let error = (error.as_ptr() as *mut *const libc::c_char);
        if !(((*this).error_).is_null()) {
            {
                let mut __tmp_7 = { (*error) };
                let mut __s =
                    ::std::slice::from_raw_parts((__tmp_7), libc::strlen((__tmp_7))).to_vec();
                __s.push(0);
                (*(*this).error_) = __s;
            };
        } else {
            (*this).error_ = (Box::leak(Box::new({
                let mut __tmp_8 = { (*error) };
                std::slice::from_raw_parts(
                    (__tmp_8),
                    (0..).take_while(|&i| *(__tmp_8).add(i) != 0).count() + 1,
                )
                .to_vec()
            })) as *mut Vec<libc::c_char>);
        }
    }
}
impl Destructible
    for std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        {
            let __p = (*this).error_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl Default
    for std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn default() -> Self {
        unsafe {
            std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
                error_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_7_2(this: *mut Self, value: RvalueRef<i32>) {
        let value = (value.as_ptr() as *mut i32);
        (&raw mut (*this).value_).write((Box::leak(Box::new((*value))) as *mut i32));
        (&raw mut (*this).error_).write(std::ptr::null_mut());
    }
}
impl std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_12_1(
        this: *mut Self,
        mut _a0: std_unexpect_t,
        args: LvalueRef<Vec<libc::c_char>>,
    ) {
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        (&raw mut (*this).error_)
            .write((Box::leak(Box::new((*args).clone())) as *mut Vec<libc::c_char>));
    }
}
static mut copies__63: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut moves__64: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut copy_assigns__65: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
static mut move_assigns__66: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    value_: *mut i32,
    error_: *mut Vec<libc::c_char>,
}
impl std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn transform_56_class__lambda_at_expected_values_cpp_98_26_(
        this: RvalueRef<Self>,
        __return: *mut std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        f: RvalueRef<FnPtr<fn(i32)>>,
    ) {
        let this = (this.as_ptr() as *mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let f = (f.as_ptr() as *mut FnPtr<fn(i32)>);
        if !(((*this).value_).is_null()) {
            std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_12_2(__return, <std_cpp2rust_invoke_value_t >::default() , RvalueRef::bind(f ), RvalueRef::bind(& mut ( * ( * this ) . value_ ) )) ;
            return;
        }
        std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_10_1(__return, (*libcc2rs::LazyStatic::get(&raw mut unexpect_38)) , RvalueRef::bind(& mut ( * ( * this ) . error_ ) )) ;
        return;
    }
}
impl Destructible
    for std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        {
            let __p = (*this).value_;
            if !__p.is_null() {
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
impl std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_6_1(
        this: *mut Self,
        other: RvalueRef<std_expected_int__const_char_ptr_>,
    ) {
        let other = (other.as_ptr() as *mut std_expected_int__const_char_ptr_);
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        (&raw mut (*this).error_).write(std::ptr::null_mut());
        if std_expected_int__const_char_ptr_::has_value(LvalueRef::bind(&raw const (*other))) {
            (*this).value_ = (Box::leak(Box::new(
                ((*((std_expected_int__const_char_ptr_::operator_deref_31(RvalueRef::bind(
                    &raw mut (*other),
                )))
                .as_ptr() as *mut i32)) as i64),
            )) as *mut i64);
        } else {
            (*this).error_ = (Box::leak(Box::new({
                let mut __tmp_9 = {
                    (*((std_expected_int__const_char_ptr_::error_41(RvalueRef::bind(
                        &raw mut (*other),
                    )))
                    .as_ptr() as *mut *const libc::c_char))
                };
                std::slice::from_raw_parts(
                    (__tmp_9),
                    (0..).take_while(|&i| *(__tmp_9).add(i) != 0).count() + 1,
                )
                .to_vec()
            })) as *mut Vec<libc::c_char>);
        }
    }
}
static mut copies__67: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut moves__69: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut copy_assigns__71: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
static mut move_assigns__74: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    value_: *mut i64,
    error_: *mut Vec<libc::c_char>,
}
impl std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn operator_deref_28(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i64>> {
        let this = (this.as_ptr() as *const std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        return LvalueRef::bind(&(*(*this).value_));
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        return !(((*this).value_).is_null());
    }
    pub unsafe fn error_38(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this = (this.as_ptr() as *const std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        return LvalueRef::bind(&(*(*this).error_));
    }
}
impl Destructible
    for std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        {
            let __p = (*this).value_;
            if !__p.is_null() {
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
impl std_expected_int__const_char_ptr_ {
    pub unsafe fn constructor_7_1(this: *mut Self, value: RvalueRef<i32>) {
        let value = (value.as_ptr() as *mut i32);
        (&raw mut (*this).value_).write((Box::leak(Box::new((*value))) as *mut i32));
        (&raw mut (*this).error_).write(std::ptr::null_mut());
    }
}
impl std_expected_int__const_char_ptr_ {
    pub unsafe fn constructor_12_2(
        this: *mut Self,
        mut _a0: std_unexpect_t,
        args: *const [libc::c_char; 2],
    ) {
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        (&raw mut (*this).error_)
            .write((Box::leak(Box::new((*args).as_ptr())) as *mut *const libc::c_char));
    }
}
static mut copies__76: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut moves__78: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut copy_assigns__80: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
static mut move_assigns__83: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_expected_int__const_char_ptr_ {
    value_: *mut i32,
    error_: *mut *const libc::c_char,
}
impl std_expected_int__const_char_ptr_ {
    pub unsafe fn operator_deref_31(this: RvalueRef<Self>) -> RvalueRef<i32> {
        let this = (this.as_ptr() as *mut std_expected_int__const_char_ptr_);
        return RvalueRef::bind(&mut (*(*this).value_));
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_expected_int__const_char_ptr_);
        return !(((*this).value_).is_null());
    }
    pub unsafe fn error_41(this: RvalueRef<Self>) -> RvalueRef<*const libc::c_char> {
        let this = (this.as_ptr() as *mut std_expected_int__const_char_ptr_);
        return RvalueRef::bind(&mut (*(*this).error_));
    }
}
impl Destructible for std_expected_int__const_char_ptr_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_expected_int__const_char_ptr_);
        {
            let __p = (*this).value_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        {
            let __p = (*this).error_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std_expected_void__int_ {
    pub unsafe fn constructor_10_1(this: *mut Self, mut _a0: std_unexpect_t, args: RvalueRef<i32>) {
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).error_).write((Box::leak(Box::new((*args))) as *mut i32));
    }
}
static mut copy_assigns__85: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut move_assigns__86: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_expected_void__int_ {
    error_: *mut i32,
}
impl std_expected_void__int_ {
    pub unsafe fn value_26(this: RvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_expected_void__int_);
        if !(((*this).error_).is_null()) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_bad_expected_access_int_ =
                        Box::leak(Box::new(<std_bad_expected_access_int_>::zero_init()));
                    std_bad_expected_access_int_::constructor_1(__p, (*(*this).error_));
                    __p
                },
                "bad_expected_access<int>",
                [
                    ("St19bad_expected_accessIiE", |__p| Box::new(__p)),
                    ("St19bad_expected_accessIvE", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_bad_expected_access_void_))
                    }),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                    }),
                ],
            );
        }
    }
}
impl Destructible for std_expected_void__int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_expected_void__int_);
        {
            let __p = (*this).error_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std_expected_std_vector_int__std_allocator_int____int_ {
    pub unsafe fn constructor_11_1(
        this: *mut Self,
        mut _a0: Tag<()>,
        list: ParameterObject<CxxInitializerList<i32>>,
    ) {
        let list = (list.as_ptr() as *mut CxxInitializerList<i32>);
        (&raw mut (*this).value_).write({
            let __p: *mut CxxVector<i32> = Box::leak(Box::new(<CxxVector<i32>>::zero_init()));
            Constructor::construct((__p), ((&mut ((*list).clone())).bind_parameter_object(),));
            __p
        });
        (&raw mut (*this).error_).write(std::ptr::null_mut());
    }
}
static mut copies__87: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut moves__89: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut copy_assigns__91: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
static mut move_assigns__94: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_expected_std_vector_int__std_allocator_int____int_ {
    value_: *mut CxxVector<i32>,
    error_: *mut i32,
}
impl std_expected_std_vector_int__std_allocator_int____int_ {
    pub unsafe fn operator_arrow_27(this: LvalueRef<Self>) -> *mut CxxVector<i32> {
        let this = (this.as_ptr() as *mut std_expected_std_vector_int__std_allocator_int____int_);
        return (*this).value_;
    }
    pub unsafe fn value_or_42_class_std_vector_int_(
        this: LvalueRef<Const<Self>>,
        __return: *mut CxxVector<i32>,
        other: RvalueRef<CxxVector<i32>>,
    ) {
        let this = (this.as_ptr() as *const std_expected_std_vector_int__std_allocator_int____int_);
        let other = (other.as_ptr() as *mut CxxVector<i32>);
        if !(((*this).value_).is_null()) {
            Constructor::construct((__return), (((*this).value_).bind_lvalue_const(),));
            return;
        }
        Constructor::construct((__return), ((other).bind_rvalue(),));
        return;
    }
}
impl Destructible for std_expected_std_vector_int__std_allocator_int____int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_expected_std_vector_int__std_allocator_int____int_);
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
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std_expected_bool__int_ {
    pub unsafe fn constructor_7_1(this: *mut Self, value: RvalueRef<bool>) {
        let value = (value.as_ptr() as *mut bool);
        (&raw mut (*this).value_).write((Box::leak(Box::new((*value))) as *mut bool));
        (&raw mut (*this).error_).write(std::ptr::null_mut());
    }
}
static mut copies__96: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut moves__98: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut copy_assigns__100: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
static mut move_assigns__103: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_expected_bool__int_ {
    value_: *mut bool,
    error_: *mut i32,
}
impl std_expected_bool__int_ {
    pub unsafe fn operator_deref_29(this: LvalueRef<Self>) -> LvalueRef<bool> {
        let this = (this.as_ptr() as *mut std_expected_bool__int_);
        return LvalueRef::bind(&mut (*(*this).value_));
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_expected_bool__int_);
        return !(((*this).value_).is_null());
    }
}
impl Destructible for std_expected_bool__int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_expected_bool__int_);
        {
            let __p = (*this).value_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        {
            let __p = (*this).error_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_expected_access_void_ {
    pub __base: std_exception,
}
impl std_bad_expected_access_void_ {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_expected_access_void_>(c"St19bad_expected_accessIvE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_bad_expected_access_void_, __base)
                as *mut std_bad_expected_access_void_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_expected_access_void_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_expected_access_void_, __base)
                as *mut std_bad_expected_access_void_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_expected_access_void_, __base)
                as *mut std_bad_expected_access_void_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_expected_access_void_::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_bad_expected_access_void_,
                    __base
                ) as *const std_bad_expected_access_void_),
            ))
        },
    };
    pub unsafe fn what_virtual(
        this: LvalueRef<Const<std_bad_expected_access_void_>>,
    ) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *const std_bad_expected_access_void_),
                __base
            ) as *const std_exception),
        ))
    }
}
impl Upcast<std_exception> for std_bad_expected_access_void_ {
    unsafe fn upcast(__p: *mut std_bad_expected_access_void_) -> *mut std_exception {
        (base_ptr!(__p, __base) as *mut std_exception)
    }
}
impl Downcast<std_bad_expected_access_void_> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_bad_expected_access_void_ {
        (derived_ptr!(__p, std_bad_expected_access_void_, __base)
            as *mut std_bad_expected_access_void_)
    }
}
impl Polymorphic for std_bad_expected_access_void_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_bad_expected_access_void_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_bad_expected_access_void_ {
    unsafe fn delete_virtual(__p: *mut std_bad_expected_access_void_) {
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_expected_access_void_ {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_expected_access_void_>) {
        let __p = (this.as_ptr() as *mut std_bad_expected_access_void_);
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_expected_access_void_ {
    unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std_bad_expected_access_void_::__VTABLE_0));
    }
    unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_expected_access_void_>>) {
        let _a0 = (_a0.as_ptr() as *const std_bad_expected_access_void_);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std_bad_expected_access_void_::__VTABLE_0));
    }
    unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_expected_access_void_>) {
        let _a0 = (_a0.as_ptr() as *mut std_bad_expected_access_void_);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std_bad_expected_access_void_::__VTABLE_0));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_bad_expected_access_void_);
        return c"bad access to std::expected without expected value".as_ptr();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_expected_access_ParseError_ {
    pub __base: std_bad_expected_access_void_,
    error_: ParseError,
}
impl std_bad_expected_access_ParseError_ {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_expected_access_ParseError_>(
            c"St19bad_expected_accessI10ParseErrorE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_bad_expected_access_ParseError_, __base.__base)
                as *mut std_bad_expected_access_ParseError_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_expected_access_ParseError_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_expected_access_void_>() {
                return (base_ptr!(__p, __base) as *mut std_bad_expected_access_void_).cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base.__base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_expected_access_ParseError_, __base.__base)
                as *mut std_bad_expected_access_ParseError_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_expected_access_ParseError_, __base.__base)
                as *mut std_bad_expected_access_ParseError_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_expected_access_void_::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_bad_expected_access_void_,
                    __base
                ) as *const std_bad_expected_access_void_),
            ))
        },
    };
}
impl Upcast<std_bad_expected_access_void_> for std_bad_expected_access_ParseError_ {
    unsafe fn upcast(
        __p: *mut std_bad_expected_access_ParseError_,
    ) -> *mut std_bad_expected_access_void_ {
        (base_ptr!(__p, __base) as *mut std_bad_expected_access_void_)
    }
}
impl Downcast<std_bad_expected_access_ParseError_> for std_bad_expected_access_void_ {
    unsafe fn downcast(
        __p: *mut std_bad_expected_access_void_,
    ) -> *mut std_bad_expected_access_ParseError_ {
        (derived_ptr!(__p, std_bad_expected_access_ParseError_, __base)
            as *mut std_bad_expected_access_ParseError_)
    }
}
impl Upcast<std_exception> for std_bad_expected_access_ParseError_ {
    unsafe fn upcast(__p: *mut std_bad_expected_access_ParseError_) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<std_bad_expected_access_ParseError_> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_bad_expected_access_ParseError_ {
        (derived_ptr!(__p, std_bad_expected_access_ParseError_, __base.__base)
            as *mut std_bad_expected_access_ParseError_)
    }
}
impl Polymorphic for std_bad_expected_access_ParseError_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std_bad_expected_access_ParseError_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_bad_expected_access_ParseError_ {
    unsafe fn delete_virtual(__p: *mut std_bad_expected_access_ParseError_) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_expected_access_ParseError_ {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_expected_access_ParseError_>) {
        let __p = (this.as_ptr() as *mut std_bad_expected_access_ParseError_);
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_expected_access_ParseError_ {
    pub unsafe fn constructor_1(this: *mut Self, error: ParameterObject<ParseError>) {
        let error = (error.as_ptr() as *mut ParseError);
        std_bad_expected_access_void_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_expected_access_ParseError_::__VTABLE_0));
        ParseError::constructor_3(&raw mut (*this).error_, RvalueRef::bind(error));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).error_));
            }
        });
    }
    pub unsafe fn error_3(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<ParseError>> {
        let this = (this.as_ptr() as *const std_bad_expected_access_ParseError_);
        return LvalueRef::bind(&(*this).error_);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_bad_expected_access_ParseError_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_bad_expected_access_ParseError_);
        std_bad_expected_access_void_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_expected_access_ParseError_::__VTABLE_0));
        (&raw mut (*this).error_).write((*_a0).error_.clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).error_));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_bad_expected_access_ParseError_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_bad_expected_access_ParseError_);
        std_bad_expected_access_void_::constructor_3(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_expected_access_ParseError_::__VTABLE_0));
        ParseError::constructor_3(&raw mut (*this).error_, RvalueRef::bind(&mut (*_a0).error_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).error_));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_expected_access_int_ {
    pub __base: std_bad_expected_access_void_,
    error_: i32,
}
impl std_bad_expected_access_int_ {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_expected_access_int_>(c"St19bad_expected_accessIiE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_bad_expected_access_int_, __base.__base)
                as *mut std_bad_expected_access_int_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_expected_access_int_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_expected_access_void_>() {
                return (base_ptr!(__p, __base) as *mut std_bad_expected_access_void_).cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base.__base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_expected_access_int_, __base.__base)
                as *mut std_bad_expected_access_int_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_expected_access_int_, __base.__base)
                as *mut std_bad_expected_access_int_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_expected_access_void_::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_bad_expected_access_void_,
                    __base
                ) as *const std_bad_expected_access_void_),
            ))
        },
    };
}
impl Upcast<std_bad_expected_access_void_> for std_bad_expected_access_int_ {
    unsafe fn upcast(__p: *mut std_bad_expected_access_int_) -> *mut std_bad_expected_access_void_ {
        (base_ptr!(__p, __base) as *mut std_bad_expected_access_void_)
    }
}
impl Downcast<std_bad_expected_access_int_> for std_bad_expected_access_void_ {
    unsafe fn downcast(
        __p: *mut std_bad_expected_access_void_,
    ) -> *mut std_bad_expected_access_int_ {
        (derived_ptr!(__p, std_bad_expected_access_int_, __base)
            as *mut std_bad_expected_access_int_)
    }
}
impl Upcast<std_exception> for std_bad_expected_access_int_ {
    unsafe fn upcast(__p: *mut std_bad_expected_access_int_) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<std_bad_expected_access_int_> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_bad_expected_access_int_ {
        (derived_ptr!(__p, std_bad_expected_access_int_, __base.__base)
            as *mut std_bad_expected_access_int_)
    }
}
impl Polymorphic for std_bad_expected_access_int_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_bad_expected_access_int_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_bad_expected_access_int_ {
    unsafe fn delete_virtual(__p: *mut std_bad_expected_access_int_) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_expected_access_int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_expected_access_int_>) {
        let __p = (this.as_ptr() as *mut std_bad_expected_access_int_);
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_expected_access_int_ {
    pub unsafe fn constructor_1(this: *mut Self, mut error: i32) {
        std_bad_expected_access_void_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_expected_access_int_::__VTABLE_0));
        (&raw mut (*this).error_).write(error);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_bad_expected_access_int_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_bad_expected_access_int_);
        std_bad_expected_access_void_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_expected_access_int_::__VTABLE_0));
        (&raw mut (*this).error_).write((*_a0).error_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_bad_expected_access_int_>) {
        let _a0 = (_a0.as_ptr() as *mut std_bad_expected_access_int_);
        std_bad_expected_access_void_::constructor_3(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_expected_access_int_::__VTABLE_0));
        (&raw mut (*this).error_).write((*_a0).error_);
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
pub static mut unexpect_38: libcc2rs::LazyStatic<std_unexpect_t> =
    libcc2rs::LazyStatic::new(|| unsafe { <std_unexpect_t>::default() });
impl std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_unexpected_const_char_ptr_ {}
impl std_unexpected_const_char_ptr_ {}
impl std_unexpected_ParseError_ {}
impl std_unexpected_ParseError_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_expected_unusable {
    __empty: u8,
}
impl std_cpp2rust_expected_unusable {}
pub unsafe fn cpp2rust_reinit_expected_20(
    to: LvalueRef<*mut Noisy>,
    from: LvalueRef<*mut Vec<libc::c_char>>,
    arg: LvalueRef<Noisy>,
) {
    let to = (to.as_ptr() as *mut *mut Noisy);
    let from = (from.as_ptr() as *mut *mut Vec<libc::c_char>);
    let arg = (arg.as_ptr() as *mut Noisy);
    {
        {
            object!(object, Noisy::constructor_2(LvalueRef::bind(arg)));
            {
                let __p = (*from);
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*from) = std::ptr::null_mut();
            (*to) = {
                let __p: *mut Noisy = Box::leak(Box::new(<Noisy>::zero_init()));
                Noisy::constructor_3(__p, RvalueRef::bind(&mut object));
                __p
            };
        }
    }
}
pub unsafe fn cpp2rust_reinit_expected_22(
    to: LvalueRef<*mut Vec<libc::c_char>>,
    from: LvalueRef<*mut Noisy>,
    arg: LvalueRef<Vec<libc::c_char>>,
) {
    let to = (to.as_ptr() as *mut *mut Vec<libc::c_char>);
    let from = (from.as_ptr() as *mut *mut Noisy);
    let arg = (arg.as_ptr() as *mut Vec<libc::c_char>);
    {
        {
            let mut object: Vec<libc::c_char> = (*arg).clone();
            let _dtor_object = DestroyGuard::new(&raw mut object);
            {
                let __p = (*from);
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*from) = std::ptr::null_mut();
            (*to) = (Box::leak(Box::new(std::mem::replace((&mut object), vec![0])))
                as *mut Vec<libc::c_char>);
        }
    }
}
pub unsafe fn cpp2rust_reinit_expected_23(
    to: LvalueRef<*mut Vec<libc::c_char>>,
    from: LvalueRef<*mut Noisy>,
    arg: RvalueRef<*const libc::c_char>,
) {
    let to = (to.as_ptr() as *mut *mut Vec<libc::c_char>);
    let from = (from.as_ptr() as *mut *mut Noisy);
    let arg = (arg.as_ptr() as *mut *const libc::c_char);
    {
        {
            let mut object: Vec<libc::c_char> = {
                let mut __tmp_10 = { (*arg) };
                std::slice::from_raw_parts(
                    (__tmp_10),
                    (0..).take_while(|&i| *(__tmp_10).add(i) != 0).count() + 1,
                )
                .to_vec()
            };
            let _dtor_object = DestroyGuard::new(&raw mut object);
            {
                let __p = (*from);
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*from) = std::ptr::null_mut();
            (*to) = (Box::leak(Box::new(std::mem::replace((&mut object), vec![0])))
                as *mut Vec<libc::c_char>);
        }
    }
}
pub unsafe fn cpp2rust_reinit_expected_21(
    to: LvalueRef<*mut Noisy>,
    from: LvalueRef<*mut Vec<libc::c_char>>,
    arg: RvalueRef<Noisy>,
) {
    let to = (to.as_ptr() as *mut *mut Noisy);
    let from = (from.as_ptr() as *mut *mut Vec<libc::c_char>);
    let arg = (arg.as_ptr() as *mut Noisy);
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
            let __p: *mut Noisy = Box::leak(Box::new(<Noisy>::zero_init()));
            Noisy::constructor_3(__p, RvalueRef::bind(arg));
            __p
        };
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
impl std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_double__ParseError_ {}
impl std_expected_double__ParseError_ {}
impl std_expected_double__ParseError_ {}
impl std_expected_double__ParseError_ {}
impl std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_double__int_ {}
impl std_expected_double__int_ {}
impl std_expected_std_unique_ptr_int__std_default_delete_int____int_ {}
impl std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_int__const_char_ptr_ {}
impl std_expected_int__const_char_ptr_ {}
impl std_expected_void__int_ {}
impl std_expected_std_vector_int__std_allocator_int____int_ {}
impl std_expected_bool__int_ {}
pub unsafe fn operator_eq_105(
    a: LvalueRef<
        Const<
            std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    >,
    b: LvalueRef<
        Const<
            std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    >,
) -> bool {
    let a = (a.as_ptr() as *const std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
    let b = (b.as_ptr() as *const std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
    if ( ( ( std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const ( * a ) ) , ) as i32 ) ) != ( ( std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const ( * b ) ) , ) as i32 ) ) ) { return false ;
}
    return if std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const ( * a ) ) , ) { ( ( ( * ((std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_28 ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *const i64 ) ) ) == ( ( * ((std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_28 ( LvalueRef::bind(&raw const ( * b ) ) , ) ).as_ptr() as *const i64 ) ) ) ) } else { (&( * ((std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_38 ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) == (&( * ((std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_38 ( LvalueRef::bind(&raw const ( * b ) ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) } ;
}
pub unsafe fn operator_eq_106(
    a: LvalueRef<
        Const<
            std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    >,
    b: LvalueRef<Const<i64>>,
) -> bool {
    let a = (a.as_ptr() as *const std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
    let b = (b.as_ptr() as *const i64);
    return ( std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const ( * a ) ) , ) ) && ( ( ( ( * ((std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_28 ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *const i64 ) ) ) == ( ( * b ) ) ) ) ;
}
pub unsafe fn operator_eq_107(
    a: LvalueRef<
        Const<
            std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    >,
    b: LvalueRef<
        Const<std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
) -> bool {
    let a = (a.as_ptr() as *const std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
    let b = (b.as_ptr() as *const std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
    return ( ! ( std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const ( * a ) ) , ) ) ) && ( (&( * ((std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_27 ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) == (&( * ((std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___::error_8 ( LvalueRef::bind(&raw const ( * b ) ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) ) ;
}
pub unsafe fn operator_eq_108(
    a: LvalueRef<
        Const<
            std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    >,
    b: LvalueRef<
        Const<std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
) -> bool {
    let a = (a.as_ptr() as *const std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
    let b = (b.as_ptr() as *const std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
    return ( ! ( std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const ( * a ) ) , ) ) ) && ( (&( * ((std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_38 ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) == (&( * ((std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___::error_8 ( LvalueRef::bind(&raw const ( * b ) ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) ) ;
}
pub unsafe fn swap_109(
    a: LvalueRef<
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
    b: LvalueRef<
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
) {
    let a = (a.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
    let b = (b.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
    std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::swap(
        LvalueRef::bind(&raw mut (*a)),
        LvalueRef::bind(b),
    );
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
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_logic_error {
    pub __base: std_exception,
    __what: Vec<libc::c_char>,
}
impl std_logic_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_logic_error>(c"St11logic_error"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_logic_error,
                    __base
                ) as *const std_logic_error),
            ))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_logic_error>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std_logic_error), __base) as *const std_exception),
        ))
    }
}
impl Upcast<std_exception> for std_logic_error {
    unsafe fn upcast(__p: *mut std_logic_error) -> *mut std_exception {
        (base_ptr!(__p, __base) as *mut std_exception)
    }
}
impl Downcast<std_logic_error> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_logic_error {
        (derived_ptr!(__p, std_logic_error, __base) as *mut std_logic_error)
    }
}
impl Polymorphic for std_logic_error {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_logic_error) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_logic_error {
    unsafe fn delete_virtual(__p: *mut std_logic_error) {
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_logic_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_logic_error>) {
        let __p = (this.as_ptr() as *mut std_logic_error);
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_logic_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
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
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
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
        let this = (this.as_ptr() as *const std_logic_error);
        return ((*this).__what).as_ptr();
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_logic_error>>) {
        let _a0 = (_a0.as_ptr() as *const std_logic_error);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(((*_a0).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_logic_error>) {
        let _a0 = (_a0.as_ptr() as *mut std_logic_error);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace((&mut (*_a0).__what), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_invalid_argument {
    pub __base: std_logic_error,
}
impl std_invalid_argument {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_invalid_argument>(c"St16invalid_argument"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_invalid_argument, __base.__base)
                as *mut std_invalid_argument);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_invalid_argument>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base.__base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_invalid_argument, __base.__base)
                as *mut std_invalid_argument);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_invalid_argument, __base.__base)
                as *mut std_invalid_argument);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_logic_error,
                    __base
                ) as *const std_logic_error),
            ))
        },
    };
}
impl Upcast<std_logic_error> for std_invalid_argument {
    unsafe fn upcast(__p: *mut std_invalid_argument) -> *mut std_logic_error {
        (base_ptr!(__p, __base) as *mut std_logic_error)
    }
}
impl Downcast<std_invalid_argument> for std_logic_error {
    unsafe fn downcast(__p: *mut std_logic_error) -> *mut std_invalid_argument {
        (derived_ptr!(__p, std_invalid_argument, __base) as *mut std_invalid_argument)
    }
}
impl Upcast<std_exception> for std_invalid_argument {
    unsafe fn upcast(__p: *mut std_invalid_argument) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<std_invalid_argument> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_invalid_argument {
        (derived_ptr!(__p, std_invalid_argument, __base.__base) as *mut std_invalid_argument)
    }
}
impl Polymorphic for std_invalid_argument {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_invalid_argument) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_invalid_argument {
    unsafe fn delete_virtual(__p: *mut std_invalid_argument) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_invalid_argument {
    unsafe fn destroy_virtual(this: LvalueRef<std_invalid_argument>) {
        let __p = (this.as_ptr() as *mut std_invalid_argument);
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_invalid_argument {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
        std_logic_error::constructor_1(&raw mut (*this).__base, LvalueRef::bind(what));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_logic_error::constructor_2(&raw mut (*this).__base, what);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_invalid_argument>>) {
        let _a0 = (_a0.as_ptr() as *const std_invalid_argument);
        std_logic_error::constructor_4(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_invalid_argument>) {
        let _a0 = (_a0.as_ptr() as *mut std_invalid_argument);
        std_logic_error::constructor_5(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_out_of_range {
    pub __base: std_logic_error,
}
impl std_out_of_range {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_out_of_range>(c"St12out_of_range"),
        __cast: |__this, __type| unsafe {
            let __p =
                (derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_out_of_range>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base.__base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_logic_error,
                    __base
                ) as *const std_logic_error),
            ))
        },
    };
}
impl Upcast<std_logic_error> for std_out_of_range {
    unsafe fn upcast(__p: *mut std_out_of_range) -> *mut std_logic_error {
        (base_ptr!(__p, __base) as *mut std_logic_error)
    }
}
impl Downcast<std_out_of_range> for std_logic_error {
    unsafe fn downcast(__p: *mut std_logic_error) -> *mut std_out_of_range {
        (derived_ptr!(__p, std_out_of_range, __base) as *mut std_out_of_range)
    }
}
impl Upcast<std_exception> for std_out_of_range {
    unsafe fn upcast(__p: *mut std_out_of_range) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<std_out_of_range> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_out_of_range {
        (derived_ptr!(__p, std_out_of_range, __base.__base) as *mut std_out_of_range)
    }
}
impl Polymorphic for std_out_of_range {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_out_of_range) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_out_of_range {
    unsafe fn delete_virtual(__p: *mut std_out_of_range) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_out_of_range {
    unsafe fn destroy_virtual(this: LvalueRef<std_out_of_range>) {
        let __p = (this.as_ptr() as *mut std_out_of_range);
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_out_of_range {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
        std_logic_error::constructor_1(&raw mut (*this).__base, LvalueRef::bind(what));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_logic_error::constructor_2(&raw mut (*this).__base, what);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_out_of_range>>) {
        let _a0 = (_a0.as_ptr() as *const std_out_of_range);
        std_logic_error::constructor_4(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_out_of_range>) {
        let _a0 = (_a0.as_ptr() as *mut std_out_of_range);
        std_logic_error::constructor_5(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_int_ {
    __empty: u8,
}
impl std_default_delete_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = (this.as_ptr() as *const std_default_delete_int_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<i32>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            (_a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub pointer_: *mut i32,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut i32) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__);
        return !(((*this).data_.pointer_).is_null());
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = (this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn operator_eq_110(
    p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = (p.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__);
    return !(std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind(
        &raw const (*p),
    )));
}
pub unsafe fn make_unique_111(
    __return: *mut std_unique_ptr_int__std_default_delete_int__,
    args: RvalueRef<i32>,
) {
    let args = (args.as_ptr() as *mut i32);
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return,
        (Box::leak(Box::new((*args))) as *mut i32),
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Noisy {
    pub n: Vec<libc::c_char>,
}
impl Noisy {
    pub unsafe fn constructor_1(this: *mut Self, s: ParameterObject<Vec<libc::c_char>>) {
        let s = (s.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).n).write(std::mem::replace((&mut (*s)), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
            }
        });
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"+".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*this).n)));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Noisy>>) {
        let o = (o.as_ptr() as *const Noisy);
        (&raw mut (*this).n).write(((*o).n).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
            }
        });
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"c".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*this).n)));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Noisy>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let o = (o.as_ptr() as *mut Noisy);
        (&raw mut (*this).n).write(std::mem::replace((&mut (*o).n), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
            }
        });
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"m".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*this).n)));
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
impl Destructible for Noisy {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut Noisy);
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"-".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*this).n)));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
    }
}
pub unsafe fn make_112(
    __return: *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    mut i: i32,
) {
    if ((i) < (0)) {
        {
            temporary!(__tmp_11: std_unexpected_const_char_ptr_ = ZeroInitialization::zero_init());
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_9_1(__return, RvalueRef::bind(temporary!(__tmp_11, std_unexpected_const_char_ptr_::constructor_3_1(&raw mut __tmp_11, & std::mem::transmute(*b"negative\0") ) ) ))
        };
        return;
    }
    {
        temporary!(__tmp_13: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_12: Vec<libc::c_char> = ZeroInitialization::zero_init());
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_10_2(__return, Tag::new() , RvalueRef::bind(temporary!(__tmp_12 = {let mut __s = ::std::slice::from_raw_parts((c"n" .as_ptr() ), libc::strlen((c"n" .as_ptr() ))).to_vec(); __s.extend_from_slice((&(*temporary!(__tmp_13 = (i ).format_into(&mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as libc::c_char).chain([0]).collect::<Vec<_>>() ) ) )); __s} ) ))
    };
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct ParseError {
    pub pos: i32,
    pub what: Vec<libc::c_char>,
}
impl ParseError {
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<ParseError>>,
    ) -> bool {
        let this = (this.as_ptr() as *const ParseError);
        let _a0 = (_a0.as_ptr() as *const ParseError);
        return (((*this).pos) == ((*_a0).pos)) && ((&(*this).what) == (&(*_a0).what));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<ParseError>) {
        let _a0 = (_a0.as_ptr() as *mut ParseError);
        (&raw mut (*this).pos).write((*_a0).pos);
        (&raw mut (*this).what).write(std::mem::replace((&mut (*_a0).what), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).what));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).pos).write(0_i32);
        (&raw mut (*this).what).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).what));
            }
        });
    }
}
pub unsafe fn number_113(
    __return: *mut std_expected_double__ParseError_,
    s: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let s = (s.as_ptr() as *const Vec<libc::c_char>);
    match ::libcc2rs::catch::<()>(&["St16invalid_argument"], || unsafe {
        let mut n: usize = 0_usize;
        let mut d: f64 = stod_114(LvalueRef::bind(s), (&mut n as *mut usize));
        if ((n) != ((*s).len() - 1)) {
            {
                temporary!(__tmp_15: ParseError = ZeroInitialization::zero_init());
                temporary!(__tmp_14: std_unexpected_ParseError_ = ZeroInitialization::zero_init());
                std_expected_double__ParseError_::constructor_9_2(
                    __return,
                    RvalueRef::bind(temporary!(
                        __tmp_14,
                        std_unexpected_ParseError_::constructor_3_1(
                            &raw mut __tmp_14,
                            RvalueRef::bind(temporary!(
                                __tmp_15 = ParseError {
                                    pos: (n as i32),
                                    what: std::slice::from_raw_parts(
                                        (c"trailing".as_ptr()),
                                        (0..)
                                            .take_while(|&i| *(c"trailing".as_ptr()).add(i) != 0)
                                            .count()
                                            + 1
                                    )
                                    .to_vec(),
                                }
                            ))
                        )
                    )),
                )
            };
            return ::libcc2rs::Flow::Return(());
        }
        std_expected_double__ParseError_::constructor_7_1(__return, RvalueRef::bind(&mut d));
        return ::libcc2rs::Flow::Return(());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Ok(::libcc2rs::Flow::Return(__value)) => {
            return __value;
        }
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<*mut std_invalid_argument>("St16invalid_argument")
            {
                {
                    temporary!(__tmp_17: i32 = ZeroInitialization::zero_init());
                    temporary!(__tmp_16: std_unexpected_ParseError_ = ZeroInitialization::zero_init());
                    std_expected_double__ParseError_::constructor_9_2(
                        __return,
                        RvalueRef::bind(temporary!(
                            __tmp_16,
                            std_unexpected_ParseError_::constructor_4_2(
                                &raw mut __tmp_16,
                                Tag::new(),
                                RvalueRef::bind(temporary!(__tmp_17 = 0)),
                                &std::mem::transmute(*b"not a number\0")
                            )
                        )),
                    )
                };
                return;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn divide_115(__return: *mut std_expected_double__ParseError_, mut a: f64, mut b: f64) {
    if ((b) == (0_f64)) {
        {
            temporary!(__tmp_19: ParseError = ZeroInitialization::zero_init());
            temporary!(__tmp_18: std_unexpected_ParseError_ = ZeroInitialization::zero_init());
            std_expected_double__ParseError_::constructor_9_2(
                __return,
                RvalueRef::bind(temporary!(
                    __tmp_18,
                    std_unexpected_ParseError_::constructor_3_1(
                        &raw mut __tmp_18,
                        RvalueRef::bind(temporary!(
                            __tmp_19 = ParseError {
                                pos: -1_i32,
                                what: std::slice::from_raw_parts(
                                    (c"zero".as_ptr()),
                                    (0..)
                                        .take_while(|&i| *(c"zero".as_ptr()).add(i) != 0)
                                        .count()
                                        + 1
                                )
                                .to_vec(),
                            }
                        ))
                    )
                )),
            )
        };
        return;
    }
    {
        temporary!(__tmp_20: f64 = ZeroInitialization::zero_init());
        std_expected_double__ParseError_::constructor_7_1(
            __return,
            RvalueRef::bind(temporary!(__tmp_20 = ((a) / (b)))),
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
        object!(a, (std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ ), |a| make_112 ( a , 1 , ) );
        object!(b, (std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ ), |b| make_112 ( b , - 1_i32 , ) );
        {
            match (({
                {
                    ((*libcc2rs::cout_unsafe()) ).put_str(&string_bytes((&( * std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_arrow_27 ( LvalueRef::bind(&raw mut a ) , ) ) . n )));
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_21,) => {
                    (( * __tmp_21 ) ).put_str(&string_bytes((&( * ((std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_39 ( LvalueRef::bind(&raw mut b ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) )));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
        swap_109(LvalueRef::bind(&mut a), LvalueRef::bind(&mut b));
        {
            match (({
                match (({
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"| ".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                    &raw mut (*libcc2rs::cout_unsafe())
                } as *mut Stream),)
                {
                    (__tmp_23,) => {
                        (( * __tmp_23 ) ).put_str(&string_bytes((&( * std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_arrow_27 ( LvalueRef::bind(&raw mut b ) , ) ) . n )));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_22,) => {
                    (( * __tmp_22 ) ).put_str(&string_bytes((&( * ((std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_39 ( LvalueRef::bind(&raw mut a ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) )));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
        assign!(a = b);
        {
            temporary!(__tmp_24: std_unexpected_const_char_ptr_ = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_24,
                    std_unexpected_const_char_ptr_::constructor_3_2(
                        &raw mut __tmp_24,
                        &std::mem::transmute(*b"gone\0")
                    )
                );
                std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_22_const_char_ptr ( LvalueRef::bind(&raw mut b ) , RvalueRef ::bind ( & mut __tmp_24 ) , )
            })
        };
        {
            temporary!(__tmp_28: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_29: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                match (({
                    match (({
                        match (({
                            (*libcc2rs::cout_unsafe()).put_str(
                                ::std::ffi::CStr::from_ptr((c"| ".as_ptr()) as *const libc::c_char)
                                    .to_bytes(),
                            );
                            &raw mut (*libcc2rs::cout_unsafe())
                        } as *mut Stream),)
                        {
                            (__tmp_27,) => {
                                (( * __tmp_27 ) ).put_str(&string_bytes((&( ( * ((std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_29 ( LvalueRef::bind(&raw mut a ) , ) ).as_ptr() as *mut Noisy ) ) ) . n )));
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put_str(
                                ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char)
                                    .to_bytes(),
                            );
                            &raw mut (*libcc2rs::cout_unsafe())
                        }
                    } as *mut Stream),)
                    {
                        (__tmp_26,) => {
                            (( * __tmp_26 ) ).put_str(&string_bytes((&(*temporary!(__tmp_28, std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_or_44_const_char__ref_arr5arr ( LvalueRef::bind(&raw const b ) , &raw mut __tmp_28 , & std::mem::transmute(*b"none\0") , ) ) ) )));
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                } as *mut Stream),)
                {
                    (__tmp_25,) => {
                        (( * __tmp_25 ) ).put_str(&string_bytes((&(*temporary!(__tmp_29, std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_or_44_const_char__ref_arr5arr ( LvalueRef::bind(&raw const a ) , &raw mut __tmp_29 , & std::mem::transmute(*b"none\0") , ) ) ) )));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                }
            }
        };
        {
            temporary!(__tmp_31: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_30: Noisy = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_30,
                    Noisy::constructor_1(
                        &raw mut __tmp_30,
                        ParameterObject::bind(temporary!(
                            __tmp_31 = std::slice::from_raw_parts(
                                (c"fresh".as_ptr()),
                                (0..)
                                    .take_while(|&i| *(c"fresh".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        ))
                    )
                );
                std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_20_struct_Noisy ( LvalueRef::bind(&raw mut a ) , RvalueRef ::bind ( & mut __tmp_30 ) , )
            })
        };
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"| ".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        };
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
    {
        temporary!(__tmp_33: [ *const libc::c_char ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_32: CxxInitializerList<*const libc::c_char> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<*const libc::c_char> = temporary!(
            __tmp_32 = CxxInitializerList::new(
                (temporary!(
                    __tmp_33 = [
                        c"1.5".as_ptr(),
                        c"2x".as_ptr(),
                        c"zz".as_ptr(),
                        c"0".as_ptr(),
                    ]
                ) as *const *const libc::c_char),
                4
            )
        );
        let mut __begin1: *const *const libc::c_char = (*__range1).begin();
        let mut __end1: *const *const libc::c_char = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut s: *const libc::c_char = (*__begin1);
            object!(r, (std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ ), |r| { temporary!(__tmp_37: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_36: std_expected_double__ParseError_ = ZeroInitialization::zero_init());temporary!(__tmp_38: FnPtr<fn(*mut std_expected_double__ParseError_ ,f64 ,)> = ZeroInitialization::zero_init());temporary!(__tmp_35: std_expected_double__ParseError_ = ZeroInitialization::zero_init());temporary!(__tmp_39: FnPtr<fn(f64 ,) -> f64 > = ZeroInitialization::zero_init());temporary!(__tmp_34: std_expected_double__ParseError_ = ZeroInitialization::zero_init());temporary!(__tmp_40: FnPtr<fn(*mut Vec<libc::c_char> ,ParameterObject<ParseError >,)> = ZeroInitialization::zero_init());( { let __object = &mut ( * (temporary!(__tmp_34, ( { let __object = &mut ( * (temporary!(__tmp_35, ( { let __object = &mut ( * (temporary!(__tmp_36, ( { temporary!(__tmp_37 = std::slice::from_raw_parts((s ), (0..).take_while(|&i| *(s ).add(i) != 0).count() + 1).to_vec() ); number_113 ( &raw mut __tmp_36 , LvalueRef ::bind ( & mut __tmp_37 ) , ) } ) ) ) ) ; temporary!(__tmp_38 = FnPtr::<fn(*mut std_expected_double__ParseError_ ,f64 ,)>::new ( | __return: *mut std_expected_double__ParseError_ , mut d : f64 , | { unsafe { divide_115 ( __return , 3_f64 , d , ) ;
return ;
;
} } ) ); std_expected_double__ParseError_::and_then_54_class__lambda_at_expected_values_cpp_67_28_ ( RvalueRef::bind(__object) , &raw mut __tmp_35 , RvalueRef ::bind ( & mut __tmp_38 ) , ) } ) ) ) ) ; temporary!(__tmp_39 = FnPtr::<fn(f64 ,) -> f64 >::new ( | mut d : f64 , | -> f64 { unsafe { return ( ( d ) + ( 1_f64 ) ) ;
} } ) ); std_expected_double__ParseError_::transform_56_class__lambda_at_expected_values_cpp_68_29_ ( RvalueRef::bind(__object) , &raw mut __tmp_34 , RvalueRef ::bind ( & mut __tmp_39 ) , ) } ) ) ) ) ; temporary!(__tmp_40 = FnPtr::<fn(*mut Vec<libc::c_char> ,ParameterObject<ParseError >,)>::new ( | __return: *mut Vec<libc::c_char> , e : ParameterObject<ParseError > , | { unsafe { let e = (e.as_ptr() as *mut ParseError ); __return .write ( { temporary!(__tmp_41: Vec<libc::c_char> = ZeroInitialization::zero_init());{let mut __s = ({let mut __tmp2 = ((( * e ) . what ).clone()); __tmp2.pop(); __tmp2.extend_from_slice(::std::slice::from_raw_parts( (c"@" .as_ptr() ), (0..).position(|i| *(c"@" .as_ptr() ).add(i) == 0).unwrap(), )); __tmp2.push(0); __tmp2} ); __s.append_chars(((*temporary!(__tmp_41 = (( * e ) . pos ).format_into(&mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as libc::c_char).chain([0]).collect::<Vec<_>>() ) ) ).chars()); __s} } ) ;
return ;
;
} } ) ); std_expected_double__ParseError_::transform_error_57_class__lambda_at_expected_values_cpp_69_35_ ( RvalueRef::bind(__object) , r , RvalueRef ::bind ( & mut __tmp_40 ) , ) } )  });
            if std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___::to_bool ( LvalueRef::bind(&raw const r ) , ) { { { let mut __tmp_42 = { ( * ((std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_29 ( LvalueRef::bind(&raw mut r ) , ) ).as_ptr() as *mut f64 ) )  }; ((*libcc2rs::cout_unsafe()) ).put((__tmp_42 )); } ;
 {((*libcc2rs::cout_unsafe()) ).put_str(::std::ffi::CStr::from_ptr((c"\n" .as_ptr() ) as *const libc::c_char).to_bytes());} } ;
} else { { {((*libcc2rs::cout_unsafe()) ).put_str(&string_bytes((&( * ((std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_39 ( LvalueRef::bind(&raw mut r ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) )));} ;
 {((*libcc2rs::cout_unsafe()) ).put_str(::std::ffi::CStr::from_ptr((c"\n" .as_ptr() ) as *const libc::c_char).to_bytes());} } ;
}
        }
    }
    object!(fixed, (std_expected_double__int_), |fixed| {
        temporary!(__tmp_44: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_43: std_expected_double__ParseError_ = ZeroInitialization::zero_init());
        temporary!(__tmp_45: FnPtr<fn(*mut std_expected_double__int_ ,LvalueRef<Const<ParseError >>,)> = ZeroInitialization::zero_init());
        ({
            let __object = &mut (*(temporary!(
                __tmp_43,
                ({
                    temporary!(
                        __tmp_44 = std::slice::from_raw_parts(
                            (c"q".as_ptr()),
                            (0..).take_while(|&i| *(c"q".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    );
                    number_113(&raw mut __tmp_43, LvalueRef::bind(&mut __tmp_44))
                })
            )));
            temporary!(
                __tmp_45 =
                    FnPtr::<fn(*mut std_expected_double__int_, LvalueRef<Const<ParseError>>)>::new(
                        |__return: *mut std_expected_double__int_,
                         e: LvalueRef<Const<ParseError>>| {
                            unsafe {
                                let e = (e.as_ptr() as *const ParseError);
                                {
                                    temporary!(__tmp_46: f64 = ZeroInitialization::zero_init());
                                    std_expected_double__int_::constructor_7_2(
                                        __return,
                                        RvalueRef::bind(temporary!(
                                            __tmp_46 = (((*e).pos as f64) + (0.5_f64))
                                        )),
                                    )
                                };
                                return;
                            }
                        }
                    )
            );
            std_expected_double__ParseError_::or_else_55_class__lambda_at_expected_values_cpp_78_7_(
                RvalueRef::bind(__object),
                fixed,
                RvalueRef::bind(&mut __tmp_45),
            )
        })
    });
    {
        {
            let mut __tmp_47 = {
                (*((std_expected_double__int_::value_35(LvalueRef::bind(&raw mut fixed))).as_ptr()
                    as *mut f64))
            };
            (*libcc2rs::cout_unsafe()).put((__tmp_47));
        };
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        }
    };
    object!(
        p,
        (std_expected_std_unique_ptr_int__std_default_delete_int____int_),
        |p| {
            temporary!(__tmp_49: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_48: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
            std_expected_std_unique_ptr_int__std_default_delete_int____int_::constructor_7_1(
                p,
                RvalueRef::bind(temporary!(
                    __tmp_48,
                    ({
                        temporary!(__tmp_49 = 4);
                        make_unique_111(&raw mut __tmp_48, RvalueRef::bind(&mut __tmp_49))
                    })
                )),
            )
        }
    );
    object!(
        q,
        std_expected_std_unique_ptr_int__std_default_delete_int____int_::constructor_4(
            RvalueRef::bind(&mut p)
        )
    );
    {
        match (({
            {
                let mut __tmp_51 = {
                    ( * ((std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(&raw const ( * ((std_expected_std_unique_ptr_int__std_default_delete_int____int_ :: operator_deref_29 ( LvalueRef::bind(&raw mut q ) , ) ).as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__ ) ) ) , ) ).as_ptr() as *mut i32 ) )
                };
                (*libcc2rs::cout_unsafe()).put((__tmp_51));
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_50,) => {
                (( * __tmp_50 ) ).put((( ( { let _p: *const std_unique_ptr_int__std_default_delete_int__  = ((std_expected_std_unique_ptr_int__std_default_delete_int____int_::value_35 ( LvalueRef::bind(&raw mut p ) , ) ).as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__ ) ; operator_eq_110 ( LvalueRef ::bind ( _p ) , std::ptr::null_mut() , ) } ) ) ));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        }
    };
    object!(
        taken,
        std_unique_ptr_int__std_default_delete_int__::constructor_6(RvalueRef::bind(
            ((std_expected_std_unique_ptr_int__std_default_delete_int____int_::value_37(
                RvalueRef::bind(&raw mut q),
            ))
            .as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__)
        ))
    );
    {
        {
            let mut __tmp_52 = {
                (*((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                    &raw const taken,
                )))
                .as_ptr() as *mut i32))
            };
            (*libcc2rs::cout_unsafe()).put((__tmp_52));
        };
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        }
    };
    let mut v : std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ = <std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ;
    let _dtor_v = DestroyGuard::new(&raw mut v);
    {
        let mut __tmp_53 = {
            std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const v ) , )
        };
        (*libcc2rs::cout_unsafe()).put((__tmp_53));
    };
    {
        temporary!(__tmp_54: std_unexpected_const_char_ptr_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_54,
                std_unexpected_const_char_ptr_::constructor_3_2(
                    &raw mut __tmp_54,
                    &std::mem::transmute(*b"oops\0")
                )
            );
            std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_19_const_char_ptr ( LvalueRef::bind(&raw mut v ) , RvalueRef ::bind ( & mut __tmp_54 ) , )
        })
    };
    {
        temporary!(__tmp_59: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_58: std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());
        match ((match (({
            let mut __tmp_57 = {
                std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const v ) , )
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_57));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_56,) => {
                (( * __tmp_56 ) ).put_str(&string_bytes((&( * ((std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_28 ( LvalueRef::bind(&raw mut v ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) )));
                &raw mut (*__tmp_56)
            }
        } as *mut Stream),)
        {
            (__tmp_55,) => {
                (( * __tmp_55 ) ).put((( ( { let _a: *const std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___  = & v ; temporary!(__tmp_58, std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3_1(&raw mut __tmp_58, RvalueRef::bind(temporary!(__tmp_59 = std::slice::from_raw_parts((c"oops" .as_ptr() ), (0..).take_while(|&i| *(c"oops" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ) )) ); operator_eq_107 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_58 ) , ) } ) ) ));
            }
        }
    };
    std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::emplace(
        LvalueRef::bind(&raw mut v),
    );
    {
        {
            let mut __tmp_60 = {
                std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::to_bool ( LvalueRef::bind(&raw const v ) , )
            };
            (*libcc2rs::cout_unsafe()).put((__tmp_60));
        };
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        }
    };
    let mut calls: i32 = 0;
    object!(
        w,
        (std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___),
        |w| {
            temporary!(__tmp_62: FnPtr<fn(*mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ ,)> = ZeroInitialization::zero_init());
            temporary!(__tmp_61: std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());
            temporary!(__tmp_64: FnPtr<fn(i32 ,)> = ZeroInitialization::zero_init());
            ({
                let __object = &mut (*(temporary!(
                    __tmp_61,
                    ({
                        temporary!(__tmp_62 = lambda! ( { let calls : *mut i32 = & mut calls ;
} , | __return: *mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ , | { ( * calls ) .prefix_inc() ;
{ temporary!(__tmp_63: i32 = ZeroInitialization::zero_init());std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_7_2(__return, RvalueRef::bind(temporary!(__tmp_63 = 9 ) )) } ;
return ;
;
} ) );
                        std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::and_then_33_class__lambda_at_expected_values_cpp_95_23_ ( LvalueRef::bind(&raw mut v ) , &raw mut __tmp_61 , RvalueRef ::bind ( & mut __tmp_62 ) , )
                    })
                )));
                temporary!(
                    __tmp_64 = lambda!(
                        {
                            let calls: *mut i32 = &mut calls;
                        },
                        |mut x: i32| {
                            (*calls) += x;
                        }
                    )
                );
                std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::transform_56_class__lambda_at_expected_values_cpp_98_26_ ( RvalueRef::bind(__object) , w , RvalueRef ::bind ( & mut __tmp_64 ) , )
            })
        }
    );
    {
        {
            {
                let mut __tmp_65 = {
                    std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const w ) , )
                };
                (*libcc2rs::cout_unsafe()).put((__tmp_65));
            };
            {
                (*libcc2rs::cout_unsafe()).put((calls));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        }
    };
    object!(
        widened,
        (std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___),
        |widened| {
            temporary!(__tmp_67: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_66: std_expected_int__const_char_ptr_ = ZeroInitialization::zero_init());
            std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_6_1(widened, RvalueRef::bind(temporary!(__tmp_66, std_expected_int__const_char_ptr_::constructor_7_1(&raw mut __tmp_66, RvalueRef::bind(temporary!(__tmp_67 = 5 ) )) ) ))
        }
    );
    object!(
        widened2,
        (std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___),
        |widened2| {
            temporary!(__tmp_68: std_expected_int__const_char_ptr_ = ZeroInitialization::zero_init());
            std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_6_1(widened2, RvalueRef::bind(temporary!(__tmp_68, std_expected_int__const_char_ptr_::constructor_12_2(&raw mut __tmp_68, (*libcc2rs::LazyStatic::get(&raw mut unexpect_38)) , & std::mem::transmute(*b"e\0") ) ) ))
        }
    );
    {
        temporary!(__tmp_73: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_75: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_74: std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());
        temporary!(__tmp_76: i64 = ZeroInitialization::zero_init());
        {
            match ((match ((match (({
                let mut __tmp_72 = {
                    ({
                        let _a: *const std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  = & widened ;
                        temporary!(__tmp_73 = 5_i64);
                        operator_eq_106(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_73))
                    })
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_72));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_71,) => {
                    (( * __tmp_71 ) ).put((( ( { let _a: *const std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  = & widened ; operator_eq_105 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & widened2 ) , ) } ) ) ));
                    &raw mut (*__tmp_71)
                }
            } as *mut Stream),)
            {
                (__tmp_70,) => {
                    (( * __tmp_70 ) ).put((( ( { let _a: *const std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  = & widened2 ; temporary!(__tmp_74, std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3_1(&raw mut __tmp_74, RvalueRef::bind(temporary!(__tmp_75 = std::slice::from_raw_parts((c"e" .as_ptr() ), (0..).take_while(|&i| *(c"e" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ) )) ); operator_eq_108 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_74 ) , ) } ) ) ));
                    &raw mut (*__tmp_70)
                }
            } as *mut Stream),)
            {
                (__tmp_69,) => {
                    (( * __tmp_69 ) ).put((( ! ( ( { let _a: *const std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  = & widened ; temporary!(__tmp_76 = 6_i64 ); operator_eq_106 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_76 ) , ) } ) ) ) ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        }
    };
    match ::libcc2rs::catch::<()>(&["St19bad_expected_accessI10ParseErrorE"], || unsafe {
        {
            temporary!(__tmp_78: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_77: std_expected_double__ParseError_ = ZeroInitialization::zero_init());
            std_expected_double__ParseError_::value_37(RvalueRef::bind(
                &mut (*(temporary!(
                    __tmp_77,
                    ({
                        temporary!(
                            __tmp_78 = std::slice::from_raw_parts(
                                (c"w".as_ptr()),
                                (0..).take_while(|&i| *(c"w".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec()
                        );
                        number_113(&raw mut __tmp_77, LvalueRef::bind(&mut __tmp_78))
                    })
                ))),
            ))
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_bad_expected_access_ParseError_>(
                "St19bad_expected_accessI10ParseErrorE",
            ) {
                let e: *const std_bad_expected_access_ParseError_ = __thrown;
                {
                    match (({
                        {
                            (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                                (&(*((std_bad_expected_access_ParseError_::error_3(
                                    LvalueRef::bind(&raw const (*e)),
                                ))
                                .as_ptr()
                                    as *const ParseError))
                                    .what),
                            ));
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put_str(
                                ::std::ffi::CStr::from_ptr((c"|".as_ptr()) as *const libc::c_char)
                                    .to_bytes(),
                            );
                            &raw mut (*libcc2rs::cout_unsafe())
                        }
                    } as *mut Stream),)
                    {
                        (__tmp_79,) => {
                            (*__tmp_79).put_str(
                                ::std::ffi::CStr::from_ptr(
                                    (std_bad_expected_access_void_::what_virtual(LvalueRef::bind(
                                        &raw const (*e).__base,
                                    ))) as *const libc::c_char,
                                )
                                .to_bytes(),
                            );
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char)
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
    match ::libcc2rs::catch::<()>(&["St19bad_expected_accessIvE"], || unsafe {
        {
            temporary!(__tmp_81: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_80: std_expected_void__int_ = ZeroInitialization::zero_init());
            std_expected_void__int_::value_26(RvalueRef::bind(
                &mut (*(temporary!(
                    __tmp_80,
                    std_expected_void__int_::constructor_10_1(
                        &raw mut __tmp_80,
                        (*libcc2rs::LazyStatic::get(&raw mut unexpect_38)),
                        RvalueRef::bind(temporary!(__tmp_81 = 3))
                    )
                ))),
            ))
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<*mut std_bad_expected_access_void_>("St19bad_expected_accessIvE")
            {
                let e: *const std_bad_expected_access_void_ = __thrown;
                {
                    {
                        let mut __tmp_82 = {
                            std_bad_expected_access_void_::what_virtual(LvalueRef::bind(
                                &raw const (*e),
                            ))
                        };
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((__tmp_82) as *const libc::c_char)
                                .to_bytes(),
                        );
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char)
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
    object!(
        list,
        (std_expected_std_vector_int__std_allocator_int____int_),
        |list| {
            temporary!(__tmp_84: [ i32 ; 3] = ZeroInitialization::zero_init());
            temporary!(__tmp_83: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            std_expected_std_vector_int__std_allocator_int____int_::constructor_11_1(
                list,
                Tag::new(),
                ParameterObject::bind(temporary!(
                    __tmp_83 = CxxInitializerList::new(
                        (temporary!(__tmp_84 = [1, 2, 3,]) as *const i32),
                        3
                    )
                )),
            )
        }
    );
    {
        temporary!(__tmp_88: CxxVector<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_87: CxxVector<i32> = ZeroInitialization::zero_init());
        {
            match (({
                {
                    let mut __tmp_86 = {
                        ( ( (( * ( std_expected_std_vector_int__std_allocator_int____int_ :: operator_arrow_27 ( LvalueRef::bind(&raw mut list ) , ) ) .cast_const() ) ).size() ) as u64 )
                    };
                    (*libcc2rs::cout_unsafe()).put((__tmp_86));
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_85,) => {
                    (( * __tmp_85 ) ).put(((*((*temporary!(__tmp_87, ( { temporary!(__tmp_88, Constructor::construct((&raw mut __tmp_88), ()) ); std_expected_std_vector_int__std_allocator_int____int_::value_or_42_class_std_vector_int_ ( LvalueRef::bind(&raw const list ) , &raw mut __tmp_87 , RvalueRef ::bind ( & mut __tmp_88 ) , ) } ) ) ) ).back()) ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        }
    };
    object!(flag, (std_expected_bool__int_), |flag| {
        temporary!(__tmp_89: bool = ZeroInitialization::zero_init());
        std_expected_bool__int_::constructor_7_1(
            flag,
            RvalueRef::bind(temporary!(__tmp_89 = false)),
        )
    });
    {
        match (({
            let mut __tmp_91 =
                { std_expected_bool__int_::has_value(LvalueRef::bind(&raw const flag)) };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_91));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_90,) => {
                (*__tmp_90).put(
                    (*((std_expected_bool__int_::operator_deref_29(LvalueRef::bind(&raw mut flag)))
                        .as_ptr() as *mut bool)),
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        }
    };
    0
}
pub unsafe fn throwing___throw_invalid_argument_116(mut what: *const libc::c_char) {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_invalid_argument =
                Box::leak(Box::new(<std_invalid_argument>::zero_init()));
            std_invalid_argument::constructor_2(__p, what);
            __p
        },
        "std::invalid_argument",
        [
            ("St16invalid_argument", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new((base_ptr!(__p, __base) as *mut std_logic_error))
            }),
            ("St9exception", |__p| {
                Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
            }),
        ],
    );
}
pub unsafe fn throwing___throw_out_of_range_117(mut what: *const libc::c_char) {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_out_of_range = Box::leak(Box::new(<std_out_of_range>::zero_init()));
            std_out_of_range::constructor_2(__p, what);
            __p
        },
        "std::out_of_range",
        [
            ("St12out_of_range", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new((base_ptr!(__p, __base) as *mut std_logic_error))
            }),
            ("St9exception", |__p| {
                Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
            }),
        ],
    );
}
pub unsafe fn stod_114(string: LvalueRef<Const<Vec<libc::c_char>>>, mut end: *mut usize) -> f64 {
    let string = (string.as_ptr() as *const Vec<libc::c_char>);
    let mut begin: *const libc::c_char = (*string).as_ptr();
    let mut after: *mut libc::c_char = std::ptr::null_mut();
    let mut saved: i32 = (*libcc2rs::cpp2rust_errno_unsafe());
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
    let mut value: f64 = libc::strtod((begin), (&mut after as *mut *mut libc::c_char));
    if (((after).cast_const()) == (begin)) {
        throwing___throw_invalid_argument_116(c"stod".as_ptr());
    }
    if ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ERANGE)) {
        throwing___throw_out_of_range_117(c"stod".as_ptr());
    }
    (*libcc2rs::cpp2rust_errno_unsafe()) = saved;
    if !((end).is_null()) {
        (*end) = ((((after as usize).wrapping_sub(begin as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
            as usize);
    }
    return value;
}
impl Constructor<(RvalueRef<Self>,)> for Noisy {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Noisy::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl MoveAssignable
    for std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_expected_bool__int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_expected_bool__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_expected_bool__int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_expected_bool__int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_expected_double__ParseError_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_expected_double__ParseError_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_expected_double__ParseError_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_expected_double__ParseError_::move_assign is never defined")
    }
}
impl CopyAssignable for std_expected_double__int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_expected_double__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_expected_double__int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_expected_double__int_::move_assign is never defined")
    }
}
impl CopyAssignable
    for std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_expected_int__const_char_ptr_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_expected_int__const_char_ptr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_expected_int__const_char_ptr_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_expected_int__const_char_ptr_::move_assign is never defined")
    }
}
impl CopyAssignable
    for std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_expected_std_unique_ptr_int__std_default_delete_int____int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_std_unique_ptr_int__std_default_delete_int____int_::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_expected_std_vector_int__std_allocator_int____int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_std_vector_int__std_allocator_int____int_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_expected_std_vector_int__std_allocator_int____int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_std_vector_int__std_allocator_int____int_::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_expected_void__int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_expected_void__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_expected_void__int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_expected_void__int_::move_assign is never defined")
    }
}
impl CopyAssignable
    for std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut copies__6);
    libcc2rs::LazyStatic::get(&raw mut moves__9);
    libcc2rs::LazyStatic::get(&raw mut copy_assigns__12);
    libcc2rs::LazyStatic::get(&raw mut move_assigns__17);
    libcc2rs::LazyStatic::get(&raw mut copies__24);
    libcc2rs::LazyStatic::get(&raw mut moves__27);
    libcc2rs::LazyStatic::get(&raw mut copy_assigns__30);
    libcc2rs::LazyStatic::get(&raw mut move_assigns__35);
    libcc2rs::LazyStatic::get(&raw mut copies__39);
    libcc2rs::LazyStatic::get(&raw mut moves__40);
    libcc2rs::LazyStatic::get(&raw mut copy_assigns__41);
    libcc2rs::LazyStatic::get(&raw mut move_assigns__42);
    libcc2rs::LazyStatic::get(&raw mut copies__43);
    libcc2rs::LazyStatic::get(&raw mut moves__45);
    libcc2rs::LazyStatic::get(&raw mut copy_assigns__47);
    libcc2rs::LazyStatic::get(&raw mut move_assigns__50);
    libcc2rs::LazyStatic::get(&raw mut copies__52);
    libcc2rs::LazyStatic::get(&raw mut moves__54);
    libcc2rs::LazyStatic::get(&raw mut copy_assigns__56);
    libcc2rs::LazyStatic::get(&raw mut move_assigns__59);
    libcc2rs::LazyStatic::get(&raw mut copy_assigns__61);
    libcc2rs::LazyStatic::get(&raw mut move_assigns__62);
    libcc2rs::LazyStatic::get(&raw mut copies__63);
    libcc2rs::LazyStatic::get(&raw mut moves__64);
    libcc2rs::LazyStatic::get(&raw mut copy_assigns__65);
    libcc2rs::LazyStatic::get(&raw mut move_assigns__66);
    libcc2rs::LazyStatic::get(&raw mut copies__67);
    libcc2rs::LazyStatic::get(&raw mut moves__69);
    libcc2rs::LazyStatic::get(&raw mut copy_assigns__71);
    libcc2rs::LazyStatic::get(&raw mut move_assigns__74);
    libcc2rs::LazyStatic::get(&raw mut copies__76);
    libcc2rs::LazyStatic::get(&raw mut moves__78);
    libcc2rs::LazyStatic::get(&raw mut copy_assigns__80);
    libcc2rs::LazyStatic::get(&raw mut move_assigns__83);
    libcc2rs::LazyStatic::get(&raw mut copy_assigns__85);
    libcc2rs::LazyStatic::get(&raw mut move_assigns__86);
    libcc2rs::LazyStatic::get(&raw mut copies__87);
    libcc2rs::LazyStatic::get(&raw mut moves__89);
    libcc2rs::LazyStatic::get(&raw mut copy_assigns__91);
    libcc2rs::LazyStatic::get(&raw mut move_assigns__94);
    libcc2rs::LazyStatic::get(&raw mut copies__96);
    libcc2rs::LazyStatic::get(&raw mut moves__98);
    libcc2rs::LazyStatic::get(&raw mut copy_assigns__100);
    libcc2rs::LazyStatic::get(&raw mut move_assigns__103);
    libcc2rs::LazyStatic::get(&raw mut unexpect_38);
}
