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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_A_ {
    __empty: u8,
}
impl std_default_delete_A_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut A) {
        let this = (this.as_ptr() as *const std_default_delete_A_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(((::std::mem::size_of::<A>()) > (0_usize)), "sizeof(T) > 0");;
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
pub struct std___unique_ptr_data_A_ptr__std_default_delete_A___true_ {
    pub pointer_: *mut A,
}
impl std___unique_ptr_data_A_ptr__std_default_delete_A___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut A) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __get(this: LvalueRef<Const<Self>>) -> LvalueRef<std_default_delete_A_> {
        let this =
            (this.as_ptr() as *const std___unique_ptr_data_A_ptr__std_default_delete_A___true_);
        return LvalueRef::bind(&mut (*libcc2rs::LazyStatic::get(&raw mut deleter_0)));
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut A) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_A_ptr__std_default_delete_A___true_);
        let mut deleter: std_default_delete_A_ = <std_default_delete_A_>::default();
        std_default_delete_A_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_A__std_default_delete_A__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut A) {
        std___unique_ptr_data_A_ptr__std_default_delete_A___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_A__std_default_delete_A__ {
    data_: std___unique_ptr_data_A_ptr__std_default_delete_A___true_,
}
impl std_unique_ptr_A__std_default_delete_A__ {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut A {
        let this = (this.as_ptr() as *const std_unique_ptr_A__std_default_delete_A__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn get_deleter_17(this: LvalueRef<Self>) -> LvalueRef<std_default_delete_A_> {
        let this = (this.as_ptr() as *mut std_unique_ptr_A__std_default_delete_A__);
        return LvalueRef::bind(
            ((std___unique_ptr_data_A_ptr__std_default_delete_A___true_::__get(LvalueRef::bind(
                &raw const (*this).data_,
            )))
            .as_ptr() as *mut std_default_delete_A_),
        );
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut A {
        let this = (this.as_ptr() as *mut std_unique_ptr_A__std_default_delete_A__);
        let mut p: *mut A = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_A__std_default_delete_A__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_A__std_default_delete_A__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut A = (*this).data_.pointer_;
                std___unique_ptr_data_A_ptr__std_default_delete_A___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_1(
    __return: *mut std_unique_ptr_A__std_default_delete_A__,
    args: RvalueRef<i32>,
) {
    let args = (args.as_ptr() as *mut i32);
    std_unique_ptr_A__std_default_delete_A__::constructor_3_1(__return, {
        let __p: *mut A = Box::leak(Box::new(<A>::zero_init()));
        A::constructor_1(__p, (*args));
        __p
    });
    return;
}
static mut deleter_0: libcc2rs::LazyStatic<std_default_delete_A_> =
    libcc2rs::LazyStatic::new(|| unsafe { <std_default_delete_A_>::default() });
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
impl std_shared_ptr_Node_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Node) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_Node_::__new_block_39_struct_Node(
            p, FalseType,
        ));
        std_shared_ptr_Node_::__share_this_43_struct_Node(LvalueRef::bind(this), p);
    }
}
impl std_shared_ptr_Node_ {
    pub unsafe fn constructor_13_2(this: *mut Self, other: LvalueRef<Const<std_weak_ptr_Node_>>) {
        let other = (other.as_ptr() as *const std_weak_ptr_Node_);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        if std_weak_ptr_Node_::expired(LvalueRef::bind(&raw const (*other))) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_bad_weak_ptr =
                        Box::leak(Box::new(<std_bad_weak_ptr>::zero_init()));
                    std_bad_weak_ptr::constructor_1(__p);
                    __p
                },
                "bad_weak_ptr",
                [
                    ("St12bad_weak_ptr", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_exception))
                    }),
                ],
            );
        }
        std___control_block::acquire((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_Node_ {
    pointer_: *mut Node,
    block_: *mut std___control_block,
}
impl std_shared_ptr_Node_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: *mut ::libc::c_void) {
        (&raw mut (*this).pointer_).write(std::ptr::null_mut());
        (&raw mut (*this).block_).write(std::ptr::null_mut());
    }
    pub unsafe fn constructor_9(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_Node_>>) {
        let other = (other.as_ptr() as *const std_shared_ptr_Node_);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_11(this: *mut Self, other: RvalueRef<std_shared_ptr_Node_>) {
        let other = (other.as_ptr() as *mut std_shared_ptr_Node_);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_Node_>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_Node_);
        let other = (other.as_ptr() as *mut std_shared_ptr_Node_);
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Node {
        let this = (this.as_ptr() as *const std_shared_ptr_Node_);
        return (*this).pointer_;
    }
    pub unsafe fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const std_shared_ptr_Node_);
        return if ((*this).block_).is_null() {
            0_i64
        } else {
            (*(*this).block_).uses
        };
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_shared_ptr_Node_);
        return !(((*this).pointer_).is_null());
    }
    unsafe fn __new_block_39_struct_Node(
        mut p: *mut Node,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Node>()) > (0_usize)),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(
                (base_ptr!(
                    {
                        let __p: *mut std___pointer_block_Node_ =
                            Box::leak(Box::new(<std___pointer_block_Node_>::zero_init()));
                        std___pointer_block_Node_::constructor_1(__p, p);
                        __p
                    },
                    __base
                ) as *mut std___control_block),
            );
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
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_42_struct_Node_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut Node,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_Node_);
    }
    unsafe fn __share_this_43_struct_Node(this: LvalueRef<Self>, mut p: *mut Node) {
        let this = (this.as_ptr() as *mut std_shared_ptr_Node_);
        std_shared_ptr_Node_::__share_42_struct_Node_struct_std_integral_constant__Bool__false_(
            LvalueRef::bind(this),
            p,
            FalseType,
            0_i64,
        );
    }
}
impl Destructible for std_shared_ptr_Node_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_Node_);
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_Node_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_Node_>>,
    ) -> LvalueRef<std_shared_ptr_Node_> {
        let this = (this.as_ptr() as *mut std_shared_ptr_Node_);
        let other = (other.as_ptr() as *const std_shared_ptr_Node_);
        {
            temporary!(__tmp_0: std_shared_ptr_Node_ = ZeroInitialization::zero_init());
            std_shared_ptr_Node_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_0,
                        std_shared_ptr_Node_::constructor_9(
                            &raw mut __tmp_0,
                            LvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_shared_ptr_Node_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_Node_>,
    ) -> LvalueRef<std_shared_ptr_Node_> {
        let this = (this.as_ptr() as *mut std_shared_ptr_Node_);
        let other = (other.as_ptr() as *mut std_shared_ptr_Node_);
        {
            temporary!(__tmp_1: std_shared_ptr_Node_ = ZeroInitialization::zero_init());
            std_shared_ptr_Node_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_1,
                        std_shared_ptr_Node_::constructor_11(
                            &raw mut __tmp_1,
                            RvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_shared_ptr_Node_ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_Node_ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_shared_ptr_A_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut A) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_A_::__new_block_39_struct_A(p, FalseType));
        std_shared_ptr_A_::__share_this_43_struct_A(LvalueRef::bind(this), p);
    }
}
impl std_shared_ptr_A_ {
    pub unsafe fn constructor_15_2(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_A__std_default_delete_A__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_A__std_default_delete_A__);
        (&raw mut (*this).pointer_).write(std::ptr::null_mut());
        (&raw mut (*this).block_).write(std::ptr::null_mut());
        if !((std_unique_ptr_A__std_default_delete_A__::get(LvalueRef::bind(&raw const (*other))))
            .is_null())
        {
            let mut copy: std_default_delete_A_ =
                (*((std_unique_ptr_A__std_default_delete_A__::get_deleter_17(LvalueRef::bind(
                    &raw mut (*other),
                )))
                .as_ptr() as *mut std_default_delete_A_));
            (*this).block_ = (base_ptr!(
                {
                    let __p: *mut std___deleter_block_A_ptr__std_default_delete_A__ = Box::leak(
                        Box::new(<std___deleter_block_A_ptr__std_default_delete_A__>::zero_init()),
                    );
                    std___deleter_block_A_ptr__std_default_delete_A__::constructor_1(
                        __p,
                        std_unique_ptr_A__std_default_delete_A__::get(LvalueRef::bind(
                            &raw const (*other),
                        )),
                        LvalueRef::bind(&mut copy),
                    );
                    __p
                },
                __base
            ) as *mut std___control_block);
            (*this).pointer_ =
                std_unique_ptr_A__std_default_delete_A__::get(LvalueRef::bind(&raw const (*other)));
            std_shared_ptr_A_::__share_this_43_struct_A(
                LvalueRef::bind(this),
                std_unique_ptr_A__std_default_delete_A__::release(LvalueRef::bind(
                    &raw mut (*other),
                )),
            );
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_A_ {
    pointer_: *mut A,
    block_: *mut std___control_block,
}
impl std_shared_ptr_A_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_9(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_A_>>) {
        let other = (other.as_ptr() as *const std_shared_ptr_A_);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_11(this: *mut Self, other: RvalueRef<std_shared_ptr_A_>) {
        let other = (other.as_ptr() as *mut std_shared_ptr_A_);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_A_>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_A_);
        let other = (other.as_ptr() as *mut std_shared_ptr_A_);
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_A_);
        {
            temporary!(__tmp_2: std_shared_ptr_A_ = ZeroInitialization::zero_init());
            std_shared_ptr_A_::swap(
                LvalueRef::bind(&mut (*(temporary!(__tmp_2 = <std_shared_ptr_A_>::default())))),
                LvalueRef::bind(&mut (*this)),
            )
        };
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut A {
        let this = (this.as_ptr() as *const std_shared_ptr_A_);
        return (*this).pointer_;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<A> {
        let this = (this.as_ptr() as *const std_shared_ptr_A_);
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut A {
        let this = (this.as_ptr() as *const std_shared_ptr_A_);
        return (*this).pointer_;
    }
    pub unsafe fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const std_shared_ptr_A_);
        return if ((*this).block_).is_null() {
            0_i64
        } else {
            (*(*this).block_).uses
        };
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_shared_ptr_A_);
        return !(((*this).pointer_).is_null());
    }
    pub unsafe fn reset_25_struct_A_void(this: LvalueRef<Self>, mut p: *mut A) {
        let this = (this.as_ptr() as *mut std_shared_ptr_A_);
        {
            temporary!(__tmp_3: std_shared_ptr_A_ = ZeroInitialization::zero_init());
            std_shared_ptr_A_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_3,
                        std_shared_ptr_A_::constructor_3_1(&raw mut __tmp_3, p)
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
    }
    unsafe fn __new_block_39_struct_A(
        mut p: *mut A,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(((::std::mem::size_of::<A>()) > (0_usize)), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(
                (base_ptr!(
                    {
                        let __p: *mut std___pointer_block_A_ =
                            Box::leak(Box::new(<std___pointer_block_A_>::zero_init()));
                        std___pointer_block_A_::constructor_1(__p, p);
                        __p
                    },
                    __base
                ) as *mut std___control_block),
            );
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
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_42_struct_A_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut A,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_A_);
    }
    unsafe fn __share_this_43_struct_A(this: LvalueRef<Self>, mut p: *mut A) {
        let this = (this.as_ptr() as *mut std_shared_ptr_A_);
        std_shared_ptr_A_::__share_42_struct_A_struct_std_integral_constant__Bool__false_(
            LvalueRef::bind(this),
            p,
            FalseType,
            0_i64,
        );
    }
}
impl Destructible for std_shared_ptr_A_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_A_);
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_A_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_A_>>,
    ) -> LvalueRef<std_shared_ptr_A_> {
        let this = (this.as_ptr() as *mut std_shared_ptr_A_);
        let other = (other.as_ptr() as *const std_shared_ptr_A_);
        {
            temporary!(__tmp_4: std_shared_ptr_A_ = ZeroInitialization::zero_init());
            std_shared_ptr_A_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_4,
                        std_shared_ptr_A_::constructor_9(&raw mut __tmp_4, LvalueRef::bind(other))
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_shared_ptr_A_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_A_>,
    ) -> LvalueRef<std_shared_ptr_A_> {
        let this = (this.as_ptr() as *mut std_shared_ptr_A_);
        let other = (other.as_ptr() as *mut std_shared_ptr_A_);
        {
            temporary!(__tmp_5: std_shared_ptr_A_ = ZeroInitialization::zero_init());
            std_shared_ptr_A_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_5,
                        std_shared_ptr_A_::constructor_11(&raw mut __tmp_5, RvalueRef::bind(other))
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_shared_ptr_A_ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_A_ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_shared_ptr_Base_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Der) {
        (&raw mut (*this).pointer_).write((base_ptr!(p, __base) as *mut Base));
        (&raw mut (*this).block_).write(std_shared_ptr_Base_::__new_block_39_struct_Der(
            p, FalseType,
        ));
        std_shared_ptr_Base_::__share_this_43_struct_Der(LvalueRef::bind(this), p);
    }
}
impl std_shared_ptr_Base_ {
    pub unsafe fn constructor_12_2(this: *mut Self, other: RvalueRef<std_shared_ptr_Der_>) {
        let other = (other.as_ptr() as *mut std_shared_ptr_Der_);
        (&raw mut (*this).pointer_).write((base_ptr!((*other).pointer_, __base) as *mut Base));
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_Base_ {
    pointer_: *mut Base,
    block_: *mut std___control_block,
}
impl std_shared_ptr_Base_ {
    pub unsafe fn constructor_9(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_Base_>>) {
        let other = (other.as_ptr() as *const std_shared_ptr_Base_);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_Base_>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_Base_);
        let other = (other.as_ptr() as *mut std_shared_ptr_Base_);
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut Base {
        let this = (this.as_ptr() as *const std_shared_ptr_Base_);
        return (*this).pointer_;
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Base {
        let this = (this.as_ptr() as *const std_shared_ptr_Base_);
        return (*this).pointer_;
    }
    pub unsafe fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const std_shared_ptr_Base_);
        return if ((*this).block_).is_null() {
            0_i64
        } else {
            (*(*this).block_).uses
        };
    }
    unsafe fn __new_block_39_struct_Der(
        mut p: *mut Der,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Der>()) > (0_usize)),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(
                (base_ptr!(
                    {
                        let __p: *mut std___pointer_block_Der_ =
                            Box::leak(Box::new(<std___pointer_block_Der_>::zero_init()));
                        std___pointer_block_Der_::constructor_1(__p, p);
                        __p
                    },
                    __base
                ) as *mut std___control_block),
            );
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
                        let __p = (base_ptr!(__p, __base) as *mut Base);
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_42_struct_Der_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut Der,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_Base_);
    }
    unsafe fn __share_this_43_struct_Der(this: LvalueRef<Self>, mut p: *mut Der) {
        let this = (this.as_ptr() as *mut std_shared_ptr_Base_);
        std_shared_ptr_Base_::__share_42_struct_Der_struct_std_integral_constant__Bool__false_(
            LvalueRef::bind(this),
            p,
            FalseType,
            0_i64,
        );
    }
}
impl Destructible for std_shared_ptr_Base_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_Base_);
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_Base_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_Base_>>,
    ) -> LvalueRef<std_shared_ptr_Base_> {
        let this = (this.as_ptr() as *mut std_shared_ptr_Base_);
        let other = (other.as_ptr() as *const std_shared_ptr_Base_);
        {
            temporary!(__tmp_6: std_shared_ptr_Base_ = ZeroInitialization::zero_init());
            std_shared_ptr_Base_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_6,
                        std_shared_ptr_Base_::constructor_9(
                            &raw mut __tmp_6,
                            LvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_shared_ptr_Der_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Der) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_)
            .write(std_shared_ptr_Der_::__new_block_39_struct_Der(p, FalseType));
        std_shared_ptr_Der_::__share_this_43_struct_Der(LvalueRef::bind(this), p);
    }
}
impl std_shared_ptr_Der_ {
    pub unsafe fn constructor_8_2(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_Base_>>,
        mut p: *mut Der,
    ) {
        let other = (other.as_ptr() as *const std_shared_ptr_Base_);
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_Der_ {
    pointer_: *mut Der,
    block_: *mut std___control_block,
}
impl std_shared_ptr_Der_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Der {
        let this = (this.as_ptr() as *const std_shared_ptr_Der_);
        return (*this).pointer_;
    }
    unsafe fn __new_block_39_struct_Der(
        mut p: *mut Der,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Der>()) > (0_usize)),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(
                (base_ptr!(
                    {
                        let __p: *mut std___pointer_block_Der_ =
                            Box::leak(Box::new(<std___pointer_block_Der_>::zero_init()));
                        std___pointer_block_Der_::constructor_1(__p, p);
                        __p
                    },
                    __base
                ) as *mut std___control_block),
            );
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
                        let __p = (base_ptr!(__p, __base) as *mut Base);
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_42_struct_Der_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut Der,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_Der_);
    }
    unsafe fn __share_this_43_struct_Der(this: LvalueRef<Self>, mut p: *mut Der) {
        let this = (this.as_ptr() as *mut std_shared_ptr_Der_);
        std_shared_ptr_Der_::__share_42_struct_Der_struct_std_integral_constant__Bool__false_(
            LvalueRef::bind(this),
            p,
            FalseType,
            0_i64,
        );
    }
}
impl Destructible for std_shared_ptr_Der_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_Der_);
        std___control_block::release((*this).block_);
    }
}
impl Default for std_shared_ptr_Der_ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_Der_ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_shared_ptr_const_A_ {
    pub unsafe fn constructor_10_1(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_A_>>) {
        let other = (other.as_ptr() as *const std_shared_ptr_A_);
        (&raw mut (*this).pointer_).write(((*other).pointer_).cast_const());
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_const_A_ {
    pointer_: *const A,
    block_: *mut std___control_block,
}
impl std_shared_ptr_const_A_ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *const A {
        let this = (this.as_ptr() as *const std_shared_ptr_const_A_);
        return (*this).pointer_;
    }
}
impl Destructible for std_shared_ptr_const_A_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_const_A_);
        std___control_block::release((*this).block_);
    }
}
impl std_weak_ptr_Node_ {
    pub unsafe fn constructor_4_1(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_Node_>>) {
        let other = (other.as_ptr() as *const std_shared_ptr_Node_);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire_weak((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_weak_ptr_Node_ {
    pointer_: *mut Node,
    block_: *mut std___control_block,
}
impl std_weak_ptr_Node_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, other: LvalueRef<Const<std_weak_ptr_Node_>>) {
        let other = (other.as_ptr() as *const std_weak_ptr_Node_);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire_weak((*this).block_);
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_weak_ptr_Node_>) {
        let this = (this.as_ptr() as *mut std_weak_ptr_Node_);
        let other = (other.as_ptr() as *mut std_weak_ptr_Node_);
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const std_weak_ptr_Node_);
        return if ((*this).block_).is_null() {
            0_i64
        } else {
            (*(*this).block_).uses
        };
    }
    pub unsafe fn expired(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_weak_ptr_Node_);
        return ((std_weak_ptr_Node_::use_count(LvalueRef::bind(this))) == (0_i64));
    }
    pub unsafe fn lock(this: LvalueRef<Const<Self>>, __return: *mut std_shared_ptr_Node_) {
        let this = (this.as_ptr() as *const std_weak_ptr_Node_);
        if std_weak_ptr_Node_::expired(LvalueRef::bind(this)) {
            (__return).write(<std_shared_ptr_Node_>::default());
        } else {
            std_shared_ptr_Node_::constructor_13_2(__return, LvalueRef::bind(&(*this)));
        };
        return;
    }
    pub unsafe fn operator_assign_10_struct_Node_void(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_Node_>>,
    ) -> LvalueRef<std_weak_ptr_Node_> {
        let this = (this.as_ptr() as *mut std_weak_ptr_Node_);
        let other = (other.as_ptr() as *const std_shared_ptr_Node_);
        {
            temporary!(__tmp_7: std_weak_ptr_Node_ = ZeroInitialization::zero_init());
            std_weak_ptr_Node_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_7,
                        std_weak_ptr_Node_::constructor_4_1(
                            &raw mut __tmp_7,
                            LvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for std_weak_ptr_Node_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_weak_ptr_Node_);
        std___control_block::release_weak((*this).block_);
    }
}
impl CopyAssignable for std_weak_ptr_Node_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_weak_ptr_Node_>>,
    ) -> LvalueRef<std_weak_ptr_Node_> {
        let this = (this.as_ptr() as *mut std_weak_ptr_Node_);
        let other = (other.as_ptr() as *const std_weak_ptr_Node_);
        {
            temporary!(__tmp_8: std_weak_ptr_Node_ = ZeroInitialization::zero_init());
            std_weak_ptr_Node_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_8,
                        std_weak_ptr_Node_::constructor_2(&raw mut __tmp_8, LvalueRef::bind(other))
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_weak_ptr_Node_ {
    fn default() -> Self {
        unsafe {
            std_weak_ptr_Node_ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_weak_ptr {
    pub __base: std_exception,
}
impl std_bad_weak_ptr {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_weak_ptr>(c"St12bad_weak_ptr"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_bad_weak_ptr, __base) as *mut std_bad_weak_ptr);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_weak_ptr>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_weak_ptr, __base) as *mut std_bad_weak_ptr);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_weak_ptr, __base) as *mut std_bad_weak_ptr);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_weak_ptr::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_bad_weak_ptr,
                    __base
                ) as *const std_bad_weak_ptr),
            ))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_weak_ptr>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std_bad_weak_ptr), __base) as *const std_exception),
        ))
    }
}
impl Upcast<std_exception> for std_bad_weak_ptr {
    unsafe fn upcast(__p: *mut std_bad_weak_ptr) -> *mut std_exception {
        (base_ptr!(__p, __base) as *mut std_exception)
    }
}
impl Downcast<std_bad_weak_ptr> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_bad_weak_ptr {
        (derived_ptr!(__p, std_bad_weak_ptr, __base) as *mut std_bad_weak_ptr)
    }
}
impl Polymorphic for std_bad_weak_ptr {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_bad_weak_ptr) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_bad_weak_ptr {
    unsafe fn delete_virtual(__p: *mut std_bad_weak_ptr) {
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_weak_ptr {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_weak_ptr>) {
        let __p = (this.as_ptr() as *mut std_bad_weak_ptr);
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_weak_ptr {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_bad_weak_ptr);
        return c"bad_weak_ptr".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_weak_ptr>>) {
        let _a0 = (_a0.as_ptr() as *const std_bad_weak_ptr);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_weak_ptr::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_weak_ptr>) {
        let _a0 = (_a0.as_ptr() as *mut std_bad_weak_ptr);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_weak_ptr::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_weak_ptr::__VTABLE_0));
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
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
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
impl Polymorphic for std___control_block {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___control_block) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___control_block {
    unsafe fn delete_virtual(__p: *mut std___control_block) {
        let __p = (__p as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___control_block {
    unsafe fn destroy_virtual(this: LvalueRef<std___control_block>) {
        let __p = (this.as_ptr() as *mut std___control_block);
        let __p = (__p as *mut std___control_block);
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
        let this = (this.as_ptr() as *mut std___control_block);
        let _a0 = (_a0.as_ptr() as *const std_type_info);
        return std::ptr::null_mut();
    }
    pub unsafe fn acquire(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).uses = (((*block).uses) + (1_i64));
        }
    }
    pub unsafe fn release(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).uses = (((*block).uses) - (1_i64));
            if (((*block).uses) == (0_i64)) {
                std___control_block::dispose_virtual(LvalueRef::bind(&raw mut (*block)));
                std___control_block::release_weak(block);
            }
        }
    }
    pub unsafe fn acquire_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).weak_uses = (((*block).weak_uses) + (1_i64));
        }
    }
    pub unsafe fn release_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).weak_uses = (((*block).weak_uses) - (1_i64));
            if (((*block).weak_uses) == (0_i64)) {
                {
                    let __p = block;
                    if !__p.is_null() {
                        let __p = (__p as *mut std___control_block);
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = (_a0.as_ptr() as *const std___control_block);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write((*_a0).uses);
        (&raw mut (*this).weak_uses).write((*_a0).weak_uses);
    }
}
impl Destructible for std___control_block {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___control_block);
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
pub struct std___pointer_block_A_ {
    pub __base: std___control_block,
    pointer_: *mut A,
}
impl std___pointer_block_A_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_A_>(c"St15__pointer_blockI1AE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_A_, __base)
                as *mut std___pointer_block_A_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_A_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return (base_ptr!(__p, __base) as *mut std___control_block).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_A_, __base)
                as *mut std___pointer_block_A_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_A_, __base)
                as *mut std___pointer_block_A_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_A_::dispose(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *mut std___control_block),
                    std___pointer_block_A_,
                    __base
                ) as *mut std___pointer_block_A_),
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_A_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *mut std___pointer_block_A_), __base)
                as *mut std___control_block),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_A_ {
    unsafe fn upcast(__p: *mut std___pointer_block_A_) -> *mut std___control_block {
        (base_ptr!(__p, __base) as *mut std___control_block)
    }
}
impl Downcast<std___pointer_block_A_> for std___control_block {
    unsafe fn downcast(__p: *mut std___control_block) -> *mut std___pointer_block_A_ {
        (derived_ptr!(__p, std___pointer_block_A_, __base) as *mut std___pointer_block_A_)
    }
}
impl Polymorphic for std___pointer_block_A_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___pointer_block_A_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___pointer_block_A_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_A_) {
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_A_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_A_>) {
        let __p = (this.as_ptr() as *mut std___pointer_block_A_);
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_A_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut A) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_A_::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___pointer_block_A_);
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_A_>>) {
        let _a0 = (_a0.as_ptr() as *const std___pointer_block_A_);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_A_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_A_>) {
        let _a0 = (_a0.as_ptr() as *mut std___pointer_block_A_);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_A_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_Node_ {
    pub __base: std___control_block,
    pointer_: *mut Node,
}
impl std___pointer_block_Node_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_Node_>(c"St15__pointer_blockI4NodeE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_Node_, __base)
                as *mut std___pointer_block_Node_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_Node_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return (base_ptr!(__p, __base) as *mut std___control_block).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_Node_, __base)
                as *mut std___pointer_block_Node_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_Node_, __base)
                as *mut std___pointer_block_Node_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_Node_::dispose(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *mut std___control_block),
                    std___pointer_block_Node_,
                    __base
                ) as *mut std___pointer_block_Node_),
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_Node_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *mut std___pointer_block_Node_), __base)
                as *mut std___control_block),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_Node_ {
    unsafe fn upcast(__p: *mut std___pointer_block_Node_) -> *mut std___control_block {
        (base_ptr!(__p, __base) as *mut std___control_block)
    }
}
impl Downcast<std___pointer_block_Node_> for std___control_block {
    unsafe fn downcast(__p: *mut std___control_block) -> *mut std___pointer_block_Node_ {
        (derived_ptr!(__p, std___pointer_block_Node_, __base) as *mut std___pointer_block_Node_)
    }
}
impl Polymorphic for std___pointer_block_Node_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___pointer_block_Node_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___pointer_block_Node_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_Node_) {
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_Node_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_Node_>) {
        let __p = (this.as_ptr() as *mut std___pointer_block_Node_);
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_Node_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut Node) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_Node_::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___pointer_block_Node_);
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_Node_>>) {
        let _a0 = (_a0.as_ptr() as *const std___pointer_block_Node_);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_Node_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_Node_>) {
        let _a0 = (_a0.as_ptr() as *mut std___pointer_block_Node_);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_Node_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_Der_ {
    pub __base: std___control_block,
    pointer_: *mut Der,
}
impl std___pointer_block_Der_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_Der_>(c"St15__pointer_blockI3DerE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_Der_, __base)
                as *mut std___pointer_block_Der_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_Der_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return (base_ptr!(__p, __base) as *mut std___control_block).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_Der_, __base)
                as *mut std___pointer_block_Der_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_Der_, __base)
                as *mut std___pointer_block_Der_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_Der_::dispose(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *mut std___control_block),
                    std___pointer_block_Der_,
                    __base
                ) as *mut std___pointer_block_Der_),
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_Der_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *mut std___pointer_block_Der_), __base)
                as *mut std___control_block),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_Der_ {
    unsafe fn upcast(__p: *mut std___pointer_block_Der_) -> *mut std___control_block {
        (base_ptr!(__p, __base) as *mut std___control_block)
    }
}
impl Downcast<std___pointer_block_Der_> for std___control_block {
    unsafe fn downcast(__p: *mut std___control_block) -> *mut std___pointer_block_Der_ {
        (derived_ptr!(__p, std___pointer_block_Der_, __base) as *mut std___pointer_block_Der_)
    }
}
impl Polymorphic for std___pointer_block_Der_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___pointer_block_Der_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___pointer_block_Der_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_Der_) {
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_Der_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_Der_>) {
        let __p = (this.as_ptr() as *mut std___pointer_block_Der_);
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_Der_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut Der) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_Der_::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___pointer_block_Der_);
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                let __p = (base_ptr!(__p, __base) as *mut Base);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_Der_>>) {
        let _a0 = (_a0.as_ptr() as *const std___pointer_block_Der_);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_Der_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_Der_>) {
        let _a0 = (_a0.as_ptr() as *mut std___pointer_block_Der_);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_Der_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___deleter_block_A_ptr__std_default_delete_A__ {
    pub __base: std___control_block,
    pointer_: *mut A,
    deleter_: std_default_delete_A_,
}
impl std___deleter_block_A_ptr__std_default_delete_A__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___deleter_block_A_ptr__std_default_delete_A__>(
            c"St15__deleter_blockIP1ASt14default_deleteIS0_EE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___deleter_block_A_ptr__std_default_delete_A__,
                __base
            ) as *mut std___deleter_block_A_ptr__std_default_delete_A__);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<std___deleter_block_A_ptr__std_default_delete_A__>()
            {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return (base_ptr!(__p, __base) as *mut std___control_block).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___deleter_block_A_ptr__std_default_delete_A__,
                __base
            ) as *mut std___deleter_block_A_ptr__std_default_delete_A__);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___deleter_block_A_ptr__std_default_delete_A__,
                __base
            ) as *mut std___deleter_block_A_ptr__std_default_delete_A__);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___deleter_block_A_ptr__std_default_delete_A__::dispose(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *mut std___control_block),
                    std___deleter_block_A_ptr__std_default_delete_A__,
                    __base
                ) as *mut std___deleter_block_A_ptr__std_default_delete_A__),
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___deleter_block_A_ptr__std_default_delete_A__::deleter(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *mut std___control_block),
                        std___deleter_block_A_ptr__std_default_delete_A__,
                        __base
                    )
                        as *mut std___deleter_block_A_ptr__std_default_delete_A__),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(
        this: LvalueRef<std___deleter_block_A_ptr__std_default_delete_A__>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *mut std___deleter_block_A_ptr__std_default_delete_A__),
                __base
            ) as *mut std___control_block),
        ))
    }
    pub unsafe fn deleter_virtual(
        this: LvalueRef<std___deleter_block_A_ptr__std_default_delete_A__>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        std___control_block::deleter_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *mut std___deleter_block_A_ptr__std_default_delete_A__),
                    __base
                ) as *mut std___control_block),
            ),
            __a0,
        )
    }
}
impl Upcast<std___control_block> for std___deleter_block_A_ptr__std_default_delete_A__ {
    unsafe fn upcast(
        __p: *mut std___deleter_block_A_ptr__std_default_delete_A__,
    ) -> *mut std___control_block {
        (base_ptr!(__p, __base) as *mut std___control_block)
    }
}
impl Downcast<std___deleter_block_A_ptr__std_default_delete_A__> for std___control_block {
    unsafe fn downcast(
        __p: *mut std___control_block,
    ) -> *mut std___deleter_block_A_ptr__std_default_delete_A__ {
        (derived_ptr!(
            __p,
            std___deleter_block_A_ptr__std_default_delete_A__,
            __base
        ) as *mut std___deleter_block_A_ptr__std_default_delete_A__)
    }
}
impl Polymorphic for std___deleter_block_A_ptr__std_default_delete_A__ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___deleter_block_A_ptr__std_default_delete_A__,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___deleter_block_A_ptr__std_default_delete_A__ {
    unsafe fn delete_virtual(__p: *mut std___deleter_block_A_ptr__std_default_delete_A__) {
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___deleter_block_A_ptr__std_default_delete_A__ {
    unsafe fn destroy_virtual(this: LvalueRef<std___deleter_block_A_ptr__std_default_delete_A__>) {
        let __p = (this.as_ptr() as *mut std___deleter_block_A_ptr__std_default_delete_A__);
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___deleter_block_A_ptr__std_default_delete_A__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut p: *mut A,
        deleter: LvalueRef<std_default_delete_A_>,
    ) {
        let deleter = (deleter.as_ptr() as *mut std_default_delete_A_);
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___deleter_block_A_ptr__std_default_delete_A__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).deleter_).write((*deleter));
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___deleter_block_A_ptr__std_default_delete_A__);
        ({
            let _p: *mut A = (*this).pointer_;
            std_default_delete_A_::operator_call(LvalueRef::bind(&raw const (*this).deleter_), _p)
        });
    }
    pub unsafe fn deleter(
        this: LvalueRef<Self>,
        type_: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let this = (this.as_ptr() as *mut std___deleter_block_A_ptr__std_default_delete_A__);
        let type_ = (type_.as_ptr() as *const std_type_info);
        return if std_type_info::operator_eq(
            LvalueRef::bind(&raw const (*type_)),
            LvalueRef::bind(
                ((type_info_of_2(c"St14default_deleteI1AE".as_ptr())).as_ptr()
                    as *const std_type_info),
            ),
        ) {
            ((&mut (*this).deleter_) as *mut _ as *mut ::libc::c_void)
        } else {
            std::ptr::null_mut()
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___deleter_block_A_ptr__std_default_delete_A__>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___deleter_block_A_ptr__std_default_delete_A__);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___deleter_block_A_ptr__std_default_delete_A__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        (&raw mut (*this).deleter_).write((*_a0).deleter_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___deleter_block_A_ptr__std_default_delete_A__>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___deleter_block_A_ptr__std_default_delete_A__);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___deleter_block_A_ptr__std_default_delete_A__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        (&raw mut (*this).deleter_).write((*_a0).deleter_);
    }
}
impl std_shared_ptr_Node_ {}
impl std_shared_ptr_Node_ {}
impl std_shared_ptr_A_ {}
impl std_shared_ptr_A_ {}
impl std_shared_ptr_Base_ {}
impl std_shared_ptr_Base_ {}
impl std_shared_ptr_Der_ {}
impl std_shared_ptr_Der_ {}
impl std_shared_ptr_const_A_ {}
impl std_weak_ptr_Node_ {}
pub unsafe fn make_shared_3(__return: *mut std_shared_ptr_A_, args: LvalueRef<i32>) {
    let args = (args.as_ptr() as *mut i32);
    let mut p: *mut A = {
        let __p: *mut A = Box::leak(Box::new(<A>::zero_init()));
        A::constructor_1(__p, (*args));
        __p
    };
    std_shared_ptr_A_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn make_shared_4(__return: *mut std_shared_ptr_Node_, args: RvalueRef<i32>) {
    let args = (args.as_ptr() as *mut i32);
    let mut p: *mut Node = {
        let __p: *mut Node = Box::leak(Box::new(<Node>::zero_init()));
        Node::constructor_1(__p, (*args));
        __p
    };
    std_shared_ptr_Node_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn make_shared_5(__return: *mut std_shared_ptr_Der_) {
    let mut p: *mut Der = {
        let __p: *mut Der = Box::leak(Box::new(<Der>::zero_init()));
        Der::constructor_1(__p);
        __p
    };
    std_shared_ptr_Der_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn static_pointer_cast_6(
    __return: *mut std_shared_ptr_Der_,
    p: LvalueRef<Const<std_shared_ptr_Base_>>,
) {
    let p = (p.as_ptr() as *const std_shared_ptr_Base_);
    std_shared_ptr_Der_::constructor_8_2(
        __return,
        LvalueRef::bind(p),
        (derived_ptr!(
            std_shared_ptr_Base_::get(LvalueRef::bind(&raw const (*p)),),
            Der,
            __base
        ) as *mut Der),
    );
    return;
}
pub unsafe fn dynamic_pointer_cast_7(
    __return: *mut std_shared_ptr_Der_,
    p: LvalueRef<Const<std_shared_ptr_Base_>>,
) {
    let p = (p.as_ptr() as *const std_shared_ptr_Base_);
    let mut result: *mut Der = {
        let __p = std_shared_ptr_Base_::get(LvalueRef::bind(&raw const (*p)));
        if __p.is_null() {
            std::ptr::null_mut()
        } else {
            let __p = (__p as *mut Base);
            let __f = (*__p).__vptr.get().__cast;
            (__f(__p, ::std::any::TypeId::of::<Der>()) as *mut Der)
        }
    };
    if (result).is_null() {
        __return.write(<std_shared_ptr_Der_>::default());
        return;
    }
    std_shared_ptr_Der_::constructor_8_2(__return, LvalueRef::bind(p), result);
    return;
}
pub unsafe fn operator_eq_8(
    a: LvalueRef<Const<std_shared_ptr_A_>>,
    b: LvalueRef<Const<std_shared_ptr_A_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_shared_ptr_A_);
    let b = (b.as_ptr() as *const std_shared_ptr_A_);
    return ((std_shared_ptr_A_::get(LvalueRef::bind(&raw const (*a))))
        == (std_shared_ptr_A_::get(LvalueRef::bind(&raw const (*b)))));
}
pub unsafe fn operator_eq_9(
    p: LvalueRef<Const<std_shared_ptr_A_>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = (p.as_ptr() as *const std_shared_ptr_A_);
    return !(std_shared_ptr_A_::to_bool(LvalueRef::bind(&raw const (*p))));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct A {
    pub k: i32,
}
impl A {
    pub unsafe fn constructor_1(this: *mut Self, mut k: i32) {
        (&raw mut (*this).k).write(k);
        libc::printf(c"A%d ".as_ptr() as *const libc::c_char, (k));
    }
}
impl Destructible for A {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut A);
        libc::printf(c"~A%d ".as_ptr() as *const libc::c_char, ((*this).k));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Node {
    pub v: i32,
    pub next: std_shared_ptr_Node_,
    pub prev: std_weak_ptr_Node_,
}
impl Node {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        (&raw mut (*this).next).write(<std_shared_ptr_Node_>::default());
        (&raw mut (*this).prev).write(<std_weak_ptr_Node_>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Node>>) {
        let _a0 = (_a0.as_ptr() as *const Node);
        (&raw mut (*this).v).write((*_a0).v);
        std_shared_ptr_Node_::constructor_9(&raw mut (*this).next, LvalueRef::bind(&(*_a0).next));
        std_weak_ptr_Node_::constructor_2(&raw mut (*this).prev, LvalueRef::bind(&(*_a0).prev));
    }
}
impl Destructible for Node {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Node);
        libc::printf(c"~N%d ".as_ptr() as *const libc::c_char, ((*this).v));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).prev));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).next));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Base {
    pub __vptr: VPtr<Base_VTable>,
}
pub struct Base_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Base, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Base),
    pub __destroy: unsafe fn(*mut Base),
    pub f: unsafe fn(LvalueRef<Const<Base>>) -> i32,
}
impl Base {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Base>(c"4Base"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Base>() {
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
        f: |__this| unsafe { Base::f(LvalueRef::bind((__this.as_ptr() as *const Base))) },
    };
    pub unsafe fn f_virtual(this: LvalueRef<Const<Base>>) -> i32 {
        let __f = (*(this.as_ptr() as *const Base)).__vptr.get().f;
        __f(this)
    }
}
impl Polymorphic for Base {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Base) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Base);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Base {
    unsafe fn delete_virtual(__p: *mut Base) {
        let __p = (__p as *mut Base);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Base {
    unsafe fn destroy_virtual(this: LvalueRef<Base>) {
        let __p = (this.as_ptr() as *mut Base);
        let __p = (__p as *mut Base);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Base {
    pub unsafe fn f(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Base);
        return 1;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Base>>) {
        let _a0 = (_a0.as_ptr() as *const Base);
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
    }
}
impl Destructible for Base {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Base);
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
        libc::printf(c"~Base ".as_ptr() as *const libc::c_char);
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Der {
    pub __base: Base,
    pub x: i32,
}
impl Der {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Der>(c"3Der"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Der, __base) as *mut Der);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Der>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Base>() {
                return (base_ptr!(__p, __base) as *mut Base).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Der, __base) as *mut Der);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Der, __base) as *mut Der);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this| unsafe {
            Der::f(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const Base), Der, __base) as *const Der),
            ))
        },
    };
    pub unsafe fn f_virtual(this: LvalueRef<Const<Der>>) -> i32 {
        Base::f_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Der), __base) as *const Base),
        ))
    }
}
impl Upcast<Base> for Der {
    unsafe fn upcast(__p: *mut Der) -> *mut Base {
        (base_ptr!(__p, __base) as *mut Base)
    }
}
impl Downcast<Der> for Base {
    unsafe fn downcast(__p: *mut Base) -> *mut Der {
        (derived_ptr!(__p, Der, __base) as *mut Der)
    }
}
impl Polymorphic for Der {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Der) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Base);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Der {
    unsafe fn delete_virtual(__p: *mut Der) {
        let __p = (base_ptr!(__p, __base) as *mut Base);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Der {
    unsafe fn destroy_virtual(this: LvalueRef<Der>) {
        let __p = (this.as_ptr() as *mut Der);
        let __p = (base_ptr!(__p, __base) as *mut Base);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Der {
    pub unsafe fn f(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Der);
        return (*this).x;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Der>>) {
        let _a0 = (_a0.as_ptr() as *const Der);
        Base::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Der::__VTABLE_0));
        (&raw mut (*this).x).write((*_a0).x);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Base::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Der::__VTABLE_0));
        (&raw mut (*this).x).write(5);
    }
}
impl Destructible for Der {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Der);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Der::__VTABLE_0));
        libc::printf(c"~Der ".as_ptr() as *const libc::c_char);
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub unsafe fn by_10(p: ParameterObject<std_shared_ptr_A_>) {
    let p = (p.as_ptr() as *mut std_shared_ptr_A_);
    libc::printf(
        c"c%ld ".as_ptr() as *const libc::c_char,
        (std_shared_ptr_A_::use_count(LvalueRef::bind(&raw const (*p)))),
    );
}
pub unsafe fn mk_11(__return: *mut std_shared_ptr_A_, mut i: i32) {
    object!(p, (std_shared_ptr_A_), |p| make_shared_3(
        p,
        LvalueRef::bind(&mut i),
    ));
    std_shared_ptr_A_::constructor_11(__return, RvalueRef::bind(&mut p));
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
        object!(
            p,
            std_shared_ptr_A_::constructor_3_1({
                let __p: *mut A = Box::leak(Box::new(<A>::zero_init()));
                A::constructor_1(__p, 1);
                __p
            })
        );
        object!(q, std_shared_ptr_A_::constructor_9(LvalueRef::bind(&p)));
        libc::printf(
            c"%ld %d ".as_ptr() as *const libc::c_char,
            (std_shared_ptr_A_::use_count(LvalueRef::bind(&raw const p))),
            ((*std_shared_ptr_A_::operator_arrow(LvalueRef::bind(&raw const q))).k),
        );
        {
            temporary!(__tmp_9: std_shared_ptr_A_ = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_9,
                    std_shared_ptr_A_::constructor_9(&raw mut __tmp_9, LvalueRef::bind(&p))
                );
                by_10(ParameterObject::bind(&mut __tmp_9))
            })
        };
        {
            temporary!(__tmp_10: std_shared_ptr_A_ = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_10,
                    std_shared_ptr_A_::constructor_11(&raw mut __tmp_10, RvalueRef::bind(&mut q))
                );
                by_10(ParameterObject::bind(&mut __tmp_10))
            })
        };
        libc::printf(
            c"%ld %d ".as_ptr() as *const libc::c_char,
            (std_shared_ptr_A_::use_count(LvalueRef::bind(&raw const p))),
            (({
                let _p: *const std_shared_ptr_A_ = &q;
                operator_eq_9(LvalueRef::bind(_p), std::ptr::null_mut())
            }) as i32),
        );
        {
            temporary!(__tmp_11: std_shared_ptr_A_ = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_11, mk_11(&raw mut __tmp_11, 2,));
                assign!(p = RvalueRef(__tmp_11))
            })
        };
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            ((*((std_shared_ptr_A_::operator_deref(LvalueRef::bind(&raw const p))).as_ptr()
                as *mut A))
                .k),
        );
        std_shared_ptr_A_::reset(LvalueRef::bind(&raw mut p));
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            (std_shared_ptr_A_::to_bool(LvalueRef::bind(&raw const p)) as i32),
        );
        std_shared_ptr_A_::reset_25_struct_A_void(LvalueRef::bind(&raw mut p), {
            let __p: *mut A = Box::leak(Box::new(<A>::zero_init()));
            A::constructor_1(__p, 3);
            __p
        });
        if std_shared_ptr_A_::to_bool(LvalueRef::bind(&raw const p)) {
            libc::printf(c"yes ".as_ptr() as *const libc::c_char);
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        object!(a, (std_shared_ptr_Node_), |a| {
            temporary!(__tmp_12: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_12 = 1);
                make_shared_4(a, RvalueRef::bind(&mut __tmp_12))
            })
        });
        {
            temporary!(__tmp_14: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_13: std_shared_ptr_Node_ = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_13,
                    ({
                        temporary!(__tmp_14 = 2);
                        make_shared_4(&raw mut __tmp_13, RvalueRef::bind(&mut __tmp_14))
                    })
                );
                assign!(
                    (*std_shared_ptr_Node_::operator_arrow(LvalueRef::bind(&raw const a),)).next =
                        RvalueRef(__tmp_13)
                )
            })
        };
        ({
            let _other: *const std_shared_ptr_Node_ = &a;
            std_weak_ptr_Node_::operator_assign_10_struct_Node_void(
                LvalueRef::bind(
                    &raw mut (*std_shared_ptr_Node_::operator_arrow(LvalueRef::bind(
                        &raw const (*std_shared_ptr_Node_::operator_arrow(LvalueRef::bind(
                            &raw const a,
                        )))
                        .next,
                    )))
                    .prev,
                ),
                LvalueRef::bind(_other),
            )
        });
        libc::printf(
            c"%ld %ld ".as_ptr() as *const libc::c_char,
            (std_shared_ptr_Node_::use_count(LvalueRef::bind(&raw const a))),
            (std_shared_ptr_Node_::use_count(LvalueRef::bind(
                &raw const (*std_shared_ptr_Node_::operator_arrow(LvalueRef::bind(&raw const a)))
                    .next,
            ))),
        );
        {
            object!(s, (std_shared_ptr_Node_), |s| std_weak_ptr_Node_::lock(
                LvalueRef::bind(
                    &raw const (*std_shared_ptr_Node_::operator_arrow(LvalueRef::bind(
                        &raw const (*std_shared_ptr_Node_::operator_arrow(LvalueRef::bind(
                            &raw const a
                        ),))
                        .next
                    ),))
                    .prev
                ),
                s,
            ));
            if std_shared_ptr_Node_::to_bool(LvalueRef::bind(&raw const s)) {
                libc::printf(
                    c"%d %ld ".as_ptr() as *const libc::c_char,
                    ((*std_shared_ptr_Node_::operator_arrow(LvalueRef::bind(&raw const s))).v),
                    (std_shared_ptr_Node_::use_count(LvalueRef::bind(&raw const s))),
                );
            }
        }
        object!(w, std_weak_ptr_Node_::constructor_4_1(LvalueRef::bind(&a)));
        {
            temporary!(__tmp_15: std_shared_ptr_Node_ = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_15,
                    std_shared_ptr_Node_::constructor_2(&raw mut __tmp_15, std::ptr::null_mut())
                );
                assign!(a = RvalueRef(__tmp_15))
            })
        };
        libc::printf(
            c"exp%d ".as_ptr() as *const libc::c_char,
            (std_weak_ptr_Node_::expired(LvalueRef::bind(&raw const w)) as i32),
        );
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        object!(b, (std_shared_ptr_Base_), |b| {
            temporary!(__tmp_16: std_shared_ptr_Der_ = ZeroInitialization::zero_init());
            std_shared_ptr_Base_::constructor_12_2(
                b,
                RvalueRef::bind(temporary!(__tmp_16, make_shared_5(&raw mut __tmp_16,))),
            )
        });
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            (Base::f_virtual(LvalueRef::bind(
                &raw const (*(std_shared_ptr_Base_::operator_arrow(LvalueRef::bind(&raw const b)))
                    .cast_const()),
            ))),
        );
        object!(d, (std_shared_ptr_Der_), |d| dynamic_pointer_cast_7(
            d,
            LvalueRef::bind(&b),
        ));
        libc::printf(
            c"%d %ld ".as_ptr() as *const libc::c_char,
            ((*std_shared_ptr_Der_::operator_arrow(LvalueRef::bind(&raw const d))).x),
            (std_shared_ptr_Base_::use_count(LvalueRef::bind(&raw const b))),
        );
        object!(s, (std_shared_ptr_Der_), |s| static_pointer_cast_6(
            s,
            LvalueRef::bind(&b),
        ));
        (*std_shared_ptr_Der_::operator_arrow(LvalueRef::bind(&raw const s))).x = 9;
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            (Base::f_virtual(LvalueRef::bind(
                &raw const (*(std_shared_ptr_Base_::operator_arrow(LvalueRef::bind(&raw const b)))
                    .cast_const()),
            ))),
        );
        object!(
            raw_,
            std_shared_ptr_Base_::constructor_3_1({
                let __p: *mut Der = Box::leak(Box::new(<Der>::zero_init()));
                Der::constructor_1(__p);
                __p
            })
        );
        assign!(b = raw_);
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        object!(v, (CxxVector<std_shared_ptr_A_>), |v| {
            Constructor::construct((v), ())
        });
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (3)) {
                'for_body: {
                    {
                        temporary!(__tmp_17: std_shared_ptr_A_ = ZeroInitialization::zero_init());
                        CxxVector::push_back(
                            (&mut v).bind_lvalue(),
                            (temporary!(
                                __tmp_17,
                                make_shared_3(&raw mut __tmp_17, LvalueRef::bind(&mut i),)
                            ))
                            .bind_rvalue(),
                        )
                    };
                }
                i.postfix_inc();
            }
        }
        object!(w, (CxxVector<std_shared_ptr_A_>), |w| {
            Constructor::construct((w), ((&mut v).bind_lvalue_const(),))
        });
        libc::printf(
            c"%ld ".as_ptr() as *const libc::c_char,
            (std_shared_ptr_A_::use_count(LvalueRef::bind(&raw const (*(v).element((0_usize)))))),
        );
        CxxVector::clear((&mut v).bind_lvalue());
        libc::printf(
            c"%ld ".as_ptr() as *const libc::c_char,
            (std_shared_ptr_A_::use_count(LvalueRef::bind(&raw const (*(w).element((1_usize)))))),
        );
        {
            temporary!(__tmp_18: RandomAccessIterator<std_shared_ptr_A_> = ZeroInitialization::zero_init());
            CxxVector::erase(
                (&mut w).bind_lvalue(),
                (temporary!(
                    __tmp_18,
                    Constructor::construct(
                        (&raw mut __tmp_18),
                        ((&mut ((w).begin())).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            )
        };
        CxxVector::pop_back((&mut w).bind_lvalue());
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        object!(u, (std_unique_ptr_A__std_default_delete_A__), |u| {
            temporary!(__tmp_19: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_19 = 7);
                make_unique_1(u, RvalueRef::bind(&mut __tmp_19))
            })
        });
        object!(
            s,
            std_shared_ptr_A_::constructor_15_2(RvalueRef::bind(&mut u))
        );
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            ((*std_shared_ptr_A_::operator_arrow(LvalueRef::bind(&raw const s))).k),
        );
        let mut t: std_shared_ptr_A_ = <std_shared_ptr_A_>::default();
        let _dtor_t = DestroyGuard::new(&raw mut t);
        assign!(t = s);
        std_shared_ptr_A_::swap(LvalueRef::bind(&raw mut t), LvalueRef::bind(&mut s));
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            (({
                let _a: *const std_shared_ptr_A_ = &s;
                operator_eq_8(LvalueRef::bind(_a), LvalueRef::bind(&t))
            }) as i32),
        );
        object!(
            c,
            std_shared_ptr_const_A_::constructor_10_1(LvalueRef::bind(&s))
        );
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            ((*std_shared_ptr_const_A_::operator_arrow(LvalueRef::bind(&raw const c))).k),
        );
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    0
}
pub unsafe fn type_info_of_2(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_12 = (*libcc2rs::LazyStatic::get(&raw mut first_13));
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
    (*libcc2rs::LazyStatic::get(&raw mut first_13)) = {
        let __p: *mut Node_12 = Box::leak(Box::new(<Node_12>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write((*libcc2rs::LazyStatic::get(&raw mut first_13)));
        };
        __p
    };
    return LvalueRef::bind(&(*(*libcc2rs::LazyStatic::get(&raw mut first_13))).info);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_12 {
    pub info: std_type_info,
    pub next: *mut Node_12,
}
static mut first_13: libcc2rs::LazyStatic<*mut Node_12> =
    libcc2rs::LazyStatic::new(|| unsafe { std::ptr::null_mut() });
impl Constructor<(RvalueRef<Self>,)> for std_shared_ptr_A_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_shared_ptr_A_::constructor_11(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_shared_ptr_A_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        std_shared_ptr_A_::constructor_9(__return, LvalueRef::bind(args));
    }
}
impl MoveAssignable for std_shared_ptr_Base_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Base_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_Der_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Der_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_Der_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Der_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_const_A_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_const_A_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_const_A_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_const_A_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_A__std_default_delete_A__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_A__std_default_delete_A__::move_assign is never defined")
    }
}
impl MoveAssignable for std_weak_ptr_Node_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_Node_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
