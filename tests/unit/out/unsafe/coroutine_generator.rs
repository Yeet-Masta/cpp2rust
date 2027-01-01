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
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_alloc {
    pub __base: std_exception,
}
impl std_bad_alloc {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_alloc>(c"St9bad_alloc"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_alloc::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_alloc,
                __base
            ) as *const std_bad_alloc))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_alloc>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_alloc,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_alloc {
    unsafe fn delete_virtual(__p: *mut std_bad_alloc) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_alloc {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_alloc>) {
        let __p = this.as_ptr() as *mut std_bad_alloc;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_alloc {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_alloc;
        return c"std::bad_alloc".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_alloc>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_alloc;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_alloc>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_alloc;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
}
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_coroutine_handle_void_ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_void_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: *mut ::libc::c_void) {
        (&raw mut (*this).address_).write(std::ptr::null_mut());
    }
    pub unsafe fn operator_assign_3(
        this: LvalueRef<Self>,
        mut _a0: *mut ::libc::c_void,
    ) -> LvalueRef<std_coroutine_handle_void_> {
        let this = this.as_ptr() as *mut std_coroutine_handle_void_;
        (*this).address_ = std::ptr::null_mut();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn address(this: LvalueRef<Const<Self>>) -> *mut ::libc::c_void {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        return (*this).address_;
    }
    pub unsafe fn from_address(mut address: *mut ::libc::c_void) -> std_coroutine_handle_void_ {
        let mut result: std_coroutine_handle_void_ = <std_coroutine_handle_void_>::default();
        result.address_ = address;
        return result;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        return !(((*this).address_).is_null());
    }
    pub unsafe fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        return libcc2rs::coroutine::done((*this).address_);
    }
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        libcc2rs::coroutine::resume((*this).address_);
    }
    pub unsafe fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        libcc2rs::coroutine::resume((*this).address_);
    }
    pub unsafe fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        libcc2rs::coroutine::destroy((*this).address_);
    }
}
impl Default for std_coroutine_handle_void_ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_void_ {
                address_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_coroutine_handle_Gen_promise_type_ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_Gen_promise_type_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn from_promise(
        promise: LvalueRef<Gen_promise_type>,
    ) -> std_coroutine_handle_Gen_promise_type_ {
        let promise = promise.as_ptr() as *mut Gen_promise_type;
        return std_coroutine_handle_Gen_promise_type_::from_address(
            <*mut ::libc::c_void as libcc2rs::coroutine::Handle>::from_promise(
                (promise) as *mut ::libc::c_void,
            ),
        );
    }
    pub unsafe fn operator_assign_4(
        this: LvalueRef<Self>,
        mut _a0: *mut ::libc::c_void,
    ) -> LvalueRef<std_coroutine_handle_Gen_promise_type_> {
        let this = this.as_ptr() as *mut std_coroutine_handle_Gen_promise_type_;
        (*this).address_ = std::ptr::null_mut();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn from_address(
        mut address: *mut ::libc::c_void,
    ) -> std_coroutine_handle_Gen_promise_type_ {
        let mut result: std_coroutine_handle_Gen_promise_type_ =
            <std_coroutine_handle_Gen_promise_type_>::default();
        result.address_ = address;
        return result;
    }
    pub unsafe fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_ptr() as *const std_coroutine_handle_Gen_promise_type_;
        return std_coroutine_handle_void_::from_address((*this).address_);
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_coroutine_handle_Gen_promise_type_;
        return !(((*this).address_).is_null());
    }
    pub unsafe fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_coroutine_handle_Gen_promise_type_;
        return libcc2rs::coroutine::done((*this).address_);
    }
    pub unsafe fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_Gen_promise_type_;
        libcc2rs::coroutine::resume((*this).address_);
    }
    pub unsafe fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_Gen_promise_type_;
        libcc2rs::coroutine::destroy((*this).address_);
    }
    pub unsafe fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<Gen_promise_type> {
        let this = this.as_ptr() as *const std_coroutine_handle_Gen_promise_type_;
        return LvalueRef::bind(
            &mut (*((libcc2rs::coroutine::promise((*this).address_)) as *mut Gen_promise_type)),
        );
    }
}
impl Default for std_coroutine_handle_Gen_promise_type_ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_Gen_promise_type_ {
                address_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_suspend_always {
    __empty: EmptyObject,
}
impl std_suspend_always {
    pub unsafe fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_suspend_always;
        return false;
    }
    pub unsafe fn await_suspend(this: LvalueRef<Const<Self>>, mut _a0: std_coroutine_handle_void_) {
        let this = this.as_ptr() as *const std_suspend_always;
    }
    pub unsafe fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_suspend_always;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Gen_promise_type {
    pub v: i32,
}
impl Gen_promise_type {
    pub unsafe fn get_return_object(this: LvalueRef<Self>, __return: *mut Gen) {
        let this = this.as_ptr() as *mut Gen_promise_type;
        Gen::constructor_1(
            __return,
            std_coroutine_handle_Gen_promise_type_::from_promise(LvalueRef::bind(&mut (*this))),
        );
        return;
    }
    pub unsafe fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_ptr() as *mut Gen_promise_type;
        return <std_suspend_always>::default();
    }
    pub unsafe fn final_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_ptr() as *mut Gen_promise_type;
        return <std_suspend_always>::default();
    }
    pub unsafe fn yield_value(this: LvalueRef<Self>, mut x: i32) -> std_suspend_always {
        let this = this.as_ptr() as *mut Gen_promise_type;
        (*this).v = x;
        return <std_suspend_always>::default();
    }
    pub unsafe fn return_void(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Gen_promise_type;
    }
    pub unsafe fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Gen_promise_type;
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct Gen {
    pub h: std_coroutine_handle_Gen_promise_type_,
}
impl Gen {
    pub unsafe fn constructor_1(this: *mut Self, mut h: std_coroutine_handle_Gen_promise_type_) {
        (&raw mut (*this).h).write(h);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: RvalueRef<Gen>) {
        let o = o.as_ptr() as *mut Gen;
        (&raw mut (*this).h).write({
            temporary!(__tmp_0: *mut ::libc::c_void = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_0 = std::ptr::null_mut());
                exchange_1(LvalueRef::bind(&mut (*o).h), RvalueRef::bind(&mut __tmp_0))
            }
        });
    }
    pub unsafe fn next(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut Gen;
        std_coroutine_handle_Gen_promise_type_::resume(LvalueRef::bind(&raw const (*this).h));
        return !(std_coroutine_handle_Gen_promise_type_::done(LvalueRef::bind(
            &raw const (*this).h,
        )));
    }
}
impl Destructible for Gen {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Gen;
        if std_coroutine_handle_Gen_promise_type_::to_bool(LvalueRef::bind(&raw const (*this).h)) {
            std_coroutine_handle_Gen_promise_type_::destroy(LvalueRef::bind(&raw const (*this).h));
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct T {
    pub n: *const libc::c_char,
}
impl T {
    pub unsafe fn constructor_1(this: *mut Self, mut n: *const libc::c_char) {
        (&raw mut (*this).n).write(n);
        libc::printf(c"+%s ".as_ptr() as *const libc::c_char, n);
    }
}
impl Destructible for T {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut T;
        libc::printf(c"-%s ".as_ptr() as *const libc::c_char, (*this).n);
    }
}
pub unsafe fn g_2(__return: *mut Gen, mut n: i32) {
    let __promise = Box::leak(Box::new(Gen_promise_type { v: n })) as *mut Gen_promise_type;
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    Gen_promise_type::get_return_object(LvalueRef::bind(&raw mut (*__promise)), __return);
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
                let _ = &n;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    move || unsafe {
                        {
                            let __p = __promise;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_1: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_0: *mut std_suspend_always = temporary!(
                            __tmp_1 = Gen_promise_type::initial_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_0),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_2: std_coroutine_handle_Gen_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_0 ) ) , std_coroutine_handle_Gen_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_2 = std_coroutine_handle_Gen_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(&raw const (*__awaiter_0)))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { object!(t, T::constructor_1(c"t" .as_ptr() )); ;
;
{ let mut i : i32 = 0 ;
;
;
'loop_: while   ( i ) < ( n )   { 'for_body: { { temporary!(__tmp_3: std_suspend_always = ZeroInitialization::zero_init());{ let __awaiter_1: *mut std_suspend_always  = temporary!(__tmp_3 = Gen_promise_type::yield_value ( LvalueRef::bind(&raw mut ( * __promise ) ) , i , ) ) ;if !(std_suspend_always::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_1 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_4: std_coroutine_handle_Gen_promise_type_ = ZeroInitialization::zero_init());std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_1 ) ) , std_coroutine_handle_Gen_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_4 = std_coroutine_handle_Gen_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_suspend_always::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_1 ) ) , ) } } ;
} i .postfix_inc() ;
} } } Gen_promise_type::return_void ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        Gen_promise_type::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise),
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_5: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_2: *mut std_suspend_always = temporary!(
                            __tmp_5 = Gen_promise_type::final_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_2),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_6: std_coroutine_handle_Gen_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_2 ) ) , std_coroutine_handle_Gen_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_6 = std_coroutine_handle_Gen_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(&raw const (*__awaiter_2)))
                    }
                };
            }
        }
    });
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        object!(x, Gen, |x| g_2(x, 3,));
        'loop_: while Gen::next(LvalueRef::bind(&raw mut x)) {
            libc::printf(
                c"%d ".as_ptr() as *const libc::c_char,
                (*((std_coroutine_handle_Gen_promise_type_::promise(LvalueRef::bind(
                    &raw const x.h,
                )))
                .as_ptr() as *mut Gen_promise_type))
                    .v,
            );
        }
        libc::printf(c"\n".as_ptr() as *const libc::c_char);
    }
    {
        object!(x, Gen, |x| g_2(x, 3,));
        Gen::next(LvalueRef::bind(&raw mut x));
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    0
}
pub unsafe fn exchange_1(
    object: LvalueRef<std_coroutine_handle_Gen_promise_type_>,
    value: RvalueRef<*mut ::libc::c_void>,
) -> std_coroutine_handle_Gen_promise_type_ {
    let object = object.as_ptr() as *mut std_coroutine_handle_Gen_promise_type_;
    let value = value.as_ptr() as *mut *mut ::libc::c_void;
    let mut old: std_coroutine_handle_Gen_promise_type_ = *object;
    std_coroutine_handle_Gen_promise_type_::operator_assign_4(
        LvalueRef::bind(&raw mut (*object)),
        std::ptr::null_mut::<::libc::c_void>(),
    );
    return old;
}
pub unsafe fn current_new_handler_3() -> LvalueRef<Option<unsafe fn()>> {
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut handler_4)));
}
pub unsafe fn get_new_handler_5() -> Option<unsafe fn()> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return *((current_new_handler_3()).as_ptr() as *mut Option<unsafe fn()>);
}
static mut handler_4: std::cell::LazyCell<Option<unsafe fn()>> =
    std::cell::LazyCell::new(|| unsafe { None });
pub unsafe fn throwing___throw_bad_alloc_6() {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_bad_alloc = Box::leak(Box::new(<std_bad_alloc>::zero_init()));
            std_bad_alloc::constructor_1(__p);
            __p
        },
        "std::bad_alloc",
        [
            ("St9bad_alloc", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn throwing_operator_New_7(mut size: usize) -> *mut ::libc::c_void {
    'loop_: while true {
        let mut p: *mut ::libc::c_void = if ((size) >> (47)) == (0_usize) {
            c_malloc(if (size) != (0_usize) { size } else { 1_usize })
        } else {
            std::ptr::null_mut()
        };
        if !((p).is_null()) {
            return p;
        }
        let mut handler: Option<unsafe fn()> = get_new_handler_5();
        if (handler).is_none() {
            throwing___throw_bad_alloc_6();
        }
        (handler).unwrap()();
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
