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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_function_void______false__ {
    base_: std___cpp2rust_deque_iterator_std_function_void______false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_function_void______false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_deque_iterator_std_function_void______false__
{
    type DifferenceType = isize;
    type ValueType = std_function_void____;
    type Pointer = *mut std_function_void____;
    type Reference = LvalueRef<std_function_void____>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_function_void______true__ {
    base_: std___cpp2rust_deque_iterator_std_function_void______true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_function_void______true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_deque_iterator_std_function_void______true__
{
    type DifferenceType = isize;
    type ValueType = std_function_void____;
    type Pointer = *const std_function_void____;
    type Reference = LvalueRef<Const<std_function_void____>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { base_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *mut Vec<libc::c_char> ; type Reference = LvalueRef<Vec<libc::c_char> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { base_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *const Vec<libc::c_char> ; type Reference = LvalueRef<Const<Vec<libc::c_char> >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_0 {
    pub __low: u32,
    pub __high: u32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union __atomic_wide_counter {
    pub __value64: u64,
    pub __value32: anon_0,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __pthread_internal_list {
    pub __prev: *mut __pthread_internal_list,
    pub __next: *mut __pthread_internal_list,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __pthread_mutex_s {
    pub __lock: i32,
    pub __count: u32,
    pub __owner: i32,
    pub __nusers: u32,
    pub __kind: i32,
    pub __spins: i16,
    pub __elision: i16,
    pub __list: __pthread_internal_list,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __pthread_rwlock_arch_t {
    pub __readers: u32,
    pub __writers: u32,
    pub __wrphase_futex: u32,
    pub __writers_futex: u32,
    pub __pad3: u32,
    pub __pad4: u32,
    pub __cur_writer: i32,
    pub __shared: i32,
    pub __rwelision: i8,
    pub __pad1: [u8; 7],
    pub __pad2: u64,
    pub __flags: u32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __pthread_cond_s {
    pub __wseq: __atomic_wide_counter,
    pub __g1_start: __atomic_wide_counter,
    pub __g_refs: [u32; 2],
    pub __g_size: [u32; 2],
    pub __g1_orig_size: u32,
    pub __wrefs: u32,
    pub __g_signals: [u32; 2],
}
pub unsafe fn __cpp2rust_invoke_memfun_deref_1(
    f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,)> > >,
    object: RvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,
) {
    let f = (f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,)> > );
    let object = (object.as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ );
    (*f).call(LvalueRef::bind(&mut (*(*object))));
    return;
}
pub unsafe fn __cpp2rust_invoke_memfun_deref_2(
    f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,)> > >,
    object: RvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,
) {
    let f = (f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,)> > );
    let object = (object.as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ );
    (*f).call(LvalueRef::bind(&mut (*(*object))));
    return;
}
pub unsafe fn __invoke_3(f: RvalueRef<FnPtr<fn()>>) {
    let f = (f.as_ptr() as *mut FnPtr<fn()>);
    {
        (*f).call();
        return;
    }
}
pub unsafe fn __invoke_4(
    f: LvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_>,
) -> i32 {
    let f = (f.as_ptr()
        as *mut std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_);
    {
        return std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_ :: operator_call_2 ( LvalueRef::bind(&raw mut ( * f ) ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_5(
    f: LvalueRef<FnPtr<fn(i32, i32) -> i32>>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32, i32) -> i32>);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        return ({
            let _a: i32 = (*args_1);
            let _b: i32 = (*args_2);
            (*f).call(_a, _b)
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_6(
    __return: *mut Vec<libc::c_char>,
    f: LvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__>,
) {
    let f = (f.as_ptr() as *mut std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__);
    {
        std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__::operator_call_2(
            LvalueRef::bind(&raw mut (*f)),
            __return,
        );
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_7(
    __return: *mut Vec<libc::c_char>,
    f: LvalueRef<FnPtr<fn(*mut Vec<libc::c_char>)>>,
) {
    let f = (f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>)>);
    {
        (*f).call(__return);
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_8(
    __return: *mut Vec<libc::c_char>,
    f: LvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) {
    let f = (f.as_ptr() as *mut std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
    {
        std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call_2 ( LvalueRef::bind(&raw mut ( * f ) ) , __return , ) ;
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_9(
    __return: *mut Vec<libc::c_char>,
    f: LvalueRef<
        FnPtr<
            fn(
                *mut Vec<libc::c_char>,
                ParameterObject<Vec<libc::c_char>>,
                LvalueRef<Const<Vec<libc::c_char>>>,
            ),
        >,
    >,
    args_1: LvalueRef<*const libc::c_char>,
    args_2: LvalueRef<Vec<libc::c_char>>,
) {
    let f = (f.as_ptr()
        as *mut FnPtr<
            fn(
                *mut Vec<libc::c_char>,
                ParameterObject<Vec<libc::c_char>>,
                LvalueRef<Const<Vec<libc::c_char>>>,
            ),
        >);
    let args_1 = (args_1.as_ptr() as *mut *const libc::c_char);
    let args_2 = (args_2.as_ptr() as *mut Vec<libc::c_char>);
    {
        {
            temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_0 = {
                        let mut __tmp_1 = { (*args_1) };
                        std::slice::from_raw_parts(
                            (__tmp_1),
                            (0..).take_while(|&i| *(__tmp_1).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }
                );
                (*f).call(
                    __return,
                    ParameterObject::bind(&mut __tmp_0),
                    LvalueRef::bind(args_2),
                )
            })
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_10(f: RvalueRef<FnPtr<fn()>>) {
    let f = (f.as_ptr() as *mut FnPtr<fn()>);
    {
        (*f).call();
        return;
    }
}
pub unsafe fn __invoke_11(f: RvalueRef<FnPtr<fn()>>) {
    let f = (f.as_ptr() as *mut FnPtr<fn()>);
    {
        (*f).call();
        return;
    }
}
pub unsafe fn __invoke_12(f: RvalueRef<FnPtr<fn() -> i32>>) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn() -> i32>);
    {
        return (*f).call();
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_13(
    f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,)> > >,
    args: RvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,
) {
    let f = (f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,)> > );
    let args = (args.as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ );
    {
        {
            {
                __cpp2rust_invoke_memfun_deref_1(RvalueRef::bind(f), RvalueRef::bind(args));
                return;
            }
        }
    }
}
pub unsafe fn __invoke_14(f: RvalueRef<FnPtr<fn() -> i32>>) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn() -> i32>);
    {
        return (*f).call();
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_15(
    f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,)> > >,
    args: RvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,
) {
    let f = (f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,)> > );
    let args = (args.as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ );
    {
        {
            {
                __cpp2rust_invoke_memfun_deref_2(RvalueRef::bind(f), RvalueRef::bind(args));
                return;
            }
        }
    }
}
pub unsafe fn __invoke_16(f: RvalueRef<FnPtr<fn()>>) {
    let f = (f.as_ptr() as *mut FnPtr<fn()>);
    {
        (*f).call();
        return;
    }
}
pub unsafe fn __invoke_17(f: RvalueRef<FnPtr<fn()>>) {
    let f = (f.as_ptr() as *mut FnPtr<fn()>);
    {
        (*f).call();
        return;
    }
}
pub unsafe fn __invoke_r_18(
    f: LvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_>,
) -> i32 {
    let f = (f.as_ptr()
        as *mut std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_);
    {
        return __invoke_4(LvalueRef::bind(f));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_r_19(
    __return: *mut Vec<libc::c_char>,
    f: LvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__>,
) {
    let f = (f.as_ptr() as *mut std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__);
    {
        __invoke_6(__return, LvalueRef::bind(f));
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_r_20(
    __return: *mut Vec<libc::c_char>,
    f: LvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) {
    let f = (f.as_ptr() as *mut std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
    {
        __invoke_8(__return, LvalueRef::bind(f));
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub type std_memory_order = i32;
pub const std_memory_order_relaxed: std_memory_order = 0;
pub const std_memory_order_consume: std_memory_order = 1;
pub const std_memory_order_acquire: std_memory_order = 2;
pub const std_memory_order_release: std_memory_order = 3;
pub const std_memory_order_acq_rel: std_memory_order = 4;
pub const std_memory_order_seq_cst: std_memory_order = 5;
pub static mut memory_order_relaxed_21: libcc2rs::LazyStatic<std_memory_order> =
    libcc2rs::LazyStatic::new(|| unsafe { std_memory_order_relaxed });
pub static mut memory_order_seq_cst_22: libcc2rs::LazyStatic<std_memory_order> =
    libcc2rs::LazyStatic::new(|| unsafe { std_memory_order_seq_cst });
impl std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<bool>) {
        let value = (value.as_ptr() as *mut bool);
        std___cpp2rust_atomic_object_bool_::constructor_2(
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
pub struct std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    pub __base: std___cpp2rust_atomic_object_bool_,
}
impl Upcast<std___cpp2rust_atomic_object_bool_>
    for std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__,
    ) -> *mut std___cpp2rust_atomic_object_bool_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_atomic_object_bool_)
    }
}
impl Downcast<std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__>
    for std___cpp2rust_atomic_object_bool_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_object_bool_,
    ) -> *mut std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__,
            __base
        ) as *mut std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__)
    }
}
impl std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> bool {
        let this = (this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__);
        return ::libcc2rs::atomic_load_unsafe(std___cpp2rust_atomic_object_bool_::__object(
            LvalueRef::bind(&raw const (*this).__base),
        ));
    }
    pub unsafe fn store(this: LvalueRef<Self>, mut value: bool, mut _a1: std_memory_order) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__);
        ::libcc2rs::atomic_store_unsafe(
            std___cpp2rust_atomic_object_bool_::__object(LvalueRef::bind(
                &raw const (*this).__base,
            )),
            value,
        );
    }
    pub unsafe fn exchange(
        this: LvalueRef<Self>,
        mut value: bool,
        mut _a1: std_memory_order,
    ) -> bool {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__);
        return ::libcc2rs::atomic_exchange_unsafe(
            std___cpp2rust_atomic_object_bool_::__object(LvalueRef::bind(
                &raw const (*this).__base,
            )),
            value,
        );
    }
}
impl Default for std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
                __base: <std___cpp2rust_atomic_object_bool_>::default(),
            }
        }
    }
}
impl std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<i32>) {
        let value = (value.as_ptr() as *mut i32);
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
impl Upcast<std___cpp2rust_atomic_object_int_>
    for std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__,
    ) -> *mut std___cpp2rust_atomic_object_int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_atomic_object_int_)
    }
}
impl Downcast<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>
    for std___cpp2rust_atomic_object_int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_object_int_,
    ) -> *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__,
            __base
        ) as *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__)
    }
}
impl std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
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
impl std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<i64>) {
        let value = (value.as_ptr() as *mut i64);
        std___cpp2rust_atomic_object_long_::constructor_2(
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
pub struct std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__ {
    pub __base: std___cpp2rust_atomic_object_long_,
}
impl Upcast<std___cpp2rust_atomic_object_long_>
    for std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__,
    ) -> *mut std___cpp2rust_atomic_object_long_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_atomic_object_long_)
    }
}
impl Downcast<std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__>
    for std___cpp2rust_atomic_object_long_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_object_long_,
    ) -> *mut std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__,
            __base
        ) as *mut std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__)
    }
}
impl std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> i64 {
        let this = (this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__);
        return ::libcc2rs::atomic_load_unsafe(std___cpp2rust_atomic_object_long_::__object(
            LvalueRef::bind(&raw const (*this).__base),
        ));
    }
    pub unsafe fn to_i64(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__);
        return std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__::load(
            LvalueRef::bind(this),
            (*libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_22)),
        );
    }
}
impl Default for std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__ {
                __base: <std___cpp2rust_atomic_object_long_>::default(),
            }
        }
    }
}
impl std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<i32>) {
        let value = (value.as_ptr() as *mut i32);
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
impl Upcast<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>
    for std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__,
    ) -> *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__)
    }
}
impl Downcast<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>
    for std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__,
    ) -> *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__,
            __base
        ) as *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__)
    }
}
impl Upcast<std___cpp2rust_atomic_object_int_>
    for std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__,
    ) -> *mut std___cpp2rust_atomic_object_int_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_atomic_object_int_)
    }
}
impl Downcast<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>
    for std___cpp2rust_atomic_object_int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_object_int_,
    ) -> *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__,
            __base.__base
        ) as *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__)
    }
}
impl std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn operator_inc_10(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__);
        return {
            let __p = std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(
                &raw const (*this).__base.__base,
            ));
            let __a = 1;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: i32| __v.wrapping_add(__a)).1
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
impl std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<i64>) {
        let value = (value.as_ptr() as *mut i64);
        std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__::constructor_2_1(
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
pub struct std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__ {
    pub __base: std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__,
}
impl Upcast<std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__>
    for std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__,
    ) -> *mut std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__)
    }
}
impl Downcast<std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__>
    for std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__,
    ) -> *mut std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__,
            __base
        ) as *mut std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__)
    }
}
impl Upcast<std___cpp2rust_atomic_object_long_>
    for std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__,
    ) -> *mut std___cpp2rust_atomic_object_long_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_atomic_object_long_)
    }
}
impl Downcast<std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__>
    for std___cpp2rust_atomic_object_long_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_object_long_,
    ) -> *mut std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__,
            __base.__base
        ) as *mut std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__)
    }
}
impl std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn fetch_add(this: LvalueRef<Self>, mut n: i64, mut _a1: std_memory_order) -> i64 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__);
        return {
            let __p = std___cpp2rust_atomic_object_long_::__object(LvalueRef::bind(
                &raw const (*this).__base.__base,
            ));
            let __a = n;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_add(__a)).0
        };
    }
}
impl Default for std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__ { __base : <std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__ >::default() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_object_bool_ {
    value_: bool,
}
impl std___cpp2rust_atomic_object_bool_ {
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(this: *mut Self, value: LvalueRef<bool>) {
        let value = (value.as_ptr() as *mut bool);
        (&raw mut (*this).value_).write((*value));
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut bool {
        let this = (this.as_ptr() as *const std___cpp2rust_atomic_object_bool_);
        return (&mut (*(&raw const (*this).value_).cast_mut()) as *mut bool);
    }
}
impl Default for std___cpp2rust_atomic_object_bool_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_atomic_object_bool_ { value_: false } }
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
        let value = (value.as_ptr() as *mut i32);
        (&raw mut (*this).value_).write((*value));
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = (this.as_ptr() as *const std___cpp2rust_atomic_object_int_);
        return (&mut (*(&raw const (*this).value_).cast_mut()) as *mut i32);
    }
}
impl Default for std___cpp2rust_atomic_object_int_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_atomic_object_int_ { value_: 0_i32 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_object_long_ {
    value_: i64,
}
impl std___cpp2rust_atomic_object_long_ {
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(this: *mut Self, value: LvalueRef<i64>) {
        let value = (value.as_ptr() as *mut i64);
        (&raw mut (*this).value_).write((*value));
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut i64 {
        let this = (this.as_ptr() as *const std___cpp2rust_atomic_object_long_);
        return (&mut (*(&raw const (*this).value_).cast_mut()) as *mut i64);
    }
}
impl Default for std___cpp2rust_atomic_object_long_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_atomic_object_long_ { value_: 0_i64 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_atomic_bool_ {
    pub __base: std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__,
}
impl Upcast<std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__>
    for std_atomic_bool_
{
    unsafe fn upcast(
        __p: *mut std_atomic_bool_,
    ) -> *mut std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__)
    }
}
impl Downcast<std_atomic_bool_>
    for std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__,
    ) -> *mut std_atomic_bool_ {
        (derived_ptr!(__p, std_atomic_bool_, __base) as *mut std_atomic_bool_)
    }
}
impl Upcast<std___cpp2rust_atomic_object_bool_> for std_atomic_bool_ {
    unsafe fn upcast(__p: *mut std_atomic_bool_) -> *mut std___cpp2rust_atomic_object_bool_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_atomic_object_bool_)
    }
}
impl Downcast<std_atomic_bool_> for std___cpp2rust_atomic_object_bool_ {
    unsafe fn downcast(__p: *mut std___cpp2rust_atomic_object_bool_) -> *mut std_atomic_bool_ {
        (derived_ptr!(__p, std_atomic_bool_, __base.__base) as *mut std_atomic_bool_)
    }
}
impl std_atomic_bool_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: bool) {
        std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::constructor_2_1(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut value),
        );
    }
}
impl Default for std_atomic_bool_ {
    fn default() -> Self {
        unsafe {
            std_atomic_bool_ { __base : <std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ >::default() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_atomic_int_ {
    pub __base: std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__,
}
impl Upcast<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>
    for std_atomic_int_
{
    unsafe fn upcast(
        __p: *mut std_atomic_int_,
    ) -> *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__)
    }
}
impl Downcast<std_atomic_int_>
    for std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__,
    ) -> *mut std_atomic_int_ {
        (derived_ptr!(__p, std_atomic_int_, __base) as *mut std_atomic_int_)
    }
}
impl Upcast<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>
    for std_atomic_int_
{
    unsafe fn upcast(
        __p: *mut std_atomic_int_,
    ) -> *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
        (base_ptr!(__p, __base.__base)
            as *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__)
    }
}
impl Downcast<std_atomic_int_>
    for std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__,
    ) -> *mut std_atomic_int_ {
        (derived_ptr!(__p, std_atomic_int_, __base.__base) as *mut std_atomic_int_)
    }
}
impl Upcast<std___cpp2rust_atomic_object_int_> for std_atomic_int_ {
    unsafe fn upcast(__p: *mut std_atomic_int_) -> *mut std___cpp2rust_atomic_object_int_ {
        (base_ptr!(__p, __base.__base.__base) as *mut std___cpp2rust_atomic_object_int_)
    }
}
impl Downcast<std_atomic_int_> for std___cpp2rust_atomic_object_int_ {
    unsafe fn downcast(__p: *mut std___cpp2rust_atomic_object_int_) -> *mut std_atomic_int_ {
        (derived_ptr!(__p, std_atomic_int_, __base.__base.__base) as *mut std_atomic_int_)
    }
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
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_atomic_long_ {
    pub __base: std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__,
}
impl Upcast<std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__>
    for std_atomic_long_
{
    unsafe fn upcast(
        __p: *mut std_atomic_long_,
    ) -> *mut std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__)
    }
}
impl Downcast<std_atomic_long_>
    for std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__,
    ) -> *mut std_atomic_long_ {
        (derived_ptr!(__p, std_atomic_long_, __base) as *mut std_atomic_long_)
    }
}
impl Upcast<std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__>
    for std_atomic_long_
{
    unsafe fn upcast(
        __p: *mut std_atomic_long_,
    ) -> *mut std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__ {
        (base_ptr!(__p, __base.__base)
            as *mut std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__)
    }
}
impl Downcast<std_atomic_long_>
    for std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__,
    ) -> *mut std_atomic_long_ {
        (derived_ptr!(__p, std_atomic_long_, __base.__base) as *mut std_atomic_long_)
    }
}
impl Upcast<std___cpp2rust_atomic_object_long_> for std_atomic_long_ {
    unsafe fn upcast(__p: *mut std_atomic_long_) -> *mut std___cpp2rust_atomic_object_long_ {
        (base_ptr!(__p, __base.__base.__base) as *mut std___cpp2rust_atomic_object_long_)
    }
}
impl Downcast<std_atomic_long_> for std___cpp2rust_atomic_object_long_ {
    unsafe fn downcast(__p: *mut std___cpp2rust_atomic_object_long_) -> *mut std_atomic_long_ {
        (derived_ptr!(__p, std_atomic_long_, __base.__base.__base) as *mut std_atomic_long_)
    }
}
impl std_atomic_long_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: i64) {
        std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__::constructor_2_1(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut value),
        );
    }
}
impl Default for std_atomic_long_ {
    fn default() -> Self {
        unsafe {
            std_atomic_long_ { __base : <std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__ >::default() , }
        }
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
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = (count.as_ptr() as *const i64);
        (&raw mut (*this).count_).write(((*count) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub unsafe fn constructor_4_2(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) {
        let other = (other.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__);
        (&raw mut (*this).count_).write({ temporary!(__tmp_2: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_2 = duration_cast_26 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_1__1000000000__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
        return (*this).count_;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_1__1000000000__> {
        let this = (this.as_ptr() as *mut std_chrono_duration_long__std_ratio_1__1000000000__);
        let other = (other.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
        (*this).count_ += (*other).count_;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn zero() -> std_chrono_duration_long__std_ratio_1__1000000000__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_3: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_3 = std_chrono_duration_values_long_::zero()
                    )),
                );
                __v
            }
        };
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = (count.as_ptr() as *const i64);
        (&raw mut (*this).count_).write(((*count) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_3_2(this: *mut Self, count: LvalueRef<Const<i32>>) {
        let count = (count.as_ptr() as *const i32);
        (&raw mut (*this).count_).write(((*count) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_4_3(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
    ) {
        let other = (other.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__);
        (&raw mut (*this).count_).write({ temporary!(__tmp_4: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_4 = duration_cast_27 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_4_4(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) {
        let other = (other.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__);
        (&raw mut (*this).count_).write({ temporary!(__tmp_5: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_5 = duration_cast_28 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_4_5(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = (other.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__);
        (&raw mut (*this).count_).write({ temporary!(__tmp_6: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_6 = duration_cast_29 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_1__1__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__);
        return (*this).count_;
    }
    pub unsafe fn operator_inc_9(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_1__1__> {
        let this = (this.as_ptr() as *mut std_chrono_duration_long__std_ratio_1__1__);
        (*this).count_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn zero() -> std_chrono_duration_long__std_ratio_1__1__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_7: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_7 = std_chrono_duration_values_long_::zero()
                    )),
                );
                __v
            }
        };
    }
    pub unsafe fn min() -> std_chrono_duration_long__std_ratio_1__1__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_8: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_8 = std_chrono_duration_values_long_::min()
                    )),
                );
                __v
            }
        };
    }
    pub unsafe fn max() -> std_chrono_duration_long__std_ratio_1__1__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_9: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_9 = std_chrono_duration_values_long_::max()
                    )),
                );
                __v
            }
        };
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = (count.as_ptr() as *const i64);
        (&raw mut (*this).count_).write(((*count) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub unsafe fn constructor_3_2(this: *mut Self, count: LvalueRef<Const<i32>>) {
        let count = (count.as_ptr() as *const i32);
        (&raw mut (*this).count_).write(((*count) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub unsafe fn constructor_4_3(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = (other.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__);
        (&raw mut (*this).count_).write({ temporary!(__tmp_10: std_chrono_duration_long__std_ratio_60__1__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_60__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_10 = duration_cast_30 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_60__1__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__);
        return (*this).count_;
    }
}
impl std_chrono_duration_long__std_ratio_3600__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = (count.as_ptr() as *const i64);
        (&raw mut (*this).count_).write(((*count) as i64));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_3600__1__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_3600__1__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__);
        return (*this).count_;
    }
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i32>>) {
        let count = (count.as_ptr() as *const i32);
        (&raw mut (*this).count_).write(((*count) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub unsafe fn constructor_3_2(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = (count.as_ptr() as *const i64);
        (&raw mut (*this).count_).write(((*count) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub unsafe fn constructor_3_3(this: *mut Self, count: LvalueRef<Const<u32>>) {
        let count = (count.as_ptr() as *const u32);
        (&raw mut (*this).count_).write(((*count) as i64));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_86400__1__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__);
        return (*this).count_;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_86400__1__> {
        let this = (this.as_ptr() as *mut std_chrono_duration_long__std_ratio_86400__1__);
        let other = (other.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__);
        (*this).count_ += (*other).count_;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn zero() -> std_chrono_duration_long__std_ratio_86400__1__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_11: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_11 = std_chrono_duration_values_long_::zero()
                    )),
                );
                __v
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___
{
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000000000__,
}
impl std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub unsafe fn constructor_2(this: *mut Self, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__ ); (&raw mut (*this).since_epoch_).write(( * d ) ); } pub unsafe fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this = (this.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ ); return ( * this ) . since_epoch_ ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___
{
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000000000__,
}
impl std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub unsafe fn constructor_2(this: *mut Self, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__ ); (&raw mut (*this).since_epoch_).write(( * d ) ); } pub unsafe fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this = (this.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ ); return ( * this ) . since_epoch_ ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_values_long_ {
    __empty: u8,
}
impl std_chrono_duration_values_long_ {
    pub unsafe fn zero() -> i64 {
        return 0_i64;
    }
    pub unsafe fn max() -> i64 {
        return <i64>::MAX;
    }
    pub unsafe fn min() -> i64 {
        return (-9223372036854775808 as i64);
    }
}
pub unsafe fn duration_cast_31(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    return {
        temporary!(__tmp_12: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_12 = (if ((1000000000 as i64) == (1_i64)) {
                        ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                            LvalueRef::bind(&raw const (*d)),
                        ) as i64)
                            * ((1 as i64) as i64))
                    } else {
                        if ((1 as i64) == (1_i64)) {
                            ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                / ((1000000000 as i64) as i64))
                        } else {
                            (((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((1 as i64) as i64))
                                / ((1000000000 as i64) as i64))
                        }
                    } as i64)
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_26(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__);
    return {
        temporary!(__tmp_13: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_13 = (if ((1 as i64) == (1_i64)) {
                        ((std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1000000000 as i64) as i64))
                    } else {
                        if ((1000000000 as i64) == (1_i64)) {
                            ((std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64))
                        } else {
                            (((std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((1000000000 as i64) as i64))
                                / ((1 as i64) as i64))
                        }
                    } as i64)
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_30(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_60__1__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__);
    return {
        temporary!(__tmp_14: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_14 = (if ((1 as i64) == (1_i64)) {
                        ((std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((60 as i64) as i64))
                    } else {
                        if ((60 as i64) == (1_i64)) {
                            ((std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64))
                        } else {
                            (((std_chrono_duration_long__std_ratio_3600__1__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((60 as i64) as i64))
                                / ((1 as i64) as i64))
                        }
                    } as i64)
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_27(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__);
    return {
        temporary!(__tmp_15: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_15 = (if ((1 as i64) == (1_i64)) {
                        ((std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((60 as i64) as i64))
                    } else {
                        if ((60 as i64) == (1_i64)) {
                            ((std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64))
                        } else {
                            (((std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((60 as i64) as i64))
                                / ((1 as i64) as i64))
                        }
                    } as i64)
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_28(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__);
    return {
        temporary!(__tmp_16: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_16 = (if ((1 as i64) == (1_i64)) {
                        ((std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((86400 as i64) as i64))
                    } else {
                        if ((86400 as i64) == (1_i64)) {
                            ((std_chrono_duration_long__std_ratio_86400__1__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                / ((1 as i64) as i64))
                        } else {
                            (((std_chrono_duration_long__std_ratio_86400__1__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((86400 as i64) as i64))
                                / ((1 as i64) as i64))
                        }
                    } as i64)
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_32(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    return {
        temporary!(__tmp_17: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_17 = (if ((1 as i64) == (1_i64)) {
                        ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                            LvalueRef::bind(&raw const (*d)),
                        ) as i64)
                            * ((1 as i64) as i64))
                    } else {
                        if ((1 as i64) == (1_i64)) {
                            ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                / ((1 as i64) as i64))
                        } else {
                            (((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((1 as i64) as i64))
                                / ((1 as i64) as i64))
                        }
                    } as i64)
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_29(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__);
    return {
        temporary!(__tmp_18: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_18 = (if ((1 as i64) == (1_i64)) {
                        ((std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((3600 as i64) as i64))
                    } else {
                        if ((3600 as i64) == (1_i64)) {
                            ((std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64))
                        } else {
                            (((std_chrono_duration_long__std_ratio_3600__1__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((3600 as i64) as i64))
                                / ((1 as i64) as i64))
                        }
                    } as i64)
                )),
            );
            __v
        }
    };
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_60__1__ {}
impl std_chrono_duration_long__std_ratio_60__1__ {}
impl std_chrono_duration_long__std_ratio_60__1__ {}
impl std_chrono_duration_long__std_ratio_3600__1__ {}
impl std_chrono_duration_long__std_ratio_86400__1__ {}
impl std_chrono_duration_long__std_ratio_86400__1__ {}
impl std_chrono_duration_long__std_ratio_86400__1__ {}
pub unsafe fn operator_add_33(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    return {
        temporary!(__tmp_20: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_21: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_19: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_19 = ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_20 = (*a))))),
                    )) + (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_21 = (*b))))),
                    )))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_34(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    return {
        temporary!(__tmp_23: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_24: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_22: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_22 = ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_23 = (*a))))),
                    )) - (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_24 = (*b))))),
                    )))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_cmp_35(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    return {
        temporary!(__tmp_25: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_26: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_25 = (*a)))),
            ))),
            &(std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_26 = (*b)))),
            ))),
        ))
    };
}
pub unsafe fn operator_cmp_36(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    let b = (b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__);
    return {
        temporary!(__tmp_27: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_28: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_27 = (*a)))),
            ))),
            &(std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_28,
                    std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(
                        &raw mut __tmp_28,
                        LvalueRef::bind(b)
                    )
                ))),
            ))),
        ))
    };
}
pub unsafe fn ceil_37(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__);
    let mut t: std_chrono_duration_long__std_ratio_1__1000000000__ =
        duration_cast_26(LvalueRef::bind(d));
    if libcc2rs::is_lt(
        ({
            let _a: *const std_chrono_duration_long__std_ratio_1__1000000000__ = &t;
            operator_cmp_36(LvalueRef::bind(_a), LvalueRef::bind(d))
        }),
    ) {
        return {
            temporary!(__tmp_29: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_29 = ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                            LvalueRef::bind(&raw const t),
                        )) + (1_i64))
                    )),
                );
                __v
            }
        };
    }
    return t;
}pub unsafe fn operator_add_38 ( t: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let t = (t.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ );
    let d = (d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__);
    return {
        temporary!(__tmp_31: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_30: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_30 = ( { temporary!(__tmp_31 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); operator_add_33 ( LvalueRef ::bind ( & mut __tmp_31 ) , LvalueRef ::bind ( d ) , ) } ) ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_sub_39(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = (a.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ );
    let b = (b.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ );
    return {
        temporary!(__tmp_32: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_33: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_32 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_33 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_sub_34(
                LvalueRef::bind(&mut __tmp_32),
                LvalueRef::bind(&mut __tmp_33),
            )
        })
    };
}
pub unsafe fn operator_cmp_40(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ );
    let b = (b.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ );
    return {
        temporary!(__tmp_34: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_35: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_34 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_35 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_cmp_35(
                LvalueRef::bind(&mut __tmp_34),
                LvalueRef::bind(&mut __tmp_35),
            )
        })
    };
}
pub unsafe fn __read_clock_41(mut id: i32) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let mut time: ::libc::timespec = std::mem::zeroed();
    libc::clock_gettime((id), (&mut time as *mut ::libc::timespec));
    return {
        temporary!(__tmp_36: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_36 = (((time.tv_sec as i64) * (1000000000_i64)) + (time.tv_nsec))
                )),
            );
            __v
        }
    };
}
pub static mut is_steady_42: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_system_clock {
    __empty: u8,
}
impl std_chrono_system_clock {
    pub unsafe fn now ( ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_37: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_37 = __read_clock_41 ( libc::CLOCK_REALTIME , ) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn to_time_t(
        t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> ::libc::time_t {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let t = (t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ );
        return {
            temporary!(__tmp_39: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            temporary!(__tmp_38: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_38 = ({
                        temporary!(__tmp_39 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) );
                        duration_cast_31(LvalueRef::bind(&mut __tmp_39))
                    })
                ))),
            )) as ::libc::time_t)
        };
    }    pub unsafe fn from_time_t ( mut t : ::libc::time_t , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_41: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_40: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_40, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(&raw mut __tmp_40, LvalueRef::bind(temporary!(__tmp_41, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_41, LvalueRef::bind(& *(&raw const t ).cast::<i64>() )) ) )) ) )) ;
                __v
            }
        };
    }
}
pub static mut is_steady_43: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_steady_clock {
    __empty: u8,
}
impl std_chrono_steady_clock {
    pub unsafe fn now ( ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_42: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_42 = __read_clock_41 ( libc::CLOCK_MONOTONIC , ) ) )) ;
                __v
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_int_ {
    __empty: u8,
}
impl std_equal_to_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_equal_to_int_);
        let a = (a.as_ptr() as *const i32);
        let b = (b.as_ptr() as *const i32);
        return ((*a) == (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: u8,
}
impl std___cpp2rust_tuple_elements_0__int__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest: RvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest = (rest.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int__int_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_> for std___cpp2rust_tuple_elements_0__int__int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__int_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int_>
    for std___cpp2rust_tuple_elements_1__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int__int_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__int__int_, __base)
            as *mut std___cpp2rust_tuple_elements_0__int__int_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__int__int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int_> for std___cpp2rust_tuple_elements_2_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int__int_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__int__int_)
    }
}
impl std___cpp2rust_tuple_elements_0__int__int_ {}
impl std___cpp2rust_tuple_elements_1__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_2_>::default());
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__int_ {
    pub __base: std___cpp2rust_tuple_elements_2_,
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_> for std___cpp2rust_tuple_elements_2_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_1__int_, __base)
            as *mut std___cpp2rust_tuple_elements_1__int_)
    }
}
impl std___cpp2rust_tuple_elements_1__int_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2_ {
    __empty: u8,
}
impl std___cpp2rust_tuple_elements_2_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_tuple_elements_2_ { __empty: 0 } }
    }
}
impl std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_2_1(this: *mut Self, mut tag: std___cpp2rust_elements_tag , first: *const [ libc::c_char ; 4] , rest: RvalueRef<Vec<libc::c_char> >, ) { let rest = (rest.as_ptr() as *mut Vec<libc::c_char> ); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2_1(&raw mut (*this).__base, tag , RvalueRef::bind(rest )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).element).write(( * first ) .as_ptr() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __base : std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ , pub element : *const libc::c_char , }
impl Upcast<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ ) -> *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ ) -> *mut std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ ) } }
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ ) -> *mut std___cpp2rust_tuple_elements_2_  { (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_tuple_elements_2_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_2_ ) -> *mut std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___, __base.__base) as *mut std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ ) } }
impl std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_7(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).element).write(( * _a0 ) . element ); } }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , first: RvalueRef<Vec<libc::c_char> >, ) { let first = (first.as_ptr() as *mut Vec<libc::c_char> ); (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_2_ >::default() ); (&raw mut (*this).element).write(std::mem::replace((&mut ( * first ) ), vec![0]) ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).element));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub __base: std___cpp2rust_tuple_elements_2_,
    pub element: Vec<libc::c_char>,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ ) -> *mut std___cpp2rust_tuple_elements_2_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_tuple_elements_2_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_2_ ) -> *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ ) } }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); (&raw mut (*this).element).write(std::mem::replace((&mut ( * _a0 ) . element ), vec![0]) ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).element));
 } }); } }
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , first: RvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >, ) { let first = (first.as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ); (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_1_ >::default() ); (&raw mut (*this).element).write(( * first ) ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { pub __base : std___cpp2rust_tuple_elements_1_ , pub element : *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ , }
impl Upcast<std___cpp2rust_tuple_elements_1_> for std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ ) -> *mut std___cpp2rust_tuple_elements_1_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_> for std___cpp2rust_tuple_elements_1_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_1_ ) -> *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_, __base) as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ ) } }
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1_ {
    __empty: u8,
}
impl std___cpp2rust_tuple_elements_1_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_1_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_tuple_elements_1_ { __empty: 0 } }
    }
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , first: RvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >, ) { let first = (first.as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ); (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_1_ >::default() ); (&raw mut (*this).element).write(( * first ) ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { pub __base : std___cpp2rust_tuple_elements_1_ , pub element : *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ , }
impl Upcast<std___cpp2rust_tuple_elements_1_> for std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ ) -> *mut std___cpp2rust_tuple_elements_1_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_> for std___cpp2rust_tuple_elements_1_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_1_ ) -> *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_, __base) as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ ) } }
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices__ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0__1_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0_ {
    __empty: u8,
}
pub unsafe fn __cpp2rust_element_44(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__int_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int__int_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_45(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_46(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) -> LvalueRef<*const libc::c_char> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_47(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) -> LvalueRef<Vec<libc::c_char>> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
    return LvalueRef::bind(&mut (*elements).element);
}pub unsafe fn __cpp2rust_element_48 ( elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ >, ) -> LvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >{
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ );
    return LvalueRef::bind(&mut (*elements).element);
}pub unsafe fn __cpp2rust_element_49 ( elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ >, ) -> LvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >{
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ );
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_50(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__int__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = (elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__int__int_);
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_51(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = (elements.as_ptr() as *const std___cpp2rust_tuple_elements_1__int_);
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_52(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
) -> LvalueRef<Const<*const libc::c_char>> {
    let elements = (elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_53(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let elements = (elements.as_ptr() as *const std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
    return LvalueRef::bind(&(*elements).element);
}pub unsafe fn __cpp2rust_element_54 ( elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ >>, ) -> LvalueRef<Const<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >>{
    let elements = (elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ );
    return LvalueRef::bind(&(*elements).element);
}pub unsafe fn __cpp2rust_element_55 ( elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ >>, ) -> LvalueRef<Const<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >>{
    let elements = (elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ );
    return LvalueRef::bind(&(*elements).element);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_tuple__ {
    __empty: u8,
}
impl std_tuple__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn swap(this: LvalueRef<Self>, _a0: LvalueRef<std_tuple__>) {
        let this = (this.as_ptr() as *mut std_tuple__);
        let _a0 = (_a0.as_ptr() as *mut std_tuple__);
    }
}
impl Default for std_tuple__ {
    fn default() -> Self {
        unsafe { std_tuple__ { __empty: 0 } }
    }
}
impl std_tuple_int__int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: LvalueRef<i32>,
        values_1: RvalueRef<i32>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut i32);
        let values_1 = (values_1.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_0__int__int_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int__int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int__int_,
}
impl std_tuple_int__int_ {
    unsafe fn __assign_28_int_int_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_int__int_>>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = (this.as_ptr() as *mut std_tuple_int__int_);
        let other = (other.as_ptr() as *const std_tuple_int__int_);
        {
            (*((__cpp2rust_element_44(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                as *mut i32)) = (*((__cpp2rust_element_50(LvalueRef::bind(&(*other).__elements)))
                .as_ptr() as *const i32));
            (*((__cpp2rust_element_45(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                as *mut i32)) =
                (*((__cpp2rust_element_51(LvalueRef::bind(&(*other).__elements.__base))).as_ptr()
                    as *const i32))
        };
    }
    unsafe fn __assign_moved_29_int_int_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_int__int_>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = (this.as_ptr() as *mut std_tuple_int__int_);
        let other = (other.as_ptr() as *mut std_tuple_int__int_);
        {
            (*((__cpp2rust_element_44(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                as *mut i32)) =
                (*((__cpp2rust_element_44(LvalueRef::bind(&mut (*other).__elements))).as_ptr()
                    as *mut i32));
            (*((__cpp2rust_element_45(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                as *mut i32)) =
                (*((__cpp2rust_element_45(LvalueRef::bind(&mut (*other).__elements.__base)))
                    .as_ptr() as *mut i32))
        };
    }
}
impl CopyAssignable for std_tuple_int__int_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_int__int_>>,
    ) -> LvalueRef<std_tuple_int__int_> {
        let this = (this.as_ptr() as *mut std_tuple_int__int_);
        let other = (other.as_ptr() as *const std_tuple_int__int_);
        std_tuple_int__int_::__assign_28_int_int_0_1(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
            <std___cpp2rust_indices_0__1_>::default(),
        );
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_tuple_int__int_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_int__int_>,
    ) -> LvalueRef<std_tuple_int__int_> {
        let this = (this.as_ptr() as *mut std_tuple_int__int_);
        let other = (other.as_ptr() as *mut std_tuple_int__int_);
        std_tuple_int__int_::__assign_moved_29_int_int_0_1(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
            <std___cpp2rust_indices_0__1_>::default(),
        );
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: *const [libc::c_char; 4],
        values_1: RvalueRef<Vec<libc::c_char>>,
    ) {
        let values_1 = (values_1.as_ptr() as *mut Vec<libc::c_char>);
        std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , values_0 , RvalueRef::bind(values_1 )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__elements));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, Destructible)]
pub struct std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __elements : std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ , }
impl std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_7(&raw mut (*this).__elements, RvalueRef::bind(& mut ( * _a0 ) . __elements )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__elements));
            }
        });
    }
    unsafe fn __assign_28_const_char_ptr_class_std_basic_string_char__0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = (this.as_ptr() as *mut std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let other = (other.as_ptr() as *const std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        {
            (*((__cpp2rust_element_46(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                as *mut *const libc::c_char)) =
                (*((__cpp2rust_element_52(LvalueRef::bind(&(*other).__elements))).as_ptr()
                    as *const *const libc::c_char));
            match (
                (((__cpp2rust_element_47(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),
                (((__cpp2rust_element_53(LvalueRef::bind(&(*other).__elements.__base))).as_ptr()
                    as *const Vec<libc::c_char>) as *const Vec<libc::c_char>),
            ) {
                (__tmp_43, __tmp_44) => {
                    (*__tmp_43) = ((*__tmp_44).clone());
                }
            }
        };
    }
    unsafe fn __assign_moved_29_const_char_ptr_class_std_basic_string_char__0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = (this.as_ptr() as *mut std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let other = (other.as_ptr() as *mut std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        {
            (*((__cpp2rust_element_46(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                as *mut *const libc::c_char)) =
                (*((__cpp2rust_element_46(LvalueRef::bind(&mut (*other).__elements))).as_ptr()
                    as *mut *const libc::c_char));
            match (
                (((__cpp2rust_element_47(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),
                (((__cpp2rust_element_47(LvalueRef::bind(&mut (*other).__elements.__base))).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),
            ) {
                (__tmp_45, __tmp_46) => {
                    (*__tmp_45) = std::mem::replace((&mut (*__tmp_46)), vec![0]);
                }
            }
        };
    }
}
impl CopyAssignable for std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, ) -> LvalueRef<std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = (this.as_ptr() as *mut std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); let other = (other.as_ptr() as *const std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___::__assign_28_const_char_ptr_class_std_basic_string_char__0_1 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0__1_ >::default() , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) -> LvalueRef<std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = (this.as_ptr() as *mut std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); let other = (other.as_ptr() as *mut std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___::__assign_moved_29_const_char_ptr_class_std_basic_string_char__0_1 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0__1_ >::default() , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { pub unsafe fn constructor_3_1(this: *mut Self, values: RvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >, ) { let values = (values.as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ); std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(values )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { pub __elements : std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ , }
impl std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { unsafe fn __assign_28_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43_____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ >>, mut _a1 : std___cpp2rust_indices_0_ , ) { let this = (this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ ); let other = (other.as_ptr() as *const std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ ); ( * ((__cpp2rust_element_48 ( LvalueRef ::bind ( & mut ( * this ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ) ) = ( * ((__cpp2rust_element_54 ( LvalueRef ::bind ( & ( * other ) . __elements ) , ) ).as_ptr() as *const *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ) ) ;
} unsafe fn __assign_moved_29_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43_____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ >, mut _a1 : std___cpp2rust_indices_0_ , ) { let this = (this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ ); let other = (other.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ ); ( * ((__cpp2rust_element_48 ( LvalueRef ::bind ( & mut ( * this ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ) ) = ( * ((__cpp2rust_element_48 ( LvalueRef ::bind ( & mut ( * other ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ) ) ;
} }
impl CopyAssignable for std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ >>, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ > { let this = (this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ ); let other = (other.as_ptr() as *const std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ ); std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_::__assign_28_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43_____ptr_0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0_ >::default() , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ >, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ > { let this = (this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ ); let other = (other.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ ); std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_::__assign_moved_29_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43_____ptr_0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0_ >::default() , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { pub unsafe fn constructor_3_1(this: *mut Self, values: RvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >, ) { let values = (values.as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ); std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(values )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { pub __elements : std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ , }
impl std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { unsafe fn __assign_28_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46_____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ >>, mut _a1 : std___cpp2rust_indices_0_ , ) { let this = (this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ ); let other = (other.as_ptr() as *const std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ ); ( * ((__cpp2rust_element_49 ( LvalueRef ::bind ( & mut ( * this ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ) ) = ( * ((__cpp2rust_element_55 ( LvalueRef ::bind ( & ( * other ) . __elements ) , ) ).as_ptr() as *const *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ) ) ;
} unsafe fn __assign_moved_29_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46_____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ >, mut _a1 : std___cpp2rust_indices_0_ , ) { let this = (this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ ); let other = (other.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ ); ( * ((__cpp2rust_element_49 ( LvalueRef ::bind ( & mut ( * this ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ) ) = ( * ((__cpp2rust_element_49 ( LvalueRef ::bind ( & mut ( * other ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ) ) ;
} }
impl CopyAssignable for std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ >>, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ > { let this = (this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ ); let other = (other.as_ptr() as *const std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ ); std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_::__assign_28_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46_____ptr_0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0_ >::default() , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ >, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ > { let this = (this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ ); let other = (other.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ ); std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_::__assign_moved_29_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46_____ptr_0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0_ >::default() , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
pub unsafe fn get_56(t: LvalueRef<std_tuple_int__int_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int__int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_44(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_57(t: LvalueRef<std_tuple_int__int_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int__int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_45(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut i32),
    );
}
pub unsafe fn get_58(
    t: LvalueRef<std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) -> LvalueRef<*const libc::c_char> {
    let t = (t.as_ptr() as *mut std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
    return LvalueRef::bind(
        ((__cpp2rust_element_46(LvalueRef::bind(&mut (*t).__elements))).as_ptr()
            as *mut *const libc::c_char),
    );
}
pub unsafe fn get_59(
    t: LvalueRef<std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) -> LvalueRef<Vec<libc::c_char>> {
    let t = (t.as_ptr() as *mut std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
    return LvalueRef::bind(
        ((__cpp2rust_element_47(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut Vec<libc::c_char>),
    );
}pub unsafe fn get_60 ( t: LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ >, ) -> LvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >{
    let t = (t.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ );
    return LvalueRef ::bind ( ((__cpp2rust_element_48 ( LvalueRef ::bind ( & mut ( * t ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ) ) ;
}pub unsafe fn get_61 ( t: LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ >, ) -> LvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >{
    let t = (t.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ );
    return LvalueRef ::bind ( ((__cpp2rust_element_49 ( LvalueRef ::bind ( & mut ( * t ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ) ) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: u8,
}
pub unsafe fn __cpp2rust_new_node_62(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i64)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: LvalueRef<i64>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_int__long__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, i64)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const i32);
    let args_3 = (args_3.as_ptr() as *mut i64);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_int__long__ = Box::leak(
                Box::new(<std___cpp2rust_hash_node_std_pair_const_int__long__>::zero_init()),
            );
            std___cpp2rust_hash_node_std_pair_const_int__long__::constructor_2_1(
                __p,
                (*args_1),
                LvalueRef::bind(args_2),
                LvalueRef::bind(args_3),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_63(
    allocator: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    args: RvalueRef<FnPtr<fn()>>,
) -> *mut std_function_void____ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<std_function_void____>);
    let args = (args.as_ptr() as *mut FnPtr<fn()>);
    {
        return {
            let __p: *mut std_function_void____ =
                Box::leak(Box::new(<std_function_void____>::zero_init()));
            std_function_void____::constructor_5_1(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_64(
    allocator: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    args: RvalueRef<FnPtr<fn()>>,
) -> *mut std_function_void____ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<std_function_void____>);
    let args = (args.as_ptr() as *mut FnPtr<fn()>);
    {
        return {
            let __p: *mut std_function_void____ =
                Box::leak(Box::new(<std_function_void____>::zero_init()));
            std_function_void____::constructor_5_2(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_65(
    allocator: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    args: RvalueRef<FnPtr<fn()>>,
) -> *mut std_function_void____ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<std_function_void____>);
    let args = (args.as_ptr() as *mut FnPtr<fn()>);
    {
        return {
            let __p: *mut std_function_void____ =
                Box::leak(Box::new(<std_function_void____>::zero_init()));
            std_function_void____::constructor_5_3(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_66(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: RvalueRef<Vec<libc::c_char>>,
) -> *mut Vec<libc::c_char> {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        return (Box::leak(Box::new(std::mem::replace((&mut (*args)), vec![0])))
            as *mut Vec<libc::c_char>);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_67(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i64)>>>,
    args: LvalueRef<(i32, i64)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_int__long__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, i64)>);
    let args = (args.as_ptr() as *mut (i32, i64));
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_int__long__ = Box::leak(
                Box::new(<std___cpp2rust_hash_node_std_pair_const_int__long__>::zero_init()),
            );
            std___cpp2rust_hash_node_std_pair_const_int__long__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_68(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i64)>>>,
    args: RvalueRef<(i32, i64)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_int__long__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, i64)>);
    let args = (args.as_ptr() as *mut (i32, i64));
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_int__long__ = Box::leak(
                Box::new(<std___cpp2rust_hash_node_std_pair_const_int__long__>::zero_init()),
            );
            std___cpp2rust_hash_node_std_pair_const_int__long__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_69(
    allocator: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    args: LvalueRef<Const<std_function_void____>>,
) -> *mut std_function_void____ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<std_function_void____>);
    let args = (args.as_ptr() as *const std_function_void____);
    {
        return {
            let __p: *mut std_function_void____ =
                Box::leak(Box::new(<std_function_void____>::zero_init()));
            std_function_void____::constructor_3(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_70(
    allocator: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    args: RvalueRef<std_function_void____>,
) -> *mut std_function_void____ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<std_function_void____>);
    let args = (args.as_ptr() as *mut std_function_void____);
    {
        return {
            let __p: *mut std_function_void____ =
                Box::leak(Box::new(<std_function_void____>::zero_init()));
            std_function_void____::constructor_4(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_71(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut Vec<libc::c_char> {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *const Vec<libc::c_char>);
    {
        return (Box::leak(Box::new((*args).clone())) as *mut Vec<libc::c_char>);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_72(
    allocator: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    args: RvalueRef<FnPtr<fn()>>,
) -> *mut std_function_void____ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<std_function_void____>);
    let args = (args.as_ptr() as *mut FnPtr<fn()>);
    {
        return __cpp2rust_new_node_63(LvalueRef::bind(allocator), RvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_73(
    allocator: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    args: RvalueRef<FnPtr<fn()>>,
) -> *mut std_function_void____ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<std_function_void____>);
    let args = (args.as_ptr() as *mut FnPtr<fn()>);
    {
        return __cpp2rust_new_node_64(LvalueRef::bind(allocator), RvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_74(
    allocator: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    args: RvalueRef<FnPtr<fn()>>,
) -> *mut std_function_void____ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<std_function_void____>);
    let args = (args.as_ptr() as *mut FnPtr<fn()>);
    {
        return __cpp2rust_new_node_65(LvalueRef::bind(allocator), RvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_75(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: RvalueRef<Vec<libc::c_char>>,
) -> *mut Vec<libc::c_char> {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        return __cpp2rust_new_node_66(LvalueRef::bind(allocator), RvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_76(
    allocator: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    args: LvalueRef<Const<std_function_void____>>,
) -> *mut std_function_void____ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<std_function_void____>);
    let args = (args.as_ptr() as *const std_function_void____);
    {
        return __cpp2rust_new_node_69(LvalueRef::bind(allocator), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_77(
    allocator: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    args: RvalueRef<std_function_void____>,
) -> *mut std_function_void____ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<std_function_void____>);
    let args = (args.as_ptr() as *mut std_function_void____);
    {
        return __cpp2rust_new_node_70(LvalueRef::bind(allocator), RvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_78(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut Vec<libc::c_char> {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *const Vec<libc::c_char>);
    {
        return __cpp2rust_new_node_71(LvalueRef::bind(allocator), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_79(
    allocator: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    mut object: *mut std_function_void____,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<std_function_void____>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_80(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_81(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i64)>>>,
    mut object: *mut std___cpp2rust_hash_node_std_pair_const_int__long__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, i64)>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_82(
    __return: *mut CxxAllocator<(i32, i64)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, i64)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, i64)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_83(
    __return: *mut CxxAllocator<std_function_void____>,
    allocator: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<std_function_void____>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_84(
    __return: *mut CxxAllocator<Vec<libc::c_char>>,
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_85(
    a: LvalueRef<Const<CxxAllocator<(i32, i64)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, i64)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, i64)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, i64)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_86(
    a: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    b: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<std_function_void____>);
    let b = (b.as_ptr() as *const CxxAllocator<std_function_void____>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_87(
    a: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let b = (b.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_88(
    a: LvalueRef<Const<CxxAllocator<(i32, i64)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, i64)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, i64)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, i64)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_89(
    a: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    b: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<std_function_void____>);
    let b = (b.as_ptr() as *const CxxAllocator<std_function_void____>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_90(
    a: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let b = (b.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_91(
    allocator: LvalueRef<CxxAllocator<(i32, i64)>>,
    other: LvalueRef<CxxAllocator<(i32, i64)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, i64)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(i32, i64)>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_92(
    allocator: LvalueRef<CxxAllocator<std_function_void____>>,
    other: LvalueRef<CxxAllocator<std_function_void____>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<std_function_void____>);
    let other = (other.as_ptr() as *mut CxxAllocator<std_function_void____>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_93(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    other: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    let other = (other.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    {}
}
pub unsafe fn __cpp2rust_replaces_allocator_94(
    a: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    b: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<std_function_void____>);
    let b = (b.as_ptr() as *const CxxAllocator<std_function_void____>);
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_replaces_allocator_95(
    a: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let b = (b.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copy_allocator_96(
    allocator: LvalueRef<CxxAllocator<(i32, i64)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, i64)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, i64)>);
    let other = (other.as_ptr() as *const CxxAllocator<(i32, i64)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_97(
    allocator: LvalueRef<CxxAllocator<std_function_void____>>,
    other: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<std_function_void____>);
    let other = (other.as_ptr() as *const CxxAllocator<std_function_void____>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_98(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    other: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    let other = (other.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_int_ {
    __empty: u8,
}
impl std_hash_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut value: i32) -> usize {
        let this = (this.as_ptr() as *const std_hash_int_);
        return (value as usize);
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_typeid {
    pub __base: std_exception,
}
impl std_bad_typeid {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_typeid>(c"St10bad_typeid"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_bad_typeid, __base) as *mut std_bad_typeid);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_typeid>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_typeid, __base) as *mut std_bad_typeid);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_typeid, __base) as *mut std_bad_typeid);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_typeid::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_bad_typeid,
                    __base
                ) as *const std_bad_typeid),
            ))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_typeid>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std_bad_typeid), __base) as *const std_exception),
        ))
    }
}
impl Upcast<std_exception> for std_bad_typeid {
    unsafe fn upcast(__p: *mut std_bad_typeid) -> *mut std_exception {
        (base_ptr!(__p, __base) as *mut std_exception)
    }
}
impl Downcast<std_bad_typeid> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_bad_typeid {
        (derived_ptr!(__p, std_bad_typeid, __base) as *mut std_bad_typeid)
    }
}
impl Polymorphic for std_bad_typeid {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_bad_typeid) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_bad_typeid {
    unsafe fn delete_virtual(__p: *mut std_bad_typeid) {
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_typeid {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_typeid>) {
        let __p = (this.as_ptr() as *mut std_bad_typeid);
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_typeid {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_bad_typeid);
        return c"std::bad_typeid".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_typeid>>) {
        let _a0 = (_a0.as_ptr() as *const std_bad_typeid);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_typeid::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_typeid>) {
        let _a0 = (_a0.as_ptr() as *mut std_bad_typeid);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_typeid::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_typeid::__VTABLE_0));
    }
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
            if __type == ::std::any::TypeId::of::<std_error_category>() {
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
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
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
impl Polymorphic for std_error_category {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_error_category) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std_error_category);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_error_category {
    unsafe fn delete_virtual(__p: *mut std_error_category) {
        let __p = (__p as *mut std_error_category);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_error_category {
    unsafe fn destroy_virtual(this: LvalueRef<std_error_category>) {
        let __p = (this.as_ptr() as *mut std_error_category);
        let __p = (__p as *mut std_error_category);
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
        let this = (this.as_ptr() as *const std_error_category);
        let other = (other.as_ptr() as *const std_error_category);
        return ((this) == (other));
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const std_error_category);
        let other = (other.as_ptr() as *const std_error_category);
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
        let category = (category.as_ptr() as *const std_error_category);
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).category_).write((category));
    }
    pub unsafe fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = (this.as_ptr() as *mut std_error_condition);
        let category = (category.as_ptr() as *const std_error_category);
        (*this).value_ = value;
        (*this).category_ = (category);
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_error_condition);
        std_error_condition::assign(
            LvalueRef::bind(this),
            0,
            LvalueRef::bind(((generic_category_99()).as_ptr() as *const std_error_category)),
        );
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const std_error_condition);
        return (*this).value_;
    }
    pub unsafe fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = (this.as_ptr() as *const std_error_condition);
        return LvalueRef::bind(&(*(*this).category_));
    }
    pub unsafe fn message(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const std_error_condition);
        ({
            let _arg0: i32 = (*this).value_;
            std_error_category::message_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                __return,
                _arg0,
            )
        });
        return;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_error_condition);
        return (((*this).value_) != (0));
    }
}
impl Default for std_error_condition {
    fn default() -> Self {
        unsafe {
            std_error_condition {
                value_: 0,
                category_: ((generic_category_99()).as_ptr() as *const std_error_category),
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
        let category = (category.as_ptr() as *const std_error_category);
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).category_).write((category));
    }
    pub unsafe fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = (this.as_ptr() as *mut std_error_code);
        let category = (category.as_ptr() as *const std_error_category);
        (*this).value_ = value;
        (*this).category_ = (category);
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_error_code);
        std_error_code::assign(
            LvalueRef::bind(this),
            0,
            LvalueRef::bind(((system_category_100()).as_ptr() as *const std_error_category)),
        );
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const std_error_code);
        return (*this).value_;
    }
    pub unsafe fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = (this.as_ptr() as *const std_error_code);
        return LvalueRef::bind(&(*(*this).category_));
    }
    pub unsafe fn default_error_condition(this: LvalueRef<Const<Self>>) -> std_error_condition {
        let this = (this.as_ptr() as *const std_error_code);
        return ({
            let _code: i32 = (*this).value_;
            std_error_category::default_error_condition_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                _code,
            )
        });
    }
    pub unsafe fn message(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const std_error_code);
        ({
            let _arg0: i32 = (*this).value_;
            std_error_category::message_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                __return,
                _arg0,
            )
        });
        return;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_error_code);
        return (((*this).value_) != (0));
    }
}
impl Default for std_error_code {
    fn default() -> Self {
        unsafe {
            std_error_code {
                value_: 0,
                category_: ((system_category_100()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn operator_eq_101(
    a: LvalueRef<Const<std_error_condition>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = (a.as_ptr() as *const std_error_condition);
    let b = (b.as_ptr() as *const std_error_condition);
    return ({
        let __object = &raw const (*((std_error_condition::category(LvalueRef::bind(
            &raw const (*a),
        )))
        .as_ptr() as *const std_error_category));
        let _other: *const std_error_category =
            ((std_error_condition::category(LvalueRef::bind(&raw const (*b)))).as_ptr()
                as *const std_error_category);
        std_error_category::operator_eq(LvalueRef::bind(__object), LvalueRef::bind(_other))
    }) && ((std_error_condition::value(LvalueRef::bind(&raw const (*a))))
        == (std_error_condition::value(LvalueRef::bind(&raw const (*b)))));
}
impl std_error_category {
    pub unsafe fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = (this.as_ptr() as *const std_error_category);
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
        let this = (this.as_ptr() as *const std_error_category);
        let condition = (condition.as_ptr() as *const std_error_condition);
        return {
            temporary!(__tmp_47: std_error_condition = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_47 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_101(LvalueRef::bind(&mut __tmp_47), LvalueRef::bind(condition))
            })
        };
    }
}
impl std_error_category {
    pub unsafe fn equivalent_9(
        this: LvalueRef<Const<Self>>,
        code: LvalueRef<Const<std_error_code>>,
        mut condition: i32,
    ) -> bool {
        let this = (this.as_ptr() as *const std_error_category);
        let code = (code.as_ptr() as *const std_error_code);
        return (std_error_category::operator_eq(
            LvalueRef::bind(&raw const (*this)),
            LvalueRef::bind(
                ((std_error_code::category(LvalueRef::bind(&raw const (*code)))).as_ptr()
                    as *const std_error_category),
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
            let __p = (derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_generic_category>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_error_category>() {
                return (base_ptr!(__p, __base) as *mut std_error_category).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_generic_category::name(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_error_category),
                    std___cpp2rust_generic_category,
                    __base
                ) as *const std___cpp2rust_generic_category),
            ))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_generic_category::message(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const std_error_category),
                        std___cpp2rust_generic_category,
                        __base
                    ) as *const std___cpp2rust_generic_category),
                ),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std_error_category::default_error_condition(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *const std___cpp2rust_generic_category),
                __base
            ) as *const std_error_category),
        ))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *const std___cpp2rust_generic_category),
                    __base
                ) as *const std_error_category),
            ),
            __a0,
            __a1,
        )
    }
}
impl Upcast<std_error_category> for std___cpp2rust_generic_category {
    unsafe fn upcast(__p: *mut std___cpp2rust_generic_category) -> *mut std_error_category {
        (base_ptr!(__p, __base) as *mut std_error_category)
    }
}
impl Downcast<std___cpp2rust_generic_category> for std_error_category {
    unsafe fn downcast(__p: *mut std_error_category) -> *mut std___cpp2rust_generic_category {
        (derived_ptr!(__p, std___cpp2rust_generic_category, __base)
            as *mut std___cpp2rust_generic_category)
    }
}
impl Polymorphic for std___cpp2rust_generic_category {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_generic_category) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_generic_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_generic_category) {
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_generic_category>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_generic_category);
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std___cpp2rust_generic_category);
        return c"generic".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = (this.as_ptr() as *const std___cpp2rust_generic_category);
        __return.write({
            let mut __tmp_48 = { (libc::strerror((code))).cast_const() };
            std::slice::from_raw_parts(
                (__tmp_48),
                (0..).take_while(|&i| *(__tmp_48).add(i) != 0).count() + 1,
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
            let __p = (derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_system_category>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_error_category>() {
                return (base_ptr!(__p, __base) as *mut std_error_category).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_system_category::name(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_error_category),
                    std___cpp2rust_system_category,
                    __base
                ) as *const std___cpp2rust_system_category),
            ))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_system_category::message(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const std_error_category),
                        std___cpp2rust_system_category,
                        __base
                    ) as *const std___cpp2rust_system_category),
                ),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std___cpp2rust_system_category::default_error_condition(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const std_error_category),
                        std___cpp2rust_system_category,
                        __base
                    ) as *const std___cpp2rust_system_category),
                ),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *const std___cpp2rust_system_category),
                __base
            ) as *const std_error_category),
        ))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *const std___cpp2rust_system_category),
                    __base
                ) as *const std_error_category),
            ),
            __a0,
            __a1,
        )
    }
    pub unsafe fn default_error_condition_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: i32,
    ) -> std_error_condition {
        std_error_category::default_error_condition_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *const std___cpp2rust_system_category),
                    __base
                ) as *const std_error_category),
            ),
            __a0,
        )
    }
}
impl Upcast<std_error_category> for std___cpp2rust_system_category {
    unsafe fn upcast(__p: *mut std___cpp2rust_system_category) -> *mut std_error_category {
        (base_ptr!(__p, __base) as *mut std_error_category)
    }
}
impl Downcast<std___cpp2rust_system_category> for std_error_category {
    unsafe fn downcast(__p: *mut std_error_category) -> *mut std___cpp2rust_system_category {
        (derived_ptr!(__p, std___cpp2rust_system_category, __base)
            as *mut std___cpp2rust_system_category)
    }
}
impl Polymorphic for std___cpp2rust_system_category {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_system_category) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_system_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_system_category) {
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_system_category>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_system_category);
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std___cpp2rust_system_category);
        return c"system".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = (this.as_ptr() as *const std___cpp2rust_system_category);
        __return.write({
            let mut __tmp_49 = { (libc::strerror((code))).cast_const() };
            std::slice::from_raw_parts(
                (__tmp_49),
                (0..).take_while(|&i| *(__tmp_49).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
    pub unsafe fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = (this.as_ptr() as *const std___cpp2rust_system_category);
        return {
            let mut __v: std_error_condition = ZeroInitialization::zero_init();
            std_error_condition::constructor_2(
                &raw mut __v,
                code,
                LvalueRef::bind(((generic_category_99()).as_ptr() as *const std_error_category)),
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
pub unsafe fn generic_category_99() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_102);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_102)).__base);
}
pub unsafe fn system_category_100() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_103);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_103)).__base);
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
                (derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_system_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base) as *mut std_runtime_error).cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base.__base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error);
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
}
impl Upcast<std_runtime_error> for std_system_error {
    unsafe fn upcast(__p: *mut std_system_error) -> *mut std_runtime_error {
        (base_ptr!(__p, __base) as *mut std_runtime_error)
    }
}
impl Downcast<std_system_error> for std_runtime_error {
    unsafe fn downcast(__p: *mut std_runtime_error) -> *mut std_system_error {
        (derived_ptr!(__p, std_system_error, __base) as *mut std_system_error)
    }
}
impl Upcast<std_exception> for std_system_error {
    unsafe fn upcast(__p: *mut std_system_error) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<std_system_error> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_system_error {
        (derived_ptr!(__p, std_system_error, __base.__base) as *mut std_system_error)
    }
}
impl Polymorphic for std_system_error {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_system_error) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_system_error {
    unsafe fn delete_virtual(__p: *mut std_system_error) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_system_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_system_error>) {
        let __p = (this.as_ptr() as *mut std_system_error);
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_system_error {
    pub unsafe fn constructor_1(this: *mut Self, mut code: std_error_code) {
        {
            temporary!(__tmp_50: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_50,
                    std_error_code::message(LvalueRef::bind(&raw const code), &raw mut __tmp_50,)
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write(code);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut code: std_error_code,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
        {
            temporary!(__tmp_52: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_51: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_51 = {
                        let mut __s = ({
                            let mut __tmp2 = ((*what).clone());
                            __tmp2.pop();
                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                (c": ".as_ptr()),
                                (0..).position(|i| *(c": ".as_ptr()).add(i) == 0).unwrap(),
                            ));
                            __tmp2.push(0);
                            __tmp2
                        });
                        __s.append_chars(
                            (*temporary!(
                                __tmp_52,
                                std_error_code::message(
                                    LvalueRef::bind(&raw const code),
                                    &raw mut __tmp_52,
                                )
                            ))
                            .chars(),
                        );
                        __s
                    }
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write(code);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        mut code: std_error_code,
        mut what: *const libc::c_char,
    ) {
        {
            temporary!(__tmp_53: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                code,
                LvalueRef::bind(temporary!(
                    __tmp_53 = std::slice::from_raw_parts(
                        (what),
                        (0..).take_while(|&i| *(what).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = (category.as_ptr() as *const std_error_category);
        std_system_error::constructor_1(this, {
            let mut __v: std_error_code = ZeroInitialization::zero_init();
            std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
            __v
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let category = (category.as_ptr() as *const std_error_category);
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
        std_system_error::constructor_2(
            this,
            {
                let mut __v: std_error_code = ZeroInitialization::zero_init();
                std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                __v
            },
            LvalueRef::bind(what),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        mut what: *const libc::c_char,
    ) {
        let category = (category.as_ptr() as *const std_error_category);
        {
            temporary!(__tmp_54: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                    __v
                },
                LvalueRef::bind(temporary!(
                    __tmp_54 = std::slice::from_raw_parts(
                        (what),
                        (0..).take_while(|&i| *(what).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = (this.as_ptr() as *const std_system_error);
        return LvalueRef::bind(&(*this).code_);
    }
    pub unsafe fn constructor_8(this: *mut Self, _a0: LvalueRef<Const<std_system_error>>) {
        let _a0 = (_a0.as_ptr() as *const std_system_error);
        std_runtime_error::constructor_4(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
    pub unsafe fn constructor_9(this: *mut Self, _a0: RvalueRef<std_system_error>) {
        let _a0 = (_a0.as_ptr() as *mut std_system_error);
        std_runtime_error::constructor_5(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
}
static mut category_102: libcc2rs::LazyStatic<std___cpp2rust_generic_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_102,
                )))
            });
            __static
        }
    });
static mut category_103: libcc2rs::LazyStatic<std___cpp2rust_system_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_103,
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
pub struct std___cpp2rust_key_of_map_int__long_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__long_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, i64)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, i64));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___
{
    pub __node_: *mut std___cpp2rust_hash_node_std_pair_const_int__long__,
    pub __allocator_: *mut CxxAllocator<(i32, i64)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ ); let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__long__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, i64)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(i32, i64)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_pair_const_int__long__  = ( * this ) . __node_ ; __cpp2rust_delete_81 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long____ { pub position : std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long____ { position : <std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ >::default() , } } } }
pub unsafe fn __cpp2rust_check_thread_104(mut error: i32) {
    if ((error) != (0)) {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_system_error =
                    Box::leak(Box::new(<std_system_error>::zero_init()));
                std_system_error::constructor_4(
                    __p,
                    error,
                    LvalueRef::bind(
                        ((generic_category_99()).as_ptr() as *const std_error_category),
                    ),
                );
                __p
            },
            "system_error",
            [
                ("St12system_error", |__p| Box::new(__p)),
                ("St13runtime_error", |__p| {
                    Box::new((base_ptr!(__p, __base) as *mut std_runtime_error))
                }),
                ("St9exception", |__p| {
                    Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                }),
            ],
        );
    }
}
pub unsafe fn __cpp2rust_system_time_105(
    time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> ::libc::timespec {
    let time = (time.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ );
    let left: std_chrono_duration_long__std_ratio_1__1000000000__ = {
        temporary!(__tmp_56: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
        temporary!(__tmp_55: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_55 = ({
                    let _a: *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = time ;
                    temporary!(__tmp_56 = std_chrono_steady_clock::now());
                    operator_sub_39(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_56))
                })
            );
            duration_cast_32(LvalueRef::bind(&mut __tmp_55))
        })
    };
    let mut ns: std_chrono_duration_long__std_ratio_1__1000000000__ = {
        temporary!(__tmp_58: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
        temporary!(__tmp_57: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_57 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(& ( * (temporary!(__tmp_58 = std_chrono_system_clock::now ( ) ) ) ) ) , ) );
            duration_cast_32(LvalueRef::bind(&mut __tmp_57))
        })
    };
    if {
        temporary!(__tmp_59: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        libcc2rs::is_gt(
            ({
                let _a: *const std_chrono_duration_long__std_ratio_1__1000000000__ = &left;
                temporary!(__tmp_59 = std_chrono_duration_long__std_ratio_1__1000000000__::zero());
                operator_cmp_35(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_59))
            }),
        )
    } {
        std_chrono_duration_long__std_ratio_1__1000000000__::operator_add_assign(
            LvalueRef::bind(&raw mut ns),
            LvalueRef::bind(&left),
        );
    }
    let mut result: ::libc::timespec = std::mem::zeroed();
    result.tv_sec = (((std_chrono_duration_long__std_ratio_1__1000000000__::count(
        LvalueRef::bind(&raw const ns),
    )) / (1000000000_i64)) as ::libc::time_t);
    result.tv_nsec = ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
        LvalueRef::bind(&raw const ns),
    )) % (1000000000_i64));
    return result;
}pub unsafe fn __cpp2rust_deadline_106 ( time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__ >>, ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let time = (time.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__);
    return {
        temporary!(__tmp_60: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
        temporary!(__tmp_61: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_60 = std_chrono_steady_clock::now());
            temporary!(__tmp_61 = ceil_37(LvalueRef::bind(time),));
            operator_add_38(
                LvalueRef::bind(&mut __tmp_60),
                LvalueRef::bind(&mut __tmp_61),
            )
        })
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_defer_lock_t {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_try_to_lock_t {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_adopt_lock_t {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_mutex {
    mutex_: ::libc::pthread_mutex_t,
}
impl std_mutex {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).mutex_).write(std::mem::zeroed());
    }
    pub unsafe fn lock(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_mutex);
        __cpp2rust_check_thread_104(libc::pthread_mutex_lock(
            (&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t),
        ));
    }
    pub unsafe fn try_lock(this: LvalueRef<Self>) -> bool {
        let this = (this.as_ptr() as *mut std_mutex);
        return ((libc::pthread_mutex_trylock(
            (&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t),
        )) == (0));
    }
    pub unsafe fn unlock(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_mutex);
        libc::pthread_mutex_unlock((&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t));
    }
    pub unsafe fn native_handle(this: LvalueRef<Self>) -> *mut ::libc::pthread_mutex_t {
        let this = (this.as_ptr() as *mut std_mutex);
        return (&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t);
    }
}
impl Destructible for std_mutex {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_mutex);
        libc::pthread_mutex_destroy((&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_lock_guard_std_mutex_ {
    mutex_: *mut std_mutex,
}
impl std_lock_guard_std_mutex_ {
    pub unsafe fn constructor_1(this: *mut Self, mutex: LvalueRef<std_mutex>) {
        let mutex = (mutex.as_ptr() as *mut std_mutex);
        (&raw mut (*this).mutex_).write(mutex);
        std_mutex::lock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
    }
}
impl Destructible for std_lock_guard_std_mutex_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_lock_guard_std_mutex_);
        std_mutex::unlock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_lock_std_mutex_ {
    mutex_: *mut std_mutex,
    owns_: bool,
}
impl std_unique_lock_std_mutex_ {
    pub unsafe fn constructor_2(this: *mut Self, mutex: LvalueRef<std_mutex>) {
        let mutex = (mutex.as_ptr() as *mut std_mutex);
        (&raw mut (*this).mutex_).write((mutex));
        (&raw mut (*this).owns_).write(false);
        std_unique_lock_std_mutex_::lock(LvalueRef::bind(this));
    }
    pub unsafe fn lock(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_lock_std_mutex_);
        std_unique_lock_std_mutex_::check(LvalueRef::bind((this).cast_const()));
        std_mutex::lock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
        (*this).owns_ = true;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut std_mutex {
        let this = (this.as_ptr() as *mut std_unique_lock_std_mutex_);
        let mut mutex: *mut std_mutex = (*this).mutex_;
        (*this).mutex_ = std::ptr::null_mut();
        (*this).owns_ = false;
        return mutex;
    }
    pub unsafe fn mutex(this: LvalueRef<Const<Self>>) -> *mut std_mutex {
        let this = (this.as_ptr() as *const std_unique_lock_std_mutex_);
        return (*this).mutex_;
    }
    unsafe fn check(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std_unique_lock_std_mutex_);
        if ((*this).mutex_).is_null() {
            __cpp2rust_check_thread_104(libc::EPERM);
        }
        if (*this).owns_ {
            __cpp2rust_check_thread_104(libc::EDEADLK);
        }
    }
}
impl Destructible for std_unique_lock_std_mutex_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_unique_lock_std_mutex_);
        if (*this).owns_ {
            std_mutex::unlock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_lock_std_shared_mutex_ {
    mutex_: *mut std_shared_mutex,
    owns_: bool,
}
impl std_unique_lock_std_shared_mutex_ {
    pub unsafe fn constructor_2(this: *mut Self, mutex: LvalueRef<std_shared_mutex>) {
        let mutex = (mutex.as_ptr() as *mut std_shared_mutex);
        (&raw mut (*this).mutex_).write((mutex));
        (&raw mut (*this).owns_).write(false);
        std_unique_lock_std_shared_mutex_::lock(LvalueRef::bind(this));
    }
    pub unsafe fn lock(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_lock_std_shared_mutex_);
        std_unique_lock_std_shared_mutex_::check(LvalueRef::bind((this).cast_const()));
        std_shared_mutex::lock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
        (*this).owns_ = true;
    }
    unsafe fn check(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std_unique_lock_std_shared_mutex_);
        if ((*this).mutex_).is_null() {
            __cpp2rust_check_thread_104(libc::EPERM);
        }
        if (*this).owns_ {
            __cpp2rust_check_thread_104(libc::EDEADLK);
        }
    }
}
impl Destructible for std_unique_lock_std_shared_mutex_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_unique_lock_std_shared_mutex_);
        if (*this).owns_ {
            std_shared_mutex::unlock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_scoped_lock_std_mutex_ {
    mutex_: *mut std_mutex,
}
impl std_scoped_lock_std_mutex_ {
    pub unsafe fn constructor_1(this: *mut Self, mutex: LvalueRef<std_mutex>) {
        let mutex = (mutex.as_ptr() as *mut std_mutex);
        (&raw mut (*this).mutex_).write(mutex);
        std_mutex::lock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
    }
}
impl Destructible for std_scoped_lock_std_mutex_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_scoped_lock_std_mutex_);
        std_mutex::unlock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
    }
}
pub unsafe fn call_once_107(flag: LvalueRef<std_once_flag>, f: RvalueRef<FnPtr<fn()>>) {
    let flag = (flag.as_ptr() as *mut std_once_flag);
    let f = (f.as_ptr() as *mut FnPtr<fn()>);
    if std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load(
        LvalueRef::bind(&raw const (*flag).done_.__base),
        (*libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_22)),
    ) {
        return;
    }
    object!(
        lock,
        std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*flag).mutex_))
    );
    if !(std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load(
        LvalueRef::bind(&raw const (*flag).done_.__base),
        (*libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_22)),
    )) {
        __invoke_16(RvalueRef::bind(f));
        std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::store(
            LvalueRef::bind(&raw mut (*flag).done_.__base),
            true,
            (*libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_22)),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct std_once_flag {
    mutex_: std_mutex,
    done_: std_atomic_bool_,
}
impl std_once_flag {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_mutex::constructor_1(&raw mut (*this).mutex_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).mutex_));
            }
        });
        std_atomic_bool_::constructor_2(&raw mut (*this).done_, false);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_std___cpp2rust_thread_main_ {
    __empty: u8,
}
impl std_default_delete_std___cpp2rust_thread_main_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut p: *mut std___cpp2rust_thread_main,
    ) {
        let this = (this.as_ptr() as *const std_default_delete_std___cpp2rust_thread_main_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<std___cpp2rust_thread_main>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_thread_main);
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_std___cpp2rust_task_int__ {
    __empty: u8,
}
impl std_default_delete_std___cpp2rust_task_int__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut p: *mut std___cpp2rust_task_int_,
    ) {
        let this = (this.as_ptr() as *const std_default_delete_std___cpp2rust_task_int__);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<std___cpp2rust_task_int_>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_task_int_);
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    __empty: u8,
}
impl std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn operator_call ( this: LvalueRef<Const<Self>> , mut p : *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { let this = (this.as_ptr() as *const std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); const _: () = assert!(true, "!is_void<T>::value"); ;
;
const _: () = assert!(( ( ::std::mem::size_of::<std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___>() ) > ( 0_usize ) ) , "sizeof(T) > 0"); ;
;
{ let __p = p ; if !__p.is_null() { let __p = (__p as *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ ); let __f = (*__p).__vptr.get().__delete; __f(__p); } } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    __empty: u8,
}
impl std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Vec<libc::c_char>>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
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
pub struct std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_
{
    pub pointer_: *mut std___cpp2rust_thread_main,
}
impl std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ { pub unsafe fn constructor_2(this: *mut Self, mut p: *mut std___cpp2rust_thread_main , ) { (&raw mut (*this).pointer_).write(p ); } pub unsafe fn __destroy ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_thread_main , ) { let this = (this.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ ); let mut deleter : std_default_delete_std___cpp2rust_thread_main_ = <std_default_delete_std___cpp2rust_thread_main_ >::default() ;
;
;
std_default_delete_std___cpp2rust_thread_main_ :: operator_call ( LvalueRef::bind(&raw const deleter ) , p , ) ;
} }
impl std___unique_ptr_data_std___cpp2rust_task_int__ptr__std_default_delete_std___cpp2rust_task_int____true_ { pub unsafe fn constructor_4_1(this: *mut Self, mut p: *mut std___cpp2rust_task_int_ , _a1: LvalueRef<std___unique_ptr_data_std___cpp2rust_task_int__ptr__std_default_delete_std___cpp2rust_task_int____true_ >, mut _a2: TrueType , ) { let _a1 = (_a1.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_task_int__ptr__std_default_delete_std___cpp2rust_task_int____true_ ); (&raw mut (*this).pointer_).write(p ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_std___cpp2rust_task_int__ptr__std_default_delete_std___cpp2rust_task_int____true_
{
    pub pointer_: *mut std___cpp2rust_task_int_,
}
impl std___unique_ptr_data_std___cpp2rust_task_int__ptr__std_default_delete_std___cpp2rust_task_int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut p: *mut std___cpp2rust_task_int_ , ) { (&raw mut (*this).pointer_).write(p ); } pub unsafe fn __destroy ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_task_int_ , ) { let this = (this.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_task_int__ptr__std_default_delete_std___cpp2rust_task_int____true_ ); let mut deleter : std_default_delete_std___cpp2rust_task_int__ = <std_default_delete_std___cpp2rust_task_int__ >::default() ;
;
;
std_default_delete_std___cpp2rust_task_int__ :: operator_call ( LvalueRef::bind(&raw const deleter ) , p , ) ;
} }
impl Default for std___unique_ptr_data_std___cpp2rust_task_int__ptr__std_default_delete_std___cpp2rust_task_int____true_ { fn default() -> Self { unsafe { std___unique_ptr_data_std___cpp2rust_task_int__ptr__std_default_delete_std___cpp2rust_task_int____true_ { pointer_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub pointer_: *mut i32,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        let mut old: *mut i32 = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___unique_ptr_data_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { pub unsafe fn constructor_4_1(this: *mut Self, mut p: *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ , _a1: LvalueRef<std___unique_ptr_data_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >, mut _a2: TrueType , ) { let _a1 = (_a1.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); (&raw mut (*this).pointer_).write(p ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { pub pointer_ : *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ , }
impl std___unique_ptr_data_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut p: *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { (&raw mut (*this).pointer_).write(p ); } pub unsafe fn __destroy ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { let this = (this.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); let mut deleter : std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ = <std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() ;
;
;
std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_call ( LvalueRef::bind(&raw const deleter ) , p , ) ;
} }
impl Default for std___unique_ptr_data_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { fn default() -> Self { unsafe { std___unique_ptr_data_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { pointer_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_
{
    pub pointer_: *mut Vec<libc::c_char>,
}
impl std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn __destroy ( this: LvalueRef<Self> , mut p : *mut Vec<libc::c_char> , ) { let this = (this.as_ptr() as *mut std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let mut deleter : std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char___ = <std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ;
;
;
std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const deleter ) , p , ) ;
} pub unsafe fn __reset ( this: LvalueRef<Self> , mut p : *mut Vec<libc::c_char> , ) { let this = (this.as_ptr() as *mut std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let mut old : *mut Vec<libc::c_char> = ( * this ) . pointer_ ;
;
;
( * this ) . pointer_ = p ;
if ! ( ( old ).is_null() ) { std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__destroy ( LvalueRef::bind(this ) , old , ) ;
} } }
impl Default for std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { fn default() -> Self { unsafe { std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { pointer_ : std::ptr::null_mut() , } } } }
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
        let this = (this.as_ptr() as *const std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ );
        return (*this).data_.pointer_;
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_thread_main {
        let this = (this.as_ptr() as *const std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ );
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut std___cpp2rust_thread_main {
        let this = (this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ );
        let mut p: *mut std___cpp2rust_thread_main = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ );
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut std___cpp2rust_thread_main = (*this).data_.pointer_;
                std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___ {
    pub unsafe fn constructor_1_1(this: *mut Self) {
        (&raw mut (*this).data_).write(<std___unique_ptr_data_std___cpp2rust_task_int__ptr__std_default_delete_std___cpp2rust_task_int____true_ >::default() );
    }
}
impl std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___ {
    pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut std___cpp2rust_task_int_) {
        std___unique_ptr_data_std___cpp2rust_task_int__ptr__std_default_delete_std___cpp2rust_task_int____true_::constructor_2(&raw mut (*this).data_, p ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___ { data_ : std___unique_ptr_data_std___cpp2rust_task_int__ptr__std_default_delete_std___cpp2rust_task_int____true_ , }
impl std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<
            std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___,
        >,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___ );
        std___unique_ptr_data_std___cpp2rust_task_int__ptr__std_default_delete_std___cpp2rust_task_int____true_::constructor_4_1(&raw mut (*this).data_, std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___::release ( LvalueRef::bind(&raw mut ( * other ) ) , ) , LvalueRef::bind(& mut ( * other ) . data_ ), TrueType ) ;
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_task_int_ {
        let this = (this.as_ptr() as *const std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___ );
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut std___cpp2rust_task_int_ {
        let this = (this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___ );
        let mut p: *mut std___cpp2rust_task_int_ = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible
    for std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___ );
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut std___cpp2rust_task_int_ = (*this).data_.pointer_;
                std___unique_ptr_data_std___cpp2rust_task_int__ptr__std_default_delete_std___cpp2rust_task_int____true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_1_1(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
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
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn reset(this: LvalueRef<Self>, mut p: *mut i32) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
            LvalueRef::bind(&raw mut (*this).data_),
            p,
        );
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
impl std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub unsafe fn constructor_1_1(this: *mut Self, ) { (&raw mut (*this).data_).write(<std___unique_ptr_data_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >::default() ); } }
impl std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { std___unique_ptr_data_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::constructor_2(&raw mut (*this).data_, p ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { data_ : std___unique_ptr_data_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ , }
impl std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub unsafe fn constructor_6(this: *mut Self, other: RvalueRef<std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let other = (other.as_ptr() as *mut std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); std___unique_ptr_data_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::constructor_4_1(&raw mut (*this).data_, std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____::release ( LvalueRef::bind(&raw mut ( * other ) ) , ) , LvalueRef::bind(& mut ( * other ) . data_ ), TrueType ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this = (this.as_ptr() as *const std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); return ( * this ) . data_ . pointer_ ;
} pub unsafe fn release ( this: LvalueRef<Self> , ) -> *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this = (this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); let mut p : *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ( * this ) . data_ . pointer_ ;
;
;
( * this ) . data_ . pointer_ = std::ptr::null_mut() ;
return p ;
} }
impl Destructible for std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); if ! ( ( ( * this ) . data_ . pointer_ ).is_null() ) { ( { let _p: *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___  = ( * this ) . data_ . pointer_ ; std___unique_ptr_data_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , ) } ) ;
} ( * this ) . data_ . pointer_ = std::ptr::null_mut() ;
} }
impl std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_1_1(this: *mut Self, ) { (&raw mut (*this).data_).write(<std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >::default() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ { data_ : std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , }
impl std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *const std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return LvalueRef ::bind ( & mut ( * ( * this ) . data_ . pointer_ ) ) ;
} pub unsafe fn reset ( this: LvalueRef<Self> , mut p : *mut Vec<libc::c_char> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__reset ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , p , ) ;
} }
impl Destructible for std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ! ( ( ( * this ) . data_ . pointer_ ).is_null() ) { ( { let _p: *mut Vec<libc::c_char>  = ( * this ) . data_ . pointer_ ; std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , ) } ) ;
} ( * this ) . data_ . pointer_ = std::ptr::null_mut() ;
} }
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut std___cpp2rust_future_state_int_) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_std___cpp2rust_future_state_int__::__new_block_40_class_std___cpp2rust_future_state_int_ ( p , FalseType , ) );
        std_shared_ptr_std___cpp2rust_future_state_int__::__share_this_44_class_std___cpp2rust_future_state_int_ ( LvalueRef::bind(this ) , p , ) ;
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub unsafe fn constructor_3_2(
        this: *mut Self,
        mut p: *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___,
    ) {
        (&raw mut (*this).pointer_)
            .write((base_ptr!(p, __base) as *mut std___cpp2rust_future_state_int_));
        (&raw mut (*this).block_).write(std_shared_ptr_std___cpp2rust_future_state_int__::__new_block_40_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43____ ( p , FalseType , ) );
        std_shared_ptr_std___cpp2rust_future_state_int__::__share_this_44_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43____ ( LvalueRef::bind(this ) , p , ) ;
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub unsafe fn constructor_3_3(
        this: *mut Self,
        mut p: *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___,
    ) {
        (&raw mut (*this).pointer_)
            .write((base_ptr!(p, __base) as *mut std___cpp2rust_future_state_int_));
        (&raw mut (*this).block_).write(std_shared_ptr_std___cpp2rust_future_state_int__::__new_block_40_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43____ ( p , FalseType , ) );
        std_shared_ptr_std___cpp2rust_future_state_int__::__share_this_44_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43____ ( LvalueRef::bind(this ) , p , ) ;
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub unsafe fn constructor_3_4(
        this: *mut Self,
        mut p: *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___,
    ) {
        (&raw mut (*this).pointer_)
            .write((base_ptr!(p, __base) as *mut std___cpp2rust_future_state_int_));
        (&raw mut (*this).block_).write(std_shared_ptr_std___cpp2rust_future_state_int__::__new_block_40_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46____ ( p , FalseType , ) );
        std_shared_ptr_std___cpp2rust_future_state_int__::__share_this_44_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46____ ( LvalueRef::bind(this ) , p , ) ;
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub unsafe fn constructor_3_5(
        this: *mut Self,
        mut p: *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___,
    ) {
        (&raw mut (*this).pointer_)
            .write((base_ptr!(p, __base) as *mut std___cpp2rust_future_state_int_));
        (&raw mut (*this).block_).write(std_shared_ptr_std___cpp2rust_future_state_int__::__new_block_40_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46____ ( p , FalseType , ) );
        std_shared_ptr_std___cpp2rust_future_state_int__::__share_this_44_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46____ ( LvalueRef::bind(this ) , p , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_std___cpp2rust_future_state_int__ {
    pointer_: *mut std___cpp2rust_future_state_int_,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int__>>,
    ) {
        let other = (other.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int__);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_12(
        this: *mut Self,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) {
        let other = (other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__);
        let other = (other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__);
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std___cpp2rust_future_state_int_> {
        let this = (this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int__);
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    pub unsafe fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_future_state_int_ {
        let this = (this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int__);
        return (*this).pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int__);
        return !(((*this).pointer_).is_null());
    }
    pub unsafe fn reset_26_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43_____void(
        this: LvalueRef<Self>,
        mut p : *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__);
        {
            temporary!(__tmp_62: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_62,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_3_2(
                            &raw mut __tmp_62,
                            p
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
    }
    pub unsafe fn reset_26_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43_____void(
        this: LvalueRef<Self>,
        mut p : *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__);
        {
            temporary!(__tmp_63: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_63,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_3_3(
                            &raw mut __tmp_63,
                            p
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
    }
    pub unsafe fn reset_26_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46_____void(
        this: LvalueRef<Self>,
        mut p : *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__);
        {
            temporary!(__tmp_64: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_64,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_3_4(
                            &raw mut __tmp_64,
                            p
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
    }
    pub unsafe fn reset_26_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46_____void(
        this: LvalueRef<Self>,
        mut p : *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__);
        {
            temporary!(__tmp_65: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_65,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_3_5(
                            &raw mut __tmp_65,
                            p
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
    }
    unsafe fn __new_block_40_class_std___cpp2rust_future_state_int_(
        mut p: *mut std___cpp2rust_future_state_int_,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<std___cpp2rust_future_state_int_>()) > (0_usize)),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(
                (base_ptr!(
                    {
                        let __p: *mut std___pointer_block_std___cpp2rust_future_state_int__ =
                            Box::leak(Box::new(
                                <std___pointer_block_std___cpp2rust_future_state_int__>::zero_init(
                                ),
                            ));
                        std___pointer_block_std___cpp2rust_future_state_int__::constructor_1(
                            __p, p,
                        );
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
                        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_future_base);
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
    unsafe fn __new_block_40_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43____(
        mut p : *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(( ( ::std::mem::size_of::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>() ) > ( 0_usize ) ) , "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(
                (base_ptr!(
                    {
                        let __p: *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____  = Box::leak(Box::new(<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ >::zero_init()));
                        std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____::constructor_1(__p, p ) ;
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
                        let __p =
                            (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base);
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
    unsafe fn __new_block_40_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43____(
        mut p : *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(( ( ::std::mem::size_of::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>() ) > ( 0_usize ) ) , "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(
                (base_ptr!(
                    {
                        let __p: *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____  = Box::leak(Box::new(<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ >::zero_init()));
                        std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____::constructor_1(__p, p ) ;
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
                        let __p =
                            (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base);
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
    unsafe fn __new_block_40_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46____(
        mut p : *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(( ( ::std::mem::size_of::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>() ) > ( 0_usize ) ) , "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(
                (base_ptr!(
                    {
                        let __p: *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____  = Box::leak(Box::new(<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ >::zero_init()));
                        std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____::constructor_1(__p, p ) ;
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
                        let __p =
                            (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base);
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
    unsafe fn __new_block_40_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46____(
        mut p : *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(( ( ::std::mem::size_of::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>() ) > ( 0_usize ) ) , "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(
                (base_ptr!(
                    {
                        let __p: *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____  = Box::leak(Box::new(<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ >::zero_init()));
                        std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____::constructor_1(__p, p ) ;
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
                        let __p =
                            (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base);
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
    unsafe fn __share_43_class_std___cpp2rust_future_state_int__struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut std___cpp2rust_future_state_int_,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__);
    }
    unsafe fn __share_43_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43_____struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0 : *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__);
    }
    unsafe fn __share_43_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43_____struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0 : *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__);
    }
    unsafe fn __share_43_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46_____struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0 : *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__);
    }
    unsafe fn __share_43_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46_____struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0 : *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__);
    }
    unsafe fn __share_this_44_class_std___cpp2rust_future_state_int_(
        this: LvalueRef<Self>,
        mut p: *mut std___cpp2rust_future_state_int_,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__);
        std_shared_ptr_std___cpp2rust_future_state_int__::__share_43_class_std___cpp2rust_future_state_int__struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
    unsafe fn __share_this_44_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43____(
        this: LvalueRef<Self>,
        mut p : *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__);
        std_shared_ptr_std___cpp2rust_future_state_int__::__share_43_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43_____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
    unsafe fn __share_this_44_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43____(
        this: LvalueRef<Self>,
        mut p : *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__);
        std_shared_ptr_std___cpp2rust_future_state_int__::__share_43_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43_____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
    unsafe fn __share_this_44_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46____(
        this: LvalueRef<Self>,
        mut p : *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__);
        std_shared_ptr_std___cpp2rust_future_state_int__::__share_43_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46_____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
    unsafe fn __share_this_44_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46____(
        this: LvalueRef<Self>,
        mut p : *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__);
        std_shared_ptr_std___cpp2rust_future_state_int__::__share_43_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46_____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_std___cpp2rust_future_state_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__);
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_std___cpp2rust_future_state_int__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int__>>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__> {
        let this = (this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__);
        let other = (other.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int__);
        {
            temporary!(__tmp_66: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_66,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_10(
                            &raw mut __tmp_66,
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
impl MoveAssignable for std_shared_ptr_std___cpp2rust_future_state_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__> {
        let this = (this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__);
        let other = (other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__);
        {
            temporary!(__tmp_67: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_67,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
                            &raw mut __tmp_67,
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
impl Default for std_shared_ptr_std___cpp2rust_future_state_int__ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_std___cpp2rust_future_state_int__ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { (&raw mut (*this).pointer_).write(p ); (&raw mut (*this).block_).write(std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_block_40_class_std___cpp2rust_future_state_class_std_basic_string_char___ ( p , FalseType , ) ); std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::__share_this_44_class_std___cpp2rust_future_state_class_std_basic_string_char___ ( LvalueRef::bind(this ) , p , ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pointer_ : *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ , block_ : *mut std___control_block , }
impl std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) { let other = (other.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); (&raw mut (*this).pointer_).write(( * other ) . pointer_ ); (&raw mut (*this).block_).write(( * other ) . block_ ); std___control_block::acquire ( ( * this ) . block_ , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let other = (other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); (&raw mut (*this).pointer_).write(( * other ) . pointer_ ); (&raw mut (*this).block_).write(( * other ) . block_ ); ( * other ) . pointer_ = std::ptr::null_mut() ;
( * other ) . block_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = (this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); swap((& mut ( * this ) . pointer_ ).bind_lvalue(), (& mut ( * other ) . pointer_ ).bind_lvalue()) ;
swap((& mut ( * this ) . block_ ).bind_lvalue(), (& mut ( * other ) . block_ ).bind_lvalue()) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = (this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return LvalueRef ::bind ( & mut ( * ( * this ) . pointer_ ) ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this = (this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return ( * this ) . pointer_ ;
} pub unsafe fn to_bool ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return ! ( ( ( * this ) . pointer_ ).is_null() ) ;
} unsafe fn __new_block_40_class_std___cpp2rust_future_state_class_std_basic_string_char___ ( mut p : *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ , mut _a1 : FalseType , ) -> *mut std___control_block { const _: () = assert!(true, "!is_void<U>::value"); ;
;
const _: () = assert!(( ( ::std::mem::size_of::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>() ) > ( 0_usize ) ) , "sizeof(U) > 0"); ;
;
match ::libcc2rs::catch::<*mut std___control_block >(&["...", ], || unsafe { return ::libcc2rs::Flow::Return ( (base_ptr!({ let __p: *mut std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  = Box::leak(Box::new(<std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >::zero_init())); std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1(__p, p ) ;
__p } , __base) as *mut std___control_block ) ) ;
; ::libcc2rs::Flow::Next }) { Ok(::libcc2rs::Flow::Next) => {} Ok(::libcc2rs::Flow::Return(__value)) => { return __value ;
} Err(__caught) => { { { let __p = p ; if !__p.is_null() { let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_future_base ); let __f = (*__p).__vptr.get().__delete; __f(__p); } } ;
::libcc2rs::rethrow() ;
} } _ => unreachable!(), } ;
panic!("ub: non-void function does not return a value") } unsafe fn __share_43_class_std___cpp2rust_future_state_class_std_basic_string_char____struct_std_integral_constant__Bool__false_ ( this: LvalueRef<Self> , mut _a0 : *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ , mut _a1 : FalseType , mut _a2 : i64 , ) { let this = (this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); } unsafe fn __share_this_44_class_std___cpp2rust_future_state_class_std_basic_string_char___ ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { let this = (this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::__share_43_class_std___cpp2rust_future_state_class_std_basic_string_char____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
} }
impl Destructible for std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); std___control_block::release ( ( * this ) . block_ , ) ;
} }
impl CopyAssignable for std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = (this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); { temporary!(__tmp_68: std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ = ZeroInitialization::zero_init());std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::swap ( LvalueRef::bind(&mut ( * (temporary!(__tmp_68, std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_10(&raw mut __tmp_68, LvalueRef::bind(other )) ) ) ) ) , LvalueRef ::bind ( & mut ( * this ) ) , ) } ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = (this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); { temporary!(__tmp_69: std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ = ZeroInitialization::zero_init());std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::swap ( LvalueRef::bind(&mut ( * (temporary!(__tmp_69, std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_12(&raw mut __tmp_69, RvalueRef::bind(other )) ) ) ) ) , LvalueRef ::bind ( & mut ( * this ) ) , ) } ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Default for std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn default() -> Self { unsafe { std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pointer_ : std::ptr::null_mut() , block_ : std::ptr::null_mut() , } } } }
impl std_shared_ptr_std_packaged_task_int_____ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut std_packaged_task_int____) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_std_packaged_task_int_____::__new_block_40_class_std_packaged_task_int__void__ ( p , FalseType , ) );
        std_shared_ptr_std_packaged_task_int_____::__share_this_44_class_std_packaged_task_int__void__ ( LvalueRef::bind(this ) , p , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_std_packaged_task_int_____ {
    pointer_: *mut std_packaged_task_int____,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std_packaged_task_int_____ {
    pub unsafe fn constructor_10(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_std_packaged_task_int_____>>,
    ) {
        let other = (other.as_ptr() as *const std_shared_ptr_std_packaged_task_int_____);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_12(
        this: *mut Self,
        other: RvalueRef<std_shared_ptr_std_packaged_task_int_____>,
    ) {
        let other = (other.as_ptr() as *mut std_shared_ptr_std_packaged_task_int_____);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std_packaged_task_int____> {
        let this = (this.as_ptr() as *const std_shared_ptr_std_packaged_task_int_____);
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut std_packaged_task_int____ {
        let this = (this.as_ptr() as *const std_shared_ptr_std_packaged_task_int_____);
        return (*this).pointer_;
    }
    unsafe fn __new_block_40_class_std_packaged_task_int__void__(
        mut p: *mut std_packaged_task_int____,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<std_packaged_task_int____>()) > (0_usize)),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(
                (base_ptr!(
                    {
                        let __p: *mut std___pointer_block_std_packaged_task_int_____ = Box::leak(
                            Box::new(<std___pointer_block_std_packaged_task_int_____>::zero_init()),
                        );
                        std___pointer_block_std_packaged_task_int_____::constructor_1(__p, p);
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
    unsafe fn __share_43_class_std_packaged_task_int__void___struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut std_packaged_task_int____,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_packaged_task_int_____);
    }
    unsafe fn __share_this_44_class_std_packaged_task_int__void__(
        this: LvalueRef<Self>,
        mut p: *mut std_packaged_task_int____,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_packaged_task_int_____);
        std_shared_ptr_std_packaged_task_int_____::__share_43_class_std_packaged_task_int__void___struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_std_packaged_task_int_____ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_packaged_task_int_____);
        std___control_block::release((*this).block_);
    }
}
impl std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ , ) { (&raw mut (*this).pointer_).write(p ); (&raw mut (*this).block_).write(std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::__new_block_40_class_std_packaged_task_class_std_basic_string_char___void__ ( p , FalseType , ) ); std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::__share_this_44_class_std_packaged_task_class_std_basic_string_char___void__ ( LvalueRef::bind(this ) , p , ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { pointer_ : *mut std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ , block_ : *mut std___control_block , }
impl std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ >>, ) { let other = (other.as_ptr() as *const std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ); (&raw mut (*this).pointer_).write(( * other ) . pointer_ ); (&raw mut (*this).block_).write(( * other ) . block_ ); std___control_block::acquire ( ( * this ) . block_ , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ >, ) { let other = (other.as_ptr() as *mut std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ); (&raw mut (*this).pointer_).write(( * other ) . pointer_ ); (&raw mut (*this).block_).write(( * other ) . block_ ); ( * other ) . pointer_ = std::ptr::null_mut() ;
( * other ) . block_ = std::ptr::null_mut() ;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ > { let this = (this.as_ptr() as *const std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ); return LvalueRef ::bind ( & mut ( * ( * this ) . pointer_ ) ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ { let this = (this.as_ptr() as *const std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ); return ( * this ) . pointer_ ;
} unsafe fn __new_block_40_class_std_packaged_task_class_std_basic_string_char___void__ ( mut p : *mut std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ , mut _a1 : FalseType , ) -> *mut std___control_block { const _: () = assert!(true, "!is_void<U>::value"); ;
;
const _: () = assert!(( ( ::std::mem::size_of::<std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______>() ) > ( 0_usize ) ) , "sizeof(U) > 0"); ;
;
match ::libcc2rs::catch::<*mut std___control_block >(&["...", ], || unsafe { return ::libcc2rs::Flow::Return ( (base_ptr!({ let __p: *mut std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______  = Box::leak(Box::new(<std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ >::zero_init())); std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::constructor_1(__p, p ) ;
__p } , __base) as *mut std___control_block ) ) ;
; ::libcc2rs::Flow::Next }) { Ok(::libcc2rs::Flow::Next) => {} Ok(::libcc2rs::Flow::Return(__value)) => { return __value ;
} Err(__caught) => { { { let __p = p ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
::libcc2rs::rethrow() ;
} } _ => unreachable!(), } ;
panic!("ub: non-void function does not return a value") } unsafe fn __share_43_class_std_packaged_task_class_std_basic_string_char___void___struct_std_integral_constant__Bool__false_ ( this: LvalueRef<Self> , mut _a0 : *mut std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ , mut _a1 : FalseType , mut _a2 : i64 , ) { let this = (this.as_ptr() as *mut std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ); } unsafe fn __share_this_44_class_std_packaged_task_class_std_basic_string_char___void__ ( this: LvalueRef<Self> , mut p : *mut std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ , ) { let this = (this.as_ptr() as *mut std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ); std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::__share_43_class_std_packaged_task_class_std_basic_string_char___void___struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
} }
impl Destructible for std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ); std___control_block::release ( ( * this ) . block_ , ) ;
} }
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
pub struct std___pointer_block_std___cpp2rust_future_state_int__ {
    pub __base: std___control_block,
    pointer_: *mut std___cpp2rust_future_state_int_,
}
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std___cpp2rust_future_state_int__>(
            c"St15__pointer_blockISt23__cpp2rust_future_stateIiEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___pointer_block_std___cpp2rust_future_state_int__,
                __base
            ) as *mut std___pointer_block_std___cpp2rust_future_state_int__);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_future_state_int__>()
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
                std___pointer_block_std___cpp2rust_future_state_int__,
                __base
            ) as *mut std___pointer_block_std___cpp2rust_future_state_int__);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___pointer_block_std___cpp2rust_future_state_int__,
                __base
            ) as *mut std___pointer_block_std___cpp2rust_future_state_int__);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_std___cpp2rust_future_state_int__::dispose(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *mut std___control_block),
                    std___pointer_block_std___cpp2rust_future_state_int__,
                    __base
                ) as *mut std___pointer_block_std___cpp2rust_future_state_int__),
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(
        this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_int__>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_int__),
                __base
            ) as *mut std___control_block),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_std___cpp2rust_future_state_int__ {
    unsafe fn upcast(
        __p: *mut std___pointer_block_std___cpp2rust_future_state_int__,
    ) -> *mut std___control_block {
        (base_ptr!(__p, __base) as *mut std___control_block)
    }
}
impl Downcast<std___pointer_block_std___cpp2rust_future_state_int__> for std___control_block {
    unsafe fn downcast(
        __p: *mut std___control_block,
    ) -> *mut std___pointer_block_std___cpp2rust_future_state_int__ {
        (derived_ptr!(
            __p,
            std___pointer_block_std___cpp2rust_future_state_int__,
            __base
        ) as *mut std___pointer_block_std___cpp2rust_future_state_int__)
    }
}
impl Polymorphic for std___pointer_block_std___cpp2rust_future_state_int__ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___pointer_block_std___cpp2rust_future_state_int__,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_std___cpp2rust_future_state_int__) {
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_int__>,
    ) {
        let __p = (this.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_int__);
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std___cpp2rust_future_state_int_) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_int__);
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_future_base);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_future_state_int__>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___pointer_block_std___cpp2rust_future_state_int__);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___pointer_block_std___cpp2rust_future_state_int__>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_int__);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int__::__VTABLE_0,
        ));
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
pub struct std___pointer_block_std_packaged_task_int_____ {
    pub __base: std___control_block,
    pointer_: *mut std_packaged_task_int____,
}
impl std___pointer_block_std_packaged_task_int_____ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std_packaged_task_int_____>(
            c"St15__pointer_blockISt13packaged_taskIFivEEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___pointer_block_std_packaged_task_int_____,
                __base
            ) as *mut std___pointer_block_std_packaged_task_int_____);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_std_packaged_task_int_____>()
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
                std___pointer_block_std_packaged_task_int_____,
                __base
            ) as *mut std___pointer_block_std_packaged_task_int_____);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___pointer_block_std_packaged_task_int_____,
                __base
            ) as *mut std___pointer_block_std_packaged_task_int_____);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_std_packaged_task_int_____::dispose(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *mut std___control_block),
                    std___pointer_block_std_packaged_task_int_____,
                    __base
                ) as *mut std___pointer_block_std_packaged_task_int_____),
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_std_packaged_task_int_____>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *mut std___pointer_block_std_packaged_task_int_____),
                __base
            ) as *mut std___control_block),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_std_packaged_task_int_____ {
    unsafe fn upcast(
        __p: *mut std___pointer_block_std_packaged_task_int_____,
    ) -> *mut std___control_block {
        (base_ptr!(__p, __base) as *mut std___control_block)
    }
}
impl Downcast<std___pointer_block_std_packaged_task_int_____> for std___control_block {
    unsafe fn downcast(
        __p: *mut std___control_block,
    ) -> *mut std___pointer_block_std_packaged_task_int_____ {
        (derived_ptr!(__p, std___pointer_block_std_packaged_task_int_____, __base)
            as *mut std___pointer_block_std_packaged_task_int_____)
    }
}
impl Polymorphic for std___pointer_block_std_packaged_task_int_____ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___pointer_block_std_packaged_task_int_____,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___pointer_block_std_packaged_task_int_____ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_std_packaged_task_int_____) {
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_packaged_task_int_____ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_std_packaged_task_int_____>) {
        let __p = (this.as_ptr() as *mut std___pointer_block_std_packaged_task_int_____);
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_packaged_task_int_____ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std_packaged_task_int____) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_packaged_task_int_____::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___pointer_block_std_packaged_task_int_____);
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_std_packaged_task_int_____>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___pointer_block_std_packaged_task_int_____);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_packaged_task_int_____::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___pointer_block_std_packaged_task_int_____>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___pointer_block_std_packaged_task_int_____);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_packaged_task_int_____::__VTABLE_0,
        ));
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
pub struct std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub __base : std___control_block , pointer_ : *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ , }
impl std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____>(c"St15__pointer_blockISt23__cpp2rust_future_stateINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *mut std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___control_block>() { return (base_ptr!(__p, __base) as *mut std___control_block ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *mut std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *mut std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, | unsafe { std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::dispose(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___control_block ), std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *mut std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ )), ) },deleter: |__this, __a0,| unsafe { std___control_block::deleter(LvalueRef::bind((__this.as_ptr() as *mut std___control_block )), __a0,) },}; pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____>, ) { std___control_block::dispose_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ ), __base) as *mut std___control_block )), ) } }
impl Upcast<std___control_block> for std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn upcast(__p: *mut std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ ) -> *mut std___control_block  { (base_ptr!(__p, __base) as *mut std___control_block ) } }
impl Downcast<std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____> for std___control_block { unsafe fn downcast(__p: *mut std___control_block ) -> *mut std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  { (derived_ptr!(__p, std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *mut std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ ) } }
impl Polymorphic for std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___control_block ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn delete_virtual(__p: *mut std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ ) { let __p = (base_ptr!(__p, __base) as *mut std___control_block ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____>) { let __p = (this.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let __p = (base_ptr!(__p, __base) as *mut std___control_block ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { std___control_block::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::__VTABLE_0)); (&raw mut (*this).pointer_).write(p ); } pub unsafe fn dispose ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); { let __p = ( * this ) . pointer_ ; if !__p.is_null() { let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_future_base ); let __f = (*__p).__vptr.get().__delete; __f(__p); } } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) { let _a0 = (_a0.as_ptr() as *const std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { pub __base : std___control_block , pointer_ : *mut std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ , }
impl std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______>(c"St15__pointer_blockISt13packaged_taskIFNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEvEEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______, __base) as *mut std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___control_block>() { return (base_ptr!(__p, __base) as *mut std___control_block ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______, __base) as *mut std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______, __base) as *mut std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, | unsafe { std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::dispose(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___control_block ), std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______, __base) as *mut std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ )), ) },deleter: |__this, __a0,| unsafe { std___control_block::deleter(LvalueRef::bind((__this.as_ptr() as *mut std___control_block )), __a0,) },}; pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______>, ) { std___control_block::dispose_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ), __base) as *mut std___control_block )), ) } }
impl Upcast<std___control_block> for std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { unsafe fn upcast(__p: *mut std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ) -> *mut std___control_block  { (base_ptr!(__p, __base) as *mut std___control_block ) } }
impl Downcast<std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______> for std___control_block { unsafe fn downcast(__p: *mut std___control_block ) -> *mut std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______  { (derived_ptr!(__p, std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______, __base) as *mut std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ) } }
impl Polymorphic for std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___control_block ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { unsafe fn delete_virtual(__p: *mut std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ) { let __p = (base_ptr!(__p, __base) as *mut std___control_block ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______>) { let __p = (this.as_ptr() as *mut std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ); let __p = (base_ptr!(__p, __base) as *mut std___control_block ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ , ) { std___control_block::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::__VTABLE_0)); (&raw mut (*this).pointer_).write(p ); } pub unsafe fn dispose ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ); { let __p = ( * this ) . pointer_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ >>, ) { let _a0 = (_a0.as_ptr() as *const std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ); std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ >, ) { let _a0 = (_a0.as_ptr() as *mut std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ); std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ { pub __base : std___control_block , pointer_ : *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ , }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____>(c"St15__pointer_blockISt22__cpp2rust_async_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____, __base) as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___control_block>() { return (base_ptr!(__p, __base) as *mut std___control_block ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____, __base) as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____, __base) as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, | unsafe { std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____::dispose(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___control_block ), std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____, __base) as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ )), ) },deleter: |__this, __a0,| unsafe { std___control_block::deleter(LvalueRef::bind((__this.as_ptr() as *mut std___control_block )), __a0,) },}; pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____>, ) { std___control_block::dispose_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ ), __base) as *mut std___control_block )), ) } }
impl Upcast<std___control_block> for std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ { unsafe fn upcast(__p: *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ ) -> *mut std___control_block  { (base_ptr!(__p, __base) as *mut std___control_block ) } }
impl Downcast<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____> for std___control_block { unsafe fn downcast(__p: *mut std___control_block ) -> *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____  { (derived_ptr!(__p, std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____, __base) as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ ) } }
impl Polymorphic for std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___control_block ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ { unsafe fn delete_virtual(__p: *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ ) { let __p = (base_ptr!(__p, __base) as *mut std___control_block ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ { unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____>) { let __p = (this.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ ); let __p = (base_ptr!(__p, __base) as *mut std___control_block ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ { pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ , ) { std___control_block::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____::__VTABLE_0)); (&raw mut (*this).pointer_).write(p ); } pub unsafe fn dispose ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ ); { let __p = ( * this ) . pointer_ ; if !__p.is_null() { let __p = (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base ); let __f = (*__p).__vptr.get().__delete; __f(__p); } } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ >>, ) { let _a0 = (_a0.as_ptr() as *const std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ ); std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ ); std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ { pub __base : std___control_block , pointer_ : *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ , }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____>(c"St15__pointer_blockISt25__cpp2rust_deferred_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___control_block>() { return (base_ptr!(__p, __base) as *mut std___control_block ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, | unsafe { std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____::dispose(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___control_block ), std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ )), ) },deleter: |__this, __a0,| unsafe { std___control_block::deleter(LvalueRef::bind((__this.as_ptr() as *mut std___control_block )), __a0,) },}; pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____>, ) { std___control_block::dispose_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ ), __base) as *mut std___control_block )), ) } }
impl Upcast<std___control_block> for std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ { unsafe fn upcast(__p: *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ ) -> *mut std___control_block  { (base_ptr!(__p, __base) as *mut std___control_block ) } }
impl Downcast<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____> for std___control_block { unsafe fn downcast(__p: *mut std___control_block ) -> *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____  { (derived_ptr!(__p, std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ ) } }
impl Polymorphic for std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___control_block ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ { unsafe fn delete_virtual(__p: *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ ) { let __p = (base_ptr!(__p, __base) as *mut std___control_block ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ { unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____>) { let __p = (this.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ ); let __p = (base_ptr!(__p, __base) as *mut std___control_block ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ { pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ , ) { std___control_block::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____::__VTABLE_0)); (&raw mut (*this).pointer_).write(p ); } pub unsafe fn dispose ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ ); { let __p = ( * this ) . pointer_ ; if !__p.is_null() { let __p = (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base ); let __f = (*__p).__vptr.get().__delete; __f(__p); } } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ >>, ) { let _a0 = (_a0.as_ptr() as *const std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ ); std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ ); std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ { pub __base : std___control_block , pointer_ : *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ , }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____>(c"St15__pointer_blockISt22__cpp2rust_async_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____, __base) as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___control_block>() { return (base_ptr!(__p, __base) as *mut std___control_block ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____, __base) as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____, __base) as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, | unsafe { std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____::dispose(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___control_block ), std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____, __base) as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ )), ) },deleter: |__this, __a0,| unsafe { std___control_block::deleter(LvalueRef::bind((__this.as_ptr() as *mut std___control_block )), __a0,) },}; pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____>, ) { std___control_block::dispose_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ ), __base) as *mut std___control_block )), ) } }
impl Upcast<std___control_block> for std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ { unsafe fn upcast(__p: *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ ) -> *mut std___control_block  { (base_ptr!(__p, __base) as *mut std___control_block ) } }
impl Downcast<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____> for std___control_block { unsafe fn downcast(__p: *mut std___control_block ) -> *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____  { (derived_ptr!(__p, std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____, __base) as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ ) } }
impl Polymorphic for std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___control_block ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ { unsafe fn delete_virtual(__p: *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ ) { let __p = (base_ptr!(__p, __base) as *mut std___control_block ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ { unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____>) { let __p = (this.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ ); let __p = (base_ptr!(__p, __base) as *mut std___control_block ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ { pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ , ) { std___control_block::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____::__VTABLE_0)); (&raw mut (*this).pointer_).write(p ); } pub unsafe fn dispose ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ ); { let __p = ( * this ) . pointer_ ; if !__p.is_null() { let __p = (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base ); let __f = (*__p).__vptr.get().__delete; __f(__p); } } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ >>, ) { let _a0 = (_a0.as_ptr() as *const std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ ); std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ ); std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ { pub __base : std___control_block , pointer_ : *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ , }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____>(c"St15__pointer_blockISt25__cpp2rust_deferred_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___control_block>() { return (base_ptr!(__p, __base) as *mut std___control_block ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, | unsafe { std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____::dispose(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___control_block ), std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ )), ) },deleter: |__this, __a0,| unsafe { std___control_block::deleter(LvalueRef::bind((__this.as_ptr() as *mut std___control_block )), __a0,) },}; pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____>, ) { std___control_block::dispose_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ ), __base) as *mut std___control_block )), ) } }
impl Upcast<std___control_block> for std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ { unsafe fn upcast(__p: *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ ) -> *mut std___control_block  { (base_ptr!(__p, __base) as *mut std___control_block ) } }
impl Downcast<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____> for std___control_block { unsafe fn downcast(__p: *mut std___control_block ) -> *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____  { (derived_ptr!(__p, std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ ) } }
impl Polymorphic for std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___control_block ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ { unsafe fn delete_virtual(__p: *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ ) { let __p = (base_ptr!(__p, __base) as *mut std___control_block ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ { unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____>) { let __p = (this.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ ); let __p = (base_ptr!(__p, __base) as *mut std___control_block ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ { pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ , ) { std___control_block::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____::__VTABLE_0)); (&raw mut (*this).pointer_).write(p ); } pub unsafe fn dispose ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ ); { let __p = ( * this ) . pointer_ ; if !__p.is_null() { let __p = (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base ); let __f = (*__p).__vptr.get().__delete; __f(__p); } } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ >>, ) { let _a0 = (_a0.as_ptr() as *const std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ ); std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ ); std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } }
impl std_shared_ptr_std___cpp2rust_future_state_int__ {}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {}
impl std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { }
impl std_shared_ptr_std_packaged_task_int_____ {}
impl std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { }
pub unsafe fn make_shared_108(
    __return: *mut std_shared_ptr_std_packaged_task_int_____,
    args: RvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_>,
) {
    let args = (args.as_ptr()
        as *mut std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_);
    let mut p: *mut std_packaged_task_int____ = {
        let __p: *mut std_packaged_task_int____ =
            Box::leak(Box::new(<std_packaged_task_int____>::zero_init()));
        std_packaged_task_int____::constructor_2_1(__p, RvalueRef::bind(args));
        __p
    };
    std_shared_ptr_std_packaged_task_int_____::constructor_3_1(__return, p);
    return;
}
pub unsafe fn make_shared_109(__return: *mut std_shared_ptr_std___cpp2rust_future_state_int__) {
    let mut p: *mut std___cpp2rust_future_state_int_ = {
        let __p: *mut std___cpp2rust_future_state_int_ =
            Box::leak(Box::new(<std___cpp2rust_future_state_int_>::zero_init()));
        std___cpp2rust_future_state_int_::constructor_1(__p);
        __p
    };
    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_3_1(__return, p);
    return;
}
pub unsafe fn make_shared_110(
    __return: *mut std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______,
    args: RvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__>,
) {
    let args =
        (args.as_ptr() as *mut std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__);
    let mut p : *mut std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ = { let __p: *mut std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______  = Box::leak(Box::new(<std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ >::zero_init())); std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______::constructor_2_1(__p, RvalueRef::bind(args )) ;
__p } ;
    std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::constructor_3_1(__return, p ) ;
    return;
}
pub unsafe fn make_shared_111(
    __return: *mut std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____,
) {
    let mut p : *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ = { let __p: *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___  = Box::leak(Box::new(<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::zero_init())); std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(__p) ;
__p } ;
    std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_3_1(__return, p ) ;
    return;
}
pub unsafe fn make_shared_112(
    __return: *mut std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______,
    args: RvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) {
    let args = (args.as_ptr() as *mut std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
    let mut p : *mut std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ = { let __p: *mut std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______  = Box::leak(Box::new(<std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ >::zero_init())); std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______::constructor_2_2(__p, RvalueRef::bind(args )) ;
__p } ;
    std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::constructor_3_1(__return, p ) ;
    return;
}
pub unsafe fn operator_eq_113(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int__>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = (p.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int__);
    return !(std_shared_ptr_std___cpp2rust_future_state_int__::to_bool(LvalueRef::bind(
        &raw const (*p),
    )));
}
pub unsafe fn operator_eq_114(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = (p.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    return ! ( std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::to_bool ( LvalueRef::bind(&raw const ( * p ) ) , ) ) ;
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
            if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() {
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
impl Polymorphic for std___cpp2rust_thread_main {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_thread_main) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_thread_main {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_thread_main) {
        let __p = (__p as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_main {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_main>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_thread_main);
        let __p = (__p as *mut std___cpp2rust_thread_main);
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
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_thread_main);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_thread_main::__VTABLE_0));
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__ {
    pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__::__VTABLE_0,
        ));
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
pub struct std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__ {
    pub __base: std___cpp2rust_thread_main,
    f_: FnPtr<fn()>,
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__>(
            c"St22__cpp2rust_thread_callIZN4PoolC1EjEUlvE_JEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__,
                >()
            {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() {
                return (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| unsafe {
            std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__::run(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_thread_main ), std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__, __base) as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__ )), )
        },
    };
    pub unsafe fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr()
                    as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__),
                __base
            ) as *mut std___cpp2rust_thread_main),
        ))
    }
}
impl Upcast<std___cpp2rust_thread_main>
    for std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__,
    ) -> *mut std___cpp2rust_thread_main {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main)
    }
}
impl Downcast<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__>
    for std___cpp2rust_thread_main
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_thread_main,
    ) -> *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__,
            __base
        ) as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__)
    }
}
impl Polymorphic for std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__>,
    ) {
        let __p = (this.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__ {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__);
        std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__::call_3(
            LvalueRef::bind(this),
            <std___cpp2rust_indices__>::default(),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__);
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__);
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    unsafe fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__);
        __invoke_3(RvalueRef::bind(&mut (*this).f_));
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__ {
    pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__::__VTABLE_0,
        ));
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
pub struct std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__ {
    pub __base: std___cpp2rust_thread_main,
    f_: FnPtr<fn()>,
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<
            std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__,
        >(c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__,
                >()
            {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() {
                return (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| unsafe {
            std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__::run(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_thread_main ), std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__, __base) as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__ )), )
        },
    };
    pub unsafe fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr()
                    as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__),
                __base
            ) as *mut std___cpp2rust_thread_main),
        ))
    }
}
impl Upcast<std___cpp2rust_thread_main>
    for std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__,
    ) -> *mut std___cpp2rust_thread_main {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main)
    }
}
impl Downcast<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__>
    for std___cpp2rust_thread_main
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_thread_main,
    ) -> *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__,
            __base
        ) as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__)
    }
}
impl Polymorphic for std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__>,
    ) {
        let __p = (this.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__ {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__);
        std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__::call_3(
            LvalueRef::bind(this),
            <std___cpp2rust_indices__>::default(),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__);
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__);
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    unsafe fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__);
        __invoke_10(RvalueRef::bind(&mut (*this).f_));
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__ {
    pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__::__VTABLE_0,
        ));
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
pub struct std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__ {
    pub __base: std___cpp2rust_thread_main,
    f_: FnPtr<fn()>,
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<
            std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__,
        >(c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__,
                >()
            {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() {
                return (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| unsafe {
            std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__::run(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_thread_main ), std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__, __base) as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__ )), )
        },
    };
    pub unsafe fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr()
                    as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__),
                __base
            ) as *mut std___cpp2rust_thread_main),
        ))
    }
}
impl Upcast<std___cpp2rust_thread_main>
    for std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__,
    ) -> *mut std___cpp2rust_thread_main {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main)
    }
}
impl Downcast<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__>
    for std___cpp2rust_thread_main
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_thread_main,
    ) -> *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__,
            __base
        ) as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__)
    }
}
impl Polymorphic for std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__>,
    ) {
        let __p = (this.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__ {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__);
        std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__::call_3(
            LvalueRef::bind(this),
            <std___cpp2rust_indices__>::default(),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__);
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__);
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    unsafe fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__);
        __invoke_11(RvalueRef::bind(&mut (*this).f_));
    }
}
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,)> > >, values: RvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >, ) { let f = (f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,)> > ); let values = (values.as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ); std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) ); std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_::constructor_3_1(&raw mut (*this).args_, RvalueRef::bind(values )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { pub __base : std___cpp2rust_thread_main , f_ : MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,)> > , args_ : std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ , }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {__type: TypeInfo::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_>(c"St22__cpp2rust_thread_callIMSt22__cpp2rust_async_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEEFvvEJPS4_EE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ );  ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, | unsafe { std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_::run(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_thread_main ), std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ )), ) },}; pub unsafe fn run_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_>, ) { std___cpp2rust_thread_main::run_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ ), __base) as *mut std___cpp2rust_thread_main )), ) } }
impl Upcast<std___cpp2rust_thread_main> for std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { unsafe fn upcast(__p: *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ ) -> *mut std___cpp2rust_thread_main  { (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main ) } }
impl Downcast<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_> for std___cpp2rust_thread_main { unsafe fn downcast(__p: *mut std___cpp2rust_thread_main ) -> *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_  { (derived_ptr!(__p, std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ ) } }
impl Polymorphic for std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ ) { let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_>) { let __p = (this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ ); let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { pub unsafe fn run ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ ); std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_::call_3_0 ( LvalueRef::bind(this ) , <std___cpp2rust_indices_0_ >::default() , ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ ); std___cpp2rust_thread_main::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ ); (&raw mut (*this).args_).write(( * _a0 ) . args_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ ); std___cpp2rust_thread_main::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ ); (&raw mut (*this).args_).write(( * _a0 ) . args_ ); } unsafe fn call_3_0 ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_indices_0_ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ ); ( { let _f: *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,)> >  = & mut ( * this ) . f_ ; let _args: *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___  = ((get_60 ( LvalueRef ::bind ( & mut ( * this ) . args_ ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ) ; __invoke_13 ( RvalueRef ::bind ( _f ) , RvalueRef ::bind ( _args ) , ) } ) ;
} }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,)> > >, values: RvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >, ) { let f = (f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,)> > ); let values = (values.as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ); std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) ); std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_::constructor_3_1(&raw mut (*this).args_, RvalueRef::bind(values )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { pub __base : std___cpp2rust_thread_main , f_ : MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,)> > , args_ : std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ , }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {__type: TypeInfo::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_>(c"St22__cpp2rust_thread_callIMSt22__cpp2rust_async_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEEFvvEJPS4_EE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ );  ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, | unsafe { std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_::run(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_thread_main ), std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ )), ) },}; pub unsafe fn run_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_>, ) { std___cpp2rust_thread_main::run_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ ), __base) as *mut std___cpp2rust_thread_main )), ) } }
impl Upcast<std___cpp2rust_thread_main> for std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { unsafe fn upcast(__p: *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ ) -> *mut std___cpp2rust_thread_main  { (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main ) } }
impl Downcast<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_> for std___cpp2rust_thread_main { unsafe fn downcast(__p: *mut std___cpp2rust_thread_main ) -> *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_  { (derived_ptr!(__p, std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ ) } }
impl Polymorphic for std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ ) { let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_>) { let __p = (this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ ); let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { pub unsafe fn run ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ ); std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_::call_3_0 ( LvalueRef::bind(this ) , <std___cpp2rust_indices_0_ >::default() , ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ ); std___cpp2rust_thread_main::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ ); (&raw mut (*this).args_).write(( * _a0 ) . args_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ ); std___cpp2rust_thread_main::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ ); (&raw mut (*this).args_).write(( * _a0 ) . args_ ); } unsafe fn call_3_0 ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_indices_0_ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ ); ( { let _f: *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,)> >  = & mut ( * this ) . f_ ; let _args: *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___  = ((get_61 ( LvalueRef ::bind ( & mut ( * this ) . args_ ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ) ; __invoke_15 ( RvalueRef ::bind ( _f ) , RvalueRef ::bind ( _args ) , ) } ) ;
} }
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__ {
    pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).move_from());
        (&raw mut (*this).args_).write(<std_tuple__>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__ {
    pub __base: std___cpp2rust_thread_main,
    f_: FnPtr<fn()>,
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<
            std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__,
        >(c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__,
                >()
            {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() {
                return (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| unsafe {
            std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__::run(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_thread_main ), std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__, __base) as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__ )), )
        },
    };
    pub unsafe fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr()
                    as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__),
                __base
            ) as *mut std___cpp2rust_thread_main),
        ))
    }
}
impl Upcast<std___cpp2rust_thread_main>
    for std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__,
    ) -> *mut std___cpp2rust_thread_main {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main)
    }
}
impl Downcast<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__>
    for std___cpp2rust_thread_main
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_thread_main,
    ) -> *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__,
            __base
        ) as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__)
    }
}
impl Polymorphic for std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__>,
    ) {
        let __p = (this.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__ {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__);
        std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__::call_3(
            LvalueRef::bind(this),
            <std___cpp2rust_indices__>::default(),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__);
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__);
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    unsafe fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__);
        __invoke_17(RvalueRef::bind(&mut (*this).f_));
    }
}
pub unsafe fn __cpp2rust_run_thread_115(mut main: *mut ::libc::c_void) -> *mut ::libc::c_void {
    object!(owner, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(( main as *mut std___cpp2rust_thread_main ) ));
    std___cpp2rust_thread_main::run_virtual ( LvalueRef::bind(&raw mut ( * std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ :: operator_arrow ( LvalueRef::bind(&raw const owner ) , ) ) ) , ) ;
    return std::ptr::null_mut();
}
impl std_thread {
    pub unsafe fn constructor_2_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1((base_ptr!({ let __p: *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__  = Box::leak(Box::new(<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__ >::zero_init())); std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__::constructor_1_1(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_thread_main ) ));
        __cpp2rust_check_thread_104 ( libcc2rs::c_pthread_create_unsafe((( & mut ( * this ) . id_ . thread_ as *mut u64 ) ), (std::ptr::null() ), (Some(__cpp2rust_run_thread_115 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void ) ), (( std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void ) )) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
impl std_thread {
    pub unsafe fn constructor_2_2(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1((base_ptr!({ let __p: *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__  = Box::leak(Box::new(<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__ >::zero_init())); std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__::constructor_1_1(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_thread_main ) ));
        __cpp2rust_check_thread_104 ( libcc2rs::c_pthread_create_unsafe((( & mut ( * this ) . id_ . thread_ as *mut u64 ) ), (std::ptr::null() ), (Some(__cpp2rust_run_thread_115 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void ) ), (( std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void ) )) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
impl std_thread {
    pub unsafe fn constructor_2_3(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1((base_ptr!({ let __p: *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__  = Box::leak(Box::new(<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__ >::zero_init())); std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__::constructor_1_1(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_thread_main ) ));
        __cpp2rust_check_thread_104 ( libcc2rs::c_pthread_create_unsafe((( & mut ( * this ) . id_ . thread_ as *mut u64 ) ), (std::ptr::null() ), (Some(__cpp2rust_run_thread_115 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void ) ), (( std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void ) )) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
impl std_thread {
    pub unsafe fn constructor_2_4(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1((base_ptr!({ let __p: *mut std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__  = Box::leak(Box::new(<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__ >::zero_init())); std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__::constructor_1_1(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_thread_main ) ));
        __cpp2rust_check_thread_104 ( libcc2rs::c_pthread_create_unsafe((( & mut ( * this ) . id_ . thread_ as *mut u64 ) ), (std::ptr::null() ), (Some(__cpp2rust_run_thread_115 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void ) ), (( std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void ) )) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
impl std_thread {
    pub unsafe fn constructor_2_5(
        this: *mut Self,
        f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,)> > >,
        args: RvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,
    ) {
        let f = (f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,)> > );
        let args = (args.as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ );
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1((base_ptr!({ let __p: *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_  = Box::leak(Box::new(<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ >::zero_init())); std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_::constructor_1_1(__p, RvalueRef::bind(f ), RvalueRef::bind(args )) ;
__p } , __base) as *mut std___cpp2rust_thread_main ) ));
        __cpp2rust_check_thread_104 ( libcc2rs::c_pthread_create_unsafe((( & mut ( * this ) . id_ . thread_ as *mut u64 ) ), (std::ptr::null() ), (Some(__cpp2rust_run_thread_115 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void ) ), (( std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void ) )) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
impl std_thread {
    pub unsafe fn constructor_2_6(
        this: *mut Self,
        f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,)> > >,
        args: RvalueRef<*mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,
    ) {
        let f = (f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,)> > );
        let args = (args.as_ptr() as *mut *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ );
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1((base_ptr!({ let __p: *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_  = Box::leak(Box::new(<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ >::zero_init())); std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_::constructor_1_1(__p, RvalueRef::bind(f ), RvalueRef::bind(args )) ;
__p } , __base) as *mut std___cpp2rust_thread_main ) ));
        __cpp2rust_check_thread_104 ( libcc2rs::c_pthread_create_unsafe((( & mut ( * this ) . id_ . thread_ as *mut u64 ) ), (std::ptr::null() ), (Some(__cpp2rust_run_thread_115 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void ) ), (( std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void ) )) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
pub unsafe fn operator_eq_116(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return ((a.thread_) == (b.thread_));
}
pub unsafe fn operator_cmp_117(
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
        let other = (other.as_ptr() as *mut std_thread);
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        std_thread::swap(LvalueRef::bind(this), LvalueRef::bind(other));
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_thread>) {
        let this = (this.as_ptr() as *mut std_thread);
        let other = (other.as_ptr() as *mut std_thread);
        swap(
            (&mut (*this).id_).bind_lvalue(),
            (&mut (*other).id_).bind_lvalue(),
        );
    }
    pub unsafe fn joinable(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_thread);
        return !({
            let _a: std_thread_id = (*this).id_;
            operator_eq_116(_a, <std_thread_id>::default())
        });
    }
    pub unsafe fn join(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_thread);
        __cpp2rust_check_thread_104(
            if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
                libc::pthread_join(((*this).id_.thread_), (std::ptr::null_mut()))
            } else {
                libc::EINVAL
            },
        );
        (*this).id_ = <std_thread_id>::default();
    }
    pub unsafe fn detach(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_thread);
        __cpp2rust_check_thread_104(
            if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
                libc::pthread_detach(((*this).id_.thread_))
            } else {
                libc::EINVAL
            },
        );
        (*this).id_ = <std_thread_id>::default();
    }
    pub unsafe fn get_id(this: LvalueRef<Const<Self>>) -> std_thread_id {
        let this = (this.as_ptr() as *const std_thread);
        return (*this).id_;
    }
    pub unsafe fn native_handle(this: LvalueRef<Self>) -> u64 {
        let this = (this.as_ptr() as *mut std_thread);
        return (*this).id_.thread_;
    }
    pub unsafe fn hardware_concurrency() -> u32 {
        return ((libc::sysconf(((84_u32) as i32))) as u32);
    }
}
impl Destructible for std_thread {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_thread);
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
        let this = (this.as_ptr() as *mut std_thread);
        let other = (other.as_ptr() as *mut std_thread);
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
pub type std_cv_status = i32;
pub const std_cv_status_no_timeout: std_cv_status = 0;
pub const std_cv_status_timeout: std_cv_status = 1;
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_condition_variable {
    cond_: ::libc::pthread_cond_t,
}
impl std_condition_variable {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).cond_).write(std::mem::zeroed());
    }
    pub unsafe fn notify_one(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_condition_variable);
        libc::pthread_cond_signal((&mut (*this).cond_ as *mut ::libc::pthread_cond_t));
    }
    pub unsafe fn notify_all(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_condition_variable);
        libc::pthread_cond_broadcast((&mut (*this).cond_ as *mut ::libc::pthread_cond_t));
    }
    pub unsafe fn wait(this: LvalueRef<Self>, lock: LvalueRef<std_unique_lock_std_mutex_>) {
        let this = (this.as_ptr() as *mut std_condition_variable);
        let lock = (lock.as_ptr() as *mut std_unique_lock_std_mutex_);
        libc::pthread_cond_wait(
            (&mut (*this).cond_ as *mut ::libc::pthread_cond_t),
            (std_mutex::native_handle(LvalueRef::bind(
                &raw mut (*std_unique_lock_std_mutex_::mutex(LvalueRef::bind(&raw const (*lock)))),
            ))),
        );
    }
    pub unsafe fn native_handle(this: LvalueRef<Self>) -> *mut ::libc::pthread_cond_t {
        let this = (this.as_ptr() as *mut std_condition_variable);
        return (&mut (*this).cond_ as *mut ::libc::pthread_cond_t);
    }
    pub unsafe fn wait_8_class__lambda_at_program_thread_pool_cpp_38_25_(
        this: LvalueRef<Self>,
        lock: LvalueRef<std_unique_lock_std_mutex_>,
        mut predicate: FnPtr<fn() -> bool>,
    ) {
        let this = (this.as_ptr() as *mut std_condition_variable);
        let lock = (lock.as_ptr() as *mut std_unique_lock_std_mutex_);
        'loop_: while !(predicate.call()) {
            std_condition_variable::wait(LvalueRef::bind(this), LvalueRef::bind(lock));
        }
    }
    pub unsafe fn wait_8_class__lambda_at_program_thread_pool_cpp_92_17_(
        this: LvalueRef<Self>,
        lock: LvalueRef<std_unique_lock_std_mutex_>,
        mut predicate: FnPtr<fn() -> bool>,
    ) {
        let this = (this.as_ptr() as *mut std_condition_variable);
        let lock = (lock.as_ptr() as *mut std_unique_lock_std_mutex_);
        'loop_: while !(predicate.call()) {
            std_condition_variable::wait(LvalueRef::bind(this), LvalueRef::bind(lock));
        }
    }
    pub unsafe fn wait_until_9_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___(
        this: LvalueRef<Self>,
        lock: LvalueRef<std_unique_lock_std_mutex_>,
        time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> std_cv_status {
        let this = (this.as_ptr() as *mut std_condition_variable);
        let lock = (lock.as_ptr() as *mut std_unique_lock_std_mutex_);
        let time = (time.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ );
        let mut end: ::libc::timespec = __cpp2rust_system_time_105(LvalueRef::bind(time));
        libc::pthread_cond_timedwait(
            (&mut (*this).cond_ as *mut ::libc::pthread_cond_t),
            (std_mutex::native_handle(LvalueRef::bind(
                &raw mut (*std_unique_lock_std_mutex_::mutex(LvalueRef::bind(&raw const (*lock)))),
            ))),
            ((&mut end as *mut ::libc::timespec).cast_const()),
        );
        return if {
            temporary!(__tmp_70: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
            libcc2rs::is_lt(
                ({
                    temporary!(__tmp_70 = std_chrono_steady_clock::now());
                    operator_cmp_40(LvalueRef::bind(&mut __tmp_70), LvalueRef::bind(time))
                }),
            )
        } {
            std_cv_status_no_timeout
        } else {
            std_cv_status_timeout
        };
    }
}
impl Destructible for std_condition_variable {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_condition_variable);
        libc::pthread_cond_destroy((&mut (*this).cond_ as *mut ::libc::pthread_cond_t));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_function_call {
    pub __base: std_exception,
}
impl std_bad_function_call {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_function_call>(c"St17bad_function_call"),
        __cast: |__this, __type| unsafe {
            let __p =
                (derived_ptr!(__this, std_bad_function_call, __base) as *mut std_bad_function_call);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_function_call>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_bad_function_call, __base) as *mut std_bad_function_call);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_bad_function_call, __base) as *mut std_bad_function_call);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_function_call::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_bad_function_call,
                    __base
                ) as *const std_bad_function_call),
            ))
        },
    };
    pub unsafe fn what_virtual(
        this: LvalueRef<Const<std_bad_function_call>>,
    ) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std_bad_function_call), __base)
                as *const std_exception),
        ))
    }
}
impl Upcast<std_exception> for std_bad_function_call {
    unsafe fn upcast(__p: *mut std_bad_function_call) -> *mut std_exception {
        (base_ptr!(__p, __base) as *mut std_exception)
    }
}
impl Downcast<std_bad_function_call> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_bad_function_call {
        (derived_ptr!(__p, std_bad_function_call, __base) as *mut std_bad_function_call)
    }
}
impl Polymorphic for std_bad_function_call {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_bad_function_call) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_bad_function_call {
    unsafe fn delete_virtual(__p: *mut std_bad_function_call) {
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_function_call {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_function_call>) {
        let __p = (this.as_ptr() as *mut std_bad_function_call);
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_function_call {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_bad_function_call);
        return c"bad_function_call".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_function_call>>) {
        let _a0 = (_a0.as_ptr() as *const std_bad_function_call);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_function_call::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_function_call>) {
        let _a0 = (_a0.as_ptr() as *mut std_bad_function_call);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_function_call::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_function_call::__VTABLE_0));
    }
}
impl std_function_void____ {
    pub unsafe fn constructor_5_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        (&raw mut (*this).callable_).write(
            std_function_void____::make_17_class__lambda_at_program_thread_pool_cpp_58_18_(
                RvalueRef::bind(f),
            ),
        );
    }
}
impl std_function_void____ {
    pub unsafe fn constructor_5_2(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        (&raw mut (*this).callable_).write(
            std_function_void____::make_17_class__lambda_at_program_thread_pool_cpp_58_18__2(
                RvalueRef::bind(f),
            ),
        );
    }
}
impl std_function_void____ {
    pub unsafe fn constructor_5_3(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        (&raw mut (*this).callable_).write(
            std_function_void____::make_17_class__lambda_at_program_thread_pool_cpp_58_18__3(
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
pub struct std_function_void____ {
    callable_: *mut std___cpp2rust_callable_base_void_,
}
impl std_function_void____ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, other: LvalueRef<Const<std_function_void____>>) {
        let other = (other.as_ptr() as *const std_function_void____);
        (&raw mut (*this).callable_).write(std::ptr::null_mut());
        if !(((*other).callable_).is_null()) {
            (*this).callable_ = std___cpp2rust_callable_base_void_::clone_virtual(LvalueRef::bind(
                &raw const (*((*other).callable_).cast_const()),
            ));
        }
    }
    pub unsafe fn constructor_4(this: *mut Self, other: RvalueRef<std_function_void____>) {
        let other = (other.as_ptr() as *mut std_function_void____);
        (&raw mut (*this).callable_).write((*other).callable_);
        (*other).callable_ = std::ptr::null_mut();
    }
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std_function_void____);
        if ((*this).callable_).is_null() {
            throwing___throw_bad_function_call_118();
        }
        std___cpp2rust_callable_base_void_::call_virtual(LvalueRef::bind(
            &raw mut (*(*this).callable_),
        ));
        return;
    }
    unsafe fn make_17_class__lambda_at_program_thread_pool_cpp_58_18_(
        f: RvalueRef<FnPtr<fn()>>,
    ) -> *mut std___cpp2rust_callable_base_void_ {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        {}
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_void_);
    }
    unsafe fn make_17_class__lambda_at_program_thread_pool_cpp_58_18__2(
        f: RvalueRef<FnPtr<fn()>>,
    ) -> *mut std___cpp2rust_callable_base_void_ {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        {}
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2 >::zero_init()));
                std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_void_);
    }
    unsafe fn make_17_class__lambda_at_program_thread_pool_cpp_58_18__3(
        f: RvalueRef<FnPtr<fn()>>,
    ) -> *mut std___cpp2rust_callable_base_void_ {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        {}
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3 >::zero_init()));
                std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_void_);
    }
}
impl Destructible for std_function_void____ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_function_void____);
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_callable_base_void_);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
impl CopyAssignable for std_function_void____ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_function_void____>>,
    ) -> LvalueRef<std_function_void____> {
        let this = (this.as_ptr() as *mut std_function_void____);
        let other = (other.as_ptr() as *const std_function_void____);
        if (((this).cast_const()) != (other)) {
            {
                let __p = (*this).callable_;
                if !__p.is_null() {
                    let __p = (__p as *mut std___cpp2rust_callable_base_void_);
                    let __f = (*__p).__vptr.get().__delete;
                    __f(__p);
                }
            };
            (*this).callable_ = std::ptr::null_mut();
            if !(((*other).callable_).is_null()) {
                (*this).callable_ = std___cpp2rust_callable_base_void_::clone_virtual(
                    LvalueRef::bind(&raw const (*((*other).callable_).cast_const())),
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_function_void____ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_function_void____>,
    ) -> LvalueRef<std_function_void____> {
        let this = (this.as_ptr() as *mut std_function_void____);
        let other = (other.as_ptr() as *mut std_function_void____);
        if ((this) != (other)) {
            {
                let __p = (*this).callable_;
                if !__p.is_null() {
                    let __p = (__p as *mut std___cpp2rust_callable_base_void_);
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
impl Default for std_function_void____ {
    fn default() -> Self {
        unsafe {
            std_function_void____ {
                callable_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_void_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_void__VTable>,
}
pub struct std___cpp2rust_callable_base_void__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___cpp2rust_callable_base_void_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_void_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_void_),
    pub call: unsafe fn(LvalueRef<std___cpp2rust_callable_base_void_>),
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> *mut std___cpp2rust_callable_base_void_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_void_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__VTable =
        std___cpp2rust_callable_base_void__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_void_>(
                c"St24__cpp2rust_callable_baseIvJEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void_>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_void_>) {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_void_))
            .__vptr
            .get()
            .call;
        __f(this)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> *mut std___cpp2rust_callable_base_void_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_void_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_void_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_void_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_callable_base_void_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___cpp2rust_callable_base_void_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable_base_void_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_void_) {
        let __p = (__p as *mut std___cpp2rust_callable_base_void_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_void_>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable_base_void_);
        let __p = (__p as *mut std___cpp2rust_callable_base_void_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable_base_void_);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_void_::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_void_::__VTABLE_0));
    }
}
impl Destructible for std___cpp2rust_callable_base_void_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable_base_void_);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_void_::__VTABLE_0));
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
pub struct std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_ {
    pub __base: std___cpp2rust_callable_base_void_,
    f_: FnPtr<fn()>,
}
impl std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__VTable = std___cpp2rust_callable_base_void__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>(c"St19__cpp2rust_callableIZN4Pool6submitIZ4mainE3$_0JRiiEEESt6futureINSt13invoke_resultIT_JDpT0_EE4typeEEOS6_DpOS7_EUlvE_vJEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_, __base) as *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_, __base) as *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_, __base) as *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, | unsafe { std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_void_ ), std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_, __base) as *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_ )), ) },clone: |__this, | unsafe { std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_void_ ), std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_, __base) as *const std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_ )), ) },type_: |__this, | unsafe { std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_void_ ), std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_, __base) as *const std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_ )), ) },};
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>,
    ) {
        std___cpp2rust_callable_base_void_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_ ), __base) as *mut std___cpp2rust_callable_base_void_ )), )
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>,
        >,
    ) -> *mut std___cpp2rust_callable_base_void_ {
        std___cpp2rust_callable_base_void_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_ ), __base) as *const std___cpp2rust_callable_base_void_ )), )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_void_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_ ), __base) as *const std___cpp2rust_callable_base_void_ )), )
    }
}
impl Upcast<std___cpp2rust_callable_base_void_>
    for std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_,
    ) -> *mut std___cpp2rust_callable_base_void_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_)
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>
    for std___cpp2rust_callable_base_void_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_callable_base_void_,
    ) -> *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_,
            __base
        ) as *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_)
    }
}
impl Polymorphic for std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>,
    ) {
        let __p = (this.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn()>>>) {
        let f = (f.as_ptr() as *const FnPtr<fn()>);
        std___cpp2rust_callable_base_void_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).copy_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        std___cpp2rust_callable_base_void_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
    }
    pub unsafe fn call(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_);
        {
            (*this).f_.call();
            return;
        }
    }
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_callable_base_void_ {
        let this = (this.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_);
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_void_);
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_);
        return LvalueRef ::bind ( ((type_info_of_119 ( c"ZN4Pool6submitIZ4mainE3$_0JRiiEEESt6futureINSt13invoke_resultIT_JDpT0_EE4typeEEOS5_DpOS6_EUlvE_" .as_ptr() , ) ).as_ptr() as *const std_type_info ) ) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_);
        std___cpp2rust_callable_base_void_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_);
        std___cpp2rust_callable_base_void_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2 {
    pub __base: std___cpp2rust_callable_base_void_,
    f_: FnPtr<fn()>,
}
impl std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2 {
    const __VTABLE_0: std___cpp2rust_callable_base_void__VTable = std___cpp2rust_callable_base_void__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>(c"St19__cpp2rust_callableIZN4Pool6submitIZ4mainE3$_0JEEESt6futureINSt13invoke_resultIT_JDpT0_EE4typeEEOS5_DpOS6_EUlvE_vJEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2, __base) as *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2 ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2, __base) as *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2 ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2, __base) as *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2 ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, | unsafe { std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_void_ ), std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2, __base) as *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2 )), ) },clone: |__this, | unsafe { std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_void_ ), std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2, __base) as *const std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2 )), ) },type_: |__this, | unsafe { std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_void_ ), std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2, __base) as *const std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2 )), ) },};
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>,
    ) {
        std___cpp2rust_callable_base_void_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2 ), __base) as *mut std___cpp2rust_callable_base_void_ )), )
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>,
        >,
    ) -> *mut std___cpp2rust_callable_base_void_ {
        std___cpp2rust_callable_base_void_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2 ), __base) as *const std___cpp2rust_callable_base_void_ )), )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_void_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2 ), __base) as *const std___cpp2rust_callable_base_void_ )), )
    }
}
impl Upcast<std___cpp2rust_callable_base_void_>
    for std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2,
    ) -> *mut std___cpp2rust_callable_base_void_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_)
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>
    for std___cpp2rust_callable_base_void_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_callable_base_void_,
    ) -> *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2 {
        (derived_ptr!(
            __p,
            std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2,
            __base
        )
            as *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2)
    }
}
impl Polymorphic for std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2 {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2 {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2 {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>,
    ) {
        let __p = (this.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2 {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn()>>>) {
        let f = (f.as_ptr() as *const FnPtr<fn()>);
        std___cpp2rust_callable_base_void_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).copy_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        std___cpp2rust_callable_base_void_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
    }
    pub unsafe fn call(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2);
        {
            (*this).f_.call();
            return;
        }
    }
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_callable_base_void_ {
        let this = (this.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2);
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2 >::zero_init()));
                std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_void_);
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2);
        return LvalueRef ::bind ( ((type_info_of_119 ( c"ZN4Pool6submitIZ4mainE3$_0JEEESt6futureINSt13invoke_resultIT_JDpT0_EE4typeEEOS4_DpOS5_EUlvE_" .as_ptr() , ) ).as_ptr() as *const std_type_info ) ) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2);
        std___cpp2rust_callable_base_void_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2);
        std___cpp2rust_callable_base_void_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3 {
    pub __base: std___cpp2rust_callable_base_void_,
    f_: FnPtr<fn()>,
}
impl std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3 {
    const __VTABLE_0: std___cpp2rust_callable_base_void__VTable = std___cpp2rust_callable_base_void__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>(c"St19__cpp2rust_callableIZN4Pool6submitIZ4mainE3$_0JRA4_KcNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEEEESt6futureINSt13invoke_resultIT_JDpT0_EE4typeEEOSE_DpOSF_EUlvE_vJEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3, __base) as *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3 ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3, __base) as *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3 ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3, __base) as *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3 ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, | unsafe { std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_void_ ), std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3, __base) as *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3 )), ) },clone: |__this, | unsafe { std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_void_ ), std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3, __base) as *const std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3 )), ) },type_: |__this, | unsafe { std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_void_ ), std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3, __base) as *const std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3 )), ) },};
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>,
    ) {
        std___cpp2rust_callable_base_void_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3 ), __base) as *mut std___cpp2rust_callable_base_void_ )), )
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>,
        >,
    ) -> *mut std___cpp2rust_callable_base_void_ {
        std___cpp2rust_callable_base_void_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3 ), __base) as *const std___cpp2rust_callable_base_void_ )), )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_void_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3 ), __base) as *const std___cpp2rust_callable_base_void_ )), )
    }
}
impl Upcast<std___cpp2rust_callable_base_void_>
    for std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3,
    ) -> *mut std___cpp2rust_callable_base_void_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_)
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>
    for std___cpp2rust_callable_base_void_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_callable_base_void_,
    ) -> *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3 {
        (derived_ptr!(
            __p,
            std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3,
            __base
        )
            as *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3)
    }
}
impl Polymorphic for std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3 {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3 {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3 {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>,
    ) {
        let __p = (this.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3 {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn()>>>) {
        let f = (f.as_ptr() as *const FnPtr<fn()>);
        std___cpp2rust_callable_base_void_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).copy_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        std___cpp2rust_callable_base_void_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
    }
    pub unsafe fn call(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3);
        {
            (*this).f_.call();
            return;
        }
    }
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_callable_base_void_ {
        let this = (this.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3);
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3 >::zero_init()));
                std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_void_);
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3);
        return LvalueRef ::bind ( ((type_info_of_119 ( c"ZN4Pool6submitIZ4mainE3$_0JRA4_KcNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEEEESt6futureINSt13invoke_resultIT_JDpT0_EE4typeEEOSD_DpOSE_EUlvE_" .as_ptr() , ) ).as_ptr() as *const std_type_info ) ) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3);
        std___cpp2rust_callable_base_void_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3);
        std___cpp2rust_callable_base_void_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_link {
    pub next: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_hash_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_link {
                next: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__long__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<(i32, i64)>) {
        let args = (args.as_ptr() as *mut (i32, i64));
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__long__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(i32, i64)>) {
        let args = (args.as_ptr() as *mut (i32, i64));
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__long__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<i64>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut i64);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write((*args));
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_node_std_pair_const_int__long__ {
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: (i32, i64),
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_pair_const_int__long__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_hash_node_std_pair_const_int__long__,
    ) -> *mut std___cpp2rust_hash_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_link)
    }
}
impl Downcast<std___cpp2rust_hash_node_std_pair_const_int__long__> for std___cpp2rust_hash_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_hash_link,
    ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__long__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_hash_node_std_pair_const_int__long__,
            __base
        ) as *mut std___cpp2rust_hash_node_std_pair_const_int__long__)
    }
}
pub unsafe fn __cpp2rust_next_bucket_count_120(mut n: usize) -> usize {
    if ((n) < (14_usize)) {
        return ((*libcc2rs::LazyStatic::get(&raw mut small_121))[(n)] as usize);
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div((::std::mem::size_of::<u32>() as usize));
    let mut first: usize = 0_usize;
    'loop_: while ((count) > (0_usize)) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if (((*libcc2rs::LazyStatic::get(&raw mut primes_122))[((first).wrapping_add(half))]
            as usize)
            < (n))
        {
            first = (first).wrapping_add((half).wrapping_add(1_usize));
            count = (count).wrapping_sub((half).wrapping_add(1_usize));
        } else {
            count = half;
        }
    }
    return if ((first)
        < ((::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div((::std::mem::size_of::<u32>() as usize))))
    {
        ((*libcc2rs::LazyStatic::get(&raw mut primes_122))[(first)] as usize)
    } else {
        ((n) | (1_usize))
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i64)> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_hash_iterator_std_pair_const_int__long___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_hash_node_std_pair_const_int__long__,
                __base
            ) as *mut std___cpp2rust_hash_node_std_pair_const_int__long__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, i64) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_hash_iterator_std_pair_const_int__long___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_hash_node_std_pair_const_int__long__,
            __base
        ) as *mut std___cpp2rust_hash_node_std_pair_const_int__long__))
            .value as *mut (i32, i64));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_int__long___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_int__long___false_);
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_int__long___false_);
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ = (*this);
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, i64);
    type Pointer = *mut (i32, i64);
    type Reference = LvalueRef<(i32, i64)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ {}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, i64);
    type Pointer = *const (i32, i64);
    type Reference = LvalueRef<Const<(i32, i64)>>;
    type IteratorCategory = ForwardIteratorTag;
}
pub unsafe fn operator_eq_123(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__long___false_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__long___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__long___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__long___false_);
    return (((*a).__link_) == ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_int_,
    equal_: std_equal_to_int_,
    allocator_: CxxAllocator<(i32, i64)>,
}
impl std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_int_ >>, allocator: LvalueRef<Const<CxxAllocator<(i32, i64)> >>, ) { let hash = (hash.as_ptr() as *const std_hash_int_ ); let equal = (equal.as_ptr() as *const std_equal_to_int_ ); let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, i64)> ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * hash ) ); (&raw mut (*this).equal_).write(( * equal ) ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
( { let _count: usize  = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_82 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . head_ = (Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__long___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__long___false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__long___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__long___false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__destroy ( LvalueRef::bind(this ) , ) ;
( { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn find_52 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__long___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__long___false_::constructor_2(&raw mut __v, (base_ptr!(( { let _key: *const i32  = key ; let _code: usize  = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , ( * key ) , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__find_88_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( _key ) , _code , ) } ) , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__long__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); __cpp2rust_delete_81 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); if ( { let _a: *const CxxAllocator<(i32, i64)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i64)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_85 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_71: std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_int__long___false_  = & position ; temporary!(__tmp_71 = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_123 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_71 ) , ) } ) ) } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_int__long___false_, bool)  = ZeroInitialization::zero_init(); ( { let _node: *mut std___cpp2rust_hash_node_std_pair_const_int__long__  = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__new_75_struct_std_pair_const_int__long_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, i64) ) ) ) , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __v , _node , ) } ) ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__long_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__long__, __base) as *const std___cpp2rust_hash_node_std_pair_const_int__long__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__long__, __base) as *const std___cpp2rust_hash_node_std_pair_const_int__long__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); let mut count : usize = __cpp2rust_next_bucket_count_120 ( n , ) ;
;
;
if ( ( n ) != ( 0_usize ) ) { ( * this ) . next_resize_ = ( ( ( ( ( count as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); if ( ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( ( * this ) . size_ ) . wrapping_add ( n ) ;
;
;
if ( ( ( ( * this ) . next_resize_ ) == ( 0_usize ) ) ) && ( ( ( size ) < ( 11_usize ) ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( ( size as f64 ) ) / ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ;
;
;
if ( ( needed ) >= ( ( ( * this ) . bucket_count_ as f64 ) ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( ( count ) < ( ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ) ) { count = ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ;
} ( { let _count: usize  = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__rehash ( LvalueRef::bind(this ) , _count , ) } ) ;
} else { ( * this ) . next_resize_ = ( ( ( ( ( ( * this ) . bucket_count_ as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__long__ , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
( { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__link_first ( LvalueRef::bind(this ) , (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) , _bucket , ) } ) ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__long___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__long___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); if ! ( ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_int__long___false_, bool) , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__long__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); let mut code : usize = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , ( * ((std___cpp2rust_key_of_map_int__long_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_pair_const_int__long__ = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__find_88_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__long_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( (({ let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__long___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__long___false_::constructor_2(&raw mut __v, (base_ptr!(found , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ), (false )) ) ;
return ;
;
} } __return .write ( ((std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__attach ( LvalueRef::bind(this ) , node , code , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); if ( ( ( count ) != ( ( * this ) . bucket_count_ ) ) ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..count ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( ( i ) < ( count ) ) { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__long__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__long__ ) , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__long__ = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__new_75_struct_std_pair_const_int__long__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__long__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__long__ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__long__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__long__ ) ) . code ;
( * last ) . next = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
let mut bucket : usize = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , (base_ptr!(node , __base) as *const std___cpp2rust_hash_link ) , ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_long_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: LvalueRef<i64 >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__long__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); let args_2 = (args_2.as_ptr() as *mut i64 ); return __cpp2rust_new_node_62 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__long__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(i32, i64) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__long__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); let args = (args.as_ptr() as *mut (i32, i64) ); return __cpp2rust_new_node_67 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__long_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, i64) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__long__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); let args = (args.as_ptr() as *mut (i32, i64) ); return __cpp2rust_new_node_68 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __find_88_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__long__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket ) ) ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__long__ = (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__long__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__long__ ) ;
;
;
if ( ( ( ( * node ) . code ) == ( code ) ) ) && ( std_equal_to_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__destroy ( LvalueRef::bind(this ) , ) ;
( * this ) . hash_ = ( * other ) . hash_ ;
( * this ) . equal_ = ( * other ) . equal_ ;
( { let _allocator: *mut CxxAllocator<(i32, i64)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, i64)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_96 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(i32, i64)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i64)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_88 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(i32, i64)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, i64)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_91 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut small_121: libcc2rs::LazyStatic<[u32; 14]> = libcc2rs::LazyStatic::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_122: libcc2rs::LazyStatic<[u32; 239]> = libcc2rs::LazyStatic::new(|| unsafe {
    [
        17_u32,
        19_u32,
        23_u32,
        29_u32,
        31_u32,
        37_u32,
        41_u32,
        43_u32,
        47_u32,
        53_u32,
        59_u32,
        61_u32,
        67_u32,
        71_u32,
        73_u32,
        79_u32,
        83_u32,
        89_u32,
        97_u32,
        103_u32,
        109_u32,
        113_u32,
        127_u32,
        137_u32,
        139_u32,
        149_u32,
        157_u32,
        167_u32,
        179_u32,
        193_u32,
        199_u32,
        211_u32,
        227_u32,
        241_u32,
        257_u32,
        277_u32,
        293_u32,
        313_u32,
        337_u32,
        359_u32,
        383_u32,
        409_u32,
        439_u32,
        467_u32,
        503_u32,
        541_u32,
        577_u32,
        619_u32,
        661_u32,
        709_u32,
        761_u32,
        823_u32,
        887_u32,
        953_u32,
        1031_u32,
        1109_u32,
        1193_u32,
        1289_u32,
        1381_u32,
        1493_u32,
        1613_u32,
        1741_u32,
        1879_u32,
        2029_u32,
        2179_u32,
        2357_u32,
        2549_u32,
        2753_u32,
        2971_u32,
        3209_u32,
        3469_u32,
        3739_u32,
        4027_u32,
        4349_u32,
        4703_u32,
        5087_u32,
        5503_u32,
        5953_u32,
        6427_u32,
        6949_u32,
        7517_u32,
        8123_u32,
        8783_u32,
        9497_u32,
        10273_u32,
        11113_u32,
        12011_u32,
        12983_u32,
        14033_u32,
        15173_u32,
        16411_u32,
        17749_u32,
        19183_u32,
        20753_u32,
        22447_u32,
        24281_u32,
        26267_u32,
        28411_u32,
        30727_u32,
        33223_u32,
        35933_u32,
        38873_u32,
        42043_u32,
        45481_u32,
        49201_u32,
        53201_u32,
        57557_u32,
        62233_u32,
        67307_u32,
        72817_u32,
        78779_u32,
        85229_u32,
        92203_u32,
        99733_u32,
        107897_u32,
        116731_u32,
        126271_u32,
        136607_u32,
        147793_u32,
        159871_u32,
        172933_u32,
        187091_u32,
        202409_u32,
        218971_u32,
        236897_u32,
        256279_u32,
        277261_u32,
        299951_u32,
        324503_u32,
        351061_u32,
        379787_u32,
        410857_u32,
        444487_u32,
        480881_u32,
        520241_u32,
        562841_u32,
        608903_u32,
        658753_u32,
        712697_u32,
        771049_u32,
        834181_u32,
        902483_u32,
        976369_u32,
        1056323_u32,
        1142821_u32,
        1236397_u32,
        1337629_u32,
        1447153_u32,
        1565659_u32,
        1693859_u32,
        1832561_u32,
        1982627_u32,
        2144977_u32,
        2320627_u32,
        2510653_u32,
        2716249_u32,
        2938679_u32,
        3179303_u32,
        3439651_u32,
        3721303_u32,
        4026031_u32,
        4355707_u32,
        4712381_u32,
        5098259_u32,
        5515729_u32,
        5967347_u32,
        6456007_u32,
        6984629_u32,
        7556579_u32,
        8175383_u32,
        8844859_u32,
        9569143_u32,
        10352717_u32,
        11200489_u32,
        12117689_u32,
        13109983_u32,
        14183539_u32,
        15345007_u32,
        16601593_u32,
        17961079_u32,
        19431899_u32,
        21023161_u32,
        22744717_u32,
        24607243_u32,
        26622317_u32,
        28802401_u32,
        31160981_u32,
        33712729_u32,
        36473443_u32,
        39460231_u32,
        42691603_u32,
        46187573_u32,
        49969847_u32,
        54061849_u32,
        58488943_u32,
        63278561_u32,
        68460391_u32,
        74066549_u32,
        80131819_u32,
        86693767_u32,
        93793069_u32,
        101473717_u32,
        109783337_u32,
        118773397_u32,
        128499677_u32,
        139022417_u32,
        150406843_u32,
        162723577_u32,
        176048909_u32,
        190465427_u32,
        206062531_u32,
        222936881_u32,
        241193053_u32,
        260944219_u32,
        282312799_u32,
        305431229_u32,
        330442829_u32,
        357502601_u32,
        386778277_u32,
        418451333_u32,
        452718089_u32,
        489790921_u32,
        529899637_u32,
        573292817_u32,
        620239453_u32,
        671030513_u32,
        725980837_u32,
        785430967_u32,
        849749479_u32,
        919334987_u32,
        994618837_u32,
        1076067617_u32,
        1164186217_u32,
        1259520799_u32,
        1362662261_u32,
        1474249943_u32,
        1594975441_u32,
        1725587117_u32,
        1866894511_u32,
    ]
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___ { pub __base : std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ , }
impl Upcast<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_> for std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___ { unsafe fn upcast(__p: *mut std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___ ) -> *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ) } }
impl Downcast<std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___> for std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ ) -> *mut std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___  { (derived_ptr!(__p, std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___, __base) as *mut std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___ ) } }
impl std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___ { pub unsafe fn constructor_1(this: *mut Self, ) { { temporary!(__tmp_72: std_hash_int_ = ZeroInitialization::zero_init());temporary!(__tmp_73: std_equal_to_int_ = ZeroInitialization::zero_init());temporary!(__tmp_74: CxxAllocator<(i32, i64)> = ZeroInitialization::zero_init());std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::constructor_1(&raw mut (*this).__base, 0_usize , LvalueRef::bind(temporary!(__tmp_72 = <std_hash_int_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_73 = <std_equal_to_int_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_74 = CxxAllocator::zero_init() ) )) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___ ); std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___ ); std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn try_emplace_6_long_ref ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_int__long___false_, bool) , key: LvalueRef<Const<i32 >>, args: LvalueRef<i64 >, ) { let this = (this.as_ptr() as *mut std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___ ); let key = (key.as_ptr() as *const i32 ); let args = (args.as_ptr() as *mut i64 ); let mut code : usize = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . __base . hash_ ) , ( * key ) , ) ;
;
;
{ let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__long__ = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__find_88_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , code , ) ;
;
;
if ! ( node ).is_null() { __return .write ( (({ let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__long___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__long___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ), (false )) ) ;
return ;
;
} } __return .write ( { temporary!(__tmp_75: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_hash_node_std_pair_const_int__long__  = ( { temporary!(__tmp_75 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_long_ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_75 ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( args ) , ) } ) ; std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , _node , code , ) } ) ), (true )) } ) ;
return ;
;
} }
impl std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        f: RvalueRef<FnPtr<fn(i32, i32) -> i32>>,
        bound_2: LvalueRef<i32>,
        bound_3: RvalueRef<i32>,
    ) {
        let f = (f.as_ptr() as *mut FnPtr<fn(i32, i32) -> i32>);
        let bound_2 = (bound_2.as_ptr() as *mut i32);
        let bound_3 = (bound_3.as_ptr() as *mut i32);
        (&raw mut (*this).f_).write((*f).move_from());
        std_tuple_int__int_::constructor_3_1(
            &raw mut (*this).bound_,
            LvalueRef::bind(bound_2),
            RvalueRef::bind(bound_3),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_ {
    f_: FnPtr<fn(i32, i32) -> i32>,
    bound_: std_tuple_int__int_,
}
impl std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_ {
    pub unsafe fn operator_call_2(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_);
        return std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_::__call_4_0_1 ( LvalueRef::bind(this ) , <std___cpp2rust_indices_0__1_ >::default() , ) ;
    }
    unsafe fn __call_4_0_1(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices_0__1_) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_);
        return ({
            let _f: *mut FnPtr<fn(i32, i32) -> i32> = &mut (*this).f_;
            let _args_1: *mut i32 = ((std___cpp2rust_bound_int__void_::get_1(LvalueRef::bind(
                ((get_56(LvalueRef::bind(&mut (*this).bound_))).as_ptr() as *mut i32),
            )))
            .as_ptr() as *mut i32);
            let _args_2: *mut i32 = ((std___cpp2rust_bound_int__void_::get_1(LvalueRef::bind(
                ((get_57(LvalueRef::bind(&mut (*this).bound_))).as_ptr() as *mut i32),
            )))
            .as_ptr() as *mut i32);
            __invoke_5(
                LvalueRef::bind(_f),
                LvalueRef::bind(_args_1),
                LvalueRef::bind(_args_2),
            )
        });
    }
}
impl std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char>)>>,
    ) {
        let f = (f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>)>);
        (&raw mut (*this).f_).write((*f).move_from());
        (&raw mut (*this).bound_).write(<std_tuple__>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__ {
    f_: FnPtr<fn(*mut Vec<libc::c_char>)>,
    bound_: std_tuple__,
}
impl std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__ {
    pub unsafe fn operator_call_2(this: LvalueRef<Self>, __return: *mut Vec<libc::c_char>) {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__);
        std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__::__call_4(
            LvalueRef::bind(this),
            __return,
            <std___cpp2rust_indices__>::default(),
        );
        return;
    }
    unsafe fn __call_4(
        this: LvalueRef<Self>,
        __return: *mut Vec<libc::c_char>,
        mut _a0: std___cpp2rust_indices__,
    ) {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__);
        __invoke_7(__return, LvalueRef::bind(&mut (*this).f_));
        return;
    }
}
impl std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char> ,ParameterObject<Vec<libc::c_char> >,LvalueRef<Const<Vec<libc::c_char> >>,)> >, bound_2: *const [ libc::c_char ; 4] , bound_3: RvalueRef<Vec<libc::c_char> >, ) { let f = (f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char> ,ParameterObject<Vec<libc::c_char> >,LvalueRef<Const<Vec<libc::c_char> >>,)> ); let bound_3 = (bound_3.as_ptr() as *mut Vec<libc::c_char> ); (&raw mut (*this).f_).write(( * f ) .move_from() ); std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3_1(&raw mut (*this).bound_, bound_2 , RvalueRef::bind(bound_3 )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).bound_));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ { f_ : FnPtr<fn(*mut Vec<libc::c_char> ,ParameterObject<Vec<libc::c_char> >,LvalueRef<Const<Vec<libc::c_char> >>,)> , bound_ : std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ , }
impl std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); (&raw mut (*this).f_).write(( * _a0 ) . f_ .move_from() ); std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_5(&raw mut (*this).bound_, RvalueRef::bind(& mut ( * _a0 ) . bound_ )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).bound_));
 } }); } pub unsafe fn operator_call_2 ( this: LvalueRef<Self> , __return: *mut Vec<libc::c_char> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___::__call_4_0_1 ( LvalueRef::bind(this ) , __return , <std___cpp2rust_indices_0__1_ >::default() , ) ;
return ;
;
} unsafe fn __call_4_0_1 ( this: LvalueRef<Self> , __return: *mut Vec<libc::c_char> , mut _a0 : std___cpp2rust_indices_0__1_ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); ( { let _f: *mut FnPtr<fn(*mut Vec<libc::c_char> ,ParameterObject<Vec<libc::c_char> >,LvalueRef<Const<Vec<libc::c_char> >>,)>  = & mut ( * this ) . f_ ; let _args_1: *mut *const libc::c_char  = ((std___cpp2rust_bound_const_char_ptr__void_::get_1 ( LvalueRef ::bind ( ((get_58 ( LvalueRef ::bind ( & mut ( * this ) . bound_ ) , ) ).as_ptr() as *mut *const libc::c_char ) ) , ) ).as_ptr() as *mut *const libc::c_char ) ; let _args_2: *mut Vec<libc::c_char>  = ((std___cpp2rust_bound_std_basic_string_char__std_char_traits_char___std_allocator_char____void_::get_1 ( LvalueRef ::bind ( ((get_59 ( LvalueRef ::bind ( & mut ( * this ) . bound_ ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ; __invoke_9 ( __return , LvalueRef ::bind ( _f ) , LvalueRef ::bind ( _args_1 ) , LvalueRef ::bind ( _args_2 ) , ) } ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_int__result__ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_int__void_ {
    __empty: u8,
}
impl std___cpp2rust_bound_int__void_ {
    pub unsafe fn get_1(bound: LvalueRef<i32>) -> LvalueRef<i32> {
        let bound = (bound.as_ptr() as *mut i32);
        return LvalueRef::bind(bound);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_const_char_ptr__result__ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_const_char_ptr__void_ {
    __empty: u8,
}
impl std___cpp2rust_bound_const_char_ptr__void_ {
    pub unsafe fn get_1(bound: LvalueRef<*const libc::c_char>) -> LvalueRef<*const libc::c_char> {
        let bound = (bound.as_ptr() as *mut *const libc::c_char);
        return LvalueRef::bind(bound);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std_basic_string_char___result__ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std_basic_string_char__std_char_traits_char___std_allocator_char____void_
{
    __empty: u8,
}
impl
    std___cpp2rust_bound_std_basic_string_char__std_char_traits_char___std_allocator_char____void_
{
    pub unsafe fn get_1(bound: LvalueRef<Vec<libc::c_char>>) -> LvalueRef<Vec<libc::c_char>> {
        let bound = (bound.as_ptr() as *mut Vec<libc::c_char>);
        return LvalueRef::bind(bound);
    }
}
impl std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_ {}
impl std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__ {}
impl std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ { }
pub unsafe fn bind_124(
    f: RvalueRef<FnPtr<fn(i32, i32) -> i32>>,
    args_1: LvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_ {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32, i32) -> i32>);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    return {
        let mut __v: std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_ =
            ZeroInitialization::zero_init();
        std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_::constructor_1_1(
            &raw mut __v,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(f),
            LvalueRef::bind(args_1),
            RvalueRef::bind(args_2),
        );
        __v
    };
}
pub unsafe fn bind_125(
    f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char>)>>,
) -> std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__ {
    let f = (f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>)>);
    return {
        let mut __v: std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__ =
            ZeroInitialization::zero_init();
        std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__::constructor_1_1(
            &raw mut __v,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(f),
        );
        __v
    };
}
pub unsafe fn bind_126(
    __return: *mut std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    f: RvalueRef<
        FnPtr<
            fn(
                *mut Vec<libc::c_char>,
                ParameterObject<Vec<libc::c_char>>,
                LvalueRef<Const<Vec<libc::c_char>>>,
            ),
        >,
    >,
    args_1: *const [libc::c_char; 4],
    args_2: RvalueRef<Vec<libc::c_char>>,
) {
    let f = (f.as_ptr()
        as *mut FnPtr<
            fn(
                *mut Vec<libc::c_char>,
                ParameterObject<Vec<libc::c_char>>,
                LvalueRef<Const<Vec<libc::c_char>>>,
            ),
        >);
    let args_2 = (args_2.as_ptr() as *mut Vec<libc::c_char>);
    std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__return, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(f ), args_1 , RvalueRef::bind(args_2 )) ;
    return;
}
pub type std_future_errc = i32;
pub const std_future_errc_future_already_retrieved: std_future_errc = 1;
pub const std_future_errc_promise_already_satisfied: std_future_errc = 2;
pub const std_future_errc_no_state: std_future_errc = 3;
pub const std_future_errc_broken_promise: std_future_errc = 4;
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_future_category {
    pub __base: std_error_category,
}
impl std___cpp2rust_future_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_category>(c"St26__cpp2rust_future_category"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std___cpp2rust_future_category, __base)
                as *mut std___cpp2rust_future_category);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_category>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_error_category>() {
                return (base_ptr!(__p, __base) as *mut std_error_category).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___cpp2rust_future_category, __base)
                as *mut std___cpp2rust_future_category);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___cpp2rust_future_category, __base)
                as *mut std___cpp2rust_future_category);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_future_category::name(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_error_category),
                    std___cpp2rust_future_category,
                    __base
                ) as *const std___cpp2rust_future_category),
            ))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_future_category::message(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const std_error_category),
                        std___cpp2rust_future_category,
                        __base
                    ) as *const std___cpp2rust_future_category),
                ),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std_error_category::default_error_condition(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_future_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *const std___cpp2rust_future_category),
                __base
            ) as *const std_error_category),
        ))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_future_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *const std___cpp2rust_future_category),
                    __base
                ) as *const std_error_category),
            ),
            __a0,
            __a1,
        )
    }
}
impl Upcast<std_error_category> for std___cpp2rust_future_category {
    unsafe fn upcast(__p: *mut std___cpp2rust_future_category) -> *mut std_error_category {
        (base_ptr!(__p, __base) as *mut std_error_category)
    }
}
impl Downcast<std___cpp2rust_future_category> for std_error_category {
    unsafe fn downcast(__p: *mut std_error_category) -> *mut std___cpp2rust_future_category {
        (derived_ptr!(__p, std___cpp2rust_future_category, __base)
            as *mut std___cpp2rust_future_category)
    }
}
impl Polymorphic for std___cpp2rust_future_category {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_future_category) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_future_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_future_category) {
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_category>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_future_category);
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std___cpp2rust_future_category);
        return c"future".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = (this.as_ptr() as *const std___cpp2rust_future_category);
        'switch: {
            match { ((code) as std_future_errc) } {
                __v if __v == std_future_errc_broken_promise => {
                    __return.write(
                        std::slice::from_raw_parts(
                            (c"Broken promise".as_ptr()),
                            (0..)
                                .take_while(|&i| *(c"Broken promise".as_ptr()).add(i) != 0)
                                .count()
                                + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                __v if __v == std_future_errc_future_already_retrieved => {
                    __return.write(
                        std::slice::from_raw_parts(
                            (c"Future already retrieved".as_ptr()),
                            (0..)
                                .take_while(|&i| {
                                    *(c"Future already retrieved".as_ptr()).add(i) != 0
                                })
                                .count()
                                + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                __v if __v == std_future_errc_promise_already_satisfied => {
                    __return.write(
                        std::slice::from_raw_parts(
                            (c"Promise already satisfied".as_ptr()),
                            (0..)
                                .take_while(|&i| {
                                    *(c"Promise already satisfied".as_ptr()).add(i) != 0
                                })
                                .count()
                                + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                __v if __v == std_future_errc_no_state => {
                    __return.write(
                        std::slice::from_raw_parts(
                            (c"No associated state".as_ptr()),
                            (0..)
                                .take_while(|&i| *(c"No associated state".as_ptr()).add(i) != 0)
                                .count()
                                + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                _ => {}
            }
        };
        __return.write(
            std::slice::from_raw_parts(
                (c"Unknown error".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"Unknown error".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec(),
        );
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_error_category::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_future_category::__VTABLE_0));
    }
}
pub unsafe fn future_category_127() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_128);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_128)).__base);
}
pub unsafe fn make_error_code_129(mut e: std_future_errc) -> std_error_code {
    return {
        let mut __v: std_error_code = ZeroInitialization::zero_init();
        std_error_code::constructor_2(
            &raw mut __v,
            (e as i32),
            LvalueRef::bind(((future_category_127()).as_ptr() as *const std_error_category)),
        );
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_future_error {
    pub __base: std_logic_error,
    code_: std_error_code,
}
impl std_future_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_future_error>(c"St12future_error"),
        __cast: |__this, __type| unsafe {
            let __p =
                (derived_ptr!(__this, std_future_error, __base.__base) as *mut std_future_error);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_future_error>() {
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
                (derived_ptr!(__this, std_future_error, __base.__base) as *mut std_future_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_future_error, __base.__base) as *mut std_future_error);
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
impl Upcast<std_logic_error> for std_future_error {
    unsafe fn upcast(__p: *mut std_future_error) -> *mut std_logic_error {
        (base_ptr!(__p, __base) as *mut std_logic_error)
    }
}
impl Downcast<std_future_error> for std_logic_error {
    unsafe fn downcast(__p: *mut std_logic_error) -> *mut std_future_error {
        (derived_ptr!(__p, std_future_error, __base) as *mut std_future_error)
    }
}
impl Upcast<std_exception> for std_future_error {
    unsafe fn upcast(__p: *mut std_future_error) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<std_future_error> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_future_error {
        (derived_ptr!(__p, std_future_error, __base.__base) as *mut std_future_error)
    }
}
impl Polymorphic for std_future_error {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_future_error) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_future_error {
    unsafe fn delete_virtual(__p: *mut std_future_error) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_future_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_future_error>) {
        let __p = (this.as_ptr() as *mut std_future_error);
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_future_error {
    pub unsafe fn constructor_1(this: *mut Self, mut e: std_future_errc) {
        {
            temporary!(__tmp_78: std_error_code = ZeroInitialization::zero_init());
            temporary!(__tmp_77: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_76: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_logic_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_76 = {
                        let mut __s = ::std::slice::from_raw_parts(
                            (c"std::future_error: ".as_ptr()),
                            libc::strlen((c"std::future_error: ".as_ptr())),
                        )
                        .to_vec();
                        __s.extend_from_slice(
                            (&(*temporary!(
                                __tmp_77,
                                std_error_code::message(
                                    LvalueRef::bind(
                                        &(*(temporary!(__tmp_78 = make_error_code_129(e,))))
                                    ),
                                    &raw mut __tmp_77,
                                )
                            ))),
                        );
                        __s
                    }
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_future_error::__VTABLE_0));
        (&raw mut (*this).code_).write(make_error_code_129(e));
    }
    pub unsafe fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = (this.as_ptr() as *const std_future_error);
        return LvalueRef::bind(&(*this).code_);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_future_error>>) {
        let _a0 = (_a0.as_ptr() as *const std_future_error);
        std_logic_error::constructor_4(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_future_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_future_error>) {
        let _a0 = (_a0.as_ptr() as *mut std_future_error);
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
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_future_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
}
pub type std_future_status = i32;
pub const std_future_status_ready: std_future_status = 0;
pub const std_future_status_timeout: std_future_status = 1;
pub const std_future_status_deferred: std_future_status = 2;
pub type std_launch = i32;
pub const std_launch_async: std_launch = 1;
pub const std_launch_deferred: std_launch = 2;
pub unsafe fn operator_bitand_130(mut a: std_launch, mut b: std_launch) -> std_launch {
    return (((a as i32) & (b as i32)) as std_launch);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_future_int_ {
    pub __base: std___cpp2rust_future_int_,
}
impl Upcast<std___cpp2rust_future_int_> for std_future_int_ {
    unsafe fn upcast(__p: *mut std_future_int_) -> *mut std___cpp2rust_future_int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_future_int_)
    }
}
impl Downcast<std_future_int_> for std___cpp2rust_future_int_ {
    unsafe fn downcast(__p: *mut std___cpp2rust_future_int_) -> *mut std_future_int_ {
        (derived_ptr!(__p, std_future_int_, __base) as *mut std_future_int_)
    }
}
impl std_future_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) {
        let state = (state.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__);
        {
            temporary!(__tmp_79: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
            std___cpp2rust_future_int_::constructor_2(
                &raw mut (*this).__base,
                ParameterObject::bind(temporary!(
                    __tmp_79,
                    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
                        &raw mut __tmp_79,
                        RvalueRef::bind(state)
                    )
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_future_int_>) {
        let _a0 = (_a0.as_ptr() as *mut std_future_int_);
        std___cpp2rust_future_int_::constructor_5(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn get(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut std_future_int_);
        std___cpp2rust_future_int_::state(LvalueRef::bind(&raw const (*this).__base));
        object!(
            state,
            std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(RvalueRef::bind(
                &mut (*this).__base.state_
            ))
        );
        return (*((std___cpp2rust_future_state_int_::get(LvalueRef::bind(
            &raw mut (*std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                LvalueRef::bind(&raw const state),
            )),
        )))
        .as_ptr() as *mut i32));
    }
    pub unsafe fn share(this: LvalueRef<Self>, __return: *mut std_shared_future_int_) {
        let this = (this.as_ptr() as *mut std_future_int_);
        std_shared_future_int_::constructor_2(__return, RvalueRef::bind(&mut (*this)));
        return;
    }
}
impl Default for std_future_int_ {
    fn default() -> Self {
        unsafe {
            std_future_int_ {
                __base: <std___cpp2rust_future_int_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub __base:
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl
    Upcast<
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > for std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn upcast(__p: *mut std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) -> *mut std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___{
        (base_ptr!(__p, __base) as *mut std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ )
    }
}
impl Downcast<std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___>
    for std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    ) -> *mut std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
        (derived_ptr!(
            __p,
            std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
            __base
        )
            as *mut std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___)
    }
}
impl std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
    ) {
        let state = (state.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
        {
            temporary!(__tmp_80: std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ = ZeroInitialization::zero_init());
            std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(&raw mut (*this).__base, ParameterObject::bind(temporary!(__tmp_80, std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_12(&raw mut __tmp_80, RvalueRef::bind(state )) )) )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<
            std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___);
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_5(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn get(this: LvalueRef<Self>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr()
            as *mut std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___);
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::state ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) ;
        object!(state, std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_12(RvalueRef::bind(& mut ( * this ) . __base . state_ )));
        __return .write ( std::mem::replace((&mut ( * ((std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___::get ( LvalueRef::bind(&raw mut ( * std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_arrow ( LvalueRef::bind(&raw const state ) , ) ) ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ), vec![0]) ) ;
        return;
    }
}
impl Default for std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    fn default() -> Self {
        unsafe {
            std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ { __base : <std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_shared_future_int_ {
    pub __base: std___cpp2rust_future_int_,
}
impl Upcast<std___cpp2rust_future_int_> for std_shared_future_int_ {
    unsafe fn upcast(__p: *mut std_shared_future_int_) -> *mut std___cpp2rust_future_int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_future_int_)
    }
}
impl Downcast<std_shared_future_int_> for std___cpp2rust_future_int_ {
    unsafe fn downcast(__p: *mut std___cpp2rust_future_int_) -> *mut std_shared_future_int_ {
        (derived_ptr!(__p, std_shared_future_int_, __base) as *mut std_shared_future_int_)
    }
}
impl std_shared_future_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, other: RvalueRef<std_future_int_>) {
        let other = (other.as_ptr() as *mut std_future_int_);
        {
            temporary!(__tmp_81: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
            std___cpp2rust_future_int_::constructor_2(
                &raw mut (*this).__base,
                ParameterObject::bind(temporary!(
                    __tmp_81,
                    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
                        &raw mut __tmp_81,
                        RvalueRef::bind(&mut (*other).__base.state_)
                    )
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *const std_shared_future_int_);
        return LvalueRef::bind(
            ((std___cpp2rust_future_state_int_::get(LvalueRef::bind(
                &raw mut (*((std___cpp2rust_future_int_::state(LvalueRef::bind(
                    &raw const (*this).__base,
                )))
                .as_ptr() as *mut std___cpp2rust_future_state_int_)),
            )))
            .as_ptr() as *mut i32),
        );
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_shared_future_int_>>) {
        let _a0 = (_a0.as_ptr() as *const std_shared_future_int_);
        std___cpp2rust_future_int_::constructor_4(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_shared_future_int_>) {
        let _a0 = (_a0.as_ptr() as *mut std_shared_future_int_);
        std___cpp2rust_future_int_::constructor_5(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl Default for std_shared_future_int_ {
    fn default() -> Self {
        unsafe {
            std_shared_future_int_ {
                __base: <std___cpp2rust_future_int_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub __base:
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl
    Upcast<
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > for std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn upcast(__p: *mut std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) -> *mut std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___{
        (base_ptr!(__p, __base) as *mut std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ )
    }
}
impl Downcast<std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___>
    for std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    ) -> *mut std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        (derived_ptr!(__p, std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ )
    }
}
impl std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_4(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_5(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl Default
    for std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn default() -> Self {
        unsafe {
            std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ { __base : <std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_promise_int_ {
    pub __base: std___cpp2rust_promise_int_,
}
impl Upcast<std___cpp2rust_promise_int_> for std_promise_int_ {
    unsafe fn upcast(__p: *mut std_promise_int_) -> *mut std___cpp2rust_promise_int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_promise_int_)
    }
}
impl Downcast<std_promise_int_> for std___cpp2rust_promise_int_ {
    unsafe fn downcast(__p: *mut std___cpp2rust_promise_int_) -> *mut std_promise_int_ {
        (derived_ptr!(__p, std_promise_int_, __base) as *mut std_promise_int_)
    }
}
impl std_promise_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_promise_int_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<std_promise_int_>) {
        let _a0 = (_a0.as_ptr() as *mut std_promise_int_);
        std___cpp2rust_promise_int_::constructor_2(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn set_value_8(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = (this.as_ptr() as *mut std_promise_int_);
        let value = (value.as_ptr() as *mut i32);
        std___cpp2rust_future_state_int_::set_1_int(
            LvalueRef::bind(
                &raw mut (*((std___cpp2rust_promise_int_::state(LvalueRef::bind(
                    &raw mut (*this).__base,
                )))
                .as_ptr() as *mut std___cpp2rust_future_state_int_)),
            ),
            RvalueRef::bind(value),
        );
        std___cpp2rust_future_base::finish(LvalueRef::bind(
            &raw mut (*std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                LvalueRef::bind(&raw const (*this).__base.state_),
            ))
            .__base,
        ));
    }
}
impl std_packaged_task_int____ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        f: RvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_>,
    ) {
        let f = (f.as_ptr()
            as *mut std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_);
        make_shared_109(&raw mut (*this).state_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
        std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___::constructor_3_2(&raw mut (*this).task_, (base_ptr!({ let __p: *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_  = Box::leak(Box::new(<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ >::zero_init())); std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_::constructor_1_1(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_task_int_ ) ) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).task_));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_packaged_task_int____ {
    state_: std_shared_ptr_std___cpp2rust_future_state_int__,
    task_: std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___,
}
impl std_packaged_task_int____ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).state_)
            .write(<std_shared_ptr_std___cpp2rust_future_state_int__>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
        std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___::constructor_1_1(&raw mut (*this).task_) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).task_));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_packaged_task_int____>) {
        let _a0 = (_a0.as_ptr() as *mut std_packaged_task_int____);
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
            &raw mut (*this).state_,
            RvalueRef::bind(&mut (*_a0).state_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
        std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___::constructor_6(&raw mut (*this).task_, RvalueRef::bind(& mut ( * _a0 ) . task_ )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).task_));
            }
        });
    }
    pub unsafe fn get_future(this: LvalueRef<Self>, __return: *mut std_future_int_) {
        let this = (this.as_ptr() as *mut std_packaged_task_int____);
        std_packaged_task_int____::check(LvalueRef::bind((this).cast_const()));
        std___cpp2rust_future_base::retrieve(LvalueRef::bind(
            &raw mut (*std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                LvalueRef::bind(&raw const (*this).state_),
            ))
            .__base,
        ));
        {
            temporary!(__tmp_82: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
            std_future_int_::constructor_2(
                __return,
                ParameterObject::bind(temporary!(
                    __tmp_82,
                    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_10(
                        &raw mut __tmp_82,
                        LvalueRef::bind(&(*this).state_)
                    )
                )),
            )
        };
        return;
    }
    pub unsafe fn operator_call(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_packaged_task_int____);
        std_packaged_task_int____::check(LvalueRef::bind((this).cast_const()));
        ({
            let __object = &raw mut ( * std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . task_ ) , ) ) ;
            let _state: *mut std___cpp2rust_future_state_int_ =
                &mut (*((std_shared_ptr_std___cpp2rust_future_state_int__::operator_deref(
                    LvalueRef::bind(&raw const (*this).state_),
                ))
                .as_ptr() as *mut std___cpp2rust_future_state_int_));
            std___cpp2rust_task_int_::run_virtual(
                LvalueRef::bind(__object),
                LvalueRef::bind(_state),
            )
        });
        std___cpp2rust_future_base::finish(LvalueRef::bind(
            &raw mut (*std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                LvalueRef::bind(&raw const (*this).state_),
            ))
            .__base,
        ));
    }
    unsafe fn check(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std_packaged_task_int____);
        if ({
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_int__ = &(*this).state_;
            operator_eq_113(LvalueRef::bind(_p), std::ptr::null_mut())
        }) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_logic_error))
                    }),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                    }),
                ],
            );
        }
    }
}
impl Destructible for std_packaged_task_int____ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_packaged_task_int____);
        if !({
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_int__ = &(*this).state_;
            operator_eq_113(LvalueRef::bind(_p), std::ptr::null_mut())
        }) {
            std___cpp2rust_future_base::abandon(LvalueRef::bind(
                &raw mut (*std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                    LvalueRef::bind(&raw const (*this).state_),
                ))
                .__base,
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).task_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
    }
}
impl std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        f: RvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__>,
    ) {
        let f =
            (f.as_ptr() as *mut std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__);
        make_shared_111(&raw mut (*this).state_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
        std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_3_2(&raw mut (*this).task_, (base_ptr!({ let __p: *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___  = Box::leak(Box::new(<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ >::zero_init())); std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).task_));
            }
        });
    }
}
impl std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        f: RvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let f = (f.as_ptr() as *mut std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        make_shared_111(&raw mut (*this).state_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
        std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_3_2(&raw mut (*this).task_, (base_ptr!({ let __p: *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___  = Box::leak(Box::new(<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ >::zero_init())); std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).task_));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ { state_ : std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ , task_ : std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____ , }
impl std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).state_).write(<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
        std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_1_1(&raw mut (*this).task_) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).task_));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ );
        std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_12(&raw mut (*this).state_, RvalueRef::bind(& mut ( * _a0 ) . state_ )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
        std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_6(&raw mut (*this).task_, RvalueRef::bind(& mut ( * _a0 ) . task_ )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).task_));
            }
        });
    }
    pub unsafe fn get_future(
        this: LvalueRef<Self>,
        __return: *mut std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    ) {
        let this = (this.as_ptr() as *mut std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ );
        std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______::check ( LvalueRef::bind(( this ) .cast_const() ) , ) ;
        std___cpp2rust_future_base::retrieve ( LvalueRef::bind(&raw mut ( * std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . state_ ) , ) ) . __base ) , ) ;
        {
            temporary!(__tmp_83: std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ = ZeroInitialization::zero_init());
            std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(__return, ParameterObject::bind(temporary!(__tmp_83, std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_10(&raw mut __tmp_83, LvalueRef::bind(& ( * this ) . state_ )) )) )
        };
        return;
    }
    pub unsafe fn operator_call(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ );
        std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______::check ( LvalueRef::bind(( this ) .cast_const() ) , ) ;
        ({
            let __object = &raw mut ( * std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . task_ ) , ) ) ;
            let _state: *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___  = & mut ( * ((std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_deref ( LvalueRef::bind(&raw const ( * this ) . state_ ) , ) ).as_ptr() as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) ;
            std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___::run_virtual ( LvalueRef::bind(__object) , LvalueRef ::bind ( _state ) , )
        });
        std___cpp2rust_future_base::finish ( LvalueRef::bind(&raw mut ( * std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . state_ ) , ) ) . __base ) , ) ;
    }
    unsafe fn check(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ );
        if ({
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & ( * this ) . state_ ;
            operator_eq_114(LvalueRef::bind(_p), std::ptr::null_mut())
        }) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_logic_error))
                    }),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                    }),
                ],
            );
        }
    }
}
impl Destructible
    for std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ );
        if !({
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & ( * this ) . state_ ;
            operator_eq_114(LvalueRef::bind(_p), std::ptr::null_mut())
        }) {
            std___cpp2rust_future_base::abandon ( LvalueRef::bind(&raw mut ( * std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . state_ ) , ) ) . __base ) , ) ;
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).task_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_future_base {
    pub __vptr: VPtr<std___cpp2rust_future_base_VTable>,
    mutex_: std_mutex,
    cond_: std_condition_variable,
    exception_: ExceptionPtr,
    claimed_: bool,
    ready_: bool,
    retrieved_: bool,
}
pub struct std___cpp2rust_future_base_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___cpp2rust_future_base, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_future_base),
    pub __destroy: unsafe fn(*mut std___cpp2rust_future_base),
    pub is_deferred: unsafe fn(LvalueRef<Const<std___cpp2rust_future_base>>) -> bool,
    pub complete: unsafe fn(LvalueRef<std___cpp2rust_future_base>),
}
impl std___cpp2rust_future_base {
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_base>(c"St22__cpp2rust_future_base"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() {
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
        is_deferred: |__this| unsafe {
            std___cpp2rust_future_base::is_deferred(LvalueRef::bind(
                (__this.as_ptr() as *const std___cpp2rust_future_base),
            ))
        },
        complete: |__this| unsafe {
            std___cpp2rust_future_base::complete(LvalueRef::bind(
                (__this.as_ptr() as *mut std___cpp2rust_future_base),
            ))
        },
    };
    pub unsafe fn is_deferred_virtual(this: LvalueRef<Const<std___cpp2rust_future_base>>) -> bool {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_future_base))
            .__vptr
            .get()
            .is_deferred;
        __f(this)
    }
    pub unsafe fn complete_virtual(this: LvalueRef<std___cpp2rust_future_base>) {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_future_base))
            .__vptr
            .get()
            .complete;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_future_base {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_future_base) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___cpp2rust_future_base);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_future_base {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_future_base) {
        let __p = (__p as *mut std___cpp2rust_future_base);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_base {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_base>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_future_base);
        let __p = (__p as *mut std___cpp2rust_future_base);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_base {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_future_base::__VTABLE_0));
        std_mutex::constructor_1(&raw mut (*this).mutex_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).mutex_));
            }
        });
        std_condition_variable::constructor_1(&raw mut (*this).cond_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).cond_));
            }
        });
        (&raw mut (*this).exception_).write(ExceptionPtr::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).exception_));
            }
        });
        (&raw mut (*this).claimed_).write(false);
        (&raw mut (*this).ready_).write(false);
        (&raw mut (*this).retrieved_).write(false);
    }
    pub unsafe fn is_deferred(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std___cpp2rust_future_base);
        return false;
    }
    pub unsafe fn complete(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_future_base);
    }
    pub unsafe fn wait(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_future_base);
        std___cpp2rust_future_base::complete_virtual(LvalueRef::bind(this));
        object!(
            lock,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(&mut (*this).mutex_))
        );
        'loop_: while !((*this).ready_) {
            std_condition_variable::wait(
                LvalueRef::bind(&raw mut (*this).cond_),
                LvalueRef::bind(&mut lock),
            );
        }
    }
    pub unsafe fn claim(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_future_base);
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        if (*this).claimed_ {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_promise_already_satisfied);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_logic_error))
                    }),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                    }),
                ],
            );
        }
        (*this).claimed_ = true;
    }
    pub unsafe fn unclaim(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_future_base);
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        (*this).claimed_ = false;
    }
    pub unsafe fn finish(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_future_base);
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        (*this).ready_ = true;
        std_condition_variable::notify_all(LvalueRef::bind(&raw mut (*this).cond_));
    }
    pub unsafe fn set_exception(this: LvalueRef<Self>, mut exception: ExceptionPtr) {
        let this = (this.as_ptr() as *mut std___cpp2rust_future_base);
        std___cpp2rust_future_base::claim(LvalueRef::bind(this));
        (*this).exception_ = (exception).clone();
    }
    pub unsafe fn abandon(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_future_base);
        {
            object!(
                lock,
                std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
            );
            if (*this).claimed_ {
                return;
            }
            (*this).claimed_ = true;
        }
        {
            temporary!(__tmp_84: std_future_error = ZeroInitialization::zero_init());
            (*this).exception_ = ({
                temporary!(
                    __tmp_84,
                    std_future_error::constructor_1(
                        &raw mut __tmp_84,
                        std_future_errc_broken_promise
                    )
                );
                make_exception_ptr_131(ParameterObject::bind(&mut __tmp_84))
            })
        };
        std___cpp2rust_future_base::finish(LvalueRef::bind(this));
    }
    pub unsafe fn retrieve(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_future_base);
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        if (*this).retrieved_ {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_future_already_retrieved);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_logic_error))
                    }),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                    }),
                ],
            );
        }
        (*this).retrieved_ = true;
    }
    pub unsafe fn rethrow(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std___cpp2rust_future_base);
        if {
            temporary!(__tmp_85: ExceptionPtr = ZeroInitialization::zero_init());
            !(((*this).exception_) == (*temporary!(__tmp_85 = ExceptionPtr::default())))
        } {
            libcc2rs::rethrow_exception(((*this).exception_.clone()));
        }
    }
    pub unsafe fn wait_until_8_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___(
        this: LvalueRef<Self>,
        time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> std_future_status {
        let this = (this.as_ptr() as *mut std___cpp2rust_future_base);
        let time = (time.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ );
        if std___cpp2rust_future_base::is_deferred_virtual(LvalueRef::bind((this).cast_const())) {
            return std_future_status_deferred;
        }
        object!(
            lock,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(&mut (*this).mutex_))
        );
        'loop_: while !((*this).ready_) {
            if ( ( ( std_condition_variable::wait_until_9_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef::bind(&raw mut ( * this ) . cond_ ) , LvalueRef ::bind ( & mut lock ) , LvalueRef ::bind ( time ) , ) ) == ( std_cv_status_timeout ) ) ) && ( ! ( ( * this ) . ready_ ) ) { return std_future_status_timeout ;
}
        }
        return std_future_status_ready;
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_future_state_int_ {
    pub __base: std___cpp2rust_future_base,
    value_: std_unique_ptr_int__std_default_delete_int__,
}
impl std___cpp2rust_future_state_int_ {
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_state_int_>(c"St23__cpp2rust_future_stateIiE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std___cpp2rust_future_state_int_, __base)
                as *mut std___cpp2rust_future_state_int_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_int_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() {
                return (base_ptr!(__p, __base) as *mut std___cpp2rust_future_base).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___cpp2rust_future_state_int_, __base)
                as *mut std___cpp2rust_future_state_int_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___cpp2rust_future_state_int_, __base)
                as *mut std___cpp2rust_future_state_int_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        is_deferred: |__this| unsafe {
            std___cpp2rust_future_base::is_deferred(LvalueRef::bind(
                (__this.as_ptr() as *const std___cpp2rust_future_base),
            ))
        },
        complete: |__this| unsafe {
            std___cpp2rust_future_base::complete(LvalueRef::bind(
                (__this.as_ptr() as *mut std___cpp2rust_future_base),
            ))
        },
    };
}
impl Upcast<std___cpp2rust_future_base> for std___cpp2rust_future_state_int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_future_state_int_,
    ) -> *mut std___cpp2rust_future_base {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_future_base)
    }
}
impl Downcast<std___cpp2rust_future_state_int_> for std___cpp2rust_future_base {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_future_base,
    ) -> *mut std___cpp2rust_future_state_int_ {
        (derived_ptr!(__p, std___cpp2rust_future_state_int_, __base)
            as *mut std___cpp2rust_future_state_int_)
    }
}
impl Polymorphic for std___cpp2rust_future_state_int_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_future_state_int_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_future_base);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_future_state_int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_future_state_int_) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_future_base);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_state_int_>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_future_state_int_);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_future_base);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_int_ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut std___cpp2rust_future_state_int_);
        std___cpp2rust_future_base::wait(LvalueRef::bind(&raw mut (*this).__base));
        std___cpp2rust_future_base::rethrow(LvalueRef::bind(&raw const (*this).__base));
        return LvalueRef::bind(
            &mut (*((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                &raw const (*this).value_,
            )))
            .as_ptr() as *mut i32)),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_future_base::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_future_state_int_::__VTABLE_0));
        std_unique_ptr_int__std_default_delete_int__::constructor_1_1(&raw mut (*this).value_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value_));
            }
        });
    }
    pub unsafe fn set_1_int(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_future_state_int_);
        let value = (value.as_ptr() as *mut i32);
        std___cpp2rust_future_base::claim(LvalueRef::bind(&raw mut (*this).__base));
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            std_unique_ptr_int__std_default_delete_int__::reset(
                LvalueRef::bind(&raw mut (*this).value_),
                (Box::leak(Box::new((*value))) as *mut i32),
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                std___cpp2rust_future_base::unclaim(LvalueRef::bind(&raw mut (*this).__base));
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
    pub unsafe fn set_result_2_class__lambda_at_future_475_34__ref(
        this: LvalueRef<Self>,
        f: LvalueRef<FnPtr<fn() -> i32>>,
    ) {
        let this = (this.as_ptr() as *mut std___cpp2rust_future_state_int_);
        let f = (f.as_ptr() as *mut FnPtr<fn() -> i32>);
        {
            temporary!(__tmp_86: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_86 = (*f).call());
                std___cpp2rust_future_state_int_::set_1_int(
                    LvalueRef::bind(this),
                    RvalueRef::bind(&mut __tmp_86),
                )
            })
        };
    }
    pub unsafe fn set_result_2_class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43___ref(
        this: LvalueRef<Self>,
        f: LvalueRef<std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__>,
    ) {
        let this = (this.as_ptr() as *mut std___cpp2rust_future_state_int_);
        let f = (f.as_ptr()
            as *mut std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__);
        {
            temporary!(__tmp_87: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_87 = std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__ :: operator_call ( LvalueRef::bind(&raw mut ( * f ) ) , ) );
                std___cpp2rust_future_state_int_::set_1_int(
                    LvalueRef::bind(this),
                    RvalueRef::bind(&mut __tmp_87),
                )
            })
        };
    }
    pub unsafe fn set_result_2_class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46___ref(
        this: LvalueRef<Self>,
        f: LvalueRef<std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__>,
    ) {
        let this = (this.as_ptr() as *mut std___cpp2rust_future_state_int_);
        let f = (f.as_ptr()
            as *mut std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__);
        {
            temporary!(__tmp_88: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_88 = std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__ :: operator_call ( LvalueRef::bind(&raw mut ( * f ) ) , ) );
                std___cpp2rust_future_state_int_::set_1_int(
                    LvalueRef::bind(this),
                    RvalueRef::bind(&mut __tmp_88),
                )
            })
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __base : std___cpp2rust_future_base , value_ : std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl
    std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>(c"St23__cpp2rust_future_stateINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_future_base ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, | unsafe { std___cpp2rust_future_base::is_deferred(LvalueRef::bind((__this.as_ptr() as *const std___cpp2rust_future_base )), ) },complete: |__this, | unsafe { std___cpp2rust_future_base::complete(LvalueRef::bind((__this.as_ptr() as *mut std___cpp2rust_future_base )), ) },};
}
impl Upcast<std___cpp2rust_future_base> for std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn upcast(__p: *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) -> *mut std___cpp2rust_future_base  { (base_ptr!(__p, __base) as *mut std___cpp2rust_future_base ) } }
impl Downcast<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_future_base { unsafe fn downcast(__p: *mut std___cpp2rust_future_base ) -> *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___  { (derived_ptr!(__p, std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) } }
impl Polymorphic for std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_future_base ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl
    std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_future_base);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl
    std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    ) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_future_base);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl
    std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this = (this.as_ptr() as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        std___cpp2rust_future_base::wait(LvalueRef::bind(&raw mut (*this).__base));
        std___cpp2rust_future_base::rethrow(LvalueRef::bind(&raw const (*this).__base));
        return LvalueRef ::bind ( & mut ( * ((std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_deref ( LvalueRef::bind(&raw const ( * this ) . value_ ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) ;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_future_base::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
        std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1_1(&raw mut (*this).value_) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value_));
            }
        });
    }
    pub unsafe fn set_1_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        value: RvalueRef<Vec<libc::c_char>>,
    ) {
        let this = (this.as_ptr() as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let value = (value.as_ptr() as *mut Vec<libc::c_char>);
        std___cpp2rust_future_base::claim(LvalueRef::bind(&raw mut (*this).__base));
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____::reset ( LvalueRef::bind(&raw mut ( * this ) . value_ ) , (Box::leak(Box::new(std::mem::replace((&mut ( * value ) ), vec![0]) )) as *mut Vec<libc::c_char> ) , ) ;
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                std___cpp2rust_future_base::unclaim(LvalueRef::bind(&raw mut (*this).__base));
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
    pub unsafe fn set_result_2_class__lambda_at_future_475_34__ref(
        this: LvalueRef<Self>,
        f: LvalueRef<FnPtr<fn(*mut Vec<libc::c_char>)>>,
    ) {
        let this = (this.as_ptr() as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let f = (f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>)>);
        {
            temporary!(__tmp_89: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_89, (*f).call(&raw mut __tmp_89,));
                std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___::set_1_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut __tmp_89 ) , )
            })
        };
    }
    pub unsafe fn set_result_2_class__lambda_at_future_475_34__ref_2(
        this: LvalueRef<Self>,
        f: LvalueRef<FnPtr<fn(*mut Vec<libc::c_char>)>>,
    ) {
        let this = (this.as_ptr() as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let f = (f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>)>);
        {
            temporary!(__tmp_90: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_90, (*f).call(&raw mut __tmp_90,));
                std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___::set_1_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut __tmp_90 ) , )
            })
        };
    }
}
pub unsafe fn __cpp2rust_set_result_132(
    state: LvalueRef<std___cpp2rust_future_state_int_>,
    f: RvalueRef<FnPtr<fn() -> i32>>,
) {
    let state = (state.as_ptr() as *mut std___cpp2rust_future_state_int_);
    let f = (f.as_ptr() as *mut FnPtr<fn() -> i32>);
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        std___cpp2rust_future_state_int_::set_result_2_class__lambda_at_future_475_34__ref(
            LvalueRef::bind(&raw mut (*state)),
            LvalueRef::bind(f),
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            std___cpp2rust_future_base::set_exception(
                LvalueRef::bind(&raw mut (*state).__base),
                libcc2rs::current_exception(),
            );
        }
        _ => unreachable!(),
    };
}
pub unsafe fn __cpp2rust_set_result_133(
    state: LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char>)>>,
) {
    let state = (state.as_ptr() as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
    let f = (f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>)>);
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___::set_result_2_class__lambda_at_future_475_34__ref ( LvalueRef::bind(&raw mut ( * state ) ) , LvalueRef ::bind ( f ) , ) ;
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            std___cpp2rust_future_base::set_exception(
                LvalueRef::bind(&raw mut (*state).__base),
                libcc2rs::current_exception(),
            );
        }
        _ => unreachable!(),
    };
}
pub unsafe fn __cpp2rust_set_result_134(
    state: LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char>)>>,
) {
    let state = (state.as_ptr() as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
    let f = (f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>)>);
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___::set_result_2_class__lambda_at_future_475_34__ref_2 ( LvalueRef::bind(&raw mut ( * state ) ) , LvalueRef ::bind ( f ) , ) ;
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            std___cpp2rust_future_base::set_exception(
                LvalueRef::bind(&raw mut (*state).__base),
                libcc2rs::current_exception(),
            );
        }
        _ => unreachable!(),
    };
}
pub unsafe fn __cpp2rust_set_result_135(
    state: LvalueRef<std___cpp2rust_future_state_int_>,
    f: LvalueRef<std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__>,
) {
    let state = (state.as_ptr() as *mut std___cpp2rust_future_state_int_);
    let f = (f.as_ptr()
        as *mut std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__);
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        std___cpp2rust_future_state_int_::set_result_2_class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43___ref ( LvalueRef::bind(&raw mut ( * state ) ) , LvalueRef ::bind ( f ) , ) ;
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            std___cpp2rust_future_base::set_exception(
                LvalueRef::bind(&raw mut (*state).__base),
                libcc2rs::current_exception(),
            );
        }
        _ => unreachable!(),
    };
}
pub unsafe fn __cpp2rust_set_result_136(
    state: LvalueRef<std___cpp2rust_future_state_int_>,
    f: LvalueRef<std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__>,
) {
    let state = (state.as_ptr() as *mut std___cpp2rust_future_state_int_);
    let f = (f.as_ptr()
        as *mut std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__);
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        std___cpp2rust_future_state_int_::set_result_2_class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46___ref ( LvalueRef::bind(&raw mut ( * state ) ) , LvalueRef ::bind ( f ) , ) ;
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            std___cpp2rust_future_base::set_exception(
                LvalueRef::bind(&raw mut (*state).__base),
                libcc2rs::current_exception(),
            );
        }
        _ => unreachable!(),
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_future_int_ {
    state_: std_shared_ptr_std___cpp2rust_future_state_int__,
}
impl std___cpp2rust_future_int_ {
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(
        this: *mut Self,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) {
        let state = (state.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__);
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
            &raw mut (*this).state_,
            RvalueRef::bind(state),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    unsafe fn state(this: LvalueRef<Const<Self>>) -> LvalueRef<std___cpp2rust_future_state_int_> {
        let this = (this.as_ptr() as *const std___cpp2rust_future_int_);
        if ({
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_int__ = &(*this).state_;
            operator_eq_113(LvalueRef::bind(_p), std::ptr::null_mut())
        }) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_logic_error))
                    }),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            &mut (*((std_shared_ptr_std___cpp2rust_future_state_int__::operator_deref(
                LvalueRef::bind(&raw const (*this).state_),
            ))
            .as_ptr() as *mut std___cpp2rust_future_state_int_)),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_future_int_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_future_int_);
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_10(
            &raw mut (*this).state_,
            LvalueRef::bind(&(*_a0).state_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_future_int_>) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_future_int_);
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
            &raw mut (*this).state_,
            RvalueRef::bind(&mut (*_a0).state_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    pub unsafe fn wait_for_3_long_struct_std_ratio_1_(
        this: LvalueRef<Const<Self>>,
        time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) -> std_future_status {
        let this = (this.as_ptr() as *const std___cpp2rust_future_int_);
        let time = (time.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__);
        return {
            temporary!(__tmp_91: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
            ({
                let __object =
                    &raw mut (*((std___cpp2rust_future_int_::state(LvalueRef::bind(this))).as_ptr()
                        as *mut std___cpp2rust_future_state_int_))
                        .__base;
                temporary!(__tmp_91 = __cpp2rust_deadline_106(LvalueRef::bind(time),));
                std___cpp2rust_future_base::wait_until_8_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_91 ) , )
            })
        };
    }
}
impl Default for std___cpp2rust_future_int_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_future_int_ {
                state_: <std_shared_ptr_std___cpp2rust_future_state_int__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ { state_ : std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(
        this: *mut Self,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
    ) {
        let state = (state.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
        std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_12(&raw mut (*this).state_, RvalueRef::bind(state )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }    unsafe fn state ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >{
        let this = (this.as_ptr() as *const std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        if ({
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & ( * this ) . state_ ;
            operator_eq_114(LvalueRef::bind(_p), std::ptr::null_mut())
        }) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_logic_error))
                    }),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                    }),
                ],
            );
        }
        return LvalueRef ::bind ( & mut ( * ((std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_deref ( LvalueRef::bind(&raw const ( * this ) . state_ ) , ) ).as_ptr() as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) ) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_10(&raw mut (*this).state_, LvalueRef::bind(& ( * _a0 ) . state_ )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_12(&raw mut (*this).state_, RvalueRef::bind(& mut ( * _a0 ) . state_ )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
}
impl Default
    for std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn default() -> Self {
        unsafe {
            std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ { state_ : <std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_promise_int_ {
    state_: std_shared_ptr_std___cpp2rust_future_state_int__,
}
impl std___cpp2rust_promise_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        make_shared_109(&raw mut (*this).state_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<std___cpp2rust_promise_int_>) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_promise_int_);
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
            &raw mut (*this).state_,
            RvalueRef::bind(&mut (*_a0).state_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    pub unsafe fn get_future(this: LvalueRef<Self>, __return: *mut std_future_int_) {
        let this = (this.as_ptr() as *mut std___cpp2rust_promise_int_);
        std___cpp2rust_future_base::retrieve(LvalueRef::bind(
            &raw mut (*((std___cpp2rust_promise_int_::state(LvalueRef::bind(this))).as_ptr()
                as *mut std___cpp2rust_future_state_int_))
                .__base,
        ));
        {
            temporary!(__tmp_92: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
            std_future_int_::constructor_2(
                __return,
                ParameterObject::bind(temporary!(
                    __tmp_92,
                    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_10(
                        &raw mut __tmp_92,
                        LvalueRef::bind(&(*this).state_)
                    )
                )),
            )
        };
        return;
    }
    unsafe fn state(this: LvalueRef<Self>) -> LvalueRef<std___cpp2rust_future_state_int_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_promise_int_);
        if ({
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_int__ = &(*this).state_;
            operator_eq_113(LvalueRef::bind(_p), std::ptr::null_mut())
        }) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_logic_error))
                    }),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            &mut (*((std_shared_ptr_std___cpp2rust_future_state_int__::operator_deref(
                LvalueRef::bind(&raw const (*this).state_),
            ))
            .as_ptr() as *mut std___cpp2rust_future_state_int_)),
        );
    }
}
impl Destructible for std___cpp2rust_promise_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std___cpp2rust_promise_int_);
        if !({
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_int__ = &(*this).state_;
            operator_eq_113(LvalueRef::bind(_p), std::ptr::null_mut())
        }) {
            std___cpp2rust_future_base::abandon(LvalueRef::bind(
                &raw mut (*std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                    LvalueRef::bind(&raw const (*this).state_),
                ))
                .__base,
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_task_int_ {
    pub __vptr: VPtr<std___cpp2rust_task_int__VTable>,
}
pub struct std___cpp2rust_task_int__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___cpp2rust_task_int_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_task_int_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_task_int_),
    pub run:
        unsafe fn(LvalueRef<std___cpp2rust_task_int_>, LvalueRef<std___cpp2rust_future_state_int_>),
}
impl std___cpp2rust_task_int_ {
    const __VTABLE_0: std___cpp2rust_task_int__VTable = std___cpp2rust_task_int__VTable {
        __type: TypeInfo::of::<std___cpp2rust_task_int_>(c"St15__cpp2rust_taskIiJEE"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_task_int_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        run: |__this, __a0| pure_virtual_call(),
    };
    pub unsafe fn run_virtual(
        this: LvalueRef<std___cpp2rust_task_int_>,
        __a0: LvalueRef<std___cpp2rust_future_state_int_>,
    ) {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_task_int_))
            .__vptr
            .get()
            .run;
        __f(this, __a0)
    }
}
impl Polymorphic for std___cpp2rust_task_int_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_task_int_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___cpp2rust_task_int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_task_int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_task_int_) {
        let __p = (__p as *mut std___cpp2rust_task_int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_task_int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_task_int_>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_task_int_);
        let __p = (__p as *mut std___cpp2rust_task_int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_task_int_ {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_task_int_>>) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_task_int_);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_task_int_::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_task_int_::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __vptr: VPtr<std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____VTable>, }
pub struct std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____VTable { pub __type: TypeInfo, pub __cast: unsafe fn(*mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ::std::any::TypeId) -> *mut (), pub __delete: unsafe fn(*mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ ), pub __destroy: unsafe fn(*mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ ), pub run: unsafe fn(LvalueRef<std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___>, LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >) , }
impl std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    const __VTABLE_0: std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____VTable = std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____VTable {__type: TypeInfo::of::<std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___>(c"St15__cpp2rust_taskINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEJEE"),__cast: |__this, __type| unsafe { let __p = __this; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |_| pure_virtual_call(),__destroy: |_| pure_virtual_call(),run: |__this, __a0,| pure_virtual_call(),};
    pub unsafe fn run_virtual(
        this: LvalueRef<
            std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
        __a0: LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ )).__vptr.get().run;
        __f(this, __a0)
    }
}
impl Polymorphic
    for std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    ) {
        let __p = (__p as *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let __p = (__p as *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
    }
}
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ { pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_ >, ) { let f = (f.as_ptr() as *mut std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_ ); std___cpp2rust_task_int_::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .clone() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_
{
    pub __base: std___cpp2rust_task_int_,
    f_: std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_,
}
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ { const __VTABLE_0: std___cpp2rust_task_int__VTable = std___cpp2rust_task_int__VTable {__type: TypeInfo::of::<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_>(c"St24__cpp2rust_task_functionISt15__cpp2rust_bindIZ4mainE3$_0JiiEEiJEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_, __base) as *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_task_int_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_task_int_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_, __base) as *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ );  ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_, __base) as *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, __a0,| unsafe { std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_::run(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_task_int_ ), std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_, __base) as *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ )), __a0,) },}; pub unsafe fn run_virtual(this: LvalueRef<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_>, __a0: LvalueRef<std___cpp2rust_future_state_int_ >,) { std___cpp2rust_task_int_::run_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ ), __base) as *mut std___cpp2rust_task_int_ )), __a0,) } }
impl Upcast<std___cpp2rust_task_int_> for std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ { unsafe fn upcast(__p: *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ ) -> *mut std___cpp2rust_task_int_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_task_int_ ) } }
impl Downcast<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_> for std___cpp2rust_task_int_ { unsafe fn downcast(__p: *mut std___cpp2rust_task_int_ ) -> *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_  { (derived_ptr!(__p, std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_, __base) as *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ ) } }
impl Polymorphic for std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_task_int_ ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ ) { let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_task_int_ ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_>) { let __p = (this.as_ptr() as *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ ); let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_task_int_ ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ { pub unsafe fn run ( this: LvalueRef<Self> , state: LvalueRef<std___cpp2rust_future_state_int_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ ); let state = (state.as_ptr() as *mut std___cpp2rust_future_state_int_ ); { temporary!(__tmp_93: FnPtr<fn() -> i32 > = ZeroInitialization::zero_init());( { temporary!(__tmp_93 = lambda! ( { let this_ : *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ = this ;
} , | | -> i32 { return __invoke_r_18 ( LvalueRef ::bind ( & mut ( * this_ ) . f_ ) , ) ;
} ) ); __cpp2rust_set_result_132 ( LvalueRef ::bind ( state ) , RvalueRef ::bind ( & mut __tmp_93 ) , ) } ) } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ ); std___cpp2rust_task_int_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .clone() ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ ); std___cpp2rust_task_int_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .clone() ); } }
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__ >, ) { let f = (f.as_ptr() as *mut std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__ ); std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .clone() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub __base:
        std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    f_: std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__,
}
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ { const __VTABLE_0: std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____VTable = std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____VTable {__type: TypeInfo::of::<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___>(c"St24__cpp2rust_task_functionISt15__cpp2rust_bindIZ4mainE3$_0JEENSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEJEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ );  ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, __a0,| unsafe { std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___::run(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ ), std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ )), __a0,) },}; pub unsafe fn run_virtual(this: LvalueRef<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___>, __a0: LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,) { std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___::run_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ ), __base) as *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ )), __a0,) } }
impl Upcast<std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn upcast(__p: *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ ) -> *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___  { (base_ptr!(__p, __base) as *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) } }
impl Downcast<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn downcast(__p: *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) -> *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___  { (derived_ptr!(__p, std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ ) } }
impl Polymorphic for std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ ) { let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___>) { let __p = (this.as_ptr() as *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ ); let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn run ( this: LvalueRef<Self> , state: LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ ); let state = (state.as_ptr() as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ ); { temporary!(__tmp_94: FnPtr<fn(*mut Vec<libc::c_char> ,)> = ZeroInitialization::zero_init());( { temporary!(__tmp_94 = lambda! ( { let this_ : *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ = this ;
} , | __return: *mut Vec<libc::c_char> , | { __invoke_r_19 ( __return , LvalueRef ::bind ( & mut ( * this_ ) . f_ ) , ) ;
return ;
;
} ) ); __cpp2rust_set_result_133 ( LvalueRef ::bind ( state ) , RvalueRef ::bind ( & mut __tmp_94 ) , ) } ) } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ ); std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .clone() ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ ); std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .clone() ); } }
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let f = (f.as_ptr() as *mut std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0)); std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_4(&raw mut (*this).f_, RvalueRef::bind(f )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __base : std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ , f_ : std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ , }
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ { const __VTABLE_0: std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____VTable = std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____VTable {__type: TypeInfo::of::<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___>(c"St24__cpp2rust_task_functionISt15__cpp2rust_bindIZ4mainE3$_0JPKcNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEEES9_JEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, __a0,| unsafe { std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___::run(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ ), std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ )), __a0,) },}; pub unsafe fn run_virtual(this: LvalueRef<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___>, __a0: LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,) { std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___::run_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ ), __base) as *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ )), __a0,) } }
impl Upcast<std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn upcast(__p: *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ ) -> *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___  { (base_ptr!(__p, __base) as *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) } }
impl Downcast<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn downcast(__p: *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) -> *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___  { (derived_ptr!(__p, std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ ) } }
impl Polymorphic for std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ ) { let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___>) { let __p = (this.as_ptr() as *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ ); let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn run ( this: LvalueRef<Self> , state: LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ ); let state = (state.as_ptr() as *mut std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ ); { temporary!(__tmp_95: FnPtr<fn(*mut Vec<libc::c_char> ,)> = ZeroInitialization::zero_init());( { temporary!(__tmp_95 = lambda! ( { let this_ : *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ = this ;
} , | __return: *mut Vec<libc::c_char> , | { __invoke_r_20 ( __return , LvalueRef ::bind ( & mut ( * this_ ) . f_ ) , ) ;
return ;
;
} ) ); __cpp2rust_set_result_134 ( LvalueRef ::bind ( state ) , RvalueRef ::bind ( & mut __tmp_95 ) , ) } ) } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ ); std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .clone() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ ); std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0)); std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_4(&raw mut (*this).f_, RvalueRef::bind(& mut ( * _a0 ) . f_ )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
 } }); } }
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___
{
    pub __base: std___cpp2rust_future_state_int_,
    f_: std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__,
    called_: std_atomic_bool_,
}
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ { const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>(c"St25__cpp2rust_deferred_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___, __base.__base) as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_int_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_future_state_int_ ).cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() { return (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___, __base.__base) as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___, __base.__base) as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, | unsafe { std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___::is_deferred(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_future_base ), std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___, __base.__base) as *const std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ )), ) },complete: |__this, | unsafe { std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___::complete(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_future_base ), std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___, __base.__base) as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ )), ) },}; pub unsafe fn is_deferred_virtual(this: LvalueRef<Const<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>>, )  -> bool { std___cpp2rust_future_base::is_deferred_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ), __base.__base) as *const std___cpp2rust_future_base )), ) } pub unsafe fn complete_virtual(this: LvalueRef<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>, ) { std___cpp2rust_future_base::complete_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ), __base.__base) as *mut std___cpp2rust_future_base )), ) } }
impl Upcast<std___cpp2rust_future_state_int_> for std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ { unsafe fn upcast(__p: *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ) -> *mut std___cpp2rust_future_state_int_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_future_state_int_ ) } }
impl Downcast<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___> for std___cpp2rust_future_state_int_ { unsafe fn downcast(__p: *mut std___cpp2rust_future_state_int_ ) -> *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___  { (derived_ptr!(__p, std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___, __base) as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ) } }
impl Upcast<std___cpp2rust_future_base> for std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ { unsafe fn upcast(__p: *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ) -> *mut std___cpp2rust_future_base  { (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base ) } }
impl Downcast<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___> for std___cpp2rust_future_base { unsafe fn downcast(__p: *mut std___cpp2rust_future_base ) -> *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___  { (derived_ptr!(__p, std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___, __base.__base) as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ) } }
impl Polymorphic for std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ) { let __p = (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>) { let __p = (this.as_ptr() as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ); let __p = (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ { pub unsafe fn constructor_1(this: *mut Self, f: RvalueRef<std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__ >, ) { let f = (f.as_ptr() as *mut std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__ ); std___cpp2rust_future_state_int_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___::__VTABLE_0)); std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__::constructor_4(&raw mut (*this).f_, RvalueRef::bind(f )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
 } }); std_atomic_bool_::constructor_2(&raw mut (*this).called_, false ) ;
} pub unsafe fn is_deferred ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ); return ! ( std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load ( LvalueRef::bind(&raw const ( * this ) . called_ . __base ) , (*libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_22)) , ) ) ;
} pub unsafe fn complete ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ); if ! ( std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::exchange ( LvalueRef::bind(&raw mut ( * this ) . called_ . __base ) , true , (*libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_22)) , ) ) { ( { let _state: *mut std___cpp2rust_future_state_int_  = & mut ( * this ) . __base ; let _f: *mut std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__  = & mut ( * this ) . f_ ; __cpp2rust_set_result_135 ( LvalueRef ::bind ( _state ) , LvalueRef ::bind ( _f ) , ) } ) ;
std___cpp2rust_future_base::finish ( LvalueRef::bind(&raw mut ( * this ) . __base . __base ) , ) ;
} } }
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___
{
    pub __base: std___cpp2rust_future_state_int_,
    f_: std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__,
    called_: std_atomic_bool_,
}
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ { const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>(c"St25__cpp2rust_deferred_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___, __base.__base) as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_int_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_future_state_int_ ).cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() { return (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___, __base.__base) as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___, __base.__base) as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, | unsafe { std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___::is_deferred(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_future_base ), std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___, __base.__base) as *const std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ )), ) },complete: |__this, | unsafe { std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___::complete(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_future_base ), std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___, __base.__base) as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ )), ) },}; pub unsafe fn is_deferred_virtual(this: LvalueRef<Const<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>>, )  -> bool { std___cpp2rust_future_base::is_deferred_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ), __base.__base) as *const std___cpp2rust_future_base )), ) } pub unsafe fn complete_virtual(this: LvalueRef<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>, ) { std___cpp2rust_future_base::complete_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ), __base.__base) as *mut std___cpp2rust_future_base )), ) } }
impl Upcast<std___cpp2rust_future_state_int_> for std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ { unsafe fn upcast(__p: *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ) -> *mut std___cpp2rust_future_state_int_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_future_state_int_ ) } }
impl Downcast<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___> for std___cpp2rust_future_state_int_ { unsafe fn downcast(__p: *mut std___cpp2rust_future_state_int_ ) -> *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___  { (derived_ptr!(__p, std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___, __base) as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ) } }
impl Upcast<std___cpp2rust_future_base> for std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ { unsafe fn upcast(__p: *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ) -> *mut std___cpp2rust_future_base  { (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base ) } }
impl Downcast<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___> for std___cpp2rust_future_base { unsafe fn downcast(__p: *mut std___cpp2rust_future_base ) -> *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___  { (derived_ptr!(__p, std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___, __base.__base) as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ) } }
impl Polymorphic for std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ) { let __p = (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>) { let __p = (this.as_ptr() as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ); let __p = (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ { pub unsafe fn constructor_1(this: *mut Self, f: RvalueRef<std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__ >, ) { let f = (f.as_ptr() as *mut std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__ ); std___cpp2rust_future_state_int_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___::__VTABLE_0)); std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__::constructor_4(&raw mut (*this).f_, RvalueRef::bind(f )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
 } }); std_atomic_bool_::constructor_2(&raw mut (*this).called_, false ) ;
} pub unsafe fn is_deferred ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ); return ! ( std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load ( LvalueRef::bind(&raw const ( * this ) . called_ . __base ) , (*libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_22)) , ) ) ;
} pub unsafe fn complete ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ); if ! ( std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::exchange ( LvalueRef::bind(&raw mut ( * this ) . called_ . __base ) , true , (*libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_22)) , ) ) { ( { let _state: *mut std___cpp2rust_future_state_int_  = & mut ( * this ) . __base ; let _f: *mut std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__  = & mut ( * this ) . f_ ; __cpp2rust_set_result_136 ( LvalueRef ::bind ( _state ) , LvalueRef ::bind ( _f ) , ) } ) ;
std___cpp2rust_future_base::finish ( LvalueRef::bind(&raw mut ( * this ) . __base . __base ) , ) ;
} } }
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___
{
    pub __base: std___cpp2rust_future_state_int_,
    f_: std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__,
    thread_: std_thread,
}
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ { const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>(c"St22__cpp2rust_async_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___, __base.__base) as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_int_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_future_state_int_ ).cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() { return (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___, __base.__base) as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___, __base.__base) as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, | unsafe { std___cpp2rust_future_base::is_deferred(LvalueRef::bind((__this.as_ptr() as *const std___cpp2rust_future_base )), ) },complete: |__this, | unsafe { std___cpp2rust_future_base::complete(LvalueRef::bind((__this.as_ptr() as *mut std___cpp2rust_future_base )), ) },}; }
impl Upcast<std___cpp2rust_future_state_int_> for std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ { unsafe fn upcast(__p: *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ) -> *mut std___cpp2rust_future_state_int_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_future_state_int_ ) } }
impl Downcast<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___> for std___cpp2rust_future_state_int_ { unsafe fn downcast(__p: *mut std___cpp2rust_future_state_int_ ) -> *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___  { (derived_ptr!(__p, std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___, __base) as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ) } }
impl Upcast<std___cpp2rust_future_base> for std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ { unsafe fn upcast(__p: *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ) -> *mut std___cpp2rust_future_base  { (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base ) } }
impl Downcast<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___> for std___cpp2rust_future_base { unsafe fn downcast(__p: *mut std___cpp2rust_future_base ) -> *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___  { (derived_ptr!(__p, std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___, __base.__base) as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ) } }
impl Polymorphic for std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ) { let __p = (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>) { let __p = (this.as_ptr() as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ); let __p = (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ { pub unsafe fn constructor_1(this: *mut Self, f: RvalueRef<std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__ >, ) { let f = (f.as_ptr() as *mut std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__ ); std___cpp2rust_future_state_int_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___::__VTABLE_0)); std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__::constructor_4(&raw mut (*this).f_, RvalueRef::bind(f )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
 } }); (&raw mut (*this).thread_).write(<std_thread >::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).thread_));
 } }); { temporary!(__tmp_97: MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,)> > = ZeroInitialization::zero_init());temporary!(__tmp_98: *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ = ZeroInitialization::zero_init());temporary!(__tmp_96: std_thread = ZeroInitialization::zero_init());( { temporary!(__tmp_96, std_thread::constructor_2_5(&raw mut __tmp_96, RvalueRef::bind(temporary!(__tmp_97 = MemberFunctionPointer::new ( Some(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___::run as unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,)) ) ) ), RvalueRef::bind(temporary!(__tmp_98 = this ) )) ); assign!(( * this ) . thread_  = RvalueRef(__tmp_96)) } ) } ;
} unsafe fn run ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ); ( { let _state: *mut std___cpp2rust_future_state_int_  = & mut ( * this ) . __base ; let _f: *mut std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__  = & mut ( * this ) . f_ ; __cpp2rust_set_result_135 ( LvalueRef ::bind ( _state ) , LvalueRef ::bind ( _f ) , ) } ) ;
std___cpp2rust_future_base::finish ( LvalueRef::bind(&raw mut ( * this ) . __base . __base ) , ) ;
} }
impl Destructible for std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ ); (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___::__VTABLE_0)); std_thread::join ( LvalueRef::bind(&raw mut ( * this ) . thread_ ) , ) ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).thread_));
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
} unsafe fn delete_object(this: *mut Self) { Self::delete_virtual(this) } }
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___
{
    pub __base: std___cpp2rust_future_state_int_,
    f_: std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__,
    thread_: std_thread,
}
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ { const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>(c"St22__cpp2rust_async_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___, __base.__base) as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_int_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_future_state_int_ ).cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() { return (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___, __base.__base) as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___, __base.__base) as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, | unsafe { std___cpp2rust_future_base::is_deferred(LvalueRef::bind((__this.as_ptr() as *const std___cpp2rust_future_base )), ) },complete: |__this, | unsafe { std___cpp2rust_future_base::complete(LvalueRef::bind((__this.as_ptr() as *mut std___cpp2rust_future_base )), ) },}; }
impl Upcast<std___cpp2rust_future_state_int_> for std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ { unsafe fn upcast(__p: *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ) -> *mut std___cpp2rust_future_state_int_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_future_state_int_ ) } }
impl Downcast<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___> for std___cpp2rust_future_state_int_ { unsafe fn downcast(__p: *mut std___cpp2rust_future_state_int_ ) -> *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___  { (derived_ptr!(__p, std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___, __base) as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ) } }
impl Upcast<std___cpp2rust_future_base> for std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ { unsafe fn upcast(__p: *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ) -> *mut std___cpp2rust_future_base  { (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base ) } }
impl Downcast<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___> for std___cpp2rust_future_base { unsafe fn downcast(__p: *mut std___cpp2rust_future_base ) -> *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___  { (derived_ptr!(__p, std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___, __base.__base) as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ) } }
impl Polymorphic for std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ) { let __p = (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>) { let __p = (this.as_ptr() as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ); let __p = (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ { pub unsafe fn constructor_1(this: *mut Self, f: RvalueRef<std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__ >, ) { let f = (f.as_ptr() as *mut std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__ ); std___cpp2rust_future_state_int_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___::__VTABLE_0)); std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__::constructor_4(&raw mut (*this).f_, RvalueRef::bind(f )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
 } }); (&raw mut (*this).thread_).write(<std_thread >::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).thread_));
 } }); { temporary!(__tmp_100: MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,)> > = ZeroInitialization::zero_init());temporary!(__tmp_101: *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ = ZeroInitialization::zero_init());temporary!(__tmp_99: std_thread = ZeroInitialization::zero_init());( { temporary!(__tmp_99, std_thread::constructor_2_6(&raw mut __tmp_99, RvalueRef::bind(temporary!(__tmp_100 = MemberFunctionPointer::new ( Some(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___::run as unsafe fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,)) ) ) ), RvalueRef::bind(temporary!(__tmp_101 = this ) )) ); assign!(( * this ) . thread_  = RvalueRef(__tmp_99)) } ) } ;
} unsafe fn run ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ); ( { let _state: *mut std___cpp2rust_future_state_int_  = & mut ( * this ) . __base ; let _f: *mut std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__  = & mut ( * this ) . f_ ; __cpp2rust_set_result_136 ( LvalueRef ::bind ( _state ) , LvalueRef ::bind ( _f ) , ) } ) ;
std___cpp2rust_future_base::finish ( LvalueRef::bind(&raw mut ( * this ) . __base . __base ) , ) ;
} }
impl Destructible for std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ ); (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___::__VTABLE_0)); std_thread::join ( LvalueRef::bind(&raw mut ( * this ) . thread_ ) , ) ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).thread_));
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
} unsafe fn delete_object(this: *mut Self) { Self::delete_virtual(this) } }
impl std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: TrueType,
        f: RvalueRef<FnPtr<fn() -> i32>>,
    ) {
        let f = (f.as_ptr() as *mut FnPtr<fn() -> i32>);
        (&raw mut (*this).f_).write((*f).move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
        (&raw mut (*this).args_).write(<std_tuple__>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__ {
    f_: FnPtr<fn() -> i32>,
    args_: std_tuple__,
}
impl std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__ {
    pub unsafe fn operator_call(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__);
        return std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__::call_3(
            LvalueRef::bind(this),
            <std___cpp2rust_indices__>::default(),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__);
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    unsafe fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__);
        return __invoke_12(RvalueRef::bind(&mut (*this).f_));
    }
}
impl std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: TrueType,
        f: RvalueRef<FnPtr<fn() -> i32>>,
    ) {
        let f = (f.as_ptr() as *mut FnPtr<fn() -> i32>);
        (&raw mut (*this).f_).write((*f).move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
        (&raw mut (*this).args_).write(<std_tuple__>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__ {
    f_: FnPtr<fn() -> i32>,
    args_: std_tuple__,
}
impl std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__ {
    pub unsafe fn operator_call(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__);
        return std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__::call_3(
            LvalueRef::bind(this),
            <std___cpp2rust_indices__>::default(),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__);
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    unsafe fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__);
        return __invoke_14(RvalueRef::bind(&mut (*this).f_));
    }
}
pub unsafe fn async_137(
    __return: *mut std_future_int_,
    mut policy: std_launch,
    f: RvalueRef<FnPtr<fn() -> i32>>,
) {
    let f = (f.as_ptr() as *mut FnPtr<fn() -> i32>);
    object!(
        call,
        std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__::constructor_1_1(
            TrueType,
            RvalueRef::bind(f)
        )
    );
    let mut state: std_shared_ptr_std___cpp2rust_future_state_int__ =
        <std_shared_ptr_std___cpp2rust_future_state_int__>::default();
    let _dtor_state = DestroyGuard::new(&raw mut state);
    if (({
        let _a: std_launch = policy;
        operator_bitand_130(_a, std_launch_async)
    }) == (std_launch_async))
    {
        std_shared_ptr_std___cpp2rust_future_state_int__::reset_26_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43_____void ( LvalueRef::bind(&raw mut state ) , { let __p: *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___  = Box::leak(Box::new(<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >::zero_init())); std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___::constructor_1(__p, RvalueRef::bind(& mut call )) ;
__p } , ) ;
    } else {
        std_shared_ptr_std___cpp2rust_future_state_int__::reset_26_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43_____void ( LvalueRef::bind(&raw mut state ) , { let __p: *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___  = Box::leak(Box::new(<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >::zero_init())); std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___::constructor_1(__p, RvalueRef::bind(& mut call )) ;
__p } , ) ;
    }
    {
        temporary!(__tmp_102: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
        std_future_int_::constructor_2(
            __return,
            ParameterObject::bind(temporary!(
                __tmp_102,
                std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
                    &raw mut __tmp_102,
                    RvalueRef::bind(&mut state)
                )
            )),
        )
    };
    return;
}
pub unsafe fn async_138(
    __return: *mut std_future_int_,
    mut policy: std_launch,
    f: RvalueRef<FnPtr<fn() -> i32>>,
) {
    let f = (f.as_ptr() as *mut FnPtr<fn() -> i32>);
    object!(
        call,
        std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__::constructor_1_1(
            TrueType,
            RvalueRef::bind(f)
        )
    );
    let mut state: std_shared_ptr_std___cpp2rust_future_state_int__ =
        <std_shared_ptr_std___cpp2rust_future_state_int__>::default();
    let _dtor_state = DestroyGuard::new(&raw mut state);
    if (({
        let _a: std_launch = policy;
        operator_bitand_130(_a, std_launch_async)
    }) == (std_launch_async))
    {
        std_shared_ptr_std___cpp2rust_future_state_int__::reset_26_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46_____void ( LvalueRef::bind(&raw mut state ) , { let __p: *mut std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___  = Box::leak(Box::new(<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >::zero_init())); std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___::constructor_1(__p, RvalueRef::bind(& mut call )) ;
__p } , ) ;
    } else {
        std_shared_ptr_std___cpp2rust_future_state_int__::reset_26_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46_____void ( LvalueRef::bind(&raw mut state ) , { let __p: *mut std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___  = Box::leak(Box::new(<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >::zero_init())); std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___::constructor_1(__p, RvalueRef::bind(& mut call )) ;
__p } , ) ;
    }
    {
        temporary!(__tmp_103: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
        std_future_int_::constructor_2(
            __return,
            ParameterObject::bind(temporary!(
                __tmp_103,
                std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
                    &raw mut __tmp_103,
                    RvalueRef::bind(&mut state)
                )
            )),
        )
    };
    return;
}
static mut category_128: libcc2rs::LazyStatic<std___cpp2rust_future_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_future_category = {
                let mut __v: std___cpp2rust_future_category = ZeroInitialization::zero_init();
                std___cpp2rust_future_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_128,
                )))
            });
            __static
        }
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_nullopt_t {
    __empty: u8,
}
impl std_nullopt_t {
    pub unsafe fn constructor_1(this: *mut Self, mut _a0: i32) {
        (&raw mut (*this).__empty).write(0);
    }
}
pub static mut nullopt_139: libcc2rs::LazyStatic<std_nullopt_t> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let mut __v: std_nullopt_t = ZeroInitialization::zero_init();
            std_nullopt_t::constructor_1(&raw mut __v, 0);
            __v
        }
    });
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: RvalueRef<Vec<libc::c_char>>) {
        let value = (value.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).value_).write(
            (Box::leak(Box::new(std::mem::replace((&mut (*value)), vec![0])))
                as *mut Vec<libc::c_char>),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    value_: *mut Vec<libc::c_char>,
}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: std_nullopt_t) {
        (&raw mut (*this).value_).write(std::ptr::null_mut());
    }
    pub unsafe fn operator_arrow_24(this: LvalueRef<Self>) -> *mut Vec<libc::c_char> {
        let this = (this.as_ptr() as *mut std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        return (*this).value_;
    }
    pub unsafe fn operator_deref_26(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this = (this.as_ptr() as *mut std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        return LvalueRef::bind(&mut (*(*this).value_));
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        return !(((*this).value_).is_null());
    }
}
impl Destructible
    for std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        {
            let __p = (*this).value_;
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
pub struct std_cpp2rust_optional_unusable {
    __empty: u8,
}
impl std_cpp2rust_optional_unusable {}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_std_function_void______false_ {
    pub __slots_: *mut *mut std_function_void____,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_function_void______false_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut slots: *mut *mut std_function_void____,
        mut mask: usize,
        mut position: usize,
    ) {
        (&raw mut (*this).__slots_).write(slots);
        (&raw mut (*this).__mask_).write(mask);
        (&raw mut (*this).__position_).write(position);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<std_function_void____> {
        let this =
            (this.as_ptr() as *const std___cpp2rust_deque_iterator_std_function_void______false_);
        return LvalueRef::bind(
            &mut (*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_std_function_void______false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_deque_iterator_std_function_void______false_);
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_std_function_void______false_ {
    type DifferenceType = isize;
    type ValueType = std_function_void____;
    type Pointer = *mut std_function_void____;
    type Reference = LvalueRef<std_function_void____>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_std_function_void______true_ {
    pub __slots_: *mut *mut std_function_void____,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_function_void______true_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut slots: *mut *mut std_function_void____,
        mut mask: usize,
        mut position: usize,
    ) {
        (&raw mut (*this).__slots_).write(slots);
        (&raw mut (*this).__mask_).write(mask);
        (&raw mut (*this).__position_).write(position);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_function_void____>> {
        let this =
            (this.as_ptr() as *const std___cpp2rust_deque_iterator_std_function_void______true_);
        return LvalueRef::bind(
            &(*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_std_function_void______true_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_deque_iterator_std_function_void______true_);
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_std_function_void______true_ {
    type DifferenceType = isize;
    type ValueType = std_function_void____;
    type Pointer = *const std_function_void____;
    type Reference = LvalueRef<Const<std_function_void____>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    pub __slots_: *mut *mut Vec<libc::c_char>,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_2(this: *mut Self, mut slots: *mut *mut Vec<libc::c_char> , mut mask: usize , mut position: usize , ) { (&raw mut (*this).__slots_).write(slots ); (&raw mut (*this).__mask_).write(mask ); (&raw mut (*this).__position_).write(position ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ ); return LvalueRef ::bind ( & mut ( * ( * ( * this ) . __slots_ . offset ( ( ( ( ( * this ) . __position_ ) & ( ( * this ) . __mask_ ) ) ) as isize ) ) ) ) ;
} pub unsafe fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ ); ( * this ) . __position_ .prefix_inc() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *mut Vec<libc::c_char> ; type Reference = LvalueRef<Vec<libc::c_char> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_
{
    pub __slots_: *mut *mut Vec<libc::c_char>,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub unsafe fn constructor_2(this: *mut Self, mut slots: *mut *mut Vec<libc::c_char> , mut mask: usize , mut position: usize , ) { (&raw mut (*this).__slots_).write(slots ); (&raw mut (*this).__mask_).write(mask ); (&raw mut (*this).__position_).write(position ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Vec<libc::c_char> >> { let this = (this.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ ); return LvalueRef ::bind ( & ( * ( * ( * this ) . __slots_ . offset ( ( ( ( ( * this ) . __position_ ) & ( ( * this ) . __mask_ ) ) ) as isize ) ) ) ) ;
} pub unsafe fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ ); ( * this ) . __position_ .prefix_inc() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *const Vec<libc::c_char> ; type Reference = LvalueRef<Const<Vec<libc::c_char> >>; type IteratorCategory = RandomAccessIteratorTag ; }
pub unsafe fn operator_eq_140(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_function_void______true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_function_void______true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_deque_iterator_std_function_void______true_);
    let b = (b.as_ptr() as *const std___cpp2rust_deque_iterator_std_function_void______true_);
    return (((*a).__position_) == ((*b).__position_));
}
pub unsafe fn operator_eq_141(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_function_void______false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_function_void______false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_deque_iterator_std_function_void______false_);
    let b = (b.as_ptr() as *const std___cpp2rust_deque_iterator_std_function_void______false_);
    return (((*a).__position_) == ((*b).__position_));
}
pub unsafe fn operator_eq_142(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ );
    let b = (b.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ );
    return (((*a).__position_) == ((*b).__position_));
}
pub unsafe fn operator_eq_143(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ );
    return (((*a).__position_) == ((*b).__position_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_deque_std_function_void______std_allocator_std_function_void______ {
    slots_: *mut *mut std_function_void____,
    capacity_: usize,
    first_: usize,
    size_: usize,
    allocator_: CxxAllocator<std_function_void____>,
}
impl std_deque_std_function_void______std_allocator_std_function_void______ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: LvalueRef<
            Const<std_deque_std_function_void______std_allocator_std_function_void______>,
        >,
    ) {
        let other = (other.as_ptr()
            as *const std_deque_std_function_void______std_allocator_std_function_void______);
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        __cpp2rust_copied_83(
            &raw mut (*this).allocator_,
            LvalueRef::bind(&(*other).allocator_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
        ({
            let _first: std___cpp2rust_deque_iterator_std_function_void______true_ =
                std_deque_std_function_void______std_allocator_std_function_void______::begin_20(
                    LvalueRef::bind(&raw const (*other)),
                );
            let _last: std___cpp2rust_deque_iterator_std_function_void______true_ =
                std_deque_std_function_void______std_allocator_std_function_void______::end_23(
                    LvalueRef::bind(&raw const (*other)),
                );
            std_deque_std_function_void______std_allocator_std_function_void______::__append_70_class_std___cpp2rust_deque_iterator_class_std_function_void__void____true_ ( LvalueRef::bind(this ) , _first , _last , )
        });
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: RvalueRef<std_deque_std_function_void______std_allocator_std_function_void______>,
    ) {
        let other = (other.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        (&raw mut (*this).slots_).write((*other).slots_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).first_).write((*other).first_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
        (*other).slots_ = std::ptr::null_mut();
        (*other).capacity_ = 0_usize;
        (*other).first_ = 0_usize;
        (*other).size_ = 0_usize;
    }
    pub unsafe fn begin_19(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_deque_iterator_std_function_void______false_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        return std_deque_std_function_void______std_allocator_std_function_void______::__iterator(
            LvalueRef::bind((this).cast_const()),
            0_usize,
        );
    }
    pub unsafe fn begin_20(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_std_function_void______true_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *const std_deque_std_function_void______std_allocator_std_function_void______);
        return std_deque_std_function_void______std_allocator_std_function_void______::__const_iterator ( LvalueRef::bind(this ) , 0_usize , ) ;
    }
    pub unsafe fn end_22(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_deque_iterator_std_function_void______false_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        return ({
            let _index: usize = (*this).size_;
            std_deque_std_function_void______std_allocator_std_function_void______::__iterator(
                LvalueRef::bind((this).cast_const()),
                _index,
            )
        });
    }
    pub unsafe fn end_23(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_std_function_void______true_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *const std_deque_std_function_void______std_allocator_std_function_void______);
        return ({
            let _index: usize = (*this).size_;
            std_deque_std_function_void______std_allocator_std_function_void______::__const_iterator(
                LvalueRef::bind(this),
                _index,
            )
        });
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr()
            as *const std_deque_std_function_void______std_allocator_std_function_void______);
        return (((*this).size_) == (0_usize));
    }
    pub unsafe fn operator_index_37(
        this: LvalueRef<Self>,
        mut i: usize,
    ) -> LvalueRef<std_function_void____> {
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        return LvalueRef::bind(
            &mut (*(*(*this).slots_.offset(
                ((((*this).first_).wrapping_add(i)) & (((*this).capacity_).wrapping_sub(1_usize)))
                    as isize,
            ))),
        );
    }
    pub unsafe fn front_41(this: LvalueRef<Self>) -> LvalueRef<std_function_void____> {
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        return LvalueRef ::bind ( & mut ( * ((std_deque_std_function_void______std_allocator_std_function_void______ :: operator_index_37 ( LvalueRef::bind(&raw mut ( ( * this ) ) ) , 0_usize , ) ).as_ptr() as *mut std_function_void____ ) ) ) ;
    }
    pub unsafe fn back_43(this: LvalueRef<Self>) -> LvalueRef<std_function_void____> {
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        return LvalueRef ::bind ( & mut ( * ((( { let _i: usize  = ( ( * this ) . size_ ) . wrapping_sub ( 1_usize ) ; std_deque_std_function_void______std_allocator_std_function_void______ :: operator_index_37 ( LvalueRef::bind(&raw mut ( ( * this ) ) ) , _i , ) } ) ).as_ptr() as *mut std_function_void____ ) ) ) ;
    }
    pub unsafe fn push_back_45(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<std_function_void____>>,
    ) {
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        let value = (value.as_ptr() as *const std_function_void____);
        ({
            let _value: *mut std_function_void____  = std_deque_std_function_void______std_allocator_std_function_void______::__new_63_const_class_std_function_void__void___ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( value ) , ) ;
            std_deque_std_function_void______std_allocator_std_function_void______::__link_back(
                LvalueRef::bind(this),
                _value,
            )
        });
    }
    pub unsafe fn push_back_46(this: LvalueRef<Self>, value: RvalueRef<std_function_void____>) {
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        let value = (value.as_ptr() as *mut std_function_void____);
        ({
            let _value: *mut std_function_void____  = std_deque_std_function_void______std_allocator_std_function_void______::__new_63_class_std_function_void__void__ ( LvalueRef::bind(this ) , RvalueRef ::bind ( value ) , ) ;
            std_deque_std_function_void______std_allocator_std_function_void______::__link_back(
                LvalueRef::bind(this),
                _value,
            )
        });
    }
    pub unsafe fn pop_back(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        (*this).size_.prefix_dec();
        ({
            let _value: *mut std_function_void____ = (*(*this).slots_.offset(
                ((((*this).first_).wrapping_add((*this).size_))
                    & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
            ));
            std_deque_std_function_void______std_allocator_std_function_void______::__delete(
                LvalueRef::bind(this),
                _value,
            )
        });
    }
    pub unsafe fn pop_front(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        ({
            let _value: *mut std_function_void____ = (*(*this)
                .slots_
                .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize));
            std_deque_std_function_void______std_allocator_std_function_void______::__delete(
                LvalueRef::bind(this),
                _value,
            )
        });
        (*this).first_.prefix_inc();
        (*this).size_.prefix_dec();
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        'loop_: while (((*this).size_) > (0_usize)) {
            std_deque_std_function_void______std_allocator_std_function_void______::pop_front(
                LvalueRef::bind(this),
            );
        }
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut value: *mut std_function_void____) {
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        __cpp2rust_delete_79(LvalueRef::bind(&(*this).allocator_), value);
    }
    unsafe fn __swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_deque_std_function_void______std_allocator_std_function_void______>,
    ) {
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        let other = (other.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        swap(
            (&mut (*this).slots_).bind_lvalue(),
            (&mut (*other).slots_).bind_lvalue(),
        );
        swap(
            ((&mut (*this).capacity_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).capacity_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((&mut (*this).first_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).first_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
    }
    unsafe fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<std_deque_std_function_void______std_allocator_std_function_void______>,
    ) {
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        let other = (other.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        if ({
            let _a: *const CxxAllocator<std_function_void____> = &(*this).allocator_;
            let _b: *const CxxAllocator<std_function_void____> = &(*other).allocator_;
            __cpp2rust_same_allocator_86(LvalueRef::bind(_a), LvalueRef::bind(_b))
        }) {
            std_deque_std_function_void______std_allocator_std_function_void______::__swap(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        } else {
            {
                let mut position : std___cpp2rust_deque_iterator_std_function_void______false_ = std_deque_std_function_void______std_allocator_std_function_void______::begin_19 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
                'loop_: while {
                    temporary!(__tmp_104: std___cpp2rust_deque_iterator_std_function_void______false_ = ZeroInitialization::zero_init());
                    !({
                        let _a: *const std___cpp2rust_deque_iterator_std_function_void______false_ =
                            &position;
                        temporary!(__tmp_104 = std_deque_std_function_void______std_allocator_std_function_void______::end_22 ( LvalueRef::bind(&raw mut ( * other ) ) , ) );
                        operator_eq_141(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_104))
                    })
                } {
                    'for_body: {
                        std_deque_std_function_void______std_allocator_std_function_void______::push_back_46 ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_deque_iterator_std_function_void______false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut std_function_void____ ) ) ) , ) ;
                    }
                    std___cpp2rust_deque_iterator_std_function_void______false_::operator_inc_7(
                        LvalueRef::bind(&raw mut position),
                    );
                }
            }
            std_deque_std_function_void______std_allocator_std_function_void______::clear(
                LvalueRef::bind(&raw mut (*other)),
            );
        }
    }
    unsafe fn __iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_std_function_void______false_ {
        let this = (this.as_ptr()
            as *const std_deque_std_function_void______std_allocator_std_function_void______);
        return {
            let mut __v: std___cpp2rust_deque_iterator_std_function_void______false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_std_function_void______false_::constructor_2(
                &raw mut __v,
                (*this).slots_,
                ((*this).capacity_).wrapping_sub(1_usize),
                ((*this).first_).wrapping_add(index),
            );
            __v
        };
    }
    unsafe fn __const_iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_std_function_void______true_ {
        let this = (this.as_ptr()
            as *const std_deque_std_function_void______std_allocator_std_function_void______);
        return {
            let mut __v: std___cpp2rust_deque_iterator_std_function_void______true_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_std_function_void______true_::constructor_2(
                &raw mut __v,
                (*this).slots_,
                ((*this).capacity_).wrapping_sub(1_usize),
                ((*this).first_).wrapping_add(index),
            );
            __v
        };
    }
    unsafe fn __reserve_one(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        if (((*this).size_) < ((*this).capacity_)) {
            return;
        }
        let mut capacity: usize = if (((*this).capacity_) == (0_usize)) {
            8_usize
        } else {
            ((*this).capacity_).wrapping_mul(2_usize)
        };
        let mut slots: *mut *mut std_function_void____ = Box::leak(
            (0..capacity)
                .map(|_| std::ptr::null_mut())
                .collect::<Box<[*mut std_function_void____]>>(),
        )
        .as_mut_ptr();
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) {
                'for_body: {
                    (*slots.offset((i) as isize)) = (*(*this).slots_.offset(
                        ((((*this).first_).wrapping_add(i))
                            & (((*this).capacity_).wrapping_sub(1_usize)))
                            as isize,
                    ));
                }
                i.prefix_inc();
            }
        }
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut std_function_void____>(),
                )))
            }
        };
        (*this).slots_ = slots;
        (*this).capacity_ = capacity;
        (*this).first_ = 0_usize;
    }
    unsafe fn __link_back(this: LvalueRef<Self>, mut value: *mut std_function_void____) {
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        std_deque_std_function_void______std_allocator_std_function_void______::__reserve_one(
            LvalueRef::bind(this),
        );
        (*(*this).slots_.offset(
            ((((*this).first_).wrapping_add((*this).size_))
                & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
        )) = value;
        (*this).size_.prefix_inc();
    }
    pub unsafe fn assign_15_class_std___cpp2rust_deque_iterator_class_std_function_void__void____true__0(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_std_function_void______true_,
        mut last: std___cpp2rust_deque_iterator_std_function_void______true_,
    ) {
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        let mut assigned: usize = 0_usize;
        'loop_: while ((assigned) < ((*this).size_))
            && (!({
                let _a: *const std___cpp2rust_deque_iterator_std_function_void______true_ = &first;
                operator_eq_140(LvalueRef::bind(_a), LvalueRef::bind(&last))
            }))
        {
            assign!(( * ((std_deque_std_function_void______std_allocator_std_function_void______ :: operator_index_37 ( LvalueRef::bind(&raw mut ( ( * this ) ) ) , assigned , ) ).as_ptr() as *mut std_function_void____ ) )  = ( * ((std___cpp2rust_deque_iterator_std_function_void______true_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const std_function_void____ ) ) );
            assigned.prefix_inc();
            std___cpp2rust_deque_iterator_std_function_void______true_::operator_inc_7(
                LvalueRef::bind(&raw mut first),
            );
        }
        'loop_: while (((*this).size_) > (assigned)) {
            std_deque_std_function_void______std_allocator_std_function_void______::pop_back(
                LvalueRef::bind(this),
            );
        }
        std_deque_std_function_void______std_allocator_std_function_void______::__append_70_class_std___cpp2rust_deque_iterator_class_std_function_void__void____true_ ( LvalueRef::bind(this ) , first , last , ) ;
    }
    pub unsafe fn emplace_back_47_class__lambda_at_program_thread_pool_cpp_58_18_(
        this: LvalueRef<Self>,
        args: RvalueRef<FnPtr<fn()>>,
    ) -> LvalueRef<std_function_void____> {
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        let args = (args.as_ptr() as *mut FnPtr<fn()>);
        ({
            let _value: *mut std_function_void____  = std_deque_std_function_void______std_allocator_std_function_void______::__new_63_class__lambda_at_program_thread_pool_cpp_58_18_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( args ) , ) ;
            std_deque_std_function_void______std_allocator_std_function_void______::__link_back(
                LvalueRef::bind(this),
                _value,
            )
        });
        return LvalueRef::bind(
            ((std_deque_std_function_void______std_allocator_std_function_void______::back_43(
                LvalueRef::bind(this),
            ))
            .as_ptr() as *mut std_function_void____),
        );
    }
    pub unsafe fn emplace_back_47_class__lambda_at_program_thread_pool_cpp_58_18__2(
        this: LvalueRef<Self>,
        args: RvalueRef<FnPtr<fn()>>,
    ) -> LvalueRef<std_function_void____> {
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        let args = (args.as_ptr() as *mut FnPtr<fn()>);
        ({
            let _value: *mut std_function_void____  = std_deque_std_function_void______std_allocator_std_function_void______::__new_63_class__lambda_at_program_thread_pool_cpp_58_18__2 ( LvalueRef::bind(this ) , RvalueRef ::bind ( args ) , ) ;
            std_deque_std_function_void______std_allocator_std_function_void______::__link_back(
                LvalueRef::bind(this),
                _value,
            )
        });
        return LvalueRef::bind(
            ((std_deque_std_function_void______std_allocator_std_function_void______::back_43(
                LvalueRef::bind(this),
            ))
            .as_ptr() as *mut std_function_void____),
        );
    }
    pub unsafe fn emplace_back_47_class__lambda_at_program_thread_pool_cpp_58_18__3(
        this: LvalueRef<Self>,
        args: RvalueRef<FnPtr<fn()>>,
    ) -> LvalueRef<std_function_void____> {
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        let args = (args.as_ptr() as *mut FnPtr<fn()>);
        ({
            let _value: *mut std_function_void____  = std_deque_std_function_void______std_allocator_std_function_void______::__new_63_class__lambda_at_program_thread_pool_cpp_58_18__3 ( LvalueRef::bind(this ) , RvalueRef ::bind ( args ) , ) ;
            std_deque_std_function_void______std_allocator_std_function_void______::__link_back(
                LvalueRef::bind(this),
                _value,
            )
        });
        return LvalueRef::bind(
            ((std_deque_std_function_void______std_allocator_std_function_void______::back_43(
                LvalueRef::bind(this),
            ))
            .as_ptr() as *mut std_function_void____),
        );
    }
    unsafe fn __new_63_class__lambda_at_program_thread_pool_cpp_58_18_(
        this: LvalueRef<Self>,
        args: RvalueRef<FnPtr<fn()>>,
    ) -> *mut std_function_void____ {
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        let args = (args.as_ptr() as *mut FnPtr<fn()>);
        return __cpp2rust_new_element_72(
            LvalueRef::bind(&(*this).allocator_),
            RvalueRef::bind(args),
        );
    }
    unsafe fn __new_63_class__lambda_at_program_thread_pool_cpp_58_18__2(
        this: LvalueRef<Self>,
        args: RvalueRef<FnPtr<fn()>>,
    ) -> *mut std_function_void____ {
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        let args = (args.as_ptr() as *mut FnPtr<fn()>);
        return __cpp2rust_new_element_73(
            LvalueRef::bind(&(*this).allocator_),
            RvalueRef::bind(args),
        );
    }
    unsafe fn __new_63_class__lambda_at_program_thread_pool_cpp_58_18__3(
        this: LvalueRef<Self>,
        args: RvalueRef<FnPtr<fn()>>,
    ) -> *mut std_function_void____ {
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        let args = (args.as_ptr() as *mut FnPtr<fn()>);
        return __cpp2rust_new_element_74(
            LvalueRef::bind(&(*this).allocator_),
            RvalueRef::bind(args),
        );
    }
    unsafe fn __new_63_const_class_std_function_void__void___ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<std_function_void____>>,
    ) -> *mut std_function_void____ {
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        let args = (args.as_ptr() as *const std_function_void____);
        return __cpp2rust_new_element_76(
            LvalueRef::bind(&(*this).allocator_),
            LvalueRef::bind(args),
        );
    }
    unsafe fn __new_63_class_std_function_void__void__(
        this: LvalueRef<Self>,
        args: RvalueRef<std_function_void____>,
    ) -> *mut std_function_void____ {
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        let args = (args.as_ptr() as *mut std_function_void____);
        return __cpp2rust_new_element_77(
            LvalueRef::bind(&(*this).allocator_),
            RvalueRef::bind(args),
        );
    }
    unsafe fn __append_70_class_std___cpp2rust_deque_iterator_class_std_function_void__void____true_(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_std_function_void______true_,
        mut last: std___cpp2rust_deque_iterator_std_function_void______true_,
    ) {
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        'loop_: while !({
            let _a: *const std___cpp2rust_deque_iterator_std_function_void______true_ = &first;
            operator_eq_140(LvalueRef::bind(_a), LvalueRef::bind(&last))
        }) {
            std_deque_std_function_void______std_allocator_std_function_void______::push_back_45(
                LvalueRef::bind(this),
                LvalueRef::bind(
                    &(*((std___cpp2rust_deque_iterator_std_function_void______true_::operator_deref(
                        LvalueRef::bind(&raw const first),
                    ))
                    .as_ptr() as *const std_function_void____)),
                ),
            );
            std___cpp2rust_deque_iterator_std_function_void______true_::operator_inc_7(
                LvalueRef::bind(&raw mut first),
            );
        }
    }
}
impl Destructible for std_deque_std_function_void______std_allocator_std_function_void______ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        std_deque_std_function_void______std_allocator_std_function_void______::clear(
            LvalueRef::bind(this),
        );
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut std_function_void____>(),
                )))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
impl CopyAssignable for std_deque_std_function_void______std_allocator_std_function_void______ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_deque_std_function_void______std_allocator_std_function_void______>,
        >,
    ) -> LvalueRef<std_deque_std_function_void______std_allocator_std_function_void______> {
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        let other = (other.as_ptr()
            as *const std_deque_std_function_void______std_allocator_std_function_void______);
        if (((this).cast_const()) != (other)) {
            if ({
                let _a: *const CxxAllocator<std_function_void____> = &(*this).allocator_;
                let _b: *const CxxAllocator<std_function_void____> = &(*other).allocator_;
                __cpp2rust_replaces_allocator_94(LvalueRef::bind(_a), LvalueRef::bind(_b))
            }) {
                std_deque_std_function_void______std_allocator_std_function_void______::clear(
                    LvalueRef::bind(this),
                );
            }
            ({
                let _allocator: *mut CxxAllocator<std_function_void____> = &mut (*this).allocator_;
                let _other: *const CxxAllocator<std_function_void____> = &(*other).allocator_;
                __cpp2rust_copy_allocator_97(LvalueRef::bind(_allocator), LvalueRef::bind(_other))
            });
            ({
                let _first: std___cpp2rust_deque_iterator_std_function_void______true_  = std_deque_std_function_void______std_allocator_std_function_void______::begin_20 ( LvalueRef::bind(&raw const ( * other ) ) , ) ;
                let _last: std___cpp2rust_deque_iterator_std_function_void______true_ =
                    std_deque_std_function_void______std_allocator_std_function_void______::end_23(
                        LvalueRef::bind(&raw const (*other)),
                    );
                std_deque_std_function_void______std_allocator_std_function_void______::assign_15_class_std___cpp2rust_deque_iterator_class_std_function_void__void____true__0 ( LvalueRef::bind(this ) , _first , _last , )
            });
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_deque_std_function_void______std_allocator_std_function_void______ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_deque_std_function_void______std_allocator_std_function_void______>,
    ) -> LvalueRef<std_deque_std_function_void______std_allocator_std_function_void______> {
        let this = (this.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        let other = (other.as_ptr()
            as *mut std_deque_std_function_void______std_allocator_std_function_void______);
        if ((this) != (other)) {
            std_deque_std_function_void______std_allocator_std_function_void______::clear(
                LvalueRef::bind(this),
            );
            if ({
                let _a: *const CxxAllocator<std_function_void____> = &(*this).allocator_;
                let _b: *const CxxAllocator<std_function_void____> = &(*other).allocator_;
                __cpp2rust_takes_memory_89(LvalueRef::bind(_a), LvalueRef::bind(_b))
            }) {
                ({
                    let _allocator: *mut CxxAllocator<std_function_void____> =
                        &mut (*this).allocator_;
                    let _other: *mut CxxAllocator<std_function_void____> = &mut (*other).allocator_;
                    __cpp2rust_move_allocator_92(
                        LvalueRef::bind(_allocator),
                        LvalueRef::bind(_other),
                    )
                });
                std_deque_std_function_void______std_allocator_std_function_void______::__swap(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                std_deque_std_function_void______std_allocator_std_function_void______::__take(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    slots_: *mut *mut Vec<libc::c_char>,
    capacity_: usize,
    first_: usize,
    size_: usize,
    allocator_: CxxAllocator<Vec<libc::c_char>>,
}
impl std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).slots_).write(std::ptr::null_mut() ); (&raw mut (*this).capacity_).write(0_usize ); (&raw mut (*this).first_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); } pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) { let other = (other.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); (&raw mut (*this).slots_).write(std::ptr::null_mut() ); (&raw mut (*this).capacity_).write(0_usize ); (&raw mut (*this).first_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); __cpp2rust_copied_84 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( { let _first: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _last: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn constructor_9(this: *mut Self, other: RvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let other = (other.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); (&raw mut (*this).slots_).write(( * other ) . slots_ ); (&raw mut (*this).capacity_).write(( * other ) . capacity_ ); (&raw mut (*this).first_).write(( * other ) . first_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . slots_ = std::ptr::null_mut() ;
( * other ) . capacity_ = 0_usize ;
( * other ) . first_ = 0_usize ;
( * other ) . size_ = 0_usize ;
} pub unsafe fn begin_19 ( this: LvalueRef<Self> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__iterator ( LvalueRef::bind(( this ) .cast_const() ) , 0_usize , ) ;
} pub unsafe fn begin_20 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this ) , 0_usize , ) ;
} pub unsafe fn end_22 ( this: LvalueRef<Self> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return ( { let _index: usize  = ( * this ) . size_ ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__iterator ( LvalueRef::bind(( this ) .cast_const() ) , _index , ) } ) ;
} pub unsafe fn end_23 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return ( { let _index: usize  = ( * this ) . size_ ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this ) , _index , ) } ) ;
} pub unsafe fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return ( ( ( * this ) . size_ ) == ( 0_usize ) ) ;
} pub unsafe fn operator_index_37 ( this: LvalueRef<Self> , mut i : usize , ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return LvalueRef ::bind ( & mut ( * ( * ( * this ) . slots_ . offset ( ( ( ( ( ( ( * this ) . first_ ) . wrapping_add ( i ) ) ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) ) ) ;
} pub unsafe fn front_41 ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return LvalueRef ::bind ( & mut ( * ((std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_index_37 ( LvalueRef::bind(&raw mut ( ( * this ) ) ) , 0_usize , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) ;
} pub unsafe fn push_back_45 ( this: LvalueRef<Self> , value: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let value = (value.as_ptr() as *const Vec<libc::c_char> ); ( { let _value: *mut Vec<libc::c_char>  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_63_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( value ) , ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link_back ( LvalueRef::bind(this ) , _value , ) } ) ;
} pub unsafe fn push_back_46 ( this: LvalueRef<Self> , value: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let value = (value.as_ptr() as *mut Vec<libc::c_char> ); ( { let _value: *mut Vec<libc::c_char>  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_63_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( value ) , ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link_back ( LvalueRef::bind(this ) , _value , ) } ) ;
} pub unsafe fn pop_back ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); ( * this ) . size_ .prefix_dec() ;
( { let _value: *mut Vec<libc::c_char>  = ( * ( * this ) . slots_ . offset ( ( ( ( ( ( ( * this ) . first_ ) . wrapping_add ( ( * this ) . size_ ) ) ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this ) , _value , ) } ) ;
} pub unsafe fn pop_front ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); ( { let _value: *mut Vec<libc::c_char>  = ( * ( * this ) . slots_ . offset ( ( ( ( ( * this ) . first_ ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this ) , _value , ) } ) ;
( * this ) . first_ .prefix_inc() ;
( * this ) . size_ .prefix_dec() ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); 'loop_: while ( ( ( * this ) . size_ ) > ( 0_usize ) ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_front ( LvalueRef::bind(this ) , ) ;
} } unsafe fn __delete ( this: LvalueRef<Self> , mut value : *mut Vec<libc::c_char> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); __cpp2rust_delete_80 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , value , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); swap((& mut ( * this ) . slots_ ).bind_lvalue(), (& mut ( * other ) . slots_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . capacity_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . capacity_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . first_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . first_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ( { let _a: *const CxxAllocator<Vec<libc::c_char>>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_87 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_105: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = & position ; temporary!(__tmp_105 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_143 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_105 ) , ) } ) ) } { 'for_body: { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_46 ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) , ) ;
} std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_7 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return { let mut __v: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(&raw mut __v, ( * this ) . slots_ , ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) , ( ( * this ) . first_ ) . wrapping_add ( index ) ) ;
__v } ;
} unsafe fn __const_iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return { let mut __v: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(&raw mut __v, ( * this ) . slots_ , ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) , ( ( * this ) . first_ ) . wrapping_add ( index ) ) ;
__v } ;
} unsafe fn __reserve_one ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ( ( ( * this ) . size_ ) < ( ( * this ) . capacity_ ) ) { ;
return ;
;
} let mut capacity : usize = if ( ( ( * this ) . capacity_ ) == ( 0_usize ) ) { 8_usize } else { ( ( * this ) . capacity_ ) . wrapping_mul ( 2_usize ) } ;
;
;
let mut slots : *mut *mut Vec<libc::c_char> = Box::leak((0..capacity ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut Vec<libc::c_char> ]>>()) .as_mut_ptr() ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while ( ( i ) < ( ( * this ) . size_ ) ) { 'for_body: { ( * slots . offset ( ( i ) as isize ) ) = ( * ( * this ) . slots_ . offset ( ( ( ( ( ( ( * this ) . first_ ) . wrapping_add ( i ) ) ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) ;
} i .prefix_inc() ;
} } { let __p = ( * this ) . slots_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut Vec<libc::c_char> >()))) } } ;
( * this ) . slots_ = slots ;
( * this ) . capacity_ = capacity ;
( * this ) . first_ = 0_usize ;
} unsafe fn __link_back ( this: LvalueRef<Self> , mut value : *mut Vec<libc::c_char> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reserve_one ( LvalueRef::bind(this ) , ) ;
( * ( * this ) . slots_ . offset ( ( ( ( ( ( ( * this ) . first_ ) . wrapping_add ( ( * this ) . size_ ) ) ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) = value ;
( * this ) . size_ .prefix_inc() ;
} pub unsafe fn assign_15_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true__0 ( this: LvalueRef<Self> , mut first : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , mut last : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let mut assigned : usize = 0_usize ;
;
;
'loop_: while ( ( ( assigned ) < ( ( * this ) . size_ ) ) ) && ( ! ( ( { let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & first ; operator_eq_142 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) ) ) { match ((((std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_index_37 ( LvalueRef::bind(&raw mut ( ( * this ) ) ) , assigned , ) ).as_ptr() as *mut Vec<libc::c_char> )  as *mut Vec<libc::c_char> ), (((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const Vec<libc::c_char> )  as *const Vec<libc::c_char> ),) { (__tmp_106, __tmp_107,) => { {( * __tmp_106 ) = ((( * __tmp_107 ) ).clone()) ;
} } } ;
assigned .prefix_inc() ;
std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut first ) , ) ;
} 'loop_: while ( ( ( * this ) . size_ ) > ( assigned ) ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_back ( LvalueRef::bind(this ) , ) ;
} std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( LvalueRef::bind(this ) , first , last , ) ;
} unsafe fn __new_63_class_std_basic_string_char_ ( this: LvalueRef<Self> , args: RvalueRef<Vec<libc::c_char> >, ) -> *mut Vec<libc::c_char> { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let args = (args.as_ptr() as *mut Vec<libc::c_char> ); return __cpp2rust_new_element_75 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_63_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut Vec<libc::c_char> { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let args = (args.as_ptr() as *const Vec<libc::c_char> ); return __cpp2rust_new_element_78 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( this: LvalueRef<Self> , mut first : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , mut last : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); 'loop_: while ! ( ( { let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & first ; operator_eq_142 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_45 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * ((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) , ) ;
std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut first ) , ) ;
} } }
impl Destructible for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . slots_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut Vec<libc::c_char> >()))) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) -> LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { if ( { let _a: *const CxxAllocator<Vec<libc::c_char>>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_replaces_allocator_95 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this ) , ) ;
} ( { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_98 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
( { let _first: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _last: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::assign_15_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true__0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) -> LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ( ( this ) != ( ( other ) ) ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<Vec<libc::c_char>>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_90 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_93 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______
{
    c: std_deque_std_function_void______std_allocator_std_function_void______,
}
impl std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______ { pub unsafe fn constructor_1(this: *mut Self, ) { std_deque_std_function_void______std_allocator_std_function_void______::constructor_1(&raw mut (*this).c) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c));
 } }); } pub unsafe fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______ ); return std_deque_std_function_void______std_allocator_std_function_void______::empty ( LvalueRef::bind(&raw const ( * this ) . c ) , ) ;
} pub unsafe fn front_11 ( this: LvalueRef<Self> , ) -> LvalueRef<std_function_void____ > { let this = (this.as_ptr() as *mut std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______ ); return LvalueRef ::bind ( ((std_deque_std_function_void______std_allocator_std_function_void______::front_41 ( LvalueRef::bind(&raw mut ( * this ) . c ) , ) ).as_ptr() as *mut std_function_void____ ) ) ;
} pub unsafe fn pop ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______ ); std_deque_std_function_void______std_allocator_std_function_void______::pop_front ( LvalueRef::bind(&raw mut ( * this ) . c ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, _a0: LvalueRef<Const<std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______ >>, ) { let _a0 = (_a0.as_ptr() as *const std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______ ); std_deque_std_function_void______std_allocator_std_function_void______::constructor_7(&raw mut (*this).c, LvalueRef::bind(& ( * _a0 ) . c )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c));
 } }); } pub unsafe fn constructor_11(this: *mut Self, _a0: RvalueRef<std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______ >, ) { let _a0 = (_a0.as_ptr() as *mut std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______ ); std_deque_std_function_void______std_allocator_std_function_void______::constructor_9(&raw mut (*this).c, RvalueRef::bind(& mut ( * _a0 ) . c )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c));
 } }); } pub unsafe fn emplace_17_class__lambda_at_program_thread_pool_cpp_58_18_ ( this: LvalueRef<Self> , args: RvalueRef<FnPtr<fn()> >, ) -> LvalueRef<std_function_void____ > { let this = (this.as_ptr() as *mut std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______ ); let args = (args.as_ptr() as *mut FnPtr<fn()> ); return LvalueRef ::bind ( ((std_deque_std_function_void______std_allocator_std_function_void______::emplace_back_47_class__lambda_at_program_thread_pool_cpp_58_18_ ( LvalueRef::bind(&raw mut ( * this ) . c ) , RvalueRef ::bind ( args ) , ) ).as_ptr() as *mut std_function_void____ ) ) ;
} pub unsafe fn emplace_17_class__lambda_at_program_thread_pool_cpp_58_18__2 ( this: LvalueRef<Self> , args: RvalueRef<FnPtr<fn()> >, ) -> LvalueRef<std_function_void____ > { let this = (this.as_ptr() as *mut std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______ ); let args = (args.as_ptr() as *mut FnPtr<fn()> ); return LvalueRef ::bind ( ((std_deque_std_function_void______std_allocator_std_function_void______::emplace_back_47_class__lambda_at_program_thread_pool_cpp_58_18__2 ( LvalueRef::bind(&raw mut ( * this ) . c ) , RvalueRef ::bind ( args ) , ) ).as_ptr() as *mut std_function_void____ ) ) ;
} pub unsafe fn emplace_17_class__lambda_at_program_thread_pool_cpp_58_18__3 ( this: LvalueRef<Self> , args: RvalueRef<FnPtr<fn()> >, ) -> LvalueRef<std_function_void____ > { let this = (this.as_ptr() as *mut std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______ ); let args = (args.as_ptr() as *mut FnPtr<fn()> ); return LvalueRef ::bind ( ((std_deque_std_function_void______std_allocator_std_function_void______::emplace_back_47_class__lambda_at_program_thread_pool_cpp_58_18__3 ( LvalueRef::bind(&raw mut ( * this ) . c ) , RvalueRef ::bind ( args ) , ) ).as_ptr() as *mut std_function_void____ ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { c : std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub unsafe fn constructor_1(this: *mut Self, ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1(&raw mut (*this).c) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c));
 } }); } pub unsafe fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); return std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::empty ( LvalueRef::bind(&raw const ( * this ) . c ) , ) ;
} pub unsafe fn front_11 ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *mut std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); return LvalueRef ::bind ( ((std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::front_41 ( LvalueRef::bind(&raw mut ( * this ) . c ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ;
} pub unsafe fn push_16 ( this: LvalueRef<Self> , value: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); let value = (value.as_ptr() as *mut Vec<libc::c_char> ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_46 ( LvalueRef::bind(&raw mut ( * this ) . c ) , RvalueRef ::bind ( value ) , ) ;
} pub unsafe fn pop ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_front ( LvalueRef::bind(&raw mut ( * this ) . c ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, _a0: LvalueRef<Const<std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>, ) { let _a0 = (_a0.as_ptr() as *const std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_7(&raw mut (*this).c, LvalueRef::bind(& ( * _a0 ) . c )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c));
 } }); } pub unsafe fn constructor_11(this: *mut Self, _a0: RvalueRef<std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let _a0 = (_a0.as_ptr() as *mut std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_9(&raw mut (*this).c, RvalueRef::bind(& mut ( * _a0 ) . c )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c));
 } }); } }
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_shared_mutex {
    lock_: ::libc::pthread_rwlock_t,
}
impl std_shared_mutex {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).lock_).write(std::mem::zeroed());
    }
    pub unsafe fn lock(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_mutex);
        __cpp2rust_check_thread_104(libc::pthread_rwlock_wrlock(
            (&mut (*this).lock_ as *mut ::libc::pthread_rwlock_t),
        ));
    }
    pub unsafe fn try_lock(this: LvalueRef<Self>) -> bool {
        let this = (this.as_ptr() as *mut std_shared_mutex);
        return ((libc::pthread_rwlock_trywrlock(
            (&mut (*this).lock_ as *mut ::libc::pthread_rwlock_t),
        )) == (0));
    }
    pub unsafe fn unlock(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_mutex);
        libc::pthread_rwlock_unlock((&mut (*this).lock_ as *mut ::libc::pthread_rwlock_t));
    }
    pub unsafe fn lock_shared(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_mutex);
        __cpp2rust_check_thread_104(libc::pthread_rwlock_rdlock(
            (&mut (*this).lock_ as *mut ::libc::pthread_rwlock_t),
        ));
    }
    pub unsafe fn try_lock_shared(this: LvalueRef<Self>) -> bool {
        let this = (this.as_ptr() as *mut std_shared_mutex);
        return ((libc::pthread_rwlock_tryrdlock(
            (&mut (*this).lock_ as *mut ::libc::pthread_rwlock_t),
        )) == (0));
    }
    pub unsafe fn unlock_shared(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_mutex);
        libc::pthread_rwlock_unlock((&mut (*this).lock_ as *mut ::libc::pthread_rwlock_t));
    }
    pub unsafe fn native_handle(this: LvalueRef<Self>) -> *mut ::libc::pthread_rwlock_t {
        let this = (this.as_ptr() as *mut std_shared_mutex);
        return (&mut (*this).lock_ as *mut ::libc::pthread_rwlock_t);
    }
}
impl Destructible for std_shared_mutex {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_mutex);
        libc::pthread_rwlock_destroy((&mut (*this).lock_ as *mut ::libc::pthread_rwlock_t));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_shared_lock_std_shared_mutex_ {
    mutex_: *mut std_shared_mutex,
    owns_: bool,
}
impl std_shared_lock_std_shared_mutex_ {
    pub unsafe fn constructor_2(this: *mut Self, mutex: LvalueRef<std_shared_mutex>) {
        let mutex = (mutex.as_ptr() as *mut std_shared_mutex);
        (&raw mut (*this).mutex_).write((mutex));
        (&raw mut (*this).owns_).write(false);
        std_shared_lock_std_shared_mutex_::lock(LvalueRef::bind(this));
    }
    pub unsafe fn lock(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_lock_std_shared_mutex_);
        std_shared_lock_std_shared_mutex_::check(LvalueRef::bind((this).cast_const()));
        std_shared_mutex::lock_shared(LvalueRef::bind(&raw mut (*(*this).mutex_)));
        (*this).owns_ = true;
    }
    unsafe fn check(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std_shared_lock_std_shared_mutex_);
        if ((*this).mutex_).is_null() {
            __cpp2rust_check_thread_104(libc::EPERM);
        }
        if (*this).owns_ {
            __cpp2rust_check_thread_104(libc::EDEADLK);
        }
    }
}
impl Destructible for std_shared_lock_std_shared_mutex_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_shared_lock_std_shared_mutex_);
        if (*this).owns_ {
            std_shared_mutex::unlock_shared(LvalueRef::bind(&raw mut (*(*this).mutex_)));
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct Pool { ws_ : CxxVector<std_thread> , q_ : std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______ , m_ : std_mutex , cv_ : std_condition_variable , stop_ : bool , }
impl Pool {
    pub unsafe fn constructor_1(this: *mut Self, mut n: u32) {
        Constructor::construct((&raw mut (*this).ws_), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).ws_));
            }
        });
        std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______::constructor_1(&raw mut (*this).q_) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).q_));
            }
        });
        std_mutex::constructor_1(&raw mut (*this).m_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).m_));
            }
        });
        std_condition_variable::constructor_1(&raw mut (*this).cv_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).cv_));
            }
        });
        (&raw mut (*this).stop_).write(false);
        {
            let mut i: u32 = 0_u32;
            'loop_: while ((i) < (n)) {
                'for_body: {
                    &mut *CxxVector::emplace_back(
                        (&mut (*this).ws_).bind_lvalue(),
                        (<RvalueRef<FnPtr<fn()>>>::bind(
                            &mut (lambda!(
                                {
                                    let this_: *mut Pool = this;
                                },
                                || {
                                    'loop_: while true {
                                        let mut f: std_function_void____ =
                                            <std_function_void____>::default();
                                        let _dtor_f = DestroyGuard::new(&raw mut f);
                                        {
                                            object!(
                                                l,
                                                std_unique_lock_std_mutex_::constructor_2(
                                                    LvalueRef::bind(&mut (*this_).m_)
                                                )
                                            );
                                            ({
                                                let _predicate: FnPtr<fn() -> bool> = lambda!(
                                                    {
                                                        let this_: *mut Pool = this_;
                                                    },
                                                    || -> bool {
                                                        return ( ( * this_ ) . stop_ ) || ( ! ( std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______::empty ( LvalueRef::bind(&raw const ( * this_ ) . q_ ) , ) ) ) ;
                                                    }
                                                );
                                                std_condition_variable::wait_8_class__lambda_at_program_thread_pool_cpp_38_25_ ( LvalueRef::bind(&raw mut ( * this_ ) . cv_ ) , LvalueRef ::bind ( & mut l ) , _predicate , )
                                            });
                                            if ( ( * this_ ) . stop_ ) && ( std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______::empty ( LvalueRef::bind(&raw const ( * this_ ) . q_ ) , ) ) { ;
return ;
;
}
                                            assign!(f  = RvalueRef(( * ((std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______::front_11 ( LvalueRef::bind(&raw mut ( * this_ ) . q_ ) , ) ).as_ptr() as *mut std_function_void____ ) ) ));
                                            std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______::pop ( LvalueRef::bind(&raw mut ( * this_ ) . q_ ) , ) ;
                                        }
                                        std_function_void____::operator_call(LvalueRef::bind(
                                            &raw const f,
                                        ));
                                    }
                                }
                            )),
                        ),),
                    );
                }
                i.prefix_inc();
            }
        }
    }
    pub unsafe fn submit_2_class__lambda_at_program_thread_pool_cpp_129_29__int_ref_int(
        this: LvalueRef<Self>,
        __return: *mut std_future_int_,
        f: RvalueRef<FnPtr<fn(i32, i32) -> i32>>,
        a_1: LvalueRef<i32>,
        a_2: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr() as *mut Pool);
        let f = (f.as_ptr() as *mut FnPtr<fn(i32, i32) -> i32>);
        let a_1 = (a_1.as_ptr() as *mut i32);
        let a_2 = (a_2.as_ptr() as *mut i32);
        object!(t, (std_shared_ptr_std_packaged_task_int_____), |t| {
            temporary!(__tmp_108: std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_ = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_108 = bind_124(
                        RvalueRef::bind(f),
                        LvalueRef::bind(a_1),
                        RvalueRef::bind(a_2),
                    )
                );
                make_shared_108(t, RvalueRef::bind(&mut __tmp_108))
            })
        });
        object!(r, (std_future_int_), |r| {
            std_packaged_task_int____::get_future(
                LvalueRef::bind(
                    &raw mut (*std_shared_ptr_std_packaged_task_int_____::operator_arrow(
                        LvalueRef::bind(&raw const t),
                    )),
                ),
                r,
            )
        });
        {
            object!(
                l,
                std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).m_))
            );
            if (*this).stop_ {
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_runtime_error =
                            Box::leak(Box::new(<std_runtime_error>::zero_init()));
                        std_runtime_error::constructor_2(__p, c"stopped".as_ptr());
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
                temporary!(__tmp_109: FnPtr<fn()> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_109 = lambda!(
                            {
                                #[copy_constructor(std_shared_ptr_std_packaged_task_int_____::constructor_10)] #[move_constructor(std_shared_ptr_std_packaged_task_int_____::constructor_12)] let t : std_shared_ptr_std_packaged_task_int_____ = { let mut __v: std_shared_ptr_std_packaged_task_int_____  = ZeroInitialization::zero_init(); std_shared_ptr_std_packaged_task_int_____::constructor_10(&raw mut __v, LvalueRef::bind(& t )) ;
__v } ;
                            },
                            || {
                                std_packaged_task_int____ :: operator_call ( LvalueRef::bind(&raw mut ( ( * ((std_shared_ptr_std_packaged_task_int_____ :: operator_deref ( LvalueRef::bind(&raw const t ) , ) ).as_ptr() as *mut std_packaged_task_int____ ) ) ) ) , ) ;
                            }
                        )
                    );
                    std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______::emplace_17_class__lambda_at_program_thread_pool_cpp_58_18_ ( LvalueRef::bind(&raw mut ( * this ) . q_ ) , RvalueRef ::bind ( & mut __tmp_109 ) , )
                })
            };
        }
        std_condition_variable::notify_one(LvalueRef::bind(&raw mut (*this).cv_));
        std_future_int_::constructor_3(__return, RvalueRef::bind(&mut r));
        return;
    }
    pub unsafe fn submit_2_class__lambda_at_program_thread_pool_cpp_135_18_(
        this: LvalueRef<Self>,
        __return: *mut std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char>)>>,
    ) {
        let this = (this.as_ptr() as *mut Pool);
        let f = (f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>)>);
        object!(t, (std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ), |t| { temporary!(__tmp_110: std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__ = ZeroInitialization::zero_init());( { temporary!(__tmp_110 = bind_125 ( RvalueRef ::bind ( f ) , ) ); make_shared_110 ( t , RvalueRef ::bind ( & mut __tmp_110 ) , ) } )  });
        object!(
            r,
            (std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___),
            |r| {
                std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______::get_future ( LvalueRef::bind(&raw mut ( * std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ :: operator_arrow ( LvalueRef::bind(&raw const t ) , ) ) ) , r , )
            }
        );
        {
            object!(
                l,
                std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).m_))
            );
            if (*this).stop_ {
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_runtime_error =
                            Box::leak(Box::new(<std_runtime_error>::zero_init()));
                        std_runtime_error::constructor_2(__p, c"stopped".as_ptr());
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
                temporary!(__tmp_111: FnPtr<fn()> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_111 = lambda!(
                            {
                                #[copy_constructor(std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::constructor_10)] #[move_constructor(std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::constructor_12)] let t : std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ = { let mut __v: std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______  = ZeroInitialization::zero_init(); std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::constructor_10(&raw mut __v, LvalueRef::bind(& t )) ;
__v } ;
                            },
                            || {
                                std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ :: operator_call ( LvalueRef::bind(&raw mut ( ( * ((std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ :: operator_deref ( LvalueRef::bind(&raw const t ) , ) ).as_ptr() as *mut std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ ) ) ) ) , ) ;
                            }
                        )
                    );
                    std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______::emplace_17_class__lambda_at_program_thread_pool_cpp_58_18__2 ( LvalueRef::bind(&raw mut ( * this ) . q_ ) , RvalueRef ::bind ( & mut __tmp_111 ) , )
                })
            };
        }
        std_condition_variable::notify_one(LvalueRef::bind(&raw mut (*this).cv_));
        std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3(__return, RvalueRef::bind(& mut r )) ;
        return;
    }
    pub unsafe fn submit_2_class__lambda_at_program_thread_pool_cpp_142_18__const_char__ref_arr4arr_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        __return: *mut std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        f: RvalueRef<
            FnPtr<
                fn(
                    *mut Vec<libc::c_char>,
                    ParameterObject<Vec<libc::c_char>>,
                    LvalueRef<Const<Vec<libc::c_char>>>,
                ),
            >,
        >,
        a_1: *const [libc::c_char; 4],
        a_2: RvalueRef<Vec<libc::c_char>>,
    ) {
        let this = (this.as_ptr() as *mut Pool);
        let f = (f.as_ptr()
            as *mut FnPtr<
                fn(
                    *mut Vec<libc::c_char>,
                    ParameterObject<Vec<libc::c_char>>,
                    LvalueRef<Const<Vec<libc::c_char>>>,
                ),
            >);
        let a_2 = (a_2.as_ptr() as *mut Vec<libc::c_char>);
        object!(t, (std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ), |t| { temporary!(__tmp_112: std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());( { temporary!(__tmp_112, bind_126 ( &raw mut __tmp_112 , RvalueRef ::bind ( f ) , a_1 , RvalueRef ::bind ( a_2 ) , ) ); make_shared_112 ( t , RvalueRef ::bind ( & mut __tmp_112 ) , ) } )  });
        object!(
            r,
            (std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___),
            |r| {
                std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______::get_future ( LvalueRef::bind(&raw mut ( * std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ :: operator_arrow ( LvalueRef::bind(&raw const t ) , ) ) ) , r , )
            }
        );
        {
            object!(
                l,
                std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).m_))
            );
            if (*this).stop_ {
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_runtime_error =
                            Box::leak(Box::new(<std_runtime_error>::zero_init()));
                        std_runtime_error::constructor_2(__p, c"stopped".as_ptr());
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
                temporary!(__tmp_113: FnPtr<fn()> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_113 = lambda!(
                            {
                                #[copy_constructor(std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::constructor_10)] #[move_constructor(std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::constructor_12)] let t : std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ = { let mut __v: std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______  = ZeroInitialization::zero_init(); std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::constructor_10(&raw mut __v, LvalueRef::bind(& t )) ;
__v } ;
                            },
                            || {
                                std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ :: operator_call ( LvalueRef::bind(&raw mut ( ( * ((std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ :: operator_deref ( LvalueRef::bind(&raw const t ) , ) ).as_ptr() as *mut std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ ) ) ) ) , ) ;
                            }
                        )
                    );
                    std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______::emplace_17_class__lambda_at_program_thread_pool_cpp_58_18__3 ( LvalueRef::bind(&raw mut ( * this ) . q_ ) , RvalueRef ::bind ( & mut __tmp_113 ) , )
                })
            };
        }
        std_condition_variable::notify_one(LvalueRef::bind(&raw mut (*this).cv_));
        std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3(__return, RvalueRef::bind(& mut r )) ;
        return;
    }
}
impl Destructible for Pool {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut Pool);
        '__body: {
            {
                object!(
                    l,
                    std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).m_))
                );
                (*this).stop_ = true;
            }
            std_condition_variable::notify_all(LvalueRef::bind(&raw mut (*this).cv_));
            {
                let mut __begin1: RandomAccessIterator<std_thread> = ((*this).ws_).begin();
                let mut __end1: RandomAccessIterator<std_thread> = ((*this).ws_).end();
                'loop_: for _ in Iterator::new(
                    (&mut __begin1).bind_lvalue(),
                    (&mut __end1).bind_lvalue_const(),
                ) {
                    let w: *mut std_thread =
                        &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                            .as_ptr() as *mut std_thread));
                    std_thread::join(LvalueRef::bind(&raw mut (*w)));
                }
            }
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).cv_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).m_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).q_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).ws_));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct Channel_std_basic_string_char__std_char_traits_char___std_allocator_char___ { q_ : std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ , m_ : std_mutex , cv_ : std_condition_variable , closed_ : bool , }
impl Channel_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn send(this: LvalueRef<Self>, v: ParameterObject<Vec<libc::c_char>>) {
        let v = (v.as_ptr() as *mut Vec<libc::c_char>);
        let this = (this.as_ptr()
            as *mut Channel_std_basic_string_char__std_char_traits_char___std_allocator_char___);
        object!(
            l,
            std_scoped_lock_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).m_))
        );
        std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::push_16 ( LvalueRef::bind(&raw mut ( * this ) . q_ ) , RvalueRef ::bind ( v ) , ) ;
        std_condition_variable::notify_one(LvalueRef::bind(&raw mut (*this).cv_));
    }
    pub unsafe fn close(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut Channel_std_basic_string_char__std_char_traits_char___std_allocator_char___);
        object!(
            l,
            std_scoped_lock_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).m_))
        );
        (*this).closed_ = true;
        std_condition_variable::notify_all(LvalueRef::bind(&raw mut (*this).cv_));
    }
    pub unsafe fn recv(
        this: LvalueRef<Self>,
        __return: *mut std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    ) {
        let this = (this.as_ptr()
            as *mut Channel_std_basic_string_char__std_char_traits_char___std_allocator_char___);
        object!(
            l,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(&mut (*this).m_))
        );
        ({
            let _predicate: FnPtr<fn() -> bool> = lambda!(
                {
                    let this_ : *mut Channel_std_basic_string_char__std_char_traits_char___std_allocator_char___ = this ;
                },
                || -> bool {
                    return ( ( * this_ ) . closed_ ) || ( ! ( std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::empty ( LvalueRef::bind(&raw const ( * this_ ) . q_ ) , ) ) ) ;
                }
            );
            std_condition_variable::wait_8_class__lambda_at_program_thread_pool_cpp_92_17_(
                LvalueRef::bind(&raw mut (*this).cv_),
                LvalueRef::bind(&mut l),
                _predicate,
            )
        });
        if std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::empty ( LvalueRef::bind(&raw const ( * this ) . q_ ) , ) { std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(__return, (*libcc2rs::LazyStatic::get(&raw mut nullopt_139)) ) ;
return ;
;
}
        let mut v : Vec<libc::c_char> = std::mem::replace((&mut ( * ((std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::front_11 ( LvalueRef::bind(&raw mut ( * this ) . q_ ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ), vec![0]) ;
        let _dtor_v = DestroyGuard::new(&raw mut v);
        std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::pop ( LvalueRef::bind(&raw mut ( * this ) . q_ ) , ) ;
        std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_6_1(__return, RvalueRef::bind(& mut v )) ;
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_1(&raw mut (*this).q_) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).q_));
            }
        });
        std_mutex::constructor_1(&raw mut (*this).m_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).m_));
            }
        });
        std_condition_variable::constructor_1(&raw mut (*this).cv_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).cv_));
            }
        });
        (&raw mut (*this).closed_).write(false);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct Cache { m_ : std_shared_mutex , c_ : std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___ , miss_ : std_atomic_int_ , }
impl Cache {
    pub unsafe fn get(this: LvalueRef<Self>, mut n: i32) -> i64 {
        let this = (this.as_ptr() as *mut Cache);
        {
            object!(
                l,
                std_shared_lock_std_shared_mutex_::constructor_2(LvalueRef::bind(&mut (*this).m_))
            );
            {
                let mut it : std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::find_52 ( LvalueRef::bind(&raw mut ( * this ) . c_ . __base ) , LvalueRef ::bind ( & n ) , ) ;
                if {
                    temporary!(__tmp_114: std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ = ZeroInitialization::zero_init());
                    !({
                        let _a: *const std___cpp2rust_hash_iterator_std_pair_const_int__long___false_  = & it ;
                        temporary!(__tmp_114 = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::end_24 ( LvalueRef::bind(&raw mut ( * this ) . c_ . __base ) , ) );
                        operator_eq_123(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_114))
                    })
                } {
                    return (( * std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ :: operator_arrow ( LvalueRef::bind(&raw const it ) , ) ) ).1 ;
                }
            }
        }
        std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::operator_inc_10(
            LvalueRef::bind(&raw mut (*this).miss_.__base),
        );
        let mut v: i64 = 1_i64;
        {
            let mut i: i32 = 2;
            'loop_: while ((i) <= (n)) {
                'for_body: {
                    v *= (i as i64);
                }
                i.prefix_inc();
            }
        }
        object!(
            l,
            std_unique_lock_std_shared_mutex_::constructor_2(LvalueRef::bind(&mut (*this).m_))
        );
        return {
            temporary!(__tmp_115: (std___cpp2rust_hash_iterator_std_pair_const_int__long___false_, bool) = ZeroInitialization::zero_init());
            (( * std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_115, std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___::try_emplace_6_long_ref ( LvalueRef::bind(&raw mut ( * this ) . c_ ) , &raw mut __tmp_115 , LvalueRef ::bind ( & n ) , LvalueRef ::bind ( & mut v ) , ) ) ) ).0 ) , ) ) ).1
        };
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const Cache);
        object!(
            l,
            std_shared_lock_std_shared_mutex_::constructor_2(LvalueRef::bind(
                &mut (*(&raw const (*this).m_).cast_mut())
            ))
        );
        return std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::size ( LvalueRef::bind(&raw const ( * this ) . c_ . __base ) , ) ;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_shared_mutex::constructor_1(&raw mut (*this).m_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).m_));
            }
        });
        std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___::constructor_1(&raw mut (*this).c_) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c_));
            }
        });
        std_atomic_int_::constructor_2(&raw mut (*this).miss_, 0);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        object!(p, Pool::constructor_1(3_u32));
        object!(fs, (CxxVector<std_future_int_>), |fs| {
            Constructor::construct((fs), ())
        });
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (8)) {
                'for_body: {
                    {
                        temporary!(__tmp_117: FnPtr<fn(i32 ,i32 ,) -> i32 > = ZeroInitialization::zero_init());
                        temporary!(__tmp_118: i32 = ZeroInitialization::zero_init());
                        temporary!(__tmp_116: std_future_int_ = ZeroInitialization::zero_init());
                        CxxVector::push_back((& mut fs ).bind_lvalue(), (temporary!(__tmp_116, ( { temporary!(__tmp_117 = FnPtr::<fn(i32 ,i32 ,) -> i32 >::new ( | mut a : i32 , mut b : i32 , | -> i32 { unsafe { return ( ( a ) * ( b ) ) ;
} } ) ); let _a_1: *mut i32  = & mut i ; temporary!(__tmp_118 = ( ( i ) + ( 1 ) ) ); Pool::submit_2_class__lambda_at_program_thread_pool_cpp_129_29__int_ref_int ( LvalueRef::bind(&raw mut p ) , &raw mut __tmp_116 , RvalueRef ::bind ( & mut __tmp_117 ) , LvalueRef ::bind ( _a_1 ) , RvalueRef ::bind ( & mut __tmp_118 ) , ) } ) )).bind_rvalue())
                    };
                }
                i.prefix_inc();
            }
        }
        let mut s: i32 = 0;
        {
            let mut __begin1: RandomAccessIterator<std_future_int_> = (fs).begin();
            let mut __end1: RandomAccessIterator<std_future_int_> = (fs).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin1).bind_lvalue(),
                (&mut __end1).bind_lvalue_const(),
            ) {
                let f: *mut std_future_int_ = &mut (*((Indirection::indirection(
                    (&mut __begin1).bind_lvalue_const(),
                ))
                .as_ptr()
                    as *mut std_future_int_));
                s += std_future_int_::get(LvalueRef::bind(&raw mut (*f)));
            }
        }
        {
            {
                (*libcc2rs::cout_unsafe()).put((s));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        };
        object!(
            bad,
            (std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___),
            |bad| {
                temporary!(__tmp_119: FnPtr<fn(*mut Vec<libc::c_char> ,)> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_119 = FnPtr::<fn(*mut Vec<libc::c_char>)>::new(
                            |__return: *mut Vec<libc::c_char>| {
                                unsafe {
                                    ::libcc2rs::throw_unsafe(
                                        {
                                            let __p: *mut std_logic_error =
                                                Box::leak(Box::new(<std_logic_error>::zero_init()));
                                            std_logic_error::constructor_2(__p, c"boom".as_ptr());
                                            __p
                                        },
                                        "std::logic_error",
                                        [
                                            ("St11logic_error", |__p| Box::new(__p)),
                                            ("St9exception", |__p| {
                                                Box::new(
                                                    (base_ptr!(__p, __base) as *mut std_exception),
                                                )
                                            }),
                                        ],
                                    );
                                    panic!("ub: non-void function does not return a value")
                                }
                            }
                        )
                    );
                    Pool::submit_2_class__lambda_at_program_thread_pool_cpp_135_18_(
                        LvalueRef::bind(&raw mut p),
                        bad,
                        RvalueRef::bind(&mut __tmp_119),
                    )
                })
            }
        );
        match ::libcc2rs::catch::<()>(&["St9exception"], || unsafe {
            {
                temporary!(__tmp_120: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_120, std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::get ( LvalueRef::bind(&raw mut bad ) , &raw mut __tmp_120 , ) );
                }
            };
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                    let e: *const std_exception = __thrown;
                    {
                        {
                            let mut __tmp_121 =
                                { std_exception::what_virtual(LvalueRef::bind(&raw const (*e))) };
                            (*libcc2rs::cout_unsafe()).put_str(
                                ::std::ffi::CStr::from_ptr((__tmp_121) as *const libc::c_char)
                                    .to_bytes(),
                            );
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                        }
                    };
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
        object!(
            str,
            (std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___),
            |str| {
                temporary!(__tmp_122: FnPtr<fn(*mut Vec<libc::c_char> ,ParameterObject<Vec<libc::c_char> >,LvalueRef<Const<Vec<libc::c_char> >>,)> = ZeroInitialization::zero_init());
                temporary!(__tmp_123: Vec<libc::c_char> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_122 = FnPtr::<
                            fn(
                                *mut Vec<libc::c_char>,
                                ParameterObject<Vec<libc::c_char>>,
                                LvalueRef<Const<Vec<libc::c_char>>>,
                            ),
                        >::new(
                            |__return: *mut Vec<libc::c_char>,
                             a: ParameterObject<Vec<libc::c_char>>,
                             b: LvalueRef<Const<Vec<libc::c_char>>>| {
                                unsafe {
                                    let a = (a.as_ptr() as *mut Vec<libc::c_char>);
                                    let b = (b.as_ptr() as *const Vec<libc::c_char>);
                                    __return.write({
                                        let mut __s = ((*a).clone());
                                        __s.append_chars((*b).chars());
                                        __s
                                    });
                                    return;
                                }
                            }
                        )
                    );
                    temporary!(
                        __tmp_123 = std::slice::from_raw_parts(
                            (c"cat".as_ptr()),
                            (0..)
                                .take_while(|&i| *(c"cat".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec()
                    );
                    Pool::submit_2_class__lambda_at_program_thread_pool_cpp_142_18__const_char__ref_arr4arr_class_std_basic_string_char_ ( LvalueRef::bind(&raw mut p ) , str , RvalueRef ::bind ( & mut __tmp_122 ) , & std::mem::transmute(*b"con\0") , RvalueRef ::bind ( & mut __tmp_123 ) , )
                })
            }
        );
        {
            temporary!(__tmp_124: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                {
                    ((*libcc2rs::cout_unsafe()) ).put_str(&string_bytes((&(*temporary!(__tmp_124, std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::get ( LvalueRef::bind(&raw mut str ) , &raw mut __tmp_124 , ) ) ) )));
                };
                {
                    (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                }
            }
        };
    }
    object!(
        ch,
        Channel_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(
        )
    );
    object!(prod, (std_thread), |prod| {
        temporary!(__tmp_125: FnPtr<fn()> = ZeroInitialization::zero_init());
        std_thread::constructor_2_2(
            prod,
            RvalueRef::bind(temporary!(
                __tmp_125 = lambda!(
                    {
                        let ch : *mut Channel_std_basic_string_char__std_char_traits_char___std_allocator_char___ = & mut ch ;
                    },
                    || {
                        {
                            let mut i: i32 = 0;
                            'loop_: while ((i) < (4)) {
                                'for_body: {
                                    {
                                        temporary!(__tmp_127: Vec<libc::c_char> = ZeroInitialization::zero_init());
                                        temporary!(__tmp_126: Vec<libc::c_char> = ZeroInitialization::zero_init());
                                        ({
                                            temporary!(
                                                __tmp_126 = {
                                                    let mut __s = ::std::slice::from_raw_parts(
                                                        (c"m".as_ptr()),
                                                        libc::strlen((c"m".as_ptr())),
                                                    )
                                                    .to_vec();
                                                    __s.extend_from_slice(
                                                        (&(*temporary!(
                                                            __tmp_127 = (i)
                                                                .format_into(
                                                                    &mut std::fmt::NumBuffer::new()
                                                                )
                                                                .bytes()
                                                                .map(|__b| __b as libc::c_char)
                                                                .chain([0])
                                                                .collect::<Vec<_>>()
                                                        ))),
                                                    );
                                                    __s
                                                }
                                            );
                                            Channel_std_basic_string_char__std_char_traits_char___std_allocator_char___::send ( LvalueRef::bind(&raw mut ( * ch ) ) , ParameterObject::bind(& mut __tmp_126) , )
                                        })
                                    };
                                }
                                i.prefix_inc();
                            }
                        }
                        Channel_std_basic_string_char__std_char_traits_char___std_allocator_char___::close ( LvalueRef::bind(&raw mut ( * ch ) ) , ) ;
                    }
                )
            )),
        )
    });
    let mut n: usize = 0_usize;
    'loop_: loop {
        object!(
            m,
            (std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___),
            |m| Channel_std_basic_string_char__std_char_traits_char___std_allocator_char___::recv(
                LvalueRef::bind(&raw mut ch),
                m,
            )
        );
        if ! ( std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::to_bool ( LvalueRef::bind(&raw const m ) , ) ) { break; }
        {
            {
                ((*libcc2rs::cout_unsafe()) ).put_str(&string_bytes((&( * ((std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_26 ( LvalueRef::bind(&raw mut m ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) )));
            };
            {
                (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
            }
        };
        n = ( ( n as u64 ) . wrapping_add ( ( ((( * ( std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_arrow_24 ( LvalueRef::bind(&raw mut m ) , ) ) .cast_const() ) ).len() - 1) as u64 ) ) ) as usize ;
    }
    std_thread::join(LvalueRef::bind(&raw mut prod));
    {
        {
            (*libcc2rs::cout_unsafe()).put((n as u64));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(c, Cache::constructor_1());
    object!(ts, (CxxVector<std_thread>), |ts| Constructor::construct(
        (ts),
        ()
    ));
    object!(tot, std_atomic_long_::constructor_2(0_i64));
    {
        let mut t: i32 = 0;
        'loop_: while ((t) < (4)) {
            'for_body: {
                &mut *CxxVector::emplace_back(
                    (&mut ts).bind_lvalue(),
                    (
                        <RvalueRef<FnPtr<fn()>>>::bind(
                            &mut (lambda!(
                                {
                                    let t: i32 = t;
                                    let tot: *mut std_atomic_long_ = &mut tot;
                                    let c: *mut Cache = &mut c;
                                },
                                || {
                                    {
                                        let mut i: i32 = 1;
                                        'loop_: while ((i) <= (10)) {
                                            'for_body: {
                                                std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__::fetch_add ( LvalueRef::bind(&raw mut ( * tot ) . __base ) , Cache::get ( LvalueRef::bind(&raw mut ( * c ) ) , ( ( ( ( ( ( ( i ) + ( t ) ) ) ) % ( 10 ) ) ) + ( 1 ) ) , ) , (*libcc2rs::LazyStatic::get(&raw mut memory_order_relaxed_21)) , ) ;
                                            }
                                            i.prefix_inc();
                                        }
                                    }
                                }
                            )),
                        ),
                        OverloadMarker::<1>,
                    ),
                );
            }
            t.prefix_inc();
        }
    }
    {
        let mut __begin1: RandomAccessIterator<std_thread> = (ts).begin();
        let mut __end1: RandomAccessIterator<std_thread> = (ts).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let t: *mut std_thread =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut std_thread));
            std_thread::join(LvalueRef::bind(&raw mut (*t)));
        }
    }
    {
        match (({
            {
                let mut __tmp_129 = {
                    std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__::to_i64(
                        LvalueRef::bind(&raw const tot.__base.__base),
                    )
                };
                (*libcc2rs::cout_unsafe()).put((__tmp_129));
            };
            {
                (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_128,) => {
                (*__tmp_128).put((Cache::size(LvalueRef::bind(&raw const c)) as u64));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(pr, std_promise_int_::constructor_1());
    object!(fut, (std_shared_future_int_), |fut| {
        temporary!(__tmp_130: std_future_int_ = ZeroInitialization::zero_init());
        std_future_int_::share(
            LvalueRef::bind(
                &mut (*(temporary!(
                    __tmp_130,
                    std___cpp2rust_promise_int_::get_future(
                        LvalueRef::bind(&raw mut pr.__base),
                        &raw mut __tmp_130,
                    )
                ))),
            ),
            fut,
        )
    });
    object!(a, (std_future_int_), |a| {
        temporary!(__tmp_131: FnPtr<fn() -> i32 > = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_131 = lambda!(
                    {
                        #[copy_constructor(std_shared_future_int_::constructor_4)]
                        #[move_constructor(std_shared_future_int_::constructor_5)]
                        let fut: std_shared_future_int_ = {
                            let mut __v: std_shared_future_int_ = ZeroInitialization::zero_init();
                            std_shared_future_int_::constructor_4(
                                &raw mut __v,
                                LvalueRef::bind(&fut),
                            );
                            __v
                        };
                    },
                    || -> i32 {
                        return ((*((std_shared_future_int_::get(LvalueRef::bind(&raw const fut)))
                            .as_ptr() as *const i32))
                            + (1));
                    }
                )
            );
            async_137(a, std_launch_async, RvalueRef::bind(&mut __tmp_131))
        })
    });
    object!(b, (std_future_int_), |b| {
        temporary!(__tmp_132: FnPtr<fn() -> i32 > = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_132 = lambda!(
                    {
                        #[copy_constructor(std_shared_future_int_::constructor_4)]
                        #[move_constructor(std_shared_future_int_::constructor_5)]
                        let fut: std_shared_future_int_ = {
                            let mut __v: std_shared_future_int_ = ZeroInitialization::zero_init();
                            std_shared_future_int_::constructor_4(
                                &raw mut __v,
                                LvalueRef::bind(&fut),
                            );
                            __v
                        };
                    },
                    || -> i32 {
                        return ((*((std_shared_future_int_::get(LvalueRef::bind(&raw const fut)))
                            .as_ptr() as *const i32))
                            * (2));
                    }
                )
            );
            async_138(b, std_launch_deferred, RvalueRef::bind(&mut __tmp_132))
        })
    });
    {
        temporary!(__tmp_133: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_133 = 20);
            std_promise_int_::set_value_8(
                LvalueRef::bind(&raw mut pr),
                RvalueRef::bind(&mut __tmp_133),
            )
        })
    };
    {
        {
            let mut __tmp_134 = {
                ((std_future_int_::get(LvalueRef::bind(&raw mut a)))
                    + (std_future_int_::get(LvalueRef::bind(&raw mut b))))
            };
            (*libcc2rs::cout_unsafe()).put((__tmp_134));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(once, std_once_flag::constructor_1());
    let mut calls: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                {
                    temporary!(__tmp_135: FnPtr<fn()> = ZeroInitialization::zero_init());
                    ({
                        temporary!(
                            __tmp_135 = lambda!(
                                {
                                    let calls: *mut i32 = &mut calls;
                                },
                                || {
                                    (*calls).prefix_inc();
                                }
                            )
                        );
                        call_once_107(LvalueRef::bind(&mut once), RvalueRef::bind(&mut __tmp_135))
                    })
                };
            }
            i.prefix_inc();
        }
    }
    {
        temporary!(__tmp_138: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_137: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        {
            match (({
                (*libcc2rs::cout_unsafe()).put((calls));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_136,) => {
                    (*__tmp_136).put(
                        (({
                            temporary!(
                                __tmp_137,
                                std_chrono_duration_long__std_ratio_1__1__::constructor_3_2(
                                    &raw mut __tmp_137,
                                    LvalueRef::bind(temporary!(__tmp_138 = 0))
                                )
                            );
                            std___cpp2rust_future_int_::wait_for_3_long_struct_std_ratio_1_(
                                LvalueRef::bind(&raw const fut.__base),
                                LvalueRef::bind(&mut __tmp_137),
                            )
                        }) == (std_future_status_ready)),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    {
        temporary!(__tmp_140: FnPtr<fn()> = ZeroInitialization::zero_init());
        temporary!(__tmp_139: std_thread = ZeroInitialization::zero_init());
        std_thread::join(LvalueRef::bind(
            &mut (*(temporary!(
                __tmp_139,
                std_thread::constructor_2_4(
                    &raw mut __tmp_139,
                    RvalueRef::bind(temporary!(
                        __tmp_140 = FnPtr::<fn()>::new(|| {
                            unsafe {
                                (*libcc2rs::LazyThreadLocal::get(&raw mut tl_144)) = 9;
                            }
                        })
                    ))
                )
            ))),
        ))
    };
    {
        {
            (*libcc2rs::cout_unsafe()).put((*libcc2rs::LazyThreadLocal::get(&raw mut tl_144)));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    0
}
static mut tl_144: libcc2rs::LazyThreadLocal<i32> = libcc2rs::LazyThreadLocal::new(|| unsafe { 5 });
pub unsafe fn make_exception_ptr_131(object: ParameterObject<std_future_error>) -> ExceptionPtr {
    let object = (object.as_ptr() as *mut std_future_error);
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_future_error =
                    Box::leak(Box::new(<std_future_error>::zero_init()));
                std_future_error::constructor_3(__p, LvalueRef::bind(object));
                __p
            },
            "std::future_error",
            [
                ("St12future_error", |__p| Box::new(__p)),
                ("St11logic_error", |__p| {
                    Box::new((base_ptr!(__p, __base) as *mut std_logic_error))
                }),
                ("St9exception", |__p| {
                    Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            return libcc2rs::current_exception();
        }
        _ => unreachable!(),
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn type_info_of_119(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        throwing___throw_bad_typeid_147();
    }
    {
        let mut node: *mut Node_145 = (*libcc2rs::LazyStatic::get(&raw mut first_146));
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
    (*libcc2rs::LazyStatic::get(&raw mut first_146)) = {
        let __p: *mut Node_145 = Box::leak(Box::new(<Node_145>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write((*libcc2rs::LazyStatic::get(&raw mut first_146)));
        };
        __p
    };
    return LvalueRef::bind(&(*(*libcc2rs::LazyStatic::get(&raw mut first_146))).info);
}
pub unsafe fn throwing___throw_bad_typeid_147() {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_bad_typeid = Box::leak(Box::new(<std_bad_typeid>::zero_init()));
            std_bad_typeid::constructor_1(__p);
            __p
        },
        "std::bad_typeid",
        [
            ("St10bad_typeid", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((base_ptr!(__p, __base) as *mut std_exception))
            }),
        ],
    );
}
pub unsafe fn throwing___throw_bad_function_call_118() {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_bad_function_call =
                Box::leak(Box::new(<std_bad_function_call>::zero_init()));
            std_bad_function_call::constructor_1(__p);
            __p
        },
        "std::bad_function_call",
        [
            ("St17bad_function_call", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((base_ptr!(__p, __base) as *mut std_exception))
            }),
        ],
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_145 {
    pub info: std_type_info,
    pub next: *mut Node_145,
}
static mut first_146: libcc2rs::LazyStatic<*mut Node_145> =
    libcc2rs::LazyStatic::new(|| unsafe { std::ptr::null_mut() });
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
        let a = (a.as_ptr() as *mut CxxAllocator<Self>);
        let args = (args.as_ptr() as *mut FnPtr<fn()>);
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
        let a = (a.as_ptr() as *mut CxxAllocator<Self>);
        let args = (args.as_ptr() as *mut FnPtr<fn()>);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            std_thread::constructor_2_3(__p, RvalueRef::bind(args));
            __p
        });
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_
{
    type IndirectionResult = LvalueRef<(i32, i64)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i64)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, i64))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_thread_id {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_thread {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_thread::constructor_4(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_future_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_future_int_::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl MoveAssignable for std_future_int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_future_int_::move_assign is never defined")
    }
}
impl MoveAssignable
    for std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_packaged_task_int____ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_packaged_task_int____::move_assign is never defined")
    }
}
impl MoveAssignable
    for std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_promise_int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_promise_int_::move_assign is never defined")
    }
}
impl MoveAssignable for std_shared_lock_std_shared_mutex_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_lock_std_shared_mutex_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_std_packaged_task_int_____ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_std_packaged_task_int_____::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_std_packaged_task_int_____ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_std_packaged_task_int_____::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::copy_assign is never defined") } }
impl MoveAssignable for std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::move_assign is never defined") } }
impl MoveAssignable for std_unique_lock_std_mutex_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_lock_std_mutex_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_lock_std_shared_mutex_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_lock_std_shared_mutex_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
impl MoveAssignable
    for std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____::move_assign is never defined") } }
impl MoveAssignable
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____::move_assign is never defined") } }
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut memory_order_relaxed_21);
    libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_22);
    libcc2rs::LazyStatic::get(&raw mut is_steady_42);
    libcc2rs::LazyStatic::get(&raw mut is_steady_43);
    libcc2rs::LazyStatic::get(&raw mut nullopt_139);
}
