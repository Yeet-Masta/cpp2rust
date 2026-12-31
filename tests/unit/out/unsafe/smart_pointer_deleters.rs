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
impl std___unique_ptr_data_int_ptr__void__ptr__int_ptr___false_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        mut p: *mut i32,
        deleter: RvalueRef<Option<unsafe fn(*mut i32)>>,
    ) {
        let deleter = (deleter.as_ptr() as *mut Option<unsafe fn(*mut i32)>);
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).deleter_).write((*deleter));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptr__void__ptr__int_ptr___false_ {
    pub pointer_: *mut i32,
    pub deleter_: Option<unsafe fn(*mut i32)>,
}
impl std___unique_ptr_data_int_ptr__void__ptr__int_ptr___false_ {
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_int_ptr__void__ptr__int_ptr___false_);
        ((*this).deleter_).unwrap()(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data__IO_FILE_ptr__Closer__true_ {
    pub pointer_: *mut ::libc::FILE,
}
impl std___unique_ptr_data__IO_FILE_ptr__Closer__true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut ::libc::FILE) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut ::libc::FILE) {
        let this = (this.as_ptr() as *mut std___unique_ptr_data__IO_FILE_ptr__Closer__true_);
        let mut deleter: Closer = <Closer>::default();
        Closer::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std___unique_ptr_data__IO_FILE_ptr__int__ptr___IO_FILE_ptr___false_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        mut p: *mut ::libc::FILE,
        deleter: RvalueRef<Option<unsafe fn(*mut ::libc::FILE) -> i32>>,
    ) {
        let deleter = (deleter.as_ptr() as *mut Option<unsafe fn(*mut ::libc::FILE) -> i32>);
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).deleter_).write((*deleter));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data__IO_FILE_ptr__int__ptr___IO_FILE_ptr___false_ {
    pub pointer_: *mut ::libc::FILE,
    pub deleter_: Option<unsafe fn(*mut ::libc::FILE) -> i32>,
}
impl std___unique_ptr_data__IO_FILE_ptr__int__ptr___IO_FILE_ptr___false_ {
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut ::libc::FILE) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data__IO_FILE_ptr__int__ptr___IO_FILE_ptr___false_);
        ((*this).deleter_).unwrap()(p);
    }
}
impl std_unique_ptr_int__void__ptr__int_ptr__ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        mut p: *mut i32,
        deleter: RvalueRef<Option<unsafe fn(*mut i32)>>,
    ) {
        let deleter = (deleter.as_ptr() as *mut Option<unsafe fn(*mut i32)>);
        std___unique_ptr_data_int_ptr__void__ptr__int_ptr___false_::constructor_3_1(
            &raw mut (*this).data_,
            p,
            RvalueRef::bind(deleter),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_int__void__ptr__int_ptr__ {
    data_: std___unique_ptr_data_int_ptr__void__ptr__int_ptr___false_,
}
impl std_unique_ptr_int__void__ptr__int_ptr__ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std_unique_ptr_int__void__ptr__int_ptr__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
}
impl Destructible for std_unique_ptr_int__void__ptr__int_ptr__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_int__void__ptr__int_ptr__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__void__ptr__int_ptr___false_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr__IO_FILE__Closer_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut ::libc::FILE) {
        std___unique_ptr_data__IO_FILE_ptr__Closer__true_::constructor_2(&raw mut (*this).data_, p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr__IO_FILE__Closer_ {
    data_: std___unique_ptr_data__IO_FILE_ptr__Closer__true_,
}
impl std_unique_ptr__IO_FILE__Closer_ {
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_unique_ptr__IO_FILE__Closer_);
        return !(((*this).data_.pointer_).is_null());
    }
}
impl Destructible for std_unique_ptr__IO_FILE__Closer_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr__IO_FILE__Closer_);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut ::libc::FILE = (*this).data_.pointer_;
                std___unique_ptr_data__IO_FILE_ptr__Closer__true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr__IO_FILE__int__ptr___IO_FILE_ptr__ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        mut p: *mut ::libc::FILE,
        deleter: RvalueRef<Option<unsafe fn(*mut ::libc::FILE) -> i32>>,
    ) {
        let deleter = (deleter.as_ptr() as *mut Option<unsafe fn(*mut ::libc::FILE) -> i32>);
        std___unique_ptr_data__IO_FILE_ptr__int__ptr___IO_FILE_ptr___false_::constructor_3_1(
            &raw mut (*this).data_,
            p,
            RvalueRef::bind(deleter),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr__IO_FILE__int__ptr___IO_FILE_ptr__ {
    data_: std___unique_ptr_data__IO_FILE_ptr__int__ptr___IO_FILE_ptr___false_,
}
impl std_unique_ptr__IO_FILE__int__ptr___IO_FILE_ptr__ {
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_unique_ptr__IO_FILE__int__ptr___IO_FILE_ptr__);
        return !(((*this).data_.pointer_).is_null());
    }
}
impl Destructible for std_unique_ptr__IO_FILE__int__ptr___IO_FILE_ptr__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr__IO_FILE__int__ptr___IO_FILE_ptr__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut ::libc::FILE = (*this).data_.pointer_;
                std___unique_ptr_data__IO_FILE_ptr__int__ptr___IO_FILE_ptr___false_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn operator_eq_0(
    p: LvalueRef<Const<std_unique_ptr__IO_FILE__Closer_>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = (p.as_ptr() as *const std_unique_ptr__IO_FILE__Closer_);
    return !(std_unique_ptr__IO_FILE__Closer_::to_bool(LvalueRef::bind(&raw const (*p))));
}
impl std_shared_ptr_Node_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Node) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_Node_::__new_block_40_struct_Node(
            p, FalseType,
        ));
        std_shared_ptr_Node_::__share_this_44_struct_Node(LvalueRef::bind(this), p);
    }
}
impl std_shared_ptr_Node_ {
    pub unsafe fn constructor_8_2(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_Node_>>,
        mut p: *mut Node,
    ) {
        let other = (other.as_ptr() as *const std_shared_ptr_Node_);
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
}
impl std_shared_ptr_Node_ {
    pub unsafe fn constructor_14_3(this: *mut Self, other: LvalueRef<Const<std_weak_ptr_Node_>>) {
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
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_Node_ {
    pointer_: *mut Node,
    block_: *mut std___control_block,
}
impl std_shared_ptr_Node_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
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
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_Node_);
        {
            temporary!(__tmp_0: std_shared_ptr_Node_ = ZeroInitialization::zero_init());
            std_shared_ptr_Node_::swap(
                LvalueRef::bind(&mut (*(temporary!(__tmp_0 = <std_shared_ptr_Node_>::default())))),
                LvalueRef::bind(&mut (*this)),
            )
        };
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut Node {
        let this = (this.as_ptr() as *const std_shared_ptr_Node_);
        return (*this).pointer_;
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
    unsafe fn __new_block_40_struct_Node(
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
    unsafe fn __share_42_struct_Node_class_std_enable_shared_from_this_struct_Node_(
        this: LvalueRef<Self>,
        mut p: *mut Node,
        mut _a1: FalseType,
        mut _a2: i32,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_Node_);
        let mut base: *const std_enable_shared_from_this_Node_ = __shared_from_this_base_1(
            (base_ptr!(p, __base) as *const std_enable_shared_from_this_Node_),
        );
        if !((base).is_null()) {
            {
                temporary!(__tmp_1: std_shared_ptr_Node_ = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_1,
                        std_shared_ptr_Node_::constructor_8_2(
                            &raw mut __tmp_1,
                            LvalueRef::bind(&(*this)),
                            p
                        )
                    );
                    std_enable_shared_from_this_Node_::__share_5_struct_Node(
                        LvalueRef::bind(&raw const (*base)),
                        LvalueRef::bind(&mut __tmp_1),
                    )
                })
            };
        }
    }
    unsafe fn __share_this_44_struct_Node(this: LvalueRef<Self>, mut p: *mut Node) {
        let this = (this.as_ptr() as *mut std_shared_ptr_Node_);
        std_shared_ptr_Node_::__share_42_struct_Node_class_std_enable_shared_from_this_struct_Node_(
            LvalueRef::bind(this),
            p,
            FalseType,
            0,
        );
    }
}
impl Destructible for std_shared_ptr_Node_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_Node_);
        std___control_block::release((*this).block_);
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_const_Node_ {
    pointer_: *const Node,
    block_: *mut std___control_block,
}
impl std_shared_ptr_const_Node_ {}
impl std_shared_ptr_int_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut i32,
        mut deleter: FnPtr<fn(*mut i32)>,
    ) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write((base_ptr!({ let __p: *mut std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__  = Box::leak(Box::new(<std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__ >::zero_init())); std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__::constructor_1(__p, p , LvalueRef::bind(& mut deleter )) ;
__p } , __base) as *mut std___control_block ) );
        std_shared_ptr_int_::__share_this_44_int(LvalueRef::bind(this), p);
    }
}
impl std_shared_ptr_int_ {
    pub unsafe fn constructor_4_2(
        this: *mut Self,
        mut p: *mut i32,
        mut deleter: Option<unsafe fn(*mut i32)>,
    ) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(
            (base_ptr!(
                {
                    let __p: *mut std___deleter_block_int_ptr__void__ptr__int_ptr__ = Box::leak(
                        Box::new(<std___deleter_block_int_ptr__void__ptr__int_ptr__>::zero_init()),
                    );
                    std___deleter_block_int_ptr__void__ptr__int_ptr__::constructor_1(
                        __p,
                        p,
                        LvalueRef::bind(&mut deleter),
                    );
                    __p
                },
                __base
            ) as *mut std___control_block),
        );
        std_shared_ptr_int_::__share_this_44_int(LvalueRef::bind(this), p);
    }
}
impl std_shared_ptr_int_ {
    pub unsafe fn constructor_8_3(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_Der_>>,
        mut p: *mut i32,
    ) {
        let other = (other.as_ptr() as *const std_shared_ptr_Der_);
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_int_ {
    pointer_: *mut i32,
    block_: *mut std___control_block,
}
impl std_shared_ptr_int_ {
    pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_int_>>) {
        let other = (other.as_ptr() as *const std_shared_ptr_int_);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_int_>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_int_);
        let other = (other.as_ptr() as *mut std_shared_ptr_int_);
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std_shared_ptr_int_);
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    pub unsafe fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const std_shared_ptr_int_);
        return if ((*this).block_).is_null() {
            0_i64
        } else {
            (*(*this).block_).uses
        };
    }
    pub unsafe fn reset_27_int_void__ptr__int_ptr__void(
        this: LvalueRef<Self>,
        mut p: *mut i32,
        mut deleter: Option<unsafe fn(*mut i32)>,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_int_);
        {
            temporary!(__tmp_2: std_shared_ptr_int_ = ZeroInitialization::zero_init());
            std_shared_ptr_int_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_2,
                        std_shared_ptr_int_::constructor_4_2(&raw mut __tmp_2, p, deleter)
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
    }
    unsafe fn __share_43_int_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut i32,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_int_);
    }
    unsafe fn __share_this_44_int(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = (this.as_ptr() as *mut std_shared_ptr_int_);
        std_shared_ptr_int_::__share_43_int_struct_std_integral_constant__Bool__false_(
            LvalueRef::bind(this),
            p,
            FalseType,
            0_i64,
        );
    }
}
impl Destructible for std_shared_ptr_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_int_);
        std___control_block::release((*this).block_);
    }
}
impl std_shared_ptr_Base_ {
    pub unsafe fn constructor_8_1(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_const_Base_>>,
        mut p: *mut Base,
    ) {
        let other = (other.as_ptr() as *const std_shared_ptr_const_Base_);
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
}
impl std_shared_ptr_Base_ {
    pub unsafe fn constructor_13_2(this: *mut Self, other: RvalueRef<std_shared_ptr_Der_>) {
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
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_Base_ {
    pointer_: *mut Base,
    block_: *mut std___control_block,
}
impl std_shared_ptr_Base_ {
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
}
impl Destructible for std_shared_ptr_Base_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_Base_);
        std___control_block::release((*this).block_);
    }
}
impl std_shared_ptr_Der_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Der) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_)
            .write(std_shared_ptr_Der_::__new_block_40_struct_Der(p, FalseType));
        std_shared_ptr_Der_::__share_this_44_struct_Der(LvalueRef::bind(this), p);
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
#[is_three_way_comparable]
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
    unsafe fn __new_block_40_struct_Der(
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
    unsafe fn __share_43_struct_Der_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut Der,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_Der_);
    }
    unsafe fn __share_this_44_struct_Der(this: LvalueRef<Self>, mut p: *mut Der) {
        let this = (this.as_ptr() as *mut std_shared_ptr_Der_);
        std_shared_ptr_Der_::__share_43_struct_Der_struct_std_integral_constant__Bool__false_(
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
impl std_shared_ptr_const_Base_ {
    pub unsafe fn constructor_11_1(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_Base_>>) {
        let other = (other.as_ptr() as *const std_shared_ptr_Base_);
        (&raw mut (*this).pointer_).write(((*other).pointer_).cast_const());
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_const_Base_ {
    pointer_: *const Base,
    block_: *mut std___control_block,
}
impl std_shared_ptr_const_Base_ {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *const Base {
        let this = (this.as_ptr() as *const std_shared_ptr_const_Base_);
        return (*this).pointer_;
    }
}
impl Destructible for std_shared_ptr_const_Base_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_const_Base_);
        std___control_block::release((*this).block_);
    }
}
impl std_shared_ptr_intarrarr_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_intarrarr_::__new_block_41_int(p, TrueType));
        std_shared_ptr_intarrarr_::__share_this_44_int(LvalueRef::bind(this), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_intarrarr_ {
    pointer_: *mut i32,
    block_: *mut std___control_block,
}
impl std_shared_ptr_intarrarr_ {
    pub unsafe fn operator_index_32_int(
        this: LvalueRef<Const<Self>>,
        mut i: isize,
    ) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std_shared_ptr_intarrarr_);
        return LvalueRef::bind(&mut (*(*this).pointer_.offset((i) as isize)));
    }
    unsafe fn __new_block_41_int(mut p: *mut i32, mut _a1: TrueType) -> *mut std___control_block {
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(
                (base_ptr!(
                    {
                        let __p: *mut std___array_block_int_ =
                            Box::leak(Box::new(<std___array_block_int_>::zero_init()));
                        std___array_block_int_::constructor_1(__p, p);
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
                        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p,
                            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                / ::std::mem::size_of::<i32>(),
                        )))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_43_int_struct_std_integral_constant__Bool__true_(
        this: LvalueRef<Self>,
        mut _a0: *mut i32,
        mut _a1: TrueType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_intarrarr_);
    }
    unsafe fn __share_this_44_int(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = (this.as_ptr() as *mut std_shared_ptr_intarrarr_);
        std_shared_ptr_intarrarr_::__share_43_int_struct_std_integral_constant__Bool__true_(
            LvalueRef::bind(this),
            p,
            TrueType,
            0_i64,
        );
    }
}
impl Destructible for std_shared_ptr_intarrarr_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_intarrarr_);
        std___control_block::release((*this).block_);
    }
}
impl std_shared_ptr_void_ {
    pub unsafe fn constructor_13_1(this: *mut Self, other: RvalueRef<std_shared_ptr_Der_>) {
        let other = (other.as_ptr() as *mut std_shared_ptr_Der_);
        (&raw mut (*this).pointer_).write(((*other).pointer_ as *mut ::libc::c_void));
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_void_ {
    pointer_: *mut ::libc::c_void,
    block_: *mut std___control_block,
}
impl std_shared_ptr_void_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_void_>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_void_);
        let other = (other.as_ptr() as *mut std_shared_ptr_void_);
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
        let this = (this.as_ptr() as *mut std_shared_ptr_void_);
        {
            temporary!(__tmp_3: std_shared_ptr_void_ = ZeroInitialization::zero_init());
            std_shared_ptr_void_::swap(
                LvalueRef::bind(&mut (*(temporary!(__tmp_3 = <std_shared_ptr_void_>::default())))),
                LvalueRef::bind(&mut (*this)),
            )
        };
    }
}
impl Destructible for std_shared_ptr_void_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_void_);
        std___control_block::release((*this).block_);
    }
}
impl Default for std_shared_ptr_void_ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_void_ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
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
            std_shared_ptr_Node_::constructor_14_3(__return, LvalueRef::bind(&(*this)));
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
            temporary!(__tmp_4: std_weak_ptr_Node_ = ZeroInitialization::zero_init());
            std_weak_ptr_Node_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_4,
                        std_weak_ptr_Node_::constructor_4_1(
                            &raw mut __tmp_4,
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
#[derive(CppRecord)]
pub struct std_weak_ptr_const_Node_ {
    pointer_: *const Node,
    block_: *mut std___control_block,
}
impl std_weak_ptr_const_Node_ {}
pub unsafe fn __shared_from_this_base_1(
    mut base: *const std_enable_shared_from_this_Node_,
) -> *const std_enable_shared_from_this_Node_ {
    return base;
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, MoveAssignable)]
pub struct std_enable_shared_from_this_Node_ {
    weak_this_: std_weak_ptr_Node_,
}
impl std_enable_shared_from_this_Node_ {
    pub unsafe fn shared_from_this_1(this: LvalueRef<Self>, __return: *mut std_shared_ptr_Node_) {
        let this = (this.as_ptr() as *mut std_enable_shared_from_this_Node_);
        std_shared_ptr_Node_::constructor_14_3(__return, LvalueRef::bind(&(*this).weak_this_));
        return;
    }
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std_enable_shared_from_this_Node_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_enable_shared_from_this_Node_);
        (&raw mut (*this).weak_this_).write(<std_weak_ptr_Node_>::default());
    }
    pub unsafe fn __share_5_struct_Node(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<std_shared_ptr_Node_>>,
    ) {
        let this = (this.as_ptr() as *const std_enable_shared_from_this_Node_);
        let p = (p.as_ptr() as *const std_shared_ptr_Node_);
        if std_weak_ptr_Node_::expired(LvalueRef::bind(
            &raw const (*(&raw const (*this).weak_this_).cast_mut()),
        )) {
            std_weak_ptr_Node_::operator_assign_10_struct_Node_void(
                LvalueRef::bind(&raw mut (*(&raw const (*this).weak_this_).cast_mut())),
                LvalueRef::bind(p),
            );
        }
    }
}
impl CopyAssignable for std_enable_shared_from_this_Node_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<std_enable_shared_from_this_Node_>>,
    ) -> LvalueRef<std_enable_shared_from_this_Node_> {
        let this = (this.as_ptr() as *mut std_enable_shared_from_this_Node_);
        let _a0 = (_a0.as_ptr() as *const std_enable_shared_from_this_Node_);
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for std_enable_shared_from_this_Node_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_enable_shared_from_this_Node_);
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).weak_this_));
    }
}
impl Default for std_enable_shared_from_this_Node_ {
    fn default() -> Self {
        unsafe {
            std_enable_shared_from_this_Node_ {
                weak_this_: <std_weak_ptr_Node_>::default(),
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
pub struct std___array_block_int_ {
    pub __base: std___control_block,
    pointer_: *mut i32,
}
impl std___array_block_int_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___array_block_int_>(c"St13__array_blockIiE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std___array_block_int_, __base)
                as *mut std___array_block_int_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___array_block_int_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return (base_ptr!(__p, __base) as *mut std___control_block).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___array_block_int_, __base)
                as *mut std___array_block_int_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___array_block_int_, __base)
                as *mut std___array_block_int_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___array_block_int_::dispose(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *mut std___control_block),
                    std___array_block_int_,
                    __base
                ) as *mut std___array_block_int_),
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___array_block_int_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *mut std___array_block_int_), __base)
                as *mut std___control_block),
        ))
    }
}
impl Upcast<std___control_block> for std___array_block_int_ {
    unsafe fn upcast(__p: *mut std___array_block_int_) -> *mut std___control_block {
        (base_ptr!(__p, __base) as *mut std___control_block)
    }
}
impl Downcast<std___array_block_int_> for std___control_block {
    unsafe fn downcast(__p: *mut std___control_block) -> *mut std___array_block_int_ {
        (derived_ptr!(__p, std___array_block_int_, __base) as *mut std___array_block_int_)
    }
}
impl Polymorphic for std___array_block_int_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___array_block_int_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___array_block_int_ {
    unsafe fn delete_virtual(__p: *mut std___array_block_int_) {
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___array_block_int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___array_block_int_>) {
        let __p = (this.as_ptr() as *mut std___array_block_int_);
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___array_block_int_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut i32) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___array_block_int_::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___array_block_int_);
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<i32>(),
                )))
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___array_block_int_>>) {
        let _a0 = (_a0.as_ptr() as *const std___array_block_int_);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___array_block_int_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___array_block_int_>) {
        let _a0 = (_a0.as_ptr() as *mut std___array_block_int_);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___array_block_int_::__VTABLE_0));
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
pub struct std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__ {
    pub __base: std___control_block,
    pointer_: *mut i32,
    deleter_: FnPtr<fn(*mut i32)>,
}
impl std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<
            std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__,
        >(c"St15__deleter_blockIPiZ4mainE3$_0E"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__,
                __base
            )
                as *mut std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__,
                >()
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
                std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__,
                __base
            )
                as *mut std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__,
                __base
            )
                as *mut std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__::dispose(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___control_block ), std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__, __base) as *mut std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__ )), )
        },
        deleter: |__this, __a0| unsafe {
            std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__::deleter(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___control_block ), std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__, __base) as *mut std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__ )), __a0,)
        },
    };
    pub unsafe fn dispose_virtual(
        this: LvalueRef<std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__ ), __base) as *mut std___control_block )), )
    }
    pub unsafe fn deleter_virtual(
        this: LvalueRef<std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        std___control_block::deleter_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__ ), __base) as *mut std___control_block )), __a0,)
    }
}
impl Upcast<std___control_block>
    for std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__
{
    unsafe fn upcast(
        __p: *mut std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__,
    ) -> *mut std___control_block {
        (base_ptr!(__p, __base) as *mut std___control_block)
    }
}
impl Downcast<std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__>
    for std___control_block
{
    unsafe fn downcast(
        __p: *mut std___control_block,
    ) -> *mut std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__ {
        (derived_ptr!(
            __p,
            std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__,
            __base
        )
            as *mut std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__)
    }
}
impl Polymorphic for std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__ {
    unsafe fn delete_virtual(
        __p: *mut std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__>,
    ) {
        let __p = (this.as_ptr()
            as *mut std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__);
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut p: *mut i32,
        deleter: LvalueRef<FnPtr<fn(*mut i32)>>,
    ) {
        let deleter = (deleter.as_ptr() as *mut FnPtr<fn(*mut i32)>);
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).deleter_).write((*deleter).move_from());
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__);
        ({
            let _q: *mut i32 = (*this).pointer_;
            (*this).deleter_.call(_q)
        });
    }
    pub unsafe fn deleter(
        this: LvalueRef<Self>,
        type_: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let this = (this.as_ptr()
            as *mut std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__);
        let type_ = (type_.as_ptr() as *const std_type_info);
        return if std_type_info::operator_eq(
            LvalueRef::bind(&raw const (*type_)),
            LvalueRef::bind(
                ((type_info_of_2(c"Z4mainE3$_0".as_ptr())).as_ptr() as *const std_type_info),
            ),
        ) {
            ((&mut (*this).deleter_) as *mut _ as *mut ::libc::c_void)
        } else {
            std::ptr::null_mut()
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        (&raw mut (*this).deleter_).write((*_a0).deleter_.copy_from());
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        (&raw mut (*this).deleter_).write((*_a0).deleter_.move_from());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___deleter_block_int_ptr__void__ptr__int_ptr__ {
    pub __base: std___control_block,
    pointer_: *mut i32,
    deleter_: Option<unsafe fn(*mut i32)>,
}
impl std___deleter_block_int_ptr__void__ptr__int_ptr__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___deleter_block_int_ptr__void__ptr__int_ptr__>(
            c"St15__deleter_blockIPiPFvS0_EE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___deleter_block_int_ptr__void__ptr__int_ptr__,
                __base
            ) as *mut std___deleter_block_int_ptr__void__ptr__int_ptr__);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<std___deleter_block_int_ptr__void__ptr__int_ptr__>()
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
                std___deleter_block_int_ptr__void__ptr__int_ptr__,
                __base
            ) as *mut std___deleter_block_int_ptr__void__ptr__int_ptr__);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___deleter_block_int_ptr__void__ptr__int_ptr__,
                __base
            ) as *mut std___deleter_block_int_ptr__void__ptr__int_ptr__);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___deleter_block_int_ptr__void__ptr__int_ptr__::dispose(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *mut std___control_block),
                    std___deleter_block_int_ptr__void__ptr__int_ptr__,
                    __base
                ) as *mut std___deleter_block_int_ptr__void__ptr__int_ptr__),
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___deleter_block_int_ptr__void__ptr__int_ptr__::deleter(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *mut std___control_block),
                        std___deleter_block_int_ptr__void__ptr__int_ptr__,
                        __base
                    )
                        as *mut std___deleter_block_int_ptr__void__ptr__int_ptr__),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(
        this: LvalueRef<std___deleter_block_int_ptr__void__ptr__int_ptr__>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *mut std___deleter_block_int_ptr__void__ptr__int_ptr__),
                __base
            ) as *mut std___control_block),
        ))
    }
    pub unsafe fn deleter_virtual(
        this: LvalueRef<std___deleter_block_int_ptr__void__ptr__int_ptr__>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        std___control_block::deleter_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *mut std___deleter_block_int_ptr__void__ptr__int_ptr__),
                    __base
                ) as *mut std___control_block),
            ),
            __a0,
        )
    }
}
impl Upcast<std___control_block> for std___deleter_block_int_ptr__void__ptr__int_ptr__ {
    unsafe fn upcast(
        __p: *mut std___deleter_block_int_ptr__void__ptr__int_ptr__,
    ) -> *mut std___control_block {
        (base_ptr!(__p, __base) as *mut std___control_block)
    }
}
impl Downcast<std___deleter_block_int_ptr__void__ptr__int_ptr__> for std___control_block {
    unsafe fn downcast(
        __p: *mut std___control_block,
    ) -> *mut std___deleter_block_int_ptr__void__ptr__int_ptr__ {
        (derived_ptr!(
            __p,
            std___deleter_block_int_ptr__void__ptr__int_ptr__,
            __base
        ) as *mut std___deleter_block_int_ptr__void__ptr__int_ptr__)
    }
}
impl Polymorphic for std___deleter_block_int_ptr__void__ptr__int_ptr__ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___deleter_block_int_ptr__void__ptr__int_ptr__,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___deleter_block_int_ptr__void__ptr__int_ptr__ {
    unsafe fn delete_virtual(__p: *mut std___deleter_block_int_ptr__void__ptr__int_ptr__) {
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___deleter_block_int_ptr__void__ptr__int_ptr__ {
    unsafe fn destroy_virtual(this: LvalueRef<std___deleter_block_int_ptr__void__ptr__int_ptr__>) {
        let __p = (this.as_ptr() as *mut std___deleter_block_int_ptr__void__ptr__int_ptr__);
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___deleter_block_int_ptr__void__ptr__int_ptr__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut p: *mut i32,
        deleter: LvalueRef<Option<unsafe fn(*mut i32)>>,
    ) {
        let deleter = (deleter.as_ptr() as *mut Option<unsafe fn(*mut i32)>);
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___deleter_block_int_ptr__void__ptr__int_ptr__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).deleter_).write((*deleter));
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___deleter_block_int_ptr__void__ptr__int_ptr__);
        ({
            let _arg0: *mut i32 = (*this).pointer_;
            ((*this).deleter_).unwrap()(_arg0)
        });
    }
    pub unsafe fn deleter(
        this: LvalueRef<Self>,
        type_: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let this = (this.as_ptr() as *mut std___deleter_block_int_ptr__void__ptr__int_ptr__);
        let type_ = (type_.as_ptr() as *const std_type_info);
        return if std_type_info::operator_eq(
            LvalueRef::bind(&raw const (*type_)),
            LvalueRef::bind(
                ((type_info_of_2(c"PFvPiE".as_ptr())).as_ptr() as *const std_type_info),
            ),
        ) {
            ((&mut (*this).deleter_) as *mut _ as *mut ::libc::c_void)
        } else {
            std::ptr::null_mut()
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___deleter_block_int_ptr__void__ptr__int_ptr__>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___deleter_block_int_ptr__void__ptr__int_ptr__);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___deleter_block_int_ptr__void__ptr__int_ptr__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        (&raw mut (*this).deleter_).write(((*_a0).deleter_));
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___deleter_block_int_ptr__void__ptr__int_ptr__>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___deleter_block_int_ptr__void__ptr__int_ptr__);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___deleter_block_int_ptr__void__ptr__int_ptr__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        (&raw mut (*this).deleter_).write(((*_a0).deleter_));
    }
}
impl std_shared_ptr_Node_ {}
impl std_shared_ptr_Node_ {}
impl std_shared_ptr_Node_ {}
impl std_shared_ptr_int_ {}
impl std_shared_ptr_int_ {}
impl std_shared_ptr_int_ {}
impl std_shared_ptr_Base_ {}
impl std_shared_ptr_Base_ {}
impl std_shared_ptr_Der_ {}
impl std_shared_ptr_Der_ {}
impl std_shared_ptr_const_Base_ {}
impl std_shared_ptr_intarrarr_ {}
impl std_shared_ptr_void_ {}
impl std_weak_ptr_Node_ {}
pub unsafe fn make_shared_3(__return: *mut std_shared_ptr_Node_, args: RvalueRef<i32>) {
    let args = (args.as_ptr() as *mut i32);
    let mut p: *mut Node = {
        let __p: *mut Node = Box::leak(Box::new(<Node>::zero_init()));
        Node::constructor_1(__p, (*args));
        __p
    };
    std_shared_ptr_Node_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn make_shared_4(__return: *mut std_shared_ptr_Der_) {
    let mut p: *mut Der = {
        let __p: *mut Der = Box::leak(Box::new(<Der>::zero_init()));
        Der::constructor_1(__p);
        __p
    };
    std_shared_ptr_Der_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn static_pointer_cast_5(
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
pub unsafe fn const_pointer_cast_6(
    __return: *mut std_shared_ptr_Base_,
    p: LvalueRef<Const<std_shared_ptr_const_Base_>>,
) {
    let p = (p.as_ptr() as *const std_shared_ptr_const_Base_);
    std_shared_ptr_Base_::constructor_8_1(
        __return,
        LvalueRef::bind(p),
        (std_shared_ptr_const_Base_::get(LvalueRef::bind(&raw const (*p)))).cast_mut(),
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
    a: LvalueRef<Const<std_shared_ptr_Node_>>,
    b: LvalueRef<Const<std_shared_ptr_Node_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_shared_ptr_Node_);
    let b = (b.as_ptr() as *const std_shared_ptr_Node_);
    return ((std_shared_ptr_Node_::get(LvalueRef::bind(&raw const (*a))))
        == (std_shared_ptr_Node_::get(LvalueRef::bind(&raw const (*b)))));
}
pub unsafe fn operator_eq_9(
    p: LvalueRef<Const<std_shared_ptr_Node_>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = (p.as_ptr() as *const std_shared_ptr_Node_);
    return !(std_shared_ptr_Node_::to_bool(LvalueRef::bind(&raw const (*p))));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Node {
    pub __base: std_enable_shared_from_this_Node_,
    pub v: i32,
}
impl Upcast<std_enable_shared_from_this_Node_> for Node {
    unsafe fn upcast(__p: *mut Node) -> *mut std_enable_shared_from_this_Node_ {
        (base_ptr!(__p, __base) as *mut std_enable_shared_from_this_Node_)
    }
}
impl Downcast<Node> for std_enable_shared_from_this_Node_ {
    unsafe fn downcast(__p: *mut std_enable_shared_from_this_Node_) -> *mut Node {
        (derived_ptr!(__p, Node, __base) as *mut Node)
    }
}
impl Node {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).__base).write(<std_enable_shared_from_this_Node_>::default());
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn self_(this: LvalueRef<Self>, __return: *mut std_shared_ptr_Node_) {
        let this = (this.as_ptr() as *mut Node);
        std_enable_shared_from_this_Node_::shared_from_this_1(
            LvalueRef::bind(&raw mut (*this).__base),
            __return,
        );
        return;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Node>>) {
        let _a0 = (_a0.as_ptr() as *const Node);
        std_enable_shared_from_this_Node_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).v).write((*_a0).v);
    }
}
impl Destructible for Node {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Node);
        libc::printf(c"~%d\n".as_ptr() as *const libc::c_char, ((*this).v));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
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
        libc::printf(c"~Base\n".as_ptr() as *const libc::c_char);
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
        (&raw mut (*this).x).write(9);
    }
}
impl Destructible for Der {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Der);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Der::__VTABLE_0));
        libc::printf(c"~Der\n".as_ptr() as *const libc::c_char);
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub unsafe fn del_10(mut p: *mut i32) {
    libc::printf(c"del %d\n".as_ptr() as *const libc::c_char, (*p));
    {
        let __p = p;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Closer {
    __empty: u8,
}
impl Closer {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut f: *mut ::libc::FILE) {
        let this = (this.as_ptr() as *const Closer);
        libc::printf(c"close\n".as_ptr() as *const libc::c_char);
        libc::fclose((f));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(n, (std_shared_ptr_Node_), |n| {
        temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_5 = 1);
            make_shared_3(n, RvalueRef::bind(&mut __tmp_5))
        })
    });
    object!(m, (std_shared_ptr_Node_), |m| Node::self_(
        LvalueRef::bind(
            &raw mut (*std_shared_ptr_Node_::operator_arrow(LvalueRef::bind(&raw const n),))
        ),
        m,
    ));
    libc::printf(
        c"%ld %d\n".as_ptr() as *const libc::c_char,
        (std_shared_ptr_Node_::use_count(LvalueRef::bind(&raw const n))),
        (({
            let _a: *const std_shared_ptr_Node_ = &m;
            operator_eq_8(LvalueRef::bind(_a), LvalueRef::bind(&n))
        }) as i32),
    );
    {
        object!(
            p,
            std_shared_ptr_int_::constructor_4_1(
                (Box::leak(Box::new(5)) as *mut i32),
                FnPtr::<fn(*mut i32)>::new(|mut q: *mut i32| {
                    unsafe {
                        libc::printf(c"lambda %d\n".as_ptr() as *const libc::c_char, (*q));
                        {
                            let __p = q;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                })
            )
        );
        object!(q, std_shared_ptr_int_::constructor_10(LvalueRef::bind(&p)));
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (*((std_shared_ptr_int_::operator_deref(LvalueRef::bind(&raw const q))).as_ptr()
                as *mut i32)),
        );
    }
    {
        object!(
            p,
            std_shared_ptr_int_::constructor_4_2(
                (Box::leak(Box::new(6)) as *mut i32),
                Some(del_10 as unsafe fn(*mut i32))
            )
        );
        std_shared_ptr_int_::reset_27_int_void__ptr__int_ptr__void(
            LvalueRef::bind(&raw mut p),
            (Box::leak(Box::new(7)) as *mut i32),
            Some(del_10 as unsafe fn(*mut i32)),
        );
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (*((std_shared_ptr_int_::operator_deref(LvalueRef::bind(&raw const p))).as_ptr()
                as *mut i32)),
        );
    }
    {
        object!(u, (std_unique_ptr_int__void__ptr__int_ptr__), |u| {
            temporary!(__tmp_6: Option<unsafe fn(*mut i32 ,)> = ZeroInitialization::zero_init());
            std_unique_ptr_int__void__ptr__int_ptr__::constructor_5_1(
                u,
                (Box::leak(Box::new(8)) as *mut i32),
                RvalueRef::bind(temporary!(__tmp_6 = Some(del_10 as unsafe fn(*mut i32)))),
            )
        });
        (*((std_unique_ptr_int__void__ptr__int_ptr__::operator_deref(LvalueRef::bind(&raw const u)))
            .as_ptr() as *mut i32)) += 1;
    }
    {
        object!(
            f,
            std_unique_ptr__IO_FILE__Closer_::constructor_3_1(libc::fopen(
                (c"/dev/null".as_ptr()),
                (c"r".as_ptr())
            ))
        );
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (!({
                let _p: *const std_unique_ptr__IO_FILE__Closer_ = &f;
                operator_eq_0(LvalueRef::bind(_p), std::ptr::null_mut())
            }) as i32),
        );
    }
    {
        object!(
            f,
            (std_unique_ptr__IO_FILE__int__ptr___IO_FILE_ptr__),
            |f| {
                temporary!(__tmp_7: Option<unsafe fn(*mut ::libc::FILE ,) -> i32 > = ZeroInitialization::zero_init());
                std_unique_ptr__IO_FILE__int__ptr___IO_FILE_ptr__::constructor_5_1(
                    f,
                    libc::fopen((c"/dev/null".as_ptr()), (c"r".as_ptr())),
                    RvalueRef::bind(temporary!(
                        __tmp_7 = (Some(fclose_pointer_11 as unsafe fn(*mut ::libc::FILE) -> i32))
                    )),
                )
            }
        );
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (std_unique_ptr__IO_FILE__int__ptr___IO_FILE_ptr__::to_bool(LvalueRef::bind(
                &raw const f,
            )) as i32),
        );
    }
    object!(b, (std_shared_ptr_Base_), |b| {
        temporary!(__tmp_8: std_shared_ptr_Der_ = ZeroInitialization::zero_init());
        std_shared_ptr_Base_::constructor_13_2(
            b,
            RvalueRef::bind(temporary!(__tmp_8, make_shared_4(&raw mut __tmp_8,))),
        )
    });
    object!(d, (std_shared_ptr_Der_), |d| dynamic_pointer_cast_7(
        d,
        LvalueRef::bind(&b),
    ));
    object!(s, (std_shared_ptr_Der_), |s| static_pointer_cast_5(
        s,
        LvalueRef::bind(&b),
    ));
    object!(
        cb,
        std_shared_ptr_const_Base_::constructor_11_1(LvalueRef::bind(&b))
    );
    object!(nc, (std_shared_ptr_Base_), |nc| const_pointer_cast_6(
        nc,
        LvalueRef::bind(&cb),
    ));
    libc::printf(
        c"%d %d %d %ld\n".as_ptr() as *const libc::c_char,
        ((*std_shared_ptr_Der_::operator_arrow(LvalueRef::bind(&raw const d))).x),
        (Der::f_virtual(LvalueRef::bind(
            &raw const (*(std_shared_ptr_Der_::operator_arrow(LvalueRef::bind(&raw const s)))
                .cast_const()),
        ))),
        (Base::f_virtual(LvalueRef::bind(
            &raw const (*(std_shared_ptr_Base_::operator_arrow(LvalueRef::bind(&raw const nc)))
                .cast_const()),
        ))),
        (std_shared_ptr_Base_::use_count(LvalueRef::bind(&raw const b))),
    );
    object!(
        alias,
        std_shared_ptr_int_::constructor_8_3(
            LvalueRef::bind(&d),
            (&mut (*std_shared_ptr_Der_::operator_arrow(LvalueRef::bind(&raw const d),)).x
                as *mut i32)
        )
    );
    (*((std_shared_ptr_int_::operator_deref(LvalueRef::bind(&raw const alias))).as_ptr()
        as *mut i32)) = 4;
    libc::printf(
        c"%d %ld\n".as_ptr() as *const libc::c_char,
        (Base::f_virtual(LvalueRef::bind(
            &raw const (*(std_shared_ptr_Base_::operator_arrow(LvalueRef::bind(&raw const b)))
                .cast_const()),
        ))),
        (std_shared_ptr_int_::use_count(LvalueRef::bind(&raw const alias))),
    );
    object!(w, std_weak_ptr_Node_::constructor_4_1(LvalueRef::bind(&n)));
    std_shared_ptr_Node_::reset(LvalueRef::bind(&raw mut n));
    std_shared_ptr_Node_::reset(LvalueRef::bind(&raw mut m));
    {
        temporary!(__tmp_9: std_shared_ptr_Node_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            (std_weak_ptr_Node_::expired(LvalueRef::bind(&raw const w)) as i32),
            (({
                temporary!(
                    __tmp_9,
                    std_weak_ptr_Node_::lock(LvalueRef::bind(&raw const w), &raw mut __tmp_9,)
                );
                operator_eq_9(LvalueRef::bind(&mut __tmp_9), std::ptr::null_mut())
            }) as i32),
        )
    };
    object!(
        arr,
        std_shared_ptr_intarrarr_::constructor_3_1(Box::leak(Box::new([1, 2, 3,])).as_mut_ptr())
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*((std_shared_ptr_intarrarr_::operator_index_32_int(
            LvalueRef::bind(&raw const arr),
            2_isize,
        ))
        .as_ptr() as *mut i32)),
    );
    object!(v, (std_shared_ptr_void_), |v| {
        temporary!(__tmp_10: std_shared_ptr_Der_ = ZeroInitialization::zero_init());
        std_shared_ptr_void_::constructor_13_1(
            v,
            RvalueRef::bind(temporary!(__tmp_10, make_shared_4(&raw mut __tmp_10,))),
        )
    });
    std_shared_ptr_void_::reset(LvalueRef::bind(&raw mut v));
    libc::printf(c"end\n".as_ptr() as *const libc::c_char);
    0
}
pub unsafe fn fclose_pointer_11(mut arg0: *mut ::libc::FILE) -> i32 {
    return libc::fclose((arg0));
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
impl CopyAssignable for std_shared_ptr_Base_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Base_::copy_assign is never defined")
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
impl CopyAssignable for std_shared_ptr_Node_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Node_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_Node_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Node_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_const_Base_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_const_Base_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_const_Base_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_const_Base_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_const_Node_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_const_Node_::copy_assign is never defined")
    }
}
impl Destructible for std_shared_ptr_const_Node_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        unreachable!("std_shared_ptr_const_Node_::destroy is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_const_Node_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_const_Node_::move_assign is never defined")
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
impl CopyAssignable for std_shared_ptr_intarrarr_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarrarr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_intarrarr_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarrarr_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_void_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_void_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_void_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_void_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr__IO_FILE__Closer_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr__IO_FILE__Closer_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr__IO_FILE__int__ptr___IO_FILE_ptr__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr__IO_FILE__int__ptr___IO_FILE_ptr__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_int__void__ptr__int_ptr__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__void__ptr__int_ptr__::move_assign is never defined")
    }
}
impl CopyAssignable for std_weak_ptr_Node_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_Node_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_weak_ptr_Node_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_Node_::move_assign is never defined")
    }
}
impl CopyAssignable for std_weak_ptr_const_Node_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_const_Node_::copy_assign is never defined")
    }
}
impl Destructible for std_weak_ptr_const_Node_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        unreachable!("std_weak_ptr_const_Node_::destroy is never defined")
    }
}
impl MoveAssignable for std_weak_ptr_const_Node_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_const_Node_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
