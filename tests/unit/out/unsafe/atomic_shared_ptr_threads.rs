#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type std_memory_order = i32;
pub const std_memory_order_relaxed: std_memory_order = 0;
pub const std_memory_order_consume: std_memory_order = 1;
pub const std_memory_order_acquire: std_memory_order = 2;
pub const std_memory_order_release: std_memory_order = 3;
pub const std_memory_order_acq_rel: std_memory_order = 4;
pub const std_memory_order_seq_cst: std_memory_order = 5;
pub static mut memory_order_seq_cst_0: libcc2rs::LazyStatic<std_memory_order> =
    libcc2rs::LazyStatic::new(|| unsafe { std_memory_order_seq_cst });
pub unsafe fn __cpp2rust_clear_padding_1(_a0: LvalueRef<i32>) {
    let _a0 = _a0.as_ptr() as *mut i32;
}
impl std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        std___cpp2rust_atomic_object_int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(value),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
    pub __base: std___cpp2rust_atomic_object_int_,
}
impl std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> i32 {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__;
        return ::libcc2rs::atomic_load_unsafe(std___cpp2rust_atomic_object_int_::__object(
            LvalueRef::bind(&raw const (*this).__base),
        ));
    }
}
impl Default for std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
                __base: <std___cpp2rust_atomic_object_int_>::default(),
            }
        }
    }
}
impl std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::constructor_2_1(
            &raw mut (*this).__base,
            LvalueRef::bind(value),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
    pub __base: std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__,
}
impl std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn operator_inc_10(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__;
        return {
            let __p = std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(
                &raw const (*this).__base.__base,
            ));
            let __a = 1;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: i32| __v.wrapping_add(__a)).1
        };
    }
    pub unsafe fn operator_dec_11(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__;
        return {
            let __p = std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(
                &raw const (*this).__base.__base,
            ));
            let __a = 1;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: i32| __v.wrapping_sub(__a)).1
        };
    }
}
impl Default for std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
                __base:
                    <std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>::default(
                    ),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_object_int_ {
    value_: i32,
}
impl std___cpp2rust_atomic_object_int_ {
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(this: *mut Self, value: LvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        (&raw mut (*this).value_).write(*value);
        {
            __cpp2rust_clear_padding_1(LvalueRef::bind(&mut (*this).value_));
        }
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std___cpp2rust_atomic_object_int_;
        return &mut (*(&raw const (*this).value_).cast_mut()) as *mut i32;
    }
}
impl Default for std___cpp2rust_atomic_object_int_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_atomic_object_int_ { value_: 0_i32 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_atomic_int_ {
    pub __base: std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__,
}
impl std_atomic_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: i32) {
        std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::constructor_2_1(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut value),
        );
    }
}
impl Default for std_atomic_int_ {
    fn default() -> Self {
        unsafe {
            std_atomic_int_ {
                __base:
                    <std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>::default(
                    ),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct std_atomic_std_shared_ptr_A__ {
    pub __base: std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__,
}
impl std_atomic_std_shared_ptr_A__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, value: ParameterObject<std_shared_ptr_A_>) {
        let value = value.as_ptr() as *mut std_shared_ptr_A_;
        {
            temporary!(__tmp_0: std_shared_ptr_A_ = ZeroInitialization::zero_init());
            std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__::constructor_2(
                &raw mut (*this).__base,
                ParameterObject::bind(temporary!(
                    __tmp_0,
                    std_shared_ptr_A_::constructor_12(&raw mut __tmp_0, RvalueRef::bind(value))
                )),
            )
        };
    }
    pub unsafe fn operator_assign_7(this: LvalueRef<Self>, mut _a0: *mut ::libc::c_void) {
        let this = this.as_ptr() as *mut std_atomic_std_shared_ptr_A__;
        {
            temporary!(__tmp_1: std_shared_ptr_A_ = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*this).__base;
                temporary!(
                    __tmp_1,
                    std_shared_ptr_A_::constructor_2(&raw mut __tmp_1, std::ptr::null_mut())
                );
                std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__::store(
                    LvalueRef::bind(__object),
                    ParameterObject::bind(&mut __tmp_1),
                    *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_0),
                )
            }
        };
    }
}
impl Default for std_atomic_std_shared_ptr_A__ {
    fn default() -> Self {
        unsafe {
            std_atomic_std_shared_ptr_A__ {
                __base: <std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__>::default(),
            }
        }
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
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std___control_block_ptr_ {
    __empty: EmptyObject,
}
impl std_less_std___control_block_ptr_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<*mut std___control_block>>,
        b: LvalueRef<Const<*mut std___control_block>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_std___control_block_ptr_;
        let a = a.as_ptr() as *const *mut std___control_block;
        let b = b.as_ptr() as *const *mut std___control_block;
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
pub unsafe fn __invoke_4(f: RvalueRef<FnPtr<fn()>>) {
    let f = f.as_ptr() as *mut FnPtr<fn()>;
    {
        (*f).call();
        return;
    }
}
pub unsafe fn __invoke_5(f: RvalueRef<FnPtr<fn()>>) {
    let f = f.as_ptr() as *mut FnPtr<fn()>;
    {
        (*f).call();
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple__ {
    __empty: EmptyObject,
}
impl std_tuple__ {
    pub unsafe fn swap(this: LvalueRef<Self>, _a0: LvalueRef<std_tuple__>) {
        let this = this.as_ptr() as *mut std_tuple__;
        let _a0 = _a0.as_ptr() as *mut std_tuple__;
    }
}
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
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write((*what).clone());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(
            std::slice::from_raw_parts(
                what,
                (0..).take_while(|&i| *(what).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = _a0.as_ptr() as *const std_runtime_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(((*_a0).__what).clone());
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = _a0.as_ptr() as *mut std_runtime_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace(&mut (*_a0).__what, vec![0]));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_runtime_error;
        return ((*this).__what).as_ptr();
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std_error_category {
    pub __vptr: VPtr<std_error_category_VTable>,
}
pub struct std_error_category_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_error_category, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_error_category),
    pub __destroy: unsafe fn(*mut std_error_category),
    pub name: unsafe fn(LvalueRef<Const<std_error_category>>) -> *const libc::c_char,
    pub message: unsafe fn(LvalueRef<Const<std_error_category>>, *mut Vec<libc::c_char>, i32),
    pub default_error_condition:
        unsafe fn(LvalueRef<Const<std_error_category>>, i32) -> std_error_condition,
    pub equivalent_8: unsafe fn(
        LvalueRef<Const<std_error_category>>,
        i32,
        LvalueRef<Const<std_error_condition>>,
    ) -> bool,
    pub equivalent_9: unsafe fn(
        LvalueRef<Const<std_error_category>>,
        LvalueRef<Const<std_error_code>>,
        i32,
    ) -> bool,
}
impl std_error_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std_error_category>(c"St14error_category"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        name: |__this| pure_virtual_call(),
        message: |__this, __a0, __a1| pure_virtual_call(),
        default_error_condition: |__this, __a0| unsafe {
            std_error_category::default_error_condition(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(this: LvalueRef<Const<std_error_category>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .name;
        __f(this)
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .message;
        __f(this, __a0, __a1)
    }
    pub unsafe fn default_error_condition_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
    ) -> std_error_condition {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .default_error_condition;
        __f(this, __a0)
    }
    pub unsafe fn equivalent_8_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
        __a1: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .equivalent_8;
        __f(this, __a0, __a1)
    }
    pub unsafe fn equivalent_9_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: LvalueRef<Const<std_error_code>>,
        __a1: i32,
    ) -> bool {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .equivalent_9;
        __f(this, __a0, __a1)
    }
}
impl std_error_category {
    unsafe fn delete_virtual(__p: *mut std_error_category) {
        let __p = __p as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_error_category {
    unsafe fn destroy_virtual(this: LvalueRef<std_error_category>) {
        let __p = this.as_ptr() as *mut std_error_category;
        let __p = __p as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_error_category {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_error_category::__VTABLE_0));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let other = other.as_ptr() as *const std_error_category;
        return (this) == (other);
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_ptr() as *const std_error_category;
        let other = other.as_ptr() as *const std_error_category;
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(this), &(other)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_error_condition {
    value_: i32,
    category_: *const std_error_category,
}
impl std_error_condition {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).category_).write(category);
    }
    pub unsafe fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_ptr() as *mut std_error_condition;
        let category = category.as_ptr() as *const std_error_category;
        (*this).value_ = value;
        (*this).category_ = category;
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_error_condition;
        std_error_condition::assign(
            LvalueRef::bind(this),
            0,
            LvalueRef::bind((generic_category_7()).as_ptr() as *const std_error_category),
        );
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_error_condition;
        return (*this).value_;
    }
    pub unsafe fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.as_ptr() as *const std_error_condition;
        return LvalueRef::bind(&(*(*this).category_));
    }
    pub unsafe fn message(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_error_condition;
        {
            let _arg0: i32 = (*this).value_;
            std_error_category::message_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                __return,
                _arg0,
            )
        };
        return;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_error_condition;
        return ((*this).value_) != (0);
    }
}
impl Default for std_error_condition {
    fn default() -> Self {
        unsafe {
            std_error_condition {
                value_: 0,
                category_: ((generic_category_7()).as_ptr() as *const std_error_category),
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
pub struct std_error_code {
    value_: i32,
    category_: *const std_error_category,
}
impl std_error_code {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).category_).write(category);
    }
    pub unsafe fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_ptr() as *mut std_error_code;
        let category = category.as_ptr() as *const std_error_category;
        (*this).value_ = value;
        (*this).category_ = category;
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_error_code;
        std_error_code::assign(
            LvalueRef::bind(this),
            0,
            LvalueRef::bind((system_category_8()).as_ptr() as *const std_error_category),
        );
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_error_code;
        return (*this).value_;
    }
    pub unsafe fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.as_ptr() as *const std_error_code;
        return LvalueRef::bind(&(*(*this).category_));
    }
    pub unsafe fn default_error_condition(this: LvalueRef<Const<Self>>) -> std_error_condition {
        let this = this.as_ptr() as *const std_error_code;
        return {
            let _code: i32 = (*this).value_;
            std_error_category::default_error_condition_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                _code,
            )
        };
    }
    pub unsafe fn message(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_error_code;
        {
            let _arg0: i32 = (*this).value_;
            std_error_category::message_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                __return,
                _arg0,
            )
        };
        return;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_error_code;
        return ((*this).value_) != (0);
    }
}
impl Default for std_error_code {
    fn default() -> Self {
        unsafe {
            std_error_code {
                value_: 0,
                category_: ((system_category_8()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn operator_eq_9(
    a: LvalueRef<Const<std_error_condition>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = a.as_ptr() as *const std_error_condition;
    let b = b.as_ptr() as *const std_error_condition;
    return ({
        let __object = &raw const (*((std_error_condition::category(LvalueRef::bind(
            &raw const (*a),
        )))
        .as_ptr() as *const std_error_category));
        let _other: *const std_error_category =
            (std_error_condition::category(LvalueRef::bind(&raw const (*b)))).as_ptr()
                as *const std_error_category;
        std_error_category::operator_eq(LvalueRef::bind(__object), LvalueRef::bind(_other))
    }) && ((std_error_condition::value(LvalueRef::bind(&raw const (*a))))
        == (std_error_condition::value(LvalueRef::bind(&raw const (*b)))));
}
impl std_error_category {
    pub unsafe fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.as_ptr() as *const std_error_category;
        return {
            let mut __v: std_error_condition = ZeroInitialization::zero_init();
            std_error_condition::constructor_2(&raw mut __v, code, LvalueRef::bind(&(*this)));
            __v
        };
    }
}
impl std_error_category {
    pub unsafe fn equivalent_8(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
        condition: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let condition = condition.as_ptr() as *const std_error_condition;
        return {
            temporary!(__tmp_2: std_error_condition = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_2 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_9(LvalueRef::bind(&mut __tmp_2), LvalueRef::bind(condition))
            }
        };
    }
}
impl std_error_category {
    pub unsafe fn equivalent_9(
        this: LvalueRef<Const<Self>>,
        code: LvalueRef<Const<std_error_code>>,
        mut condition: i32,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let code = code.as_ptr() as *const std_error_code;
        return (std_error_category::operator_eq(
            LvalueRef::bind(&raw const (*this)),
            LvalueRef::bind(
                (std_error_code::category(LvalueRef::bind(&raw const (*code)))).as_ptr()
                    as *const std_error_category,
            ),
        )) && ((std_error_code::value(LvalueRef::bind(&raw const (*code)))) == (condition));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_generic_category {
    pub __base: std_error_category,
}
impl std___cpp2rust_generic_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_generic_category>(c"St27__cpp2rust_generic_category"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_generic_category>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_generic_category::name(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_error_category,
                std___cpp2rust_generic_category,
                __base
            )
                as *const std___cpp2rust_generic_category))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_generic_category::message(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_generic_category,
                    __base
                ) as *const std___cpp2rust_generic_category),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std_error_category::default_error_condition(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_generic_category,
            __base
        ) as *const std_error_category))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_generic_category,
                __base
            ) as *const std_error_category),
            __a0,
            __a1,
        )
    }
}
impl std___cpp2rust_generic_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_generic_category) {
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_generic_category>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_generic_category;
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___cpp2rust_generic_category;
        return c"generic".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = this.as_ptr() as *const std___cpp2rust_generic_category;
        __return.write({
            let mut __tmp_3 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_3,
                (0..).take_while(|&i| *(__tmp_3).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_error_category::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_generic_category::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_system_category {
    pub __base: std_error_category,
}
impl std___cpp2rust_system_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_system_category>(c"St26__cpp2rust_system_category"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_system_category>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_system_category::name(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_error_category,
                std___cpp2rust_system_category,
                __base
            )
                as *const std___cpp2rust_system_category))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_system_category::message(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_system_category,
                    __base
                ) as *const std___cpp2rust_system_category),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std___cpp2rust_system_category::default_error_condition(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_system_category,
                    __base
                ) as *const std___cpp2rust_system_category),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_system_category,
            __base
        ) as *const std_error_category))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_system_category,
                __base
            ) as *const std_error_category),
            __a0,
            __a1,
        )
    }
    pub unsafe fn default_error_condition_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: i32,
    ) -> std_error_condition {
        std_error_category::default_error_condition_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_system_category,
                __base
            ) as *const std_error_category),
            __a0,
        )
    }
}
impl std___cpp2rust_system_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_system_category) {
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_system_category>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_system_category;
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___cpp2rust_system_category;
        return c"system".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = this.as_ptr() as *const std___cpp2rust_system_category;
        __return.write({
            let mut __tmp_4 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_4,
                (0..).take_while(|&i| *(__tmp_4).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
    pub unsafe fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.as_ptr() as *const std___cpp2rust_system_category;
        let mut known: bool = ((code) >= (0))
            && ((code) <= (libc::EHWPOISON))
            && ((code) != (41))
            && ((code) != (58));
        if known {
            return {
                let mut __v: std_error_condition = ZeroInitialization::zero_init();
                std_error_condition::constructor_2(
                    &raw mut __v,
                    code,
                    LvalueRef::bind((generic_category_7()).as_ptr() as *const std_error_category),
                );
                __v
            };
        }
        return {
            let mut __v: std_error_condition = ZeroInitialization::zero_init();
            std_error_condition::constructor_2(
                &raw mut __v,
                code,
                LvalueRef::bind(&(*this).__base),
            );
            __v
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_error_category::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_system_category::__VTABLE_0));
    }
}
pub unsafe fn generic_category_7() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_10);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_10)).__base);
}
pub unsafe fn system_category_8() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_11);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_11)).__base);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_system_error {
    pub __base: std_runtime_error,
    code_: std_error_code,
}
impl std_system_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_system_error>(c"St12system_error"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_system_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base) as *mut std_runtime_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error;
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
}
impl std_system_error {
    unsafe fn delete_virtual(__p: *mut std_system_error) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_system_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_system_error>) {
        let __p = this.as_ptr() as *mut std_system_error;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_system_error {
    pub unsafe fn constructor_1(this: *mut Self, mut code: std_error_code) {
        {
            temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_5,
                    std_error_code::message(LvalueRef::bind(&raw const code), &raw mut __tmp_5,)
                )),
            )
        };
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write(code);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut code: std_error_code,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        {
            temporary!(__tmp_7: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_6 = {
                        let mut __s = {
                            let mut __tmp2 = (*what).clone();
                            __tmp2.pop();
                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                c": ".as_ptr(),
                                (0..).position(|i| *(c": ".as_ptr()).add(i) == 0).unwrap(),
                            ));
                            __tmp2.push(0);
                            __tmp2
                        };
                        __s.append_chars(
                            (*temporary!(
                                __tmp_7,
                                std_error_code::message(
                                    LvalueRef::bind(&raw const code),
                                    &raw mut __tmp_7,
                                )
                            ))
                            .chars(),
                        );
                        __s
                    }
                )),
            )
        };
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write(code);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        mut code: std_error_code,
        mut what: *const libc::c_char,
    ) {
        {
            temporary!(__tmp_8: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                code,
                LvalueRef::bind(temporary!(
                    __tmp_8 = std::slice::from_raw_parts(
                        what,
                        (0..).take_while(|&i| *(what).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        std_system_error::constructor_1(this, {
            let mut __v: std_error_code = ZeroInitialization::zero_init();
            std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
            __v
        });
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_system_error::constructor_2(
            this,
            {
                let mut __v: std_error_code = ZeroInitialization::zero_init();
                std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                __v
            },
            LvalueRef::bind(what),
        );
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        mut what: *const libc::c_char,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        {
            temporary!(__tmp_9: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                    __v
                },
                LvalueRef::bind(temporary!(
                    __tmp_9 = std::slice::from_raw_parts(
                        what,
                        (0..).take_while(|&i| *(what).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
    }
    pub unsafe fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.as_ptr() as *const std_system_error;
        return LvalueRef::bind(&(*this).code_);
    }
    pub unsafe fn constructor_8(this: *mut Self, _a0: LvalueRef<Const<std_system_error>>) {
        let _a0 = _a0.as_ptr() as *const std_system_error;
        std_runtime_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
    pub unsafe fn constructor_9(this: *mut Self, _a0: RvalueRef<std_system_error>) {
        let _a0 = _a0.as_ptr() as *mut std_system_error;
        std_runtime_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
}
static mut category_10: libcc2rs::LazyStatic<std___cpp2rust_generic_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_10,
                )))
            });
            __static
        }
    });
static mut category_11: libcc2rs::LazyStatic<std___cpp2rust_system_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_11,
                )))
            });
            __static
        }
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_std___cpp2rust_thread_main_ {
    __empty: EmptyObject,
}
impl std_default_delete_std___cpp2rust_thread_main_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut p: *mut std___cpp2rust_thread_main,
    ) {
        let this = this.as_ptr() as *const std_default_delete_std___cpp2rust_thread_main_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<std___cpp2rust_thread_main>()) > (0_usize),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = __p as *mut std___cpp2rust_thread_main;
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_
{
    pub pointer_: *mut std___cpp2rust_thread_main,
}
impl std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ { pub unsafe fn constructor_2(this: *mut Self, mut p: *mut std___cpp2rust_thread_main , ) { (&raw mut (*this).pointer_).write(p ); } pub unsafe fn __destroy ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_thread_main , ) { let this =  this.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_  ; let mut deleter : std_default_delete_std___cpp2rust_thread_main_ = <std_default_delete_std___cpp2rust_thread_main_ >::default() ;
;
;
std_default_delete_std___cpp2rust_thread_main_ :: operator_call ( LvalueRef::bind(&raw const deleter ) , p , ) ;
} }
impl std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut std___cpp2rust_thread_main) {
        std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_::constructor_2(&raw mut (*this).data_, p ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ { data_ : std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ , }
impl std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_thread_main {
        let this =  this.as_ptr() as *const std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__  ;
        return (*this).data_.pointer_;
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_thread_main {
        let this =  this.as_ptr() as *const std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__  ;
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut std___cpp2rust_thread_main {
        let this =  this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__  ;
        let mut p: *mut std___cpp2rust_thread_main = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__  ;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut std___cpp2rust_thread_main = (*this).data_.pointer_;
                std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_shared_ptr_A_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut A) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_A_::__new_block_40_struct_A(p, FalseType));
        std_shared_ptr_A_::__share_this_44_struct_A(LvalueRef::bind(this), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_A_ {
    pointer_: *mut A,
    block_: *mut std___control_block,
}
impl std_shared_ptr_A_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: *mut ::libc::c_void) {
        (&raw mut (*this).pointer_).write(std::ptr::null_mut());
        (&raw mut (*this).block_).write(std::ptr::null_mut());
    }
    pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_A_>>) {
        let other = other.as_ptr() as *const std_shared_ptr_A_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std_shared_ptr_A_>) {
        let other = other.as_ptr() as *mut std_shared_ptr_A_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_A_>) {
        let this = this.as_ptr() as *mut std_shared_ptr_A_;
        let other = other.as_ptr() as *mut std_shared_ptr_A_;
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
        let this = this.as_ptr() as *mut std_shared_ptr_A_;
        {
            temporary!(__tmp_10: std_shared_ptr_A_ = ZeroInitialization::zero_init());
            std_shared_ptr_A_::swap(
                LvalueRef::bind(&mut (*(temporary!(__tmp_10 = <std_shared_ptr_A_>::default())))),
                LvalueRef::bind(&mut (*this)),
            )
        };
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut A {
        let this = this.as_ptr() as *const std_shared_ptr_A_;
        return (*this).pointer_;
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut A {
        let this = this.as_ptr() as *const std_shared_ptr_A_;
        return (*this).pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_shared_ptr_A_;
        return !(((*this).pointer_).is_null());
    }
    pub unsafe fn owner_before_36_struct_A(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_shared_ptr_A_>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_shared_ptr_A_;
        let other = other.as_ptr() as *const std_shared_ptr_A_;
        return {
            temporary!(__tmp_11: std_less_std___control_block_ptr_ = ZeroInitialization::zero_init());
            {
                let _a: *const *mut std___control_block = &(*this).block_;
                let _b: *const *mut std___control_block = &(*other).block_;
                std_less_std___control_block_ptr_::operator_call(
                    LvalueRef::bind(
                        &(*(temporary!(__tmp_11 = <std_less_std___control_block_ptr_>::default()))),
                    ),
                    LvalueRef::bind(_a),
                    LvalueRef::bind(_b),
                )
            }
        };
    }
    unsafe fn __new_block_40_struct_A(
        mut p: *mut A,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((::std::mem::size_of::<A>()) > (0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_A_ =
                        Box::leak(Box::new(<std___pointer_block_A_>::zero_init()));
                    std___pointer_block_A_::constructor_1(__p, p);
                    __p
                },
                __base
            ) as *mut std___control_block);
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
    unsafe fn __share_43_struct_A_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut A,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_A_;
    }
    unsafe fn __share_this_44_struct_A(this: LvalueRef<Self>, mut p: *mut A) {
        let this = this.as_ptr() as *mut std_shared_ptr_A_;
        std_shared_ptr_A_::__share_43_struct_A_struct_std_integral_constant__Bool__false_(
            LvalueRef::bind(this),
            p,
            FalseType,
            0_i64,
        );
    }
}
impl Destructible for std_shared_ptr_A_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_A_;
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_A_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_A_>>,
    ) -> LvalueRef<std_shared_ptr_A_> {
        let this = this.as_ptr() as *mut std_shared_ptr_A_;
        let other = other.as_ptr() as *const std_shared_ptr_A_;
        {
            temporary!(__tmp_12: std_shared_ptr_A_ = ZeroInitialization::zero_init());
            std_shared_ptr_A_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_12,
                        std_shared_ptr_A_::constructor_10(
                            &raw mut __tmp_12,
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
impl MoveAssignable for std_shared_ptr_A_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_A_>,
    ) -> LvalueRef<std_shared_ptr_A_> {
        let this = this.as_ptr() as *mut std_shared_ptr_A_;
        let other = other.as_ptr() as *mut std_shared_ptr_A_;
        {
            temporary!(__tmp_13: std_shared_ptr_A_ = ZeroInitialization::zero_init());
            std_shared_ptr_A_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_13,
                        std_shared_ptr_A_::constructor_12(
                            &raw mut __tmp_13,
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
impl std_weak_ptr_A_ {
    pub unsafe fn constructor_4_1(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_A_>>) {
        let other = other.as_ptr() as *const std_shared_ptr_A_;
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
pub struct std_weak_ptr_A_ {
    pointer_: *mut A,
    block_: *mut std___control_block,
}
impl std_weak_ptr_A_ {
    pub unsafe fn constructor_2(this: *mut Self, other: LvalueRef<Const<std_weak_ptr_A_>>) {
        let other = other.as_ptr() as *const std_weak_ptr_A_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire_weak((*this).block_);
    }
    pub unsafe fn constructor_5(this: *mut Self, other: RvalueRef<std_weak_ptr_A_>) {
        let other = other.as_ptr() as *mut std_weak_ptr_A_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn lock(this: LvalueRef<Const<Self>>, __return: *mut std_shared_ptr_A_) {
        let this = this.as_ptr() as *const std_weak_ptr_A_;
        let result: *mut std_shared_ptr_A_ = __return as *mut std_shared_ptr_A_;
        __return.write(<std_shared_ptr_A_>::default());
        let _returned_result = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        if std___control_block::acquire_used((*this).block_) {
            (*result).pointer_ = (*this).pointer_;
            (*result).block_ = (*this).block_;
        }
        _returned_result.release();
        return;
    }
}
impl Destructible for std_weak_ptr_A_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_weak_ptr_A_;
        std___control_block::release_weak((*this).block_);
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
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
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
impl std___control_block {
    unsafe fn delete_virtual(__p: *mut std___control_block) {
        let __p = __p as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___control_block {
    unsafe fn destroy_virtual(this: LvalueRef<std___control_block>) {
        let __p = this.as_ptr() as *mut std___control_block;
        let __p = __p as *mut std___control_block;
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
        let this = this.as_ptr() as *mut std___control_block;
        let _a0 = _a0.as_ptr() as *const std_type_info;
        return std::ptr::null_mut();
    }
    pub unsafe fn acquire(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            {
                let __p = &mut (*block).uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub unsafe fn acquire_used(mut block: *mut std___control_block) -> bool {
        if (block).is_null() {
            return false;
        }
        let mut uses: i64 = ::libcc2rs::atomic_load_unsafe(&mut (*block).uses as *mut i64);
        'loop_: while (uses) != (0_i64) {
            if ::libcc2rs::atomic_compare_exchange_unsafe(
                &mut (*block).uses as *mut i64,
                &mut uses as *mut i64,
                (uses) + (1_i64),
            ) {
                return true;
            }
        }
        return false;
    }
    pub unsafe fn release(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            if ({
                let __p = &mut (*block).uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_sub(__a)).1
            }) == (0_i64)
            {
                std___control_block::dispose_virtual(LvalueRef::bind(&raw mut (*block)));
                std___control_block::release_weak(block);
            }
        }
    }
    pub unsafe fn acquire_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            {
                let __p = &mut (*block).weak_uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub unsafe fn release_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            if ({
                let __p = &mut (*block).weak_uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_sub(__a)).1
            }) == (0_i64)
            {
                {
                    let __p = block;
                    if !__p.is_null() {
                        let __p = __p as *mut std___control_block;
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = _a0.as_ptr() as *const std___control_block;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write((*_a0).uses);
        (&raw mut (*this).weak_uses).write((*_a0).weak_uses);
    }
}
impl Destructible for std___control_block {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___control_block;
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
            let __p =
                derived_ptr!(__this, std___pointer_block_A_, __base) as *mut std___pointer_block_A_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_A_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std___pointer_block_A_, __base) as *mut std___pointer_block_A_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std___pointer_block_A_, __base) as *mut std___pointer_block_A_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_A_::dispose(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *mut std___control_block,
                std___pointer_block_A_,
                __base
            )
                as *mut std___pointer_block_A_))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_A_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_A_,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_A_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_A_) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_A_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_A_>) {
        let __p = this.as_ptr() as *mut std___pointer_block_A_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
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
        let this = this.as_ptr() as *mut std___pointer_block_A_;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_A_>>) {
        let _a0 = _a0.as_ptr() as *const std___pointer_block_A_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_A_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_A_>) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_A_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_A_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
impl std_shared_ptr_A_ {}
impl std_weak_ptr_A_ {}
pub unsafe fn make_shared_12(__return: *mut std_shared_ptr_A_, args: LvalueRef<i32>) {
    let args = args.as_ptr() as *mut i32;
    let mut p: *mut A = {
        let __p: *mut A = Box::leak(Box::new(<A>::zero_init()));
        A::constructor_1(__p, *args);
        __p
    };
    std_shared_ptr_A_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn make_shared_13(__return: *mut std_shared_ptr_A_, args: RvalueRef<i32>) {
    let args = args.as_ptr() as *mut i32;
    let mut p: *mut A = {
        let __p: *mut A = Box::leak(Box::new(<A>::zero_init()));
        A::constructor_1(__p, *args);
        __p
    };
    std_shared_ptr_A_::constructor_3_1(__return, p);
    return;
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_lock {
    locked_: *mut bool,
}
impl std___cpp2rust_lock {
    pub unsafe fn constructor_1(this: *mut Self, locked: LvalueRef<bool>) {
        let locked = locked.as_ptr() as *mut bool;
        (&raw mut (*this).locked_).write(locked);
        'loop_: while ::libcc2rs::atomic_exchange_unsafe((*this).locked_, true) {
            libc::sched_yield();
        }
    }
}
impl Destructible for std___cpp2rust_lock {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_lock;
        ::libcc2rs::atomic_store_unsafe((*this).locked_, false);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__ {
    value_: std_shared_ptr_A_,
    locked_: bool,
}
impl std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, value: ParameterObject<std_shared_ptr_A_>) {
        let value = value.as_ptr() as *mut std_shared_ptr_A_;
        std_shared_ptr_A_::constructor_12(&raw mut (*this).value_, RvalueRef::bind(value));
        (&raw mut (*this).locked_).write(false);
    }
    pub unsafe fn store(
        this: LvalueRef<Self>,
        value: ParameterObject<std_shared_ptr_A_>,
        mut _a1: std_memory_order,
    ) {
        let value = value.as_ptr() as *mut std_shared_ptr_A_;
        let this = this.as_ptr() as *mut std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__;
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(&mut (*this).locked_))
        );
        std_shared_ptr_A_::swap(
            LvalueRef::bind(&raw mut (*this).value_),
            LvalueRef::bind(value),
        );
    }
    pub unsafe fn load(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_shared_ptr_A_,
        mut _a0: std_memory_order,
    ) {
        let this = this.as_ptr() as *const std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__;
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                &mut (*(&raw const (*this).locked_).cast_mut())
            ))
        );
        std_shared_ptr_A_::constructor_10(__return, LvalueRef::bind(&(*this).value_));
        return;
    }
    pub unsafe fn compare_exchange_strong_11(
        this: LvalueRef<Self>,
        expected: LvalueRef<std_shared_ptr_A_>,
        value: ParameterObject<std_shared_ptr_A_>,
        mut _a2: std_memory_order,
    ) -> bool {
        let value = value.as_ptr() as *mut std_shared_ptr_A_;
        let this = this.as_ptr() as *mut std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__;
        let expected = expected.as_ptr() as *mut std_shared_ptr_A_;
        let mut found: std_shared_ptr_A_ = <std_shared_ptr_A_>::default();
        let _dtor_found = DestroyGuard::new(&raw mut found);
        {
            object!(
                lock,
                std___cpp2rust_lock::constructor_1(LvalueRef::bind(&mut (*this).locked_))
            );
            if std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__::__holds(
                LvalueRef::bind(&(*this).value_),
                LvalueRef::bind(expected),
            ) {
                std_shared_ptr_A_::swap(
                    LvalueRef::bind(&raw mut found),
                    LvalueRef::bind(&mut (*this).value_),
                );
                std_shared_ptr_A_::swap(
                    LvalueRef::bind(&raw mut (*this).value_),
                    LvalueRef::bind(value),
                );
                return true;
            }
            assign!(found = (*this).value_);
        }
        assign!((*expected) = RvalueRef(found));
        return false;
    }
    pub unsafe fn compare_exchange_weak_13(
        this: LvalueRef<Self>,
        expected: LvalueRef<std_shared_ptr_A_>,
        value: ParameterObject<std_shared_ptr_A_>,
        mut _a2: std_memory_order,
    ) -> bool {
        let value = value.as_ptr() as *mut std_shared_ptr_A_;
        let this = this.as_ptr() as *mut std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__;
        let expected = expected.as_ptr() as *mut std_shared_ptr_A_;
        return {
            temporary!(__tmp_14: std_shared_ptr_A_ = ZeroInitialization::zero_init());
            {
                let __object = this;
                temporary!(
                    __tmp_14,
                    std_shared_ptr_A_::constructor_12(&raw mut __tmp_14, RvalueRef::bind(value))
                );
                std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__::compare_exchange_strong_11(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(expected),
                    ParameterObject::bind(&mut __tmp_14),
                    *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_0),
                )
            }
        };
    }
    unsafe fn __holds(
        value: LvalueRef<Const<std_shared_ptr_A_>>,
        other: LvalueRef<Const<std_shared_ptr_A_>>,
    ) -> bool {
        let value = value.as_ptr() as *const std_shared_ptr_A_;
        let other = other.as_ptr() as *const std_shared_ptr_A_;
        return ( ! ( std_shared_ptr_A_::owner_before_36_struct_A ( LvalueRef::bind(&raw const ( * value ) ) , LvalueRef ::bind ( other ) , ) ) ) && ( ! ( std_shared_ptr_A_::owner_before_36_struct_A ( LvalueRef::bind(&raw const ( * other ) ) , LvalueRef ::bind ( value ) , ) ) ) && (   ( std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__::__pointer_18_struct_A ( LvalueRef ::bind ( value ) , ) ) == ( std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__::__pointer_18_struct_A ( LvalueRef ::bind ( other ) , ) )   ) ;
    }
    unsafe fn __pointer_18_struct_A(
        p: LvalueRef<Const<std_shared_ptr_A_>>,
    ) -> *const ::libc::c_void {
        let p = p.as_ptr() as *const std_shared_ptr_A_;
        return std_shared_ptr_A_::get(LvalueRef::bind(&raw const (*p))) as *const ::libc::c_void;
    }
}
impl Default for std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__ {
                value_: <std_shared_ptr_A_>::default(),
                locked_: false,
            }
        }
    }
}
pub unsafe fn __cpp2rust_check_thread_15(mut error: i32) {
    if (error) != (0) {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_system_error =
                    Box::leak(Box::new(<std_system_error>::zero_init()));
                std_system_error::constructor_4(
                    __p,
                    error,
                    LvalueRef::bind((generic_category_7()).as_ptr() as *const std_error_category),
                );
                __p
            },
            "system_error",
            [
                ("St12system_error", |__p| Box::new(__p)),
                ("St13runtime_error", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                }),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                }),
            ],
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_thread_main {
    pub __vptr: VPtr<std___cpp2rust_thread_main_VTable>,
}
pub struct std___cpp2rust_thread_main_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___cpp2rust_thread_main, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_thread_main),
    pub __destroy: unsafe fn(*mut std___cpp2rust_thread_main),
    pub run: unsafe fn(LvalueRef<std___cpp2rust_thread_main>),
}
impl std___cpp2rust_thread_main {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_main>(c"St22__cpp2rust_thread_main"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        run: |__this| pure_virtual_call(),
    };
    pub unsafe fn run_virtual(this: LvalueRef<std___cpp2rust_thread_main>) {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_thread_main))
            .__vptr
            .get()
            .run;
        __f(this)
    }
}
impl std___cpp2rust_thread_main {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_thread_main) {
        let __p = __p as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_main {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_main>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_thread_main;
        let __p = __p as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_main {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_thread_main::__VTABLE_0));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_thread_main>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_thread_main;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_thread_main::__VTABLE_0));
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__ {
    pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_ptr() as *mut FnPtr<fn()>;
        std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).move_from());
        (&raw mut (*this).args_).write(<std_tuple__>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__ {
    pub __base: std___cpp2rust_thread_main,
    f_: FnPtr<fn()>,
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<
            std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__,
        >(c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__,
                >()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| unsafe {
            std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__::run(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_thread_main  , std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__, __base) as *mut std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__  ), )
        },
    };
    pub unsafe fn run_virtual(
        this: LvalueRef<
            std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__,
        >,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr()
                as *mut std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__,
            __base
        )
            as *mut std___cpp2rust_thread_main))
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__,
        >,
    ) {
        let __p = this.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__ {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__;
        std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__::call_3(
            LvalueRef::bind(this),
            <std___cpp2rust_indices__>::default(),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__>,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__;
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__;
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    unsafe fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__;
        __invoke_4(RvalueRef::bind(&mut (*this).f_));
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__ {
    pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_ptr() as *mut FnPtr<fn()>;
        std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).move_from());
        (&raw mut (*this).args_).write(<std_tuple__>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__ {
    pub __base: std___cpp2rust_thread_main,
    f_: FnPtr<fn()>,
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<
            std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__,
        >(c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__,
                >()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| unsafe {
            std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__::run(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_thread_main  , std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__, __base) as *mut std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__  ), )
        },
    };
    pub unsafe fn run_virtual(
        this: LvalueRef<
            std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__,
        >,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr()
                as *mut std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__,
            __base
        )
            as *mut std___cpp2rust_thread_main))
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__,
        >,
    ) {
        let __p = this.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__ {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__;
        std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__::call_3(
            LvalueRef::bind(this),
            <std___cpp2rust_indices__>::default(),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__>,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__;
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__;
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    unsafe fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__;
        __invoke_5(RvalueRef::bind(&mut (*this).f_));
    }
}
pub unsafe fn __cpp2rust_run_thread_16(mut main: *mut ::libc::c_void) -> *mut ::libc::c_void {
    object!(owner, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(  main as *mut std___cpp2rust_thread_main   ));
    std___cpp2rust_thread_main::run_virtual ( LvalueRef::bind(&raw mut ( * std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ :: operator_arrow ( LvalueRef::bind(&raw const owner ) , ) ) ) , ) ;
    return std::ptr::null_mut();
}
impl std_thread {
    pub unsafe fn constructor_2_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_ptr() as *mut FnPtr<fn()>;
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1( base_ptr!({ let __p: *mut std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__  = Box::leak(Box::new(<std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__ >::zero_init())); std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__::constructor_1_1(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_thread_main   ));
        __cpp2rust_check_thread_15 ( libcc2rs::c_pthread_create_unsafe(   & mut ( * this ) . id_ . thread_ as *mut u64    ,  std::ptr::null()  ,  Some(__cpp2rust_run_thread_16 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void )  ,    std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void    ) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
impl std_thread {
    pub unsafe fn constructor_2_2(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_ptr() as *mut FnPtr<fn()>;
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1( base_ptr!({ let __p: *mut std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__  = Box::leak(Box::new(<std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__ >::zero_init())); std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__::constructor_1_1(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_thread_main   ));
        __cpp2rust_check_thread_15 ( libcc2rs::c_pthread_create_unsafe(   & mut ( * this ) . id_ . thread_ as *mut u64    ,  std::ptr::null()  ,  Some(__cpp2rust_run_thread_16 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void )  ,    std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void    ) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
pub unsafe fn operator_eq_17(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return (a.thread_) == (b.thread_);
}
pub unsafe fn operator_cmp_18(
    mut a: std_thread_id,
    mut b: std_thread_id,
) -> libcc2rs::StrongOrdering {
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(a.thread_), &(b.thread_)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_thread_id {
    thread_: u64,
}
impl std_thread_id {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut thread: u64) {
        (&raw mut (*this).thread_).write(thread);
    }
}
impl Default for std_thread_id {
    fn default() -> Self {
        unsafe { std_thread_id { thread_: 0_u64 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_thread {
    id_: std_thread_id,
}
impl std_thread {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_4(this: *mut Self, other: RvalueRef<std_thread>) {
        let other = other.as_ptr() as *mut std_thread;
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        std_thread::swap(LvalueRef::bind(this), LvalueRef::bind(other));
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_thread>) {
        let this = this.as_ptr() as *mut std_thread;
        let other = other.as_ptr() as *mut std_thread;
        swap(
            (&mut (*this).id_).bind_lvalue(),
            (&mut (*other).id_).bind_lvalue(),
        );
    }
    pub unsafe fn joinable(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_thread;
        return !({
            let _a: std_thread_id = (*this).id_;
            operator_eq_17(_a, <std_thread_id>::default())
        });
    }
    pub unsafe fn join(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_thread;
        __cpp2rust_check_thread_15(
            if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
                libc::pthread_join((*this).id_.thread_, std::ptr::null_mut())
            } else {
                libc::EINVAL
            },
        );
        (*this).id_ = <std_thread_id>::default();
    }
    pub unsafe fn detach(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_thread;
        __cpp2rust_check_thread_15(
            if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
                libc::pthread_detach((*this).id_.thread_)
            } else {
                libc::EINVAL
            },
        );
        (*this).id_ = <std_thread_id>::default();
    }
    pub unsafe fn get_id(this: LvalueRef<Const<Self>>) -> std_thread_id {
        let this = this.as_ptr() as *const std_thread;
        return (*this).id_;
    }
    pub unsafe fn native_handle(this: LvalueRef<Self>) -> u64 {
        let this = this.as_ptr() as *mut std_thread;
        return (*this).id_.thread_;
    }
    pub unsafe fn hardware_concurrency() -> u32 {
        return (libc::sysconf((84_u32) as i32)) as u32;
    }
}
impl Destructible for std_thread {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_thread;
        if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
            libcc2rs::terminate();
        }
    }
}
impl MoveAssignable for std_thread {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_thread>,
    ) -> LvalueRef<std_thread> {
        let this = this.as_ptr() as *mut std_thread;
        let other = other.as_ptr() as *mut std_thread;
        if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
            libcc2rs::terminate();
        }
        std_thread::swap(LvalueRef::bind(this), LvalueRef::bind(other));
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_thread {
    fn default() -> Self {
        unsafe {
            std_thread {
                id_: <std_thread_id>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct A {
    pub value: i32,
}
impl A {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
        std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::operator_inc_10(
            LvalueRef::bind(&raw const (*libcc2rs::LazyStatic::get(&raw mut count_19)).__base),
        );
    }
}
impl Destructible for A {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut A;
        std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::operator_dec_11(
            LvalueRef::bind(&raw const (*libcc2rs::LazyStatic::get(&raw mut count_19)).__base),
        );
    }
}
pub static mut count_19: libcc2rs::LazyStatic<std_atomic_int_> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let mut __v: std_atomic_int_ = ZeroInitialization::zero_init();
            std_atomic_int_::constructor_2(&raw mut __v, 0);
            __v
        }
    });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        object!(strong, CxxVector<std_shared_ptr_A_>, |strong| {
            Constructor::construct(strong, ())
        });
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (20) {
                'for_body: {
                    {
                        temporary!(__tmp_15: std_shared_ptr_A_ = ZeroInitialization::zero_init());
                        CxxVector::push_back(
                            (&mut strong).bind_lvalue(),
                            (temporary!(
                                __tmp_15,
                                make_shared_12(&raw mut __tmp_15, LvalueRef::bind(&mut i),)
                            ))
                            .bind_rvalue(),
                        )
                    };
                }
                i.postfix_inc();
            }
        }
        object!(weak, CxxVector<std_weak_ptr_A_>, |weak| {
            temporary!(__tmp_16: RandomAccessIterator<std_shared_ptr_A_> = ZeroInitialization::zero_init());
            temporary!(__tmp_17: RandomAccessIterator<std_shared_ptr_A_> = ZeroInitialization::zero_init());
            temporary!(__tmp_18: CxxAllocator<std_weak_ptr_A_> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_16 = (strong).begin());
                temporary!(__tmp_17 = (strong).end());
                temporary!(__tmp_18 = CxxAllocator::zero_init());
                vector_construct_values_20(
                    weak,
                    ParameterObject::bind(&mut __tmp_16),
                    ParameterObject::bind(&mut __tmp_17),
                    LvalueRef::bind(&mut __tmp_18),
                )
            }
        });
        object!(threads, CxxVector<std_thread>, |threads| {
            Constructor::construct(threads, ())
        });
        object!(expired, std_atomic_int_::constructor_2(0));
        {
            let mut t: i32 = 0;
            'loop_: while (t) < (4) {
                'for_body: {
                    &mut *CxxVector::emplace_back(
                        (&mut threads).bind_lvalue(),
                        (<RvalueRef<FnPtr<fn()>>>::bind(
                            &mut (lambda!(
                                {
                                    let t: i32 = t;
                                    let weak: *mut CxxVector<std_weak_ptr_A_> = &mut weak;
                                    let expired: *mut std_atomic_int_ = &mut expired;
                                    let strong: *mut CxxVector<std_shared_ptr_A_> = &mut strong;
                                },
                                || {
                                    {
                                        let mut i: i32 = 0;
                                        'loop_: while (i) < (2000) {
                                            'for_body: {
                                                object!(
                                                    w,
                                                    std_weak_ptr_A_::constructor_2(
                                                        LvalueRef::bind(
                                                            &(*(*weak).element(
                                                                (((i) + (t)) % (20)) as usize
                                                            ))
                                                        )
                                                    )
                                                );
                                                {
                                                    object!(p, std_shared_ptr_A_, |p| {
                                                        std_weak_ptr_A_::lock(
                                                            LvalueRef::bind(&raw const w),
                                                            p,
                                                        )
                                                    });
                                                    if std_shared_ptr_A_::to_bool(LvalueRef::bind(
                                                        &raw const p,
                                                    )) {
                                                        object!(
                                                            q,
                                                            std_shared_ptr_A_::constructor_10(
                                                                LvalueRef::bind(&p)
                                                            )
                                                        );
                                                        object!(
                                                            again,
                                                            std_weak_ptr_A_::constructor_4_1(
                                                                LvalueRef::bind(&q)
                                                            )
                                                        );
                                                    } else {
                                                        std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ :: operator_inc_10 ( LvalueRef::bind(&raw const ( * expired ) . __base ) , ) ;
                                                    }
                                                }
                                                if ((t) == (0)) && (((i) % (100)) == (0)) {
                                                    std_shared_ptr_A_::reset(LvalueRef::bind(
                                                        &raw mut (*(*strong)
                                                            .element(((i) / (100)) as usize)),
                                                    ));
                                                }
                                            }
                                            i.postfix_inc();
                                        }
                                    }
                                }
                            )),
                        ),),
                    );
                }
                t.postfix_inc();
            }
        }
        {
            let mut __begin1: RandomAccessIterator<std_thread> = (threads).begin();
            let mut __end1: RandomAccessIterator<std_thread> = (threads).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin1).bind_lvalue(),
                (&mut __end1).bind_lvalue_const(),
            ) {
                let t: *mut std_thread = &mut (*((Indirection::indirection(
                    (&mut __begin1).bind_lvalue_const(),
                ))
                .as_ptr() as *mut std_thread));
                std_thread::join(LvalueRef::bind(&raw mut (*t)));
            }
        }
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
                LvalueRef::bind(
                    &raw const (*libcc2rs::LazyStatic::get(&raw mut count_19))
                        .__base
                        .__base,
                ),
                *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_0),
            ),
            ((std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
                LvalueRef::bind(&raw const expired.__base.__base),
                *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_0),
            )) > (0)) as i32,
        );
    }
    object!(shared, std_atomic_std_shared_ptr_A__, |shared| {
        temporary!(__tmp_20: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_19: std_shared_ptr_A_ = ZeroInitialization::zero_init());
        std_atomic_std_shared_ptr_A__::constructor_3(
            shared,
            ParameterObject::bind(temporary!(__tmp_19, {
                temporary!(__tmp_20 = 0);
                make_shared_13(&raw mut __tmp_19, RvalueRef::bind(&mut __tmp_20))
            })),
        )
    });
    {
        object!(threads, CxxVector<std_thread>, |threads| {
            Constructor::construct(threads, ())
        });
        {
            let mut t: i32 = 0;
            'loop_: while (t) < (4) {
                'for_body: {
                    &mut *CxxVector::emplace_back(
                        (&mut threads).bind_lvalue(),
                        (
                            <RvalueRef<FnPtr<fn()>>>::bind(
                                &mut (lambda!(
                                    {
                                        let shared: *mut std_atomic_std_shared_ptr_A__ =
                                            &mut shared;
                                    },
                                    || {
                                        {
                                            let mut i: i32 = 0;
                                            'loop_: while (i) < (300) {
                                                'for_body: {
                                                    object!(old, std_shared_ptr_A_, |old| {
                                                        std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__::load ( LvalueRef::bind(&raw const ( * shared ) . __base ) , old ,  *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_0)  , )
                                                    });
                                                    'loop_: while {
                                                        temporary!(__tmp_22: i32 = ZeroInitialization::zero_init());
                                                        temporary!(__tmp_21: std_shared_ptr_A_ = ZeroInitialization::zero_init());
                                                        !({
                                                            let __object =
                                                                &raw mut (*shared).__base;
                                                            let _expected: *mut std_shared_ptr_A_ =
                                                                &mut old;
                                                            temporary!(__tmp_21, {
                                                                temporary!(__tmp_22 =   ( ( * std_shared_ptr_A_ :: operator_arrow ( LvalueRef::bind(&raw const old ) , ) ) . value ) + ( 1 )   );
                                                                make_shared_13(
                                                                    &raw mut __tmp_21,
                                                                    RvalueRef::bind(&mut __tmp_22),
                                                                )
                                                            });
                                                            std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__::compare_exchange_weak_13 ( LvalueRef::bind(__object) , LvalueRef ::bind ( _expected ) , ParameterObject::bind(& mut __tmp_21) ,  *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_0)  , )
                                                        })
                                                    } {
                                                    }
                                                }
                                                i.postfix_inc();
                                            }
                                        }
                                    }
                                )),
                            ),
                            OverloadMarker::<1>,
                        ),
                    );
                }
                t.postfix_inc();
            }
        }
        {
            let mut __begin1: RandomAccessIterator<std_thread> = (threads).begin();
            let mut __end1: RandomAccessIterator<std_thread> = (threads).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin1).bind_lvalue(),
                (&mut __end1).bind_lvalue_const(),
            ) {
                let t: *mut std_thread = &mut (*((Indirection::indirection(
                    (&mut __begin1).bind_lvalue_const(),
                ))
                .as_ptr() as *mut std_thread));
                std_thread::join(LvalueRef::bind(&raw mut (*t)));
            }
        }
    }
    {
        temporary!(__tmp_23: std_shared_ptr_A_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            (*std_shared_ptr_A_::operator_arrow(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_23,
                    std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__::load(
                        LvalueRef::bind(&raw const shared.__base),
                        &raw mut __tmp_23,
                        *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_0),
                    )
                ))),
            )))
            .value,
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
                LvalueRef::bind(
                    &raw const (*libcc2rs::LazyStatic::get(&raw mut count_19))
                        .__base
                        .__base,
                ),
                *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_0),
            ),
        )
    };
    std_atomic_std_shared_ptr_A__::operator_assign_7(
        LvalueRef::bind(&raw mut shared),
        std::ptr::null_mut(),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
            LvalueRef::bind(
                &raw const (*libcc2rs::LazyStatic::get(&raw mut count_19))
                    .__base
                    .__base,
            ),
            *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_0),
        ),
    );
    0
}
pub unsafe fn distance_between_21(
    first: ParameterObject<RandomAccessIterator<std_shared_ptr_A_>>,
    last: ParameterObject<RandomAccessIterator<std_shared_ptr_A_>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<std_shared_ptr_A_>;
    let last = last.as_ptr() as *mut RandomAccessIterator<std_shared_ptr_A_>;
    return {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
}
pub unsafe fn distance_22(
    first: ParameterObject<RandomAccessIterator<std_shared_ptr_A_>>,
    last: ParameterObject<RandomAccessIterator<std_shared_ptr_A_>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<std_shared_ptr_A_>;
    let last = last.as_ptr() as *mut RandomAccessIterator<std_shared_ptr_A_>;
    {
        temporary!(__tmp_24: RandomAccessIterator<std_shared_ptr_A_> = ZeroInitialization::zero_init());
        temporary!(__tmp_25: RandomAccessIterator<std_shared_ptr_A_> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_24,
                Constructor::construct(&raw mut __tmp_24, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_25,
                Constructor::construct(&raw mut __tmp_25, ((last).bind_lvalue_const(),))
            );
            distance_between_21(
                ParameterObject::bind(&mut __tmp_24),
                ParameterObject::bind(&mut __tmp_25),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub unsafe fn vector_reserve_range_23(
    self_: LvalueRef<CxxVector<std_weak_ptr_A_>>,
    first: LvalueRef<Const<RandomAccessIterator<std_shared_ptr_A_>>>,
    last: LvalueRef<Const<RandomAccessIterator<std_shared_ptr_A_>>>,
    mut _a3: ForwardIteratorTag,
) {
    let self_ = self_.as_ptr() as *mut CxxVector<std_weak_ptr_A_>;
    let first = first.as_ptr() as *const RandomAccessIterator<std_shared_ptr_A_>;
    let last = last.as_ptr() as *const RandomAccessIterator<std_shared_ptr_A_>;
    {
        temporary!(__tmp_26: RandomAccessIterator<std_shared_ptr_A_> = ZeroInitialization::zero_init());
        temporary!(__tmp_27: RandomAccessIterator<std_shared_ptr_A_> = ZeroInitialization::zero_init());
        CxxVector::reserve(
            (self_).bind_lvalue(),
            ({
                temporary!(
                    __tmp_26,
                    Constructor::construct(&raw mut __tmp_26, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_27,
                    Constructor::construct(&raw mut __tmp_27, ((last).bind_lvalue_const(),))
                );
                distance_22(
                    ParameterObject::bind(&mut __tmp_26),
                    ParameterObject::bind(&mut __tmp_27),
                )
            }) as usize,
        )
    };
}
pub unsafe fn vector_construct_values_20(
    __return: *mut CxxVector<std_weak_ptr_A_>,
    first: ParameterObject<RandomAccessIterator<std_shared_ptr_A_>>,
    last: ParameterObject<RandomAccessIterator<std_shared_ptr_A_>>,
    allocator: LvalueRef<Const<CxxAllocator<std_weak_ptr_A_>>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<std_shared_ptr_A_>;
    let last = last.as_ptr() as *mut RandomAccessIterator<std_shared_ptr_A_>;
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_weak_ptr_A_>;
    object!(result, CxxVector<std_weak_ptr_A_>, |result| {
        Constructor::construct(result, ((allocator).bind_lvalue_const(),))
    });
    vector_reserve_range_23(
        LvalueRef::bind(&mut result),
        LvalueRef::bind(first),
        LvalueRef::bind(last),
        ForwardIteratorTag,
    );
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            &mut *CxxVector::emplace_back(
                (&mut result).bind_lvalue(),
                (<LvalueRef<std_shared_ptr_A_>>::bind(
                    &mut (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut std_shared_ptr_A_)),
                ),),
            );
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((&mut result).bind_rvalue(),));
    return;
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<FnPtr<fn()>>,), OrphanRuleMarker>
    for std_thread
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (RvalueRef<FnPtr<fn()>>,),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Self>;
        let args = args.as_ptr() as *mut FnPtr<fn()>;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            std_thread::constructor_2_1(__p, RvalueRef::bind(args));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Self>,
        (RvalueRef<FnPtr<fn()>>, OverloadMarker<1>),
        OrphanRuleMarker,
    > for std_thread
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (RvalueRef<FnPtr<fn()>>, OverloadMarker<1>),
    ) {
        let (args, _) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Self>;
        let args = args.as_ptr() as *mut FnPtr<fn()>;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            std_thread::constructor_2_2(__p, RvalueRef::bind(args));
            __p
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_thread_id {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<std_shared_ptr_A_>,)> for std_weak_ptr_A_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<std_shared_ptr_A_>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut std_shared_ptr_A_;
        std_weak_ptr_A_::constructor_4_1(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_shared_ptr_A_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_shared_ptr_A_::constructor_12(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_weak_ptr_A_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_weak_ptr_A_::constructor_5(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_thread {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_thread::constructor_4(__return, RvalueRef::bind(args));
    }
}
impl
    Cpp17EmplaceConstructible<CxxAllocator<Self>, (LvalueRef<std_shared_ptr_A_>,), OrphanRuleMarker>
    for std_weak_ptr_A_
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (LvalueRef<std_shared_ptr_A_>,),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Self>;
        let args = args.as_ptr() as *mut std_shared_ptr_A_;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            std_weak_ptr_A_::constructor_4_1(__p, LvalueRef::bind(args));
            __p
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_A_ {
    __empty: EmptyObject,
}
impl MoveAssignable
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_weak_ptr_A_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_A_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_weak_ptr_A_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_A_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_0);
    libcc2rs::LazyStatic::get(&raw mut count_19);
}
