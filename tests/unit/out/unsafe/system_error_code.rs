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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_,
}
impl
    std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false__
{
}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false__ { type DifferenceType = isize ; type ValueType = (std_error_code, i32) ; type Pointer = *mut (std_error_code, i32) ; type Reference = LvalueRef<(std_error_code, i32) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___true__ { type DifferenceType = isize ; type ValueType = (std_error_code, i32) ; type Pointer = *const (std_error_code, i32) ; type Reference = LvalueRef<Const<(std_error_code, i32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_error_code_ {
    __empty: u8,
}
impl std_less_std_error_code_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_error_code>>,
        b: LvalueRef<Const<std_error_code>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_std_error_code_);
        let a = (a.as_ptr() as *const std_error_code);
        let b = (b.as_ptr() as *const std_error_code);
        return libcc2rs::is_lt(
            ({
                let _a: *const std_error_code = a;
                operator_cmp_0(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: u8,
}
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(std_error_code, i32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<std_error_code>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_error_code__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(std_error_code, i32)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const std_error_code);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_error_code__int__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_std_error_code__int__>::zero_init(),
                ));
            std___cpp2rust_tree_node_std_pair_const_std_error_code__int__::constructor_2_1(
                __p,
                (*args_1),
                LvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(std_error_code, i32)>>>,
    args: LvalueRef<Const<(std_error_code, i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_error_code__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(std_error_code, i32)>);
    let args = (args.as_ptr() as *const (std_error_code, i32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_error_code__int__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_std_error_code__int__>::zero_init(),
                ));
            std___cpp2rust_tree_node_std_pair_const_std_error_code__int__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<(std_error_code, i32)>>>,
    args: RvalueRef<(std_error_code, i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_error_code__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(std_error_code, i32)>);
    let args = (args.as_ptr() as *mut (std_error_code, i32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_error_code__int__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_std_error_code__int__>::zero_init(),
                ));
            std___cpp2rust_tree_node_std_pair_const_std_error_code__int__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_4(
    allocator: LvalueRef<Const<CxxAllocator<(std_error_code, i32)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_std_error_code__int__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(std_error_code, i32)>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_5(
    __return: *mut CxxAllocator<(std_error_code, i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(std_error_code, i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(std_error_code, i32)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_6(
    a: LvalueRef<Const<CxxAllocator<(std_error_code, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(std_error_code, i32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(std_error_code, i32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(std_error_code, i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_7(
    a: LvalueRef<Const<CxxAllocator<(std_error_code, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(std_error_code, i32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(std_error_code, i32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(std_error_code, i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_8(
    allocator: LvalueRef<CxxAllocator<(std_error_code, i32)>>,
    other: LvalueRef<CxxAllocator<(std_error_code, i32)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(std_error_code, i32)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(std_error_code, i32)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_9(
    allocator: LvalueRef<CxxAllocator<(std_error_code, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(std_error_code, i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(std_error_code, i32)>);
    let other = (other.as_ptr() as *const CxxAllocator<(std_error_code, i32)>);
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_error_code_ {
    __empty: u8,
}
impl std_hash_std_error_code_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        code: LvalueRef<Const<std_error_code>>,
    ) -> usize {
        let this = (this.as_ptr() as *const std_hash_std_error_code_);
        let code = (code.as_ptr() as *const std_error_code);
        return {
            temporary!(__tmp_0: std_hash_const_std_error_category_ptr_ = ZeroInitialization::zero_init());
            temporary!(__tmp_1: std_hash_int_ = ZeroInitialization::zero_init());
            ((std_hash_const_std_error_category_ptr_::operator_call(
                LvalueRef::bind(
                    &(*(temporary!(__tmp_0 = <std_hash_const_std_error_category_ptr_>::default()))),
                ),
                ((std_error_code::category(LvalueRef::bind(&raw const (*code)))).as_ptr()
                    as *const std_error_category),
            ))
            .wrapping_mul(31_usize))
            .wrapping_add(std_hash_int_::operator_call(
                LvalueRef::bind(&(*(temporary!(__tmp_1 = <std_hash_int_>::default())))),
                std_error_code::value(LvalueRef::bind(&raw const (*code))),
            ))
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_const_std_error_category_ptr_ {
    __empty: u8,
}
impl std_hash_const_std_error_category_ptr_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut p: *const std_error_category,
    ) -> usize {
        let this = (this.as_ptr() as *const std_hash_const_std_error_category_ptr_);
        return (p as usize);
    }
}
pub type std_errc = i32;
pub const std_errc_address_family_not_supported: std_errc = 97;
pub const std_errc_address_in_use: std_errc = 98;
pub const std_errc_address_not_available: std_errc = 99;
pub const std_errc_already_connected: std_errc = 106;
pub const std_errc_argument_list_too_long: std_errc = 7;
pub const std_errc_argument_out_of_domain: std_errc = 33;
pub const std_errc_bad_address: std_errc = 14;
pub const std_errc_bad_file_descriptor: std_errc = 9;
pub const std_errc_bad_message: std_errc = 74;
pub const std_errc_broken_pipe: std_errc = 32;
pub const std_errc_connection_aborted: std_errc = 103;
pub const std_errc_connection_already_in_progress: std_errc = 114;
pub const std_errc_connection_refused: std_errc = 111;
pub const std_errc_connection_reset: std_errc = 104;
pub const std_errc_cross_device_link: std_errc = 18;
pub const std_errc_destination_address_required: std_errc = 89;
pub const std_errc_device_or_resource_busy: std_errc = 16;
pub const std_errc_directory_not_empty: std_errc = 39;
pub const std_errc_executable_format_error: std_errc = 8;
pub const std_errc_file_exists: std_errc = 17;
pub const std_errc_file_too_large: std_errc = 27;
pub const std_errc_filename_too_long: std_errc = 36;
pub const std_errc_function_not_supported: std_errc = 38;
pub const std_errc_host_unreachable: std_errc = 113;
pub const std_errc_identifier_removed: std_errc = 43;
pub const std_errc_illegal_byte_sequence: std_errc = 84;
pub const std_errc_inappropriate_io_control_operation: std_errc = 25;
pub const std_errc_interrupted: std_errc = 4;
pub const std_errc_invalid_argument: std_errc = 22;
pub const std_errc_invalid_seek: std_errc = 29;
pub const std_errc_io_error: std_errc = 5;
pub const std_errc_is_a_directory: std_errc = 21;
pub const std_errc_message_size: std_errc = 90;
pub const std_errc_network_down: std_errc = 100;
pub const std_errc_network_reset: std_errc = 102;
pub const std_errc_network_unreachable: std_errc = 101;
pub const std_errc_no_buffer_space: std_errc = 105;
pub const std_errc_no_child_process: std_errc = 10;
pub const std_errc_no_link: std_errc = 67;
pub const std_errc_no_lock_available: std_errc = 37;
pub const std_errc_no_message_available: std_errc = 61;
pub const std_errc_no_message: std_errc = 42;
pub const std_errc_no_protocol_option: std_errc = 92;
pub const std_errc_no_space_on_device: std_errc = 28;
pub const std_errc_no_stream_resources: std_errc = 63;
pub const std_errc_no_such_device_or_address: std_errc = 6;
pub const std_errc_no_such_device: std_errc = 19;
pub const std_errc_no_such_file_or_directory: std_errc = 2;
pub const std_errc_no_such_process: std_errc = 3;
pub const std_errc_not_a_directory: std_errc = 20;
pub const std_errc_not_a_socket: std_errc = 88;
pub const std_errc_not_a_stream: std_errc = 60;
pub const std_errc_not_connected: std_errc = 107;
pub const std_errc_not_enough_memory: std_errc = 12;
pub const std_errc_not_supported: std_errc = 95;
pub const std_errc_operation_canceled: std_errc = 125;
pub const std_errc_operation_in_progress: std_errc = 115;
pub const std_errc_operation_not_permitted: std_errc = 1;
pub const std_errc_operation_not_supported: std_errc = 95;
pub const std_errc_operation_would_block: std_errc = 11;
pub const std_errc_owner_dead: std_errc = 130;
pub const std_errc_permission_denied: std_errc = 13;
pub const std_errc_protocol_error: std_errc = 71;
pub const std_errc_protocol_not_supported: std_errc = 93;
pub const std_errc_read_only_file_system: std_errc = 30;
pub const std_errc_resource_deadlock_would_occur: std_errc = 35;
pub const std_errc_resource_unavailable_try_again: std_errc = 11;
pub const std_errc_result_out_of_range: std_errc = 34;
pub const std_errc_state_not_recoverable: std_errc = 131;
pub const std_errc_stream_timeout: std_errc = 62;
pub const std_errc_text_file_busy: std_errc = 26;
pub const std_errc_timed_out: std_errc = 110;
pub const std_errc_too_many_files_open_in_system: std_errc = 23;
pub const std_errc_too_many_files_open: std_errc = 24;
pub const std_errc_too_many_links: std_errc = 31;
pub const std_errc_too_many_symbolic_link_levels: std_errc = 40;
pub const std_errc_value_too_large: std_errc = 75;
pub const std_errc_wrong_protocol_type: std_errc = 91;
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
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_error_code_enum_my_ {
    __empty: u8,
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
impl std_error_condition {
    pub unsafe fn constructor_3_1(this: *mut Self, mut e: std_errc) {
        this.write({
            temporary!(__tmp_2: std_error_condition = ZeroInitialization::zero_init());
            (*(temporary!(__tmp_2 = make_error_condition_10(e,))))
        });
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
            LvalueRef::bind(((generic_category_11()).as_ptr() as *const std_error_category)),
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
                category_: ((generic_category_11()).as_ptr() as *const std_error_category),
            }
        }
    }
}
impl std_error_code {
    pub unsafe fn constructor_3_1(this: *mut Self, mut e: my) {
        this.write({
            temporary!(__tmp_3: std_error_code = ZeroInitialization::zero_init());
            (*(temporary!(__tmp_3 = make_error_code_12(e,))))
        });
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
            LvalueRef::bind(((system_category_13()).as_ptr() as *const std_error_category)),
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
    pub unsafe fn operator_assign_5_enum_my(
        this: LvalueRef<Self>,
        mut e: my,
    ) -> LvalueRef<std_error_code> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_error_code);
        return LvalueRef::bind({
            (*this) = make_error_code_12(e);
            this
        });
    }
}
impl Default for std_error_code {
    fn default() -> Self {
        unsafe {
            std_error_code {
                value_: 0,
                category_: ((system_category_13()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn make_error_code_14(mut e: std_errc) -> std_error_code {
    return {
        let mut __v: std_error_code = ZeroInitialization::zero_init();
        std_error_code::constructor_2(
            &raw mut __v,
            (e as i32),
            LvalueRef::bind(((generic_category_11()).as_ptr() as *const std_error_category)),
        );
        __v
    };
}
pub unsafe fn make_error_condition_10(mut e: std_errc) -> std_error_condition {
    return {
        let mut __v: std_error_condition = ZeroInitialization::zero_init();
        std_error_condition::constructor_2(
            &raw mut __v,
            (e as i32),
            LvalueRef::bind(((generic_category_11()).as_ptr() as *const std_error_category)),
        );
        __v
    };
}
pub unsafe fn operator_eq_15(
    a: LvalueRef<Const<std_error_code>>,
    b: LvalueRef<Const<std_error_code>>,
) -> bool {
    let a = (a.as_ptr() as *const std_error_code);
    let b = (b.as_ptr() as *const std_error_code);
    return ({
        let __object = &raw const (*((std_error_code::category(LvalueRef::bind(&raw const (*a))))
            .as_ptr() as *const std_error_category));
        let _other: *const std_error_category =
            ((std_error_code::category(LvalueRef::bind(&raw const (*b)))).as_ptr()
                as *const std_error_category);
        std_error_category::operator_eq(LvalueRef::bind(__object), LvalueRef::bind(_other))
    }) && ((std_error_code::value(LvalueRef::bind(&raw const (*a))))
        == (std_error_code::value(LvalueRef::bind(&raw const (*b)))));
}
pub unsafe fn operator_eq_16(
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
pub unsafe fn operator_eq_17(
    a: LvalueRef<Const<std_error_code>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = (a.as_ptr() as *const std_error_code);
    let b = (b.as_ptr() as *const std_error_condition);
    return ({
        let __object = &raw const (*((std_error_code::category(LvalueRef::bind(&raw const (*a))))
            .as_ptr() as *const std_error_category));
        let _code: i32 = std_error_code::value(LvalueRef::bind(&raw const (*a)));
        std_error_category::equivalent_8_virtual(
            LvalueRef::bind(__object),
            _code,
            LvalueRef::bind(b),
        )
    }) || ({
        let __object = &raw const (*((std_error_condition::category(LvalueRef::bind(
            &raw const (*b),
        )))
        .as_ptr() as *const std_error_category));
        let _condition: i32 = std_error_condition::value(LvalueRef::bind(&raw const (*b)));
        std_error_category::equivalent_9_virtual(
            LvalueRef::bind(__object),
            LvalueRef::bind(a),
            _condition,
        )
    });
}
pub unsafe fn operator_cmp_0(
    a: LvalueRef<Const<std_error_code>>,
    b: LvalueRef<Const<std_error_code>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_error_code);
    let b = (b.as_ptr() as *const std_error_code);
    let mut order: libcc2rs::StrongOrdering = ({
        let __object = &raw const (*((std_error_code::category(LvalueRef::bind(&raw const (*a))))
            .as_ptr() as *const std_error_category));
        let _other: *const std_error_category =
            ((std_error_code::category(LvalueRef::bind(&raw const (*b)))).as_ptr()
                as *const std_error_category);
        std_error_category::operator_cmp(LvalueRef::bind(__object), LvalueRef::bind(_other))
    });
    return if !(libcc2rs::is_eq((order))) {
        order
    } else {
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_error_code::value(LvalueRef::bind(&raw const (*a)))),
            &(std_error_code::value(LvalueRef::bind(&raw const (*b)))),
        ))
    };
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
            temporary!(__tmp_4: std_error_condition = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_4 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_16(LvalueRef::bind(&mut __tmp_4), LvalueRef::bind(condition))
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
            let mut __tmp_5 = { (libc::strerror((code))).cast_const() };
            std::slice::from_raw_parts(
                (__tmp_5),
                (0..).take_while(|&i| *(__tmp_5).add(i) != 0).count() + 1,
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
            let mut __tmp_6 = { (libc::strerror((code))).cast_const() };
            std::slice::from_raw_parts(
                (__tmp_6),
                (0..).take_while(|&i| *(__tmp_6).add(i) != 0).count() + 1,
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
                LvalueRef::bind(((generic_category_11()).as_ptr() as *const std_error_category)),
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
pub unsafe fn generic_category_11() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_18);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_18)).__base);
}
pub unsafe fn system_category_13() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_19);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_19)).__base);
}
pub unsafe fn operator_shl_20(
    os: LvalueRef<Stream>,
    code: LvalueRef<Const<std_error_code>>,
) -> LvalueRef<Stream> {
    let os = (os.as_ptr() as *mut Stream);
    let code = (code.as_ptr() as *const std_error_code);
    return LvalueRef::bind(
        &mut (*match (({
            {
                let mut __tmp_8 = {
                    std_error_category::name_virtual(LvalueRef::bind(
                        &raw const (*((std_error_code::category(LvalueRef::bind(
                            &raw const (*code),
                        )))
                        .as_ptr()
                            as *const std_error_category)),
                    ))
                };
                (*os).put_str(
                    ::std::ffi::CStr::from_ptr((__tmp_8) as *const libc::c_char).to_bytes(),
                );
            };
            {
                (*os).put((':' as libc::c_char));
                &raw mut (*os)
            }
        } as *mut Stream),)
        {
            (__tmp_7,) => {
                (*__tmp_7).put((std_error_code::value(LvalueRef::bind(&raw const (*code)))));
                &mut (*__tmp_7)
            }
        }),
    );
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
            temporary!(__tmp_9: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_9,
                    std_error_code::message(LvalueRef::bind(&raw const code), &raw mut __tmp_9,)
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
            temporary!(__tmp_11: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_10: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_10 = {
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
                                __tmp_11,
                                std_error_code::message(
                                    LvalueRef::bind(&raw const code),
                                    &raw mut __tmp_11,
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
            temporary!(__tmp_12: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                code,
                LvalueRef::bind(temporary!(
                    __tmp_12 = std::slice::from_raw_parts(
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
            temporary!(__tmp_13: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                    __v
                },
                LvalueRef::bind(temporary!(
                    __tmp_13 = std::slice::from_raw_parts(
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
static mut category_18: libcc2rs::LazyStatic<std___cpp2rust_generic_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_18,
                )))
            });
            __static
        }
    });
static mut category_19: libcc2rs::LazyStatic<std___cpp2rust_system_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_19,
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
pub struct std___cpp2rust_key_of_map_std_error_code__int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_error_code__int_ {
    pub unsafe fn key(
        value: LvalueRef<Const<(std_error_code, i32)>>,
    ) -> LvalueRef<Const<std_error_code>> {
        let value = (value.as_ptr() as *const (std_error_code, i32));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_error_code__int____std_pair_const_std_error_code__int___std_allocator_std_pair_const_std_error_code__int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_std_error_code__int__,
    pub __allocator_: *mut CxxAllocator<(std_error_code, i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_error_code__int____std_pair_const_std_error_code__int___std_allocator_std_pair_const_std_error_code__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_error_code__int____std_pair_const_std_error_code__int___std_allocator_std_pair_const_std_error_code__int___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_error_code__int____std_pair_const_std_error_code__int___std_allocator_std_pair_const_std_error_code__int___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_error_code__int____std_pair_const_std_error_code__int___std_allocator_std_pair_const_std_error_code__int___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_error_code__int____std_pair_const_std_error_code__int___std_allocator_std_pair_const_std_error_code__int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_error_code__int____std_pair_const_std_error_code__int___std_allocator_std_pair_const_std_error_code__int___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_error_code__int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(std_error_code, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_error_code__int____std_pair_const_std_error_code__int___std_allocator_std_pair_const_std_error_code__int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_error_code__int____std_pair_const_std_error_code__int___std_allocator_std_pair_const_std_error_code__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_error_code__int____std_pair_const_std_error_code__int___std_allocator_std_pair_const_std_error_code__int___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_error_code__int____std_pair_const_std_error_code__int___std_allocator_std_pair_const_std_error_code__int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_error_code__int____std_pair_const_std_error_code__int___std_allocator_std_pair_const_std_error_code__int___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_error_code__int____std_pair_const_std_error_code__int___std_allocator_std_pair_const_std_error_code__int___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_error_code__int____std_pair_const_std_error_code__int___std_allocator_std_pair_const_std_error_code__int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_error_code__int____std_pair_const_std_error_code__int___std_allocator_std_pair_const_std_error_code__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_error_code__int____std_pair_const_std_error_code__int___std_allocator_std_pair_const_std_error_code__int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(std_error_code, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_error_code__int__  = ( * this ) . __node_ ; __cpp2rust_delete_4 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_error_code__int____std_pair_const_std_error_code__int___std_allocator_std_pair_const_std_error_code__int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_error_code__int____std_pair_const_std_error_code__int___std_allocator_std_pair_const_std_error_code__int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_error_code__int____std_pair_const_std_error_code__int___std_allocator_std_pair_const_std_error_code__int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_error_code__int____std_pair_const_std_error_code__int___std_allocator_std_pair_const_std_error_code__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_error_code__int____std_pair_const_std_error_code__int___std_allocator_std_pair_const_std_error_code__int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_error_code__int____std_pair_const_std_error_code__int___std_allocator_std_pair_const_std_error_code__int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_error_code__int____std_pair_const_std_error_code__int___std_allocator_std_pair_const_std_error_code__int____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_error_code__int____std_pair_const_std_error_code__int___std_allocator_std_pair_const_std_error_code__int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_error_code__int____std_pair_const_std_error_code__int___std_allocator_std_pair_const_std_error_code__int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_error_code__int____std_pair_const_std_error_code__int___std_allocator_std_pair_const_std_error_code__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_error_code__int____std_pair_const_std_error_code__int___std_allocator_std_pair_const_std_error_code__int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_link {
    pub parent: *mut std___cpp2rust_tree_link,
    pub left: *mut std___cpp2rust_tree_link,
    pub right: *mut std___cpp2rust_tree_link,
    pub red: bool,
}
impl std___cpp2rust_tree_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tree_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_link {
                parent: std::ptr::null_mut(),
                left: std::ptr::null_mut(),
                right: std::ptr::null_mut(),
                red: true,
            }
        }
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_error_code__int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(std_error_code, i32)>>) {
        let args = (args.as_ptr() as *const (std_error_code, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_error_code__int__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(std_error_code, i32)>) {
        let args = (args.as_ptr() as *mut (std_error_code, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_error_code__int__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<std_error_code>>,
    ) {
        let key = (key.as_ptr() as *const std_error_code);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(0_i32);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_error_code__int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (std_error_code, i32),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_std_error_code__int__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_std_error_code__int__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_error_code__int__>
    for std___cpp2rust_tree_link
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_error_code__int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_std_error_code__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_std_error_code__int__)
    }
}
pub unsafe fn __cpp2rust_tree_next_21(
    mut link: *mut std___cpp2rust_tree_link,
) -> *mut std___cpp2rust_tree_link {
    if !(((*link).right).is_null()) {
        link = (*link).right;
        'loop_: while !(((*link).left).is_null()) {
            link = (*link).left;
        }
        return link;
    }
    let mut parent: *mut std___cpp2rust_tree_link = (*link).parent;
    'loop_: while ((link) == ((*parent).right)) {
        link = parent;
        parent = (*parent).parent;
    }
    return if (((*link).right) != (parent)) {
        parent
    } else {
        link
    };
}
pub unsafe fn __cpp2rust_tree_previous_22(
    mut link: *mut std___cpp2rust_tree_link,
) -> *mut std___cpp2rust_tree_link {
    if ((*link).red) && ((((*link).parent).is_null()) || (((*(*link).parent).parent) == (link))) {
        return (*link).right;
    }
    if !(((*link).left).is_null()) {
        link = (*link).left;
        'loop_: while !(((*link).right).is_null()) {
            link = (*link).right;
        }
        return link;
    }
    let mut parent: *mut std___cpp2rust_tree_link = (*link).parent;
    'loop_: while ((link) == ((*parent).left)) {
        link = parent;
        parent = (*parent).parent;
    }
    return parent;
}
pub unsafe fn __cpp2rust_tree_replace_23(
    mut header: *mut std___cpp2rust_tree_link,
    mut from: *mut std___cpp2rust_tree_link,
    mut to: *mut std___cpp2rust_tree_link,
) {
    let mut parent: *mut std___cpp2rust_tree_link = (*from).parent;
    if ((parent) == (header)) {
        (*header).parent = to;
    } else if ((from) == ((*parent).left)) {
        (*parent).left = to;
    } else {
        (*parent).right = to;
    }
    if !((to).is_null()) {
        (*to).parent = parent;
    }
}
pub unsafe fn __cpp2rust_tree_rotate_left_24(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_23(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_25(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_23(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_26(
    mut header: *mut std___cpp2rust_tree_link,
    mut parent: *mut std___cpp2rust_tree_link,
    mut left: bool,
    mut link: *mut std___cpp2rust_tree_link,
) {
    (*link).parent = parent;
    (*link).left = std::ptr::null_mut();
    (*link).right = std::ptr::null_mut();
    (*link).red = true;
    if ((parent) == (header)) {
        (*header).parent = link;
        (*header).left = link;
        (*header).right = link;
    } else if left {
        (*parent).left = link;
        if ((parent) == ((*header).left)) {
            (*header).left = link;
        }
    } else {
        (*parent).right = link;
        if ((parent) == ((*header).right)) {
            (*header).right = link;
        }
    }
    'loop_: while ((link) != ((*header).parent)) && ((*(*link).parent).red) {
        parent = (*link).parent;
        let mut grandparent: *mut std___cpp2rust_tree_link = (*parent).parent;
        let mut parent_left: bool = ((parent) == ((*grandparent).left));
        let mut uncle: *mut std___cpp2rust_tree_link = if parent_left {
            (*grandparent).right
        } else {
            (*grandparent).left
        };
        if (!((uncle).is_null())) && ((*uncle).red) {
            (*parent).red = false;
            (*uncle).red = false;
            (*grandparent).red = true;
            link = grandparent;
            continue 'loop_;
        }
        if parent_left {
            if ((link) == ((*parent).right)) {
                __cpp2rust_tree_rotate_left_24(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_25(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_25(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_24(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(std_error_code, i32)> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_std_error_code__int__,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_std_error_code__int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (std_error_code, i32) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_std_error_code__int__,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_std_error_code__int__))
            .value as *mut (std_error_code, i32));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_> {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_);
        (*this).__link_ = __cpp2rust_tree_next_21((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_ =
            (*this);
        (*this).__link_ = __cpp2rust_tree_next_21((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_ {
    type DifferenceType = isize;
    type ValueType = (std_error_code, i32);
    type Pointer = *mut (std_error_code, i32);
    type Reference = LvalueRef<(std_error_code, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_>,
        >,
    ) {
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___true_ {
    type DifferenceType = isize;
    type ValueType = (std_error_code, i32);
    type Pointer = *const (std_error_code, i32);
    type Reference = LvalueRef<Const<(std_error_code, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_27(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_>>,
) -> bool {
    let a = (a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_);
    let b = (b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_);
    return (((*a).__link_) == ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_error_code_,
    allocator_: CxxAllocator<(std_error_code, i32)>,
}
impl std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_error_code_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_5 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_error_code >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ); let key = (key.as_ptr() as *const std_error_code ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__lower_bound_79_class_std_error_code ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_error_code__int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ); __cpp2rust_delete_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ); if ( { let _a: *const CxxAllocator<(std_error_code, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_error_code, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_6 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_ = std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_14: std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_  = & position ; temporary!(__tmp_14 = std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_27 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_14 ) , ) } ) ) } { 'for_body: { { temporary!(__tmp_15: std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_15 = std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_error_code__int__  = std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__new_75_struct_std_pair_const_class_std_error_code__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (std_error_code, i32) ) ) ) , ) ; std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<std_error_code >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_error_code__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_error_code__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_error_code__int__ ) ) . value ) , ) ).as_ptr() as *const std_error_code ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_error_code >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ); let key = (key.as_ptr() as *const std_error_code ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_error_code_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_error_code ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_22 ( parent , ) ;
} return if std_less_std_error_code_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const std_error_code ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_error_code__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_error_code_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_error_code__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_error_code ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const std_error_code ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_26 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_error_code__int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_error_code__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_error_code ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_ = std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_error_code__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_error_code ) ) , ) ;
;
;
std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_error_code__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ); { return { temporary!(__tmp_16: (std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_16, std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_16 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_error_code__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_error_code__int__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__new_75_const_struct_std_pair_const_class_std_error_code__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_error_code__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_error_code__int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_class_std_error_code_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<std_error_code >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_error_code__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const std_error_code ); return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_class_std_error_code__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(std_error_code, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_error_code__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ); let args = (args.as_ptr() as *const (std_error_code, i32) ); return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_class_std_error_code__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(std_error_code, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_error_code__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ); let args = (args.as_ptr() as *mut (std_error_code, i32) ); return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_class_std_error_code ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_error_code >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ); let key = (key.as_ptr() as *const std_error_code ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_error_code_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_error_code ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(std_error_code, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(std_error_code, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_9 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(std_error_code, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_error_code, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_7 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(std_error_code, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(std_error_code, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_8 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_error_code__int__value_compare {
    compare_: std_less_std_error_code_,
}
impl std_map_std_error_code__int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_error_code__int__std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int___ { pub __base : std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ , }
impl Upcast<std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_> for std_map_std_error_code__int__std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int___ { unsafe fn upcast(__p: *mut std_map_std_error_code__int__std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int___ ) -> *mut std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ) } }
impl Downcast<std_map_std_error_code__int__std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int___> for std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_ ) -> *mut std_map_std_error_code__int__std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int___  { (derived_ptr!(__p, std_map_std_error_code__int__std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int___, __base) as *mut std_map_std_error_code__int__std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int___ ) } }
impl std_map_std_error_code__int__std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn operator_index_3 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_error_code >>, ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *mut std_map_std_error_code__int__std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int___ ); let key = (key.as_ptr() as *const std_error_code ); return LvalueRef ::bind ( { temporary!(__tmp_17: (std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_17, std_map_std_error_code__int__std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int___::try_emplace_8 ( LvalueRef::bind(this ) , &raw mut __tmp_17 , LvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_error_code__int__std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_std_error_code__int__std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int___ ); std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_error_code__int__std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_std_error_code__int__std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int___ ); std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn try_emplace_8 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_, bool) , key: LvalueRef<Const<std_error_code >>, ) { let this = (this.as_ptr() as *mut std_map_std_error_code__int__std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int___ ); let key = (key.as_ptr() as *const std_error_code ); std_map_std_error_code__int__std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int___::__try_emplace_12_const_class_std_error_code_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_const_class_std_error_code_ref ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_, bool) , key: LvalueRef<Const<std_error_code >>, ) { let this = (this.as_ptr() as *mut std_map_std_error_code__int__std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int___ ); let key = (key.as_ptr() as *const std_error_code ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_18: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_error_code__int__  = ( { temporary!(__tmp_18 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__new_75_struct_std___cpp2rust_mapped_const_class_std_error_code_ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_18 ) , LvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_std_error_code__std_pair_const_std_error_code__int___std___cpp2rust_key_of_map_std_error_code__int___std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} }
pub type my = i32;
pub const my_ok: my = 0;
pub const my_bad: my = 3;
pub const my_worse: my = 4;
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct Cat {
    pub __base: std_error_category,
}
impl Cat {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<Cat>(c"3Cat"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Cat, __base) as *mut Cat);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Cat>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_error_category>() {
                return (base_ptr!(__p, __base) as *mut std_error_category).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Cat, __base) as *mut Cat);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Cat, __base) as *mut Cat);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            Cat::name(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const std_error_category), Cat, __base)
                    as *const Cat),
            ))
        },
        message: |__this, __a0, __a1| unsafe {
            Cat::message(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *const std_error_category), Cat, __base)
                        as *const Cat),
                ),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            Cat::default_error_condition(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *const std_error_category), Cat, __base)
                        as *const Cat),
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
    pub unsafe fn name_virtual(this: LvalueRef<Const<Cat>>) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Cat), __base) as *const std_error_category),
        ))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<Cat>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(
                (base_ptr!((this.as_ptr() as *const Cat), __base) as *const std_error_category),
            ),
            __a0,
            __a1,
        )
    }
    pub unsafe fn default_error_condition_virtual(
        this: LvalueRef<Const<Cat>>,
        __a0: i32,
    ) -> std_error_condition {
        std_error_category::default_error_condition_virtual(
            LvalueRef::bind(
                (base_ptr!((this.as_ptr() as *const Cat), __base) as *const std_error_category),
            ),
            __a0,
        )
    }
}
impl Upcast<std_error_category> for Cat {
    unsafe fn upcast(__p: *mut Cat) -> *mut std_error_category {
        (base_ptr!(__p, __base) as *mut std_error_category)
    }
}
impl Downcast<Cat> for std_error_category {
    unsafe fn downcast(__p: *mut std_error_category) -> *mut Cat {
        (derived_ptr!(__p, Cat, __base) as *mut Cat)
    }
}
impl Polymorphic for Cat {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Cat) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Cat {
    unsafe fn delete_virtual(__p: *mut Cat) {
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Cat {
    unsafe fn destroy_virtual(this: LvalueRef<Cat>) {
        let __p = (this.as_ptr() as *mut Cat);
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Cat {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const Cat);
        return c"my".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut c: i32,
    ) {
        let this = (this.as_ptr() as *const Cat);
        __return.write({
            let mut __tmp_19 = {
                if ((c) == (3)) {
                    c"bad".as_ptr()
                } else {
                    c"other".as_ptr()
                }
            };
            std::slice::from_raw_parts(
                (__tmp_19),
                (0..).take_while(|&i| *(__tmp_19).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
    pub unsafe fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut c: i32,
    ) -> std_error_condition {
        let this = (this.as_ptr() as *const Cat);
        if ((c) == (3)) {
            return {
                let mut __v: std_error_condition = ZeroInitialization::zero_init();
                std_error_condition::constructor_3_1(&raw mut __v, std_errc_invalid_argument);
                __v
            };
        }
        return {
            let mut __v: std_error_condition = ZeroInitialization::zero_init();
            std_error_condition::constructor_2(&raw mut __v, c, LvalueRef::bind(&(*this).__base));
            __v
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_error_category::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Cat::__VTABLE_0));
    }
}
pub unsafe fn cat_28() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut c_29);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut c_29)).__base);
}
static mut c_29: libcc2rs::LazyStatic<Cat> = libcc2rs::LazyStatic::new(|| unsafe {
    {
        let __static: Cat = {
            let mut __v: Cat = ZeroInitialization::zero_init();
            Cat::constructor_1(&raw mut __v);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                &raw mut c_29,
            )))
        });
        __static
    }
});
pub unsafe fn make_error_code_12(mut m: my) -> std_error_code {
    return {
        let mut __v: std_error_code = ZeroInitialization::zero_init();
        std_error_code::constructor_2(
            &raw mut __v,
            (m as i32),
            LvalueRef::bind(((cat_28()).as_ptr() as *const std_error_category)),
        );
        __v
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut e: std_error_code = <std_error_code>::default();
    match (((({
        let _os: *mut Stream = &mut (*match (({
            let mut __tmp_22 = { std_error_code::value(LvalueRef::bind(&raw const e)) };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_22));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_21,) => {
                (*__tmp_21).put((!(std_error_code::to_bool(LvalueRef::bind(&raw const e)))));
                &mut (*__tmp_21)
            }
        });
        let _code: *const std_error_code = &e;
        operator_shl_20(LvalueRef::bind(_os), LvalueRef::bind(_code))
    })
    .as_ptr() as *mut Stream) as *mut Stream),)
    {
        (__tmp_20,) => {
            (*__tmp_20).put_str(
                ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        }
    };
    std_error_code::operator_assign_5_enum_my(LvalueRef::bind(&raw mut e), my_bad);
    {
        temporary!(__tmp_31: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_32: std_error_condition = ZeroInitialization::zero_init());
        temporary!(__tmp_33: std_error_condition = ZeroInitialization::zero_init());
        temporary!(__tmp_34: std_error_code = ZeroInitialization::zero_init());
        temporary!(__tmp_35: std_error_code = ZeroInitialization::zero_init());
        match ((match ((match ((match ((match ((match ((match ((match (((({
            let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
            operator_shl_20(LvalueRef::bind(_os), LvalueRef::bind(&e))
        })
        .as_ptr()
            as *mut Stream)
            as *mut Stream),)
        {
            (__tmp_30,) => {
                (*__tmp_30).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
                &raw mut (*__tmp_30)
            }
        } as *mut Stream),)
        {
            (__tmp_29,) => {
                (*__tmp_29).put_str(&string_bytes(
                    (&(*temporary!(
                        __tmp_31,
                        std_error_code::message(LvalueRef::bind(&raw const e), &raw mut __tmp_31,)
                    ))),
                ));
                &raw mut (*__tmp_29)
            }
        } as *mut Stream),)
        {
            (__tmp_28,) => {
                (*__tmp_28).put_str(
                    ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
                &raw mut (*__tmp_28)
            }
        } as *mut Stream),)
        {
            (__tmp_27,) => {
                (*__tmp_27).put(
                    ({
                        let _a: *const std_error_code = &e;
                        temporary!(
                            __tmp_32,
                            std_error_condition::constructor_3_1(
                                &raw mut __tmp_32,
                                std_errc_invalid_argument
                            )
                        );
                        operator_eq_17(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_32))
                    }),
                );
                &raw mut (*__tmp_27)
            }
        } as *mut Stream),)
        {
            (__tmp_26,) => {
                (*__tmp_26).put(
                    ({
                        let _a: *const std_error_code = &e;
                        temporary!(
                            __tmp_33,
                            std_error_condition::constructor_3_1(
                                &raw mut __tmp_33,
                                std_errc_io_error
                            )
                        );
                        operator_eq_17(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_33))
                    }),
                );
                &raw mut (*__tmp_26)
            }
        } as *mut Stream),)
        {
            (__tmp_25,) => {
                (*__tmp_25).put(
                    ({
                        let _a: *const std_error_code = &e;
                        temporary!(
                            __tmp_34,
                            std_error_code::constructor_3_1(&raw mut __tmp_34, my_bad)
                        );
                        operator_eq_15(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_34))
                    }),
                );
                &raw mut (*__tmp_25)
            }
        } as *mut Stream),)
        {
            (__tmp_24,) => {
                (*__tmp_24).put(
                    (!({
                        let _a: *const std_error_code = &e;
                        temporary!(
                            __tmp_35,
                            std_error_code::constructor_3_1(&raw mut __tmp_35, my_worse)
                        );
                        operator_eq_15(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_35))
                    })),
                );
                &raw mut (*__tmp_24)
            }
        } as *mut Stream),)
        {
            (__tmp_23,) => {
                (*__tmp_23).put_str(
                    ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        }
    };
    match ::libcc2rs::catch::<()>(&["St12system_error"], || unsafe {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_system_error =
                    Box::leak(Box::new(<std_system_error>::zero_init()));
                std_system_error::constructor_6(
                    __p,
                    libc::ENOENT,
                    LvalueRef::bind(
                        ((generic_category_11()).as_ptr() as *const std_error_category),
                    ),
                    c"open".as_ptr(),
                );
                __p
            },
            "std::system_error",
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
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_system_error>("St12system_error") {
                let x: *const std_system_error = __thrown;
                {
                    temporary!(__tmp_41: std_error_condition = ZeroInitialization::zero_init());
                    match ((match ((match (((({
                        let _os: *mut Stream = &mut (*match (({
                            let mut __tmp_40 = {
                                std_runtime_error::what_virtual(LvalueRef::bind(
                                    &raw const (*x).__base,
                                ))
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put_str(
                                    ::std::ffi::CStr::from_ptr((__tmp_40) as *const libc::c_char)
                                        .to_bytes(),
                                );
                                &raw mut (*libcc2rs::cout_unsafe())
                            }
                        }
                            as *mut Stream),)
                        {
                            (__tmp_39,) => {
                                (*__tmp_39).put_str(
                                    ::std::ffi::CStr::from_ptr(
                                        (c" ".as_ptr()) as *const libc::c_char,
                                    )
                                    .to_bytes(),
                                );
                                &mut (*__tmp_39)
                            }
                        });
                        let _code: *const std_error_code =
                            ((std_system_error::code(LvalueRef::bind(&raw const (*x)))).as_ptr()
                                as *const std_error_code);
                        operator_shl_20(LvalueRef::bind(_os), LvalueRef::bind(_code))
                    })
                    .as_ptr() as *mut Stream)
                        as *mut Stream),)
                    {
                        (__tmp_38,) => {
                            (*__tmp_38).put_str(
                                ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char)
                                    .to_bytes(),
                            );
                            &raw mut (*__tmp_38)
                        }
                    } as *mut Stream),)
                    {
                        (__tmp_37,) => {
                            (*__tmp_37).put(
                                ({
                                    let _a: *const std_error_code =
                                        ((std_system_error::code(LvalueRef::bind(&raw const (*x))))
                                            .as_ptr()
                                            as *const std_error_code);
                                    temporary!(
                                        __tmp_41,
                                        std_error_condition::constructor_3_1(
                                            &raw mut __tmp_41,
                                            std_errc_no_such_file_or_directory
                                        )
                                    );
                                    operator_eq_17(
                                        LvalueRef::bind(_a),
                                        LvalueRef::bind(&mut __tmp_41),
                                    )
                                }),
                            );
                            &raw mut (*__tmp_37)
                        }
                    } as *mut Stream),)
                    {
                        (__tmp_36,) => {
                            (*__tmp_36).put_str(
                                ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char)
                                    .to_bytes(),
                            );
                        }
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["St13runtime_error"], || unsafe {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_system_error =
                    Box::leak(Box::new(<std_system_error>::zero_init()));
                std_system_error::constructor_1(__p, {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_3_1(&raw mut __v, my_worse);
                    __v
                });
                __p
            },
            "std::system_error",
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
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_runtime_error>("St13runtime_error") {
                let x: *const std_runtime_error = __thrown;
                {
                    {
                        let mut __tmp_42 =
                            { std_runtime_error::what_virtual(LvalueRef::bind(&raw const (*x))) };
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((__tmp_42) as *const libc::c_char)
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
        s,
        std_error_code::constructor_2(
            libc::EAGAIN,
            LvalueRef::bind(((system_category_13()).as_ptr() as *const std_error_category))
        )
    );
    {
        temporary!(__tmp_46: std_error_condition = ZeroInitialization::zero_init());
        temporary!(__tmp_47: std_error_condition = ZeroInitialization::zero_init());
        {
            match ((match (({
                let mut __tmp_45 = {
                    std_error_category::name_virtual(LvalueRef::bind(
                        &raw const (*((std_error_condition::category(LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_46 = std_error_code::default_error_condition(
                                    LvalueRef::bind(&raw const s),
                                )
                            ))),
                        )))
                        .as_ptr()
                            as *const std_error_category)),
                    ))
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((__tmp_45) as *const libc::c_char).to_bytes(),
                    );
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_44,) => {
                    (*__tmp_44).put(
                        ({
                            let _a: *const std_error_code = &s;
                            temporary!(
                                __tmp_47,
                                std_error_condition::constructor_3_1(
                                    &raw mut __tmp_47,
                                    std_errc_resource_unavailable_try_again
                                )
                            );
                            operator_eq_17(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_47))
                        }),
                    );
                    &raw mut (*__tmp_44)
                }
            } as *mut Stream),)
            {
                (__tmp_43,) => {
                    (*__tmp_43).put(
                        (libc::strcmp(
                            (std_error_category::name_virtual(LvalueRef::bind(
                                &raw const (*((std_error_code::category(LvalueRef::bind(
                                    &raw const s,
                                )))
                                .as_ptr()
                                    as *const std_error_category)),
                            ))),
                            (c"system".as_ptr()),
                        )),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        }
    };
    std_error_code::clear(LvalueRef::bind(&raw mut e));
    if !(std_error_code::to_bool(LvalueRef::bind(&raw const e))) {
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"clear\n".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        };
    }
    object!(m, std_map_std_error_code__int__std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int___::constructor_1());
    ( * ((std_map_std_error_code__int__std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & s ) , ) ).as_ptr() as *mut i32 ) ) = 2 ;
    {
        temporary!(__tmp_51: std_hash_std_error_code_ = ZeroInitialization::zero_init());
        temporary!(__tmp_52: std_error_code = ZeroInitialization::zero_init());
        {
            match ((match (({
                let mut __tmp_50 = {
                    ( * ((std_map_std_error_code__int__std_less_std_error_code___std_allocator_std_pair_const_std_error_code__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & s ) , ) ).as_ptr() as *mut i32 ) )
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_50));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_49,) => {
                    (*__tmp_49).put(
                        ((std_hash_std_error_code_::operator_call(
                            LvalueRef::bind(
                                &(*(temporary!(__tmp_51 = <std_hash_std_error_code_>::default()))),
                            ),
                            LvalueRef::bind(&s),
                        ))
                        .wrapping_rem(1_usize) as u64),
                    );
                    &raw mut (*__tmp_49)
                }
            } as *mut Stream),)
            {
                (__tmp_48,) => {
                    (*__tmp_48).put(
                        ((libcc2rs::is_lt(
                            ({
                                temporary!(__tmp_52 = make_error_code_14(std_errc_io_error,));
                                operator_cmp_0(LvalueRef::bind(&mut __tmp_52), LvalueRef::bind(&s))
                            }),
                        )) || (true)),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        }
    };
    0
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_
{
    type IndirectionResult = LvalueRef<(std_error_code, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(std_error_code, i32)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (std_error_code, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_error_code {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Const<Self>>,)> for std_error_code {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_error_code {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_error_code__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
