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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_array_new_length {
    pub __base: std_bad_alloc,
}
impl std_bad_array_new_length {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_array_new_length>(c"St20bad_array_new_length"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_array_new_length>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return (base_ptr!(__p, __base) as *mut std_bad_alloc).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_array_new_length::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_array_new_length,
                __base.__base
            )
                as *const std_bad_array_new_length))
        },
    };
    pub unsafe fn what_virtual(
        this: LvalueRef<Const<std_bad_array_new_length>>,
    ) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_array_new_length,
            __base.__base
        ) as *const std_exception))
    }
}
impl std_bad_array_new_length {
    unsafe fn delete_virtual(__p: *mut std_bad_array_new_length) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_array_new_length>) {
        let __p = this.as_ptr() as *mut std_bad_array_new_length;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_array_new_length;
        return c"std::bad_array_new_length".as_ptr();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_bad_alloc::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_array_new_length>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_array_new_length;
        std_bad_alloc::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_array_new_length>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_array_new_length;
        std_bad_alloc::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    container_: *mut Vec<libc::c_char>,
}
impl std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1(this: *mut Self, container: LvalueRef<Vec<libc::c_char>>) {
        let container = container.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).container_).write(container);
    }    pub unsafe fn operator_assign_2 ( this: LvalueRef<Self> , value: LvalueRef<Const<libc::c_char >>, ) -> LvalueRef<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ >{
        let this =  this.as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let value = value.as_ptr() as *const libc::c_char;
        {
            let mut __tmp_0 = { (*this).container_ };
            let mut __tmp_1 = { *value };
            (*__tmp_0).pop();
            (*__tmp_0).push(__tmp_1);
            (*__tmp_0).push(0)
        };
        return LvalueRef::bind(&mut (*this));
    }    pub unsafe fn operator_deref ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ >{
        let this =  this.as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_6(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this =  this.as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return *this;
    }
}
impl IteratorTraits
    for std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    type DifferenceType = isize;
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub unsafe fn back_inserter_0(
    container: LvalueRef<Vec<libc::c_char>>,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let container = container.as_ptr() as *mut Vec<libc::c_char>;
    return {
        let mut __v: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = ZeroInitialization::zero_init();
        std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(&raw mut __v, LvalueRef::bind(container )) ;
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_const_char_ptr_ {
    base_: *const libc::c_char,
}
impl std_reverse_iterator_const_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = libc::c_char;
    type Pointer = *const libc::c_char;
    type Reference = LvalueRef<Const<libc::c_char>>;
    type IteratorCategory = RandomAccessIteratorTag;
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
pub unsafe fn operator_eq_1(
    _a0: LvalueRef<Const<std_to_chars_result>>,
    _a1: LvalueRef<Const<std_to_chars_result>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const std_to_chars_result;
    let _a1 = _a1.as_ptr() as *const std_to_chars_result;
    return (((*_a0).ptr) == ((*_a1).ptr)) && (((*_a0).ec) == ((*_a1).ec));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_to_chars_result {
    pub ptr: *mut libc::c_char,
    pub ec: std_errc,
}
pub type std_chars_format = i32;
pub const std_chars_format_scientific: std_chars_format = 1;
pub const std_chars_format_fixed: std_chars_format = 2;
pub const std_chars_format_hex: std_chars_format = 4;
pub const std_chars_format_general: std_chars_format = 3;
pub unsafe fn to_chars_2(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: i32,
    mut base: i32,
) -> std_to_chars_result {
    let mut digits: [libc::c_char; 33] = [0 as libc::c_char; 33];
    let mut size: i32 = 0;
    let mut negative: bool = (value) < (0);
    let mut __do_while = true;
    'loop_: while __do_while || ((value) != (0)) {
        __do_while = false;
        let mut digit: i32 = (value) % (base);
        if (digit) < (0) {
            digit = -digit;
        }
        digits[(size.postfix_inc()) as usize] = if (digit) < (10) {
            (('0' as libc::c_char) as i32) + (digit)
        } else {
            ((('a' as libc::c_char) as i32) + (digit)) - (10)
        } as libc::c_char;
        value = ((value) / (base)) as i32;
    }
    if negative {
        digits[(size.postfix_inc()) as usize] = '-' as libc::c_char;
    }
    if (((last as usize).wrapping_sub(first as usize).cast_signed()
        / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
        < (size as i64)
    {
        return std_to_chars_result {
            ptr: last,
            ec: std_errc_value_too_large,
        };
    }
    'loop_: while (size) > (0) {
        (*first.postfix_inc()) = digits[(*size.prefix_dec()) as usize];
    }
    return std_to_chars_result {
        ptr: first,
        ec: 0_i32,
    };
}
pub unsafe fn __charconv_parse_3(
    mut s: *const libc::c_char,
    mut end: *mut *mut libc::c_char,
    mut _a2: f32,
) -> f32 {
    return libc::strtof(s, end);
}
pub unsafe fn __charconv_parse_4(
    mut s: *const libc::c_char,
    mut end: *mut *mut libc::c_char,
    mut _a2: f64,
) -> f64 {
    return libc::strtod(s, end);
}
pub unsafe fn __charconv_parse_5(
    mut s: *const libc::c_char,
    mut end: *mut *mut libc::c_char,
    mut _a2: f64,
) -> f64 {
    return libc::strtod(s, end);
}
pub unsafe fn __charconv_print_6(
    mut s: *mut libc::c_char,
    mut n: usize,
    mut format: libc::c_char,
    mut precision: i32,
    mut value: f64,
) -> i32 {
    let spec: [libc::c_char; 5] = [
        '%' as libc::c_char,
        '.' as libc::c_char,
        '*' as libc::c_char,
        format,
        '\0' as libc::c_char,
    ];
    return libc::snprintf(
        s as *mut libc::c_char,
        n as usize,
        spec.as_ptr() as *const libc::c_char,
        precision,
        value,
    );
}
pub unsafe fn __charconv_print_7(
    mut s: *mut libc::c_char,
    mut n: usize,
    mut format: libc::c_char,
    mut precision: i32,
    mut value: f64,
) -> i32 {
    let spec: [libc::c_char; 6] = [
        '%' as libc::c_char,
        '.' as libc::c_char,
        '*' as libc::c_char,
        'L' as libc::c_char,
        format,
        '\0' as libc::c_char,
    ];
    return libcc2rs::unsafe_va::vsnprintf(
        s as *mut libc::c_char,
        n as usize,
        spec.as_ptr() as *const libc::c_char,
        [(precision).into(), (value).into()].as_ptr(),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___charconv_decimal {
    pub digits: [libc::c_char; 40],
    pub size: i32,
    pub exponent: i32,
}
pub unsafe fn __charconv_next_8(mut text: *mut libc::c_char) -> bool {
    let mut p: *mut libc::c_char = text;
    'loop_: while ((*p) as i32) != (('e' as libc::c_char) as i32) {
        p.prefix_inc();
    }
    'loop_: while (p) != (text) {
        p.prefix_dec();
        if ((*p) as i32) == (('.' as libc::c_char) as i32) {
            continue 'loop_;
        }
        if ((*p) as i32) != (('9' as libc::c_char) as i32) {
            (*p).prefix_inc();
            return true;
        }
        (*p) = '0' as libc::c_char;
    }
    return false;
}
pub unsafe fn __charconv_shortest_9(mut value: f32) -> std___charconv_decimal {
    let mut result: std___charconv_decimal = <std___charconv_decimal>::default();
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    let mut exponent: i32 = 0;
    let mut power: bool = ({
        let (__result, __out) = libcc2rs::math::frexpf(value);
        *(&mut exponent as *mut i32) = __out;
        __result
    }) == (0.5_f64 as f32);
    {
        let mut precision: i32 = 0;
        'loop_: while true {
            'for_body: {
                {
                    let _s: *mut libc::c_char = text.as_mut_ptr();
                    let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
                    __charconv_print_6(_s, _n, 'e' as libc::c_char, precision, value as f64)
                };
                if ((precision) >= (36))
                    || ((__charconv_parse_3(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f32,
                    )) == (value))
                {
                    break 'loop_;
                }
                if (power)
                    && (__charconv_next_8(text.as_mut_ptr()))
                    && ((__charconv_parse_3(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f32,
                    )) == (value))
                {
                    break 'loop_;
                }
            }
            precision.prefix_inc();
        }
    }
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    'loop_: while ((*p) as i32) != (('e' as libc::c_char) as i32) {
        'for_body: {
            if (((*p) as i32) >= (('0' as libc::c_char) as i32))
                && (((*p) as i32) <= (('9' as libc::c_char) as i32))
            {
                result.digits[(result.size.postfix_inc()) as usize] = *p;
            }
        }
        p.prefix_inc();
    }
    result.exponent = (libc::atoi(p.offset((1) as isize))) + (1);
    'loop_: while ((result.size) > (1))
        && ((result.digits[((result.size) - (1)) as usize] as i32)
            == (('0' as libc::c_char) as i32))
    {
        result.size.prefix_dec();
    }
    return result;
}
pub unsafe fn __charconv_shortest_10(mut value: f64) -> std___charconv_decimal {
    let mut result: std___charconv_decimal = <std___charconv_decimal>::default();
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    let mut exponent: i32 = 0;
    let mut power: bool = ({
        let (__result, __out) = libcc2rs::math::frexp(value);
        *(&mut exponent as *mut i32) = __out;
        __result
    }) == (0.5_f64);
    {
        let mut precision: i32 = 0;
        'loop_: while true {
            'for_body: {
                {
                    let _s: *mut libc::c_char = text.as_mut_ptr();
                    let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
                    __charconv_print_6(_s, _n, 'e' as libc::c_char, precision, value as f64)
                };
                if ((precision) >= (36))
                    || ((__charconv_parse_4(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f64,
                    )) == (value))
                {
                    break 'loop_;
                }
                if (power)
                    && (__charconv_next_8(text.as_mut_ptr()))
                    && ((__charconv_parse_4(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f64,
                    )) == (value))
                {
                    break 'loop_;
                }
            }
            precision.prefix_inc();
        }
    }
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    'loop_: while ((*p) as i32) != (('e' as libc::c_char) as i32) {
        'for_body: {
            if (((*p) as i32) >= (('0' as libc::c_char) as i32))
                && (((*p) as i32) <= (('9' as libc::c_char) as i32))
            {
                result.digits[(result.size.postfix_inc()) as usize] = *p;
            }
        }
        p.prefix_inc();
    }
    result.exponent = (libc::atoi(p.offset((1) as isize))) + (1);
    'loop_: while ((result.size) > (1))
        && ((result.digits[((result.size) - (1)) as usize] as i32)
            == (('0' as libc::c_char) as i32))
    {
        result.size.prefix_dec();
    }
    return result;
}
pub unsafe fn __charconv_shortest_11(mut value: f64) -> std___charconv_decimal {
    let mut result: std___charconv_decimal = <std___charconv_decimal>::default();
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    let mut exponent: i32 = 0;
    let mut power: bool = ({
        let (__result, __out) = libcc2rs::math::frexp(value);
        *(&mut exponent as *mut i32) = __out;
        __result
    }) == (0.5_f64);
    {
        let mut precision: i32 = 0;
        'loop_: while true {
            'for_body: {
                {
                    let _s: *mut libc::c_char = text.as_mut_ptr();
                    let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
                    __charconv_print_7(_s, _n, 'e' as libc::c_char, precision, value as f64)
                };
                if ((precision) >= (36))
                    || ((__charconv_parse_5(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f64,
                    )) == (value))
                {
                    break 'loop_;
                }
                if (power)
                    && (__charconv_next_8(text.as_mut_ptr()))
                    && ((__charconv_parse_5(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f64,
                    )) == (value))
                {
                    break 'loop_;
                }
            }
            precision.prefix_inc();
        }
    }
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    'loop_: while ((*p) as i32) != (('e' as libc::c_char) as i32) {
        'for_body: {
            if (((*p) as i32) >= (('0' as libc::c_char) as i32))
                && (((*p) as i32) <= (('9' as libc::c_char) as i32))
            {
                result.digits[(result.size.postfix_inc()) as usize] = *p;
            }
        }
        p.prefix_inc();
    }
    result.exponent = (libc::atoi(p.offset((1) as isize))) + (1);
    'loop_: while ((result.size) > (1))
        && ((result.digits[((result.size) - (1)) as usize] as i32)
            == (('0' as libc::c_char) as i32))
    {
        result.size.prefix_dec();
    }
    return result;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___charconv_output {
    pub first: *mut libc::c_char,
    pub last: *mut libc::c_char,
    pub failed: bool,
}
impl std___charconv_output {
    pub unsafe fn put_1(this: LvalueRef<Self>, mut c: libc::c_char) {
        let this = this.as_ptr() as *mut std___charconv_output;
        if ((*this).first) == ((*this).last) {
            (*this).failed = true;
        } else {
            (*(*this).first.postfix_inc()) = c;
        }
    }
    pub unsafe fn put_2(this: LvalueRef<Self>, mut s: *const libc::c_char) {
        let this = this.as_ptr() as *mut std___charconv_output;
        'loop_: while ((*s) as i32) != (('\0' as libc::c_char) as i32) {
            'for_body: {
                std___charconv_output::put_1(LvalueRef::bind(this), *s);
            }
            s.prefix_inc();
        }
    }
    pub unsafe fn result(this: LvalueRef<Const<Self>>) -> std_to_chars_result {
        let this = this.as_ptr() as *const std___charconv_output;
        return std_to_chars_result {
            ptr: if (*this).failed {
                (*this).last
            } else {
                (*this).first
            },
            ec: if (*this).failed {
                std_errc_value_too_large
            } else {
                0_i32
            },
        };
    }
}
pub unsafe fn __charconv_put_special_12(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f32>,
) -> bool {
    let out = out.as_ptr() as *mut std___charconv_output;
    let value = value.as_ptr() as *mut f32;
    if (*value).is_sign_negative() {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), '-' as libc::c_char);
        (*value) = -(*value);
    }
    if (*value).is_nan() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"nan".as_ptr());
        return true;
    }
    if (*value).is_infinite() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"inf".as_ptr());
        return true;
    }
    return false;
}
pub unsafe fn __charconv_put_special_13(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f64>,
) -> bool {
    let out = out.as_ptr() as *mut std___charconv_output;
    let value = value.as_ptr() as *mut f64;
    if (*value).is_sign_negative() {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), '-' as libc::c_char);
        (*value) = -(*value);
    }
    if (*value).is_nan() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"nan".as_ptr());
        return true;
    }
    if (*value).is_infinite() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"inf".as_ptr());
        return true;
    }
    return false;
}
pub unsafe fn __charconv_put_special_14(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f64>,
) -> bool {
    let out = out.as_ptr() as *mut std___charconv_output;
    let value = value.as_ptr() as *mut f64;
    if (*value).is_sign_negative() {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), '-' as libc::c_char);
        (*value) = -(*value);
    }
    if (*value).is_nan() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"nan".as_ptr());
        return true;
    }
    if (*value).is_infinite() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"inf".as_ptr());
        return true;
    }
    return false;
}
pub unsafe fn __charconv_put_exponent_15(
    out: LvalueRef<std___charconv_output>,
    mut letter: libc::c_char,
    mut exponent: i32,
    mut min_digits: i32,
) {
    let out = out.as_ptr() as *mut std___charconv_output;
    std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), letter);
    std___charconv_output::put_1(
        LvalueRef::bind(&raw mut (*out)),
        if (exponent) < (0) {
            '-' as libc::c_char
        } else {
            '+' as libc::c_char
        },
    );
    let mut digits: [libc::c_char; 8] = [0 as libc::c_char; 8];
    let mut end: *mut libc::c_char = ({
        let _first: *mut libc::c_char = digits.as_mut_ptr();
        let _last: *mut libc::c_char = digits
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 8]>()) as isize);
        to_chars_2(
            _first,
            _last,
            if (exponent) < (0) {
                -exponent
            } else {
                exponent
            },
            10,
        )
    })
    .ptr;
    if (((end as usize)
        .wrapping_sub(digits.as_mut_ptr() as usize)
        .cast_signed()
        / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
        < (min_digits as i64)
    {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), '0' as libc::c_char);
    }
    {
        let mut p: *const libc::c_char = (digits.as_mut_ptr()).cast_const();
        'loop_: while (p) != ((end).cast_const()) {
            'for_body: {
                std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), *p);
            }
            p.prefix_inc();
        }
    }
}
pub unsafe fn __charconv_put_hex_16(
    out: LvalueRef<std___charconv_output>,
    mut value: f32,
    mut precision: i32,
) {
    let out = out.as_ptr() as *mut std___charconv_output;
    let mut scale: i32 = 0;
    if ((precision) < (0)) && ((value) != (0_f32)) && ((value) < (f32::MIN_POSITIVE)) {
        scale = 200;
        value = libcc2rs::math::scalbnf(value, scale);
    }
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    let mut format: *const libc::c_char = if false {
        c"%La".as_ptr()
    } else {
        c"%a".as_ptr()
    };
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    let mut exponent: i32 = 0;
    if (precision) > (40) {
        precision = 40;
    }
    if (precision) < (0) {
        libc::snprintf(
            text.as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
            format as *const libc::c_char,
            value as f64,
        );
    } else {
        {
            let _s: *mut libc::c_char = text.as_mut_ptr();
            let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
            __charconv_print_6(_s, _n, 'a' as libc::c_char, precision, value as f64)
        };
    }
    if (true) && ((precision) >= (0)) && ((value) != (0_f32)) && ((value) < (f32::MIN_POSITIVE)) {
        let mut bits: u32 = (libcc2rs::math::scalbnf(value, (126) + (24))) as u32;
        if (precision) < (6) {
            let mut unit: u32 = (1_u32) << ((4) * ((6) - (precision)));
            let mut rest: u32 = (bits).wrapping_rem(unit);
            bits = (bits).wrapping_sub(rest);
            if ((rest) > ((unit).wrapping_div(2_u32)))
                || (((rest) == ((unit).wrapping_div(2_u32)))
                    && ((((bits).wrapping_div(unit)).wrapping_rem(2_u32)) == (1_u32)))
            {
                bits = (bits).wrapping_add(unit);
            }
        }
        std___charconv_output::put_1(
            LvalueRef::bind(&raw mut (*out)),
            ((('0' as libc::c_char) as u32).wrapping_add((bits) >> (24))) as libc::c_char,
        );
        if (precision) > (0) {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), '.' as libc::c_char);
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (precision) {
                'for_body: {
                    bits = ((bits) & (16777215_u32)) << (4);
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut (*out)),
                        *c"0123456789abcdef"
                            .as_ptr()
                            .offset(((bits) >> (24)) as isize),
                    );
                }
                i.prefix_inc();
            }
        }
        __charconv_put_exponent_15(LvalueRef::bind(out), 'p' as libc::c_char, -126_i32, 1);
        return;
    }
    p = (p).wrapping_add((2 as i32) as usize);
    'loop_: while ((*p) as i32) != (('p' as libc::c_char) as i32) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), *p);
        }
        p.prefix_inc();
    }
    exponent = (libc::atoi(p.offset((1) as isize))) - (scale);
    __charconv_put_exponent_15(LvalueRef::bind(out), 'p' as libc::c_char, exponent, 1);
}
pub unsafe fn __charconv_put_hex_17(
    out: LvalueRef<std___charconv_output>,
    mut value: f64,
    mut precision: i32,
) {
    let out = out.as_ptr() as *mut std___charconv_output;
    let mut scale: i32 = 0;
    if ((precision) < (0)) && ((value) != (0_f64)) && ((value) < (f64::MIN_POSITIVE)) {
        scale = 200;
        value = libcc2rs::math::scalbn(value, scale);
    }
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    let mut format: *const libc::c_char = if false {
        c"%La".as_ptr()
    } else {
        c"%a".as_ptr()
    };
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    let mut exponent: i32 = 0;
    if (precision) > (40) {
        precision = 40;
    }
    if (precision) < (0) {
        libc::snprintf(
            text.as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
            format as *const libc::c_char,
            value as f64,
        );
    } else {
        {
            let _s: *mut libc::c_char = text.as_mut_ptr();
            let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
            __charconv_print_6(_s, _n, 'a' as libc::c_char, precision, value as f64)
        };
    }
    {}
    p = (p).wrapping_add((2 as i32) as usize);
    'loop_: while ((*p) as i32) != (('p' as libc::c_char) as i32) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), *p);
        }
        p.prefix_inc();
    }
    exponent = (libc::atoi(p.offset((1) as isize))) - (scale);
    __charconv_put_exponent_15(LvalueRef::bind(out), 'p' as libc::c_char, exponent, 1);
}
pub unsafe fn __charconv_put_hex_18(
    out: LvalueRef<std___charconv_output>,
    mut value: f64,
    mut precision: i32,
) {
    let out = out.as_ptr() as *mut std___charconv_output;
    let mut scale: i32 = 0;
    if ((precision) < (0)) && ((value) != (0_f64)) && ((value) < (f64::MIN_POSITIVE)) {
        scale = 200;
        value = libcc2rs::math::scalbn(value, scale);
    }
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    let mut format: *const libc::c_char = if true {
        c"%La".as_ptr()
    } else {
        c"%a".as_ptr()
    };
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    let mut exponent: i32 = 0;
    if (precision) > (40) {
        precision = 40;
    }
    if (precision) < (0) {
        libcc2rs::unsafe_va::vsnprintf(
            text.as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
            format as *const libc::c_char,
            [(value as f64).into()].as_ptr(),
        );
    } else {
        {
            let _s: *mut libc::c_char = text.as_mut_ptr();
            let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
            __charconv_print_7(_s, _n, 'a' as libc::c_char, precision, value as f64)
        };
    }
    {}
    p = (p).wrapping_add((2 as i32) as usize);
    'loop_: while ((*p) as i32) != (('p' as libc::c_char) as i32) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), *p);
        }
        p.prefix_inc();
    }
    exponent = (libc::atoi(p.offset((1) as isize))) - (scale);
    __charconv_put_exponent_15(LvalueRef::bind(out), 'p' as libc::c_char, exponent, 1);
}
pub unsafe fn __charconv_to_chars_19(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
    mut format: std_chars_format,
    mut plain: bool,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_12(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_16(LvalueRef::bind(&mut out), value, -1_i32);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    let mut decimal: std___charconv_decimal = __charconv_shortest_9(value);
    let mut exponent: i32 = if (value) == (0_f32) {
        0
    } else {
        (decimal.exponent) - (1)
    };
    let mut scientific: bool = (format) == (std_chars_format_scientific);
    if (plain) || ((format) == (0_i32)) {
        let mut point: i32 = ((decimal.size) > (1)) as i32;
        let mut with_exponent: i32 = ((decimal.size) + (point))
            + (if ((exponent) >= (100)) || ((exponent) <= (-100_i32)) {
                5
            } else {
                4
            });
        let mut without: i32 = if (exponent) < (0) {
            ((decimal.size) + (1)) - (exponent)
        } else {
            if ((exponent) + (1)) >= (decimal.size) {
                (exponent) + (1)
            } else {
                (decimal.size) + (1)
            }
        };
        scientific = (with_exponent) < (without);
    } else if (format) == (std_chars_format_general) {
        scientific = ((exponent) < (-4_i32)) || ((exponent) >= (6));
    }
    if scientific {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut out), decimal.digits[(0) as usize]);
        if (decimal.size) > (1) {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), '.' as libc::c_char);
            {
                let mut i: i32 = 1;
                'loop_: while (i) < (decimal.size) {
                    'for_body: {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            decimal.digits[(i) as usize],
                        );
                    }
                    i.prefix_inc();
                }
            }
        }
        __charconv_put_exponent_15(LvalueRef::bind(&mut out), 'e' as libc::c_char, exponent, 2);
    } else if (exponent) < (0) {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), c"0.".as_ptr());
        {
            let mut i: i32 = -1_i32;
            'loop_: while (i) > (exponent) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        '0' as libc::c_char,
                    );
                }
                i.prefix_dec();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (decimal.size) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    } else if ((exponent) + (1)) > (decimal.size) {
        let mut size: i32 = __charconv_print_6(
            std::ptr::null_mut(),
            0_usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        let mut text: *mut libc::c_char = Box::leak(
            (0..checked_array_size_20(((size) + (1)) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        )
        .as_mut_ptr();
        __charconv_print_6(
            text,
            ((size) + (1)) as usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), (text).cast_const());
        {
            let __p = text;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<libc::c_char>(),
                )))
            }
        };
    } else {
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (decimal.size) {
                'for_body: {
                    if (i) == ((exponent) + (1)) {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            '.' as libc::c_char,
                        );
                    }
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    }
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn __charconv_to_chars_21(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut plain: bool,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_13(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_17(LvalueRef::bind(&mut out), value, -1_i32);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    let mut decimal: std___charconv_decimal = __charconv_shortest_10(value);
    let mut exponent: i32 = if (value) == (0_f64) {
        0
    } else {
        (decimal.exponent) - (1)
    };
    let mut scientific: bool = (format) == (std_chars_format_scientific);
    if (plain) || ((format) == (0_i32)) {
        let mut point: i32 = ((decimal.size) > (1)) as i32;
        let mut with_exponent: i32 = ((decimal.size) + (point))
            + (if ((exponent) >= (100)) || ((exponent) <= (-100_i32)) {
                5
            } else {
                4
            });
        let mut without: i32 = if (exponent) < (0) {
            ((decimal.size) + (1)) - (exponent)
        } else {
            if ((exponent) + (1)) >= (decimal.size) {
                (exponent) + (1)
            } else {
                (decimal.size) + (1)
            }
        };
        scientific = (with_exponent) < (without);
    } else if (format) == (std_chars_format_general) {
        scientific = ((exponent) < (-4_i32)) || ((exponent) >= (6));
    }
    if scientific {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut out), decimal.digits[(0) as usize]);
        if (decimal.size) > (1) {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), '.' as libc::c_char);
            {
                let mut i: i32 = 1;
                'loop_: while (i) < (decimal.size) {
                    'for_body: {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            decimal.digits[(i) as usize],
                        );
                    }
                    i.prefix_inc();
                }
            }
        }
        __charconv_put_exponent_15(LvalueRef::bind(&mut out), 'e' as libc::c_char, exponent, 2);
    } else if (exponent) < (0) {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), c"0.".as_ptr());
        {
            let mut i: i32 = -1_i32;
            'loop_: while (i) > (exponent) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        '0' as libc::c_char,
                    );
                }
                i.prefix_dec();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (decimal.size) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    } else if ((exponent) + (1)) > (decimal.size) {
        let mut size: i32 = __charconv_print_6(
            std::ptr::null_mut(),
            0_usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        let mut text: *mut libc::c_char = Box::leak(
            (0..checked_array_size_20(((size) + (1)) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        )
        .as_mut_ptr();
        __charconv_print_6(
            text,
            ((size) + (1)) as usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), (text).cast_const());
        {
            let __p = text;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<libc::c_char>(),
                )))
            }
        };
    } else {
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (decimal.size) {
                'for_body: {
                    if (i) == ((exponent) + (1)) {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            '.' as libc::c_char,
                        );
                    }
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    }
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn __charconv_to_chars_22(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut plain: bool,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_14(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_18(LvalueRef::bind(&mut out), value, -1_i32);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    let mut decimal: std___charconv_decimal = __charconv_shortest_11(value);
    let mut exponent: i32 = if (value) == (0_f64) {
        0
    } else {
        (decimal.exponent) - (1)
    };
    let mut scientific: bool = (format) == (std_chars_format_scientific);
    if (plain) || ((format) == (0_i32)) {
        let mut point: i32 = ((decimal.size) > (1)) as i32;
        let mut with_exponent: i32 = ((decimal.size) + (point))
            + (if ((exponent) >= (100)) || ((exponent) <= (-100_i32)) {
                5
            } else {
                4
            });
        let mut without: i32 = if (exponent) < (0) {
            ((decimal.size) + (1)) - (exponent)
        } else {
            if ((exponent) + (1)) >= (decimal.size) {
                (exponent) + (1)
            } else {
                (decimal.size) + (1)
            }
        };
        scientific = (with_exponent) < (without);
    } else if (format) == (std_chars_format_general) {
        scientific = ((exponent) < (-4_i32)) || ((exponent) >= (6));
    }
    if scientific {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut out), decimal.digits[(0) as usize]);
        if (decimal.size) > (1) {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), '.' as libc::c_char);
            {
                let mut i: i32 = 1;
                'loop_: while (i) < (decimal.size) {
                    'for_body: {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            decimal.digits[(i) as usize],
                        );
                    }
                    i.prefix_inc();
                }
            }
        }
        __charconv_put_exponent_15(LvalueRef::bind(&mut out), 'e' as libc::c_char, exponent, 2);
    } else if (exponent) < (0) {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), c"0.".as_ptr());
        {
            let mut i: i32 = -1_i32;
            'loop_: while (i) > (exponent) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        '0' as libc::c_char,
                    );
                }
                i.prefix_dec();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (decimal.size) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    } else if ((exponent) + (1)) > (decimal.size) {
        let mut size: i32 = __charconv_print_7(
            std::ptr::null_mut(),
            0_usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        let mut text: *mut libc::c_char = Box::leak(
            (0..checked_array_size_20(((size) + (1)) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        )
        .as_mut_ptr();
        __charconv_print_7(
            text,
            ((size) + (1)) as usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), (text).cast_const());
        {
            let __p = text;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<libc::c_char>(),
                )))
            }
        };
    } else {
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (decimal.size) {
                'for_body: {
                    if (i) == ((exponent) + (1)) {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            '.' as libc::c_char,
                        );
                    }
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    }
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn __charconv_to_chars_23(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_12(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_16(LvalueRef::bind(&mut out), value, precision);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (precision) < (0) {
        precision = 6;
    };
    let mut letter: libc::c_char = if (format) == (std_chars_format_scientific) {
        'e' as libc::c_char
    } else {
        if (format) == (std_chars_format_fixed) {
            'f' as libc::c_char
        } else {
            'g' as libc::c_char
        }
    };
    let mut zeros: i32 = 0;
    if (precision) > (1100) {
        zeros = if (letter as i32) == (('g' as libc::c_char) as i32) {
            0
        } else {
            (precision) - (1100)
        };
        precision = 1100;
    }
    let mut size: i32 = __charconv_print_6(
        std::ptr::null_mut(),
        0_usize,
        letter,
        precision,
        value as f64,
    );
    let mut text: *mut libc::c_char = Box::leak(
        (0..checked_array_size_20(((size) + (1)) as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    )
    .as_mut_ptr();
    __charconv_print_6(
        text,
        ((size) + (1)) as usize,
        letter,
        precision,
        value as f64,
    );
    let mut p: *const libc::c_char = (text).cast_const();
    'loop_: while (((*p) as i32) != (('\0' as libc::c_char) as i32))
        && (((zeros) == (0)) || (((*p) as i32) != (('e' as libc::c_char) as i32)))
    {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), *p);
        }
        p.prefix_inc();
    }
    'loop_: while ((zeros) > (0)) && (!(out.failed)) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), '0' as libc::c_char);
        }
        zeros.prefix_dec();
    }
    std___charconv_output::put_2(LvalueRef::bind(&raw mut out), p);
    {
        let __p = text;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<libc::c_char>(),
            )))
        }
    };
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn __charconv_to_chars_24(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_13(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_17(LvalueRef::bind(&mut out), value, precision);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (precision) < (0) {
        precision = 6;
    };
    let mut letter: libc::c_char = if (format) == (std_chars_format_scientific) {
        'e' as libc::c_char
    } else {
        if (format) == (std_chars_format_fixed) {
            'f' as libc::c_char
        } else {
            'g' as libc::c_char
        }
    };
    let mut zeros: i32 = 0;
    if (precision) > (1100) {
        zeros = if (letter as i32) == (('g' as libc::c_char) as i32) {
            0
        } else {
            (precision) - (1100)
        };
        precision = 1100;
    }
    let mut size: i32 = __charconv_print_6(
        std::ptr::null_mut(),
        0_usize,
        letter,
        precision,
        value as f64,
    );
    let mut text: *mut libc::c_char = Box::leak(
        (0..checked_array_size_20(((size) + (1)) as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    )
    .as_mut_ptr();
    __charconv_print_6(
        text,
        ((size) + (1)) as usize,
        letter,
        precision,
        value as f64,
    );
    let mut p: *const libc::c_char = (text).cast_const();
    'loop_: while (((*p) as i32) != (('\0' as libc::c_char) as i32))
        && (((zeros) == (0)) || (((*p) as i32) != (('e' as libc::c_char) as i32)))
    {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), *p);
        }
        p.prefix_inc();
    }
    'loop_: while ((zeros) > (0)) && (!(out.failed)) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), '0' as libc::c_char);
        }
        zeros.prefix_dec();
    }
    std___charconv_output::put_2(LvalueRef::bind(&raw mut out), p);
    {
        let __p = text;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<libc::c_char>(),
            )))
        }
    };
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn __charconv_to_chars_25(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_14(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_18(LvalueRef::bind(&mut out), value, precision);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (precision) < (0) {
        precision = 6;
    };
    let mut letter: libc::c_char = if (format) == (std_chars_format_scientific) {
        'e' as libc::c_char
    } else {
        if (format) == (std_chars_format_fixed) {
            'f' as libc::c_char
        } else {
            'g' as libc::c_char
        }
    };
    let mut zeros: i32 = 0;
    if (precision) > (1100) {
        zeros = if (letter as i32) == (('g' as libc::c_char) as i32) {
            0
        } else {
            (precision) - (1100)
        };
        precision = 1100;
    }
    let mut size: i32 = __charconv_print_7(
        std::ptr::null_mut(),
        0_usize,
        letter,
        precision,
        value as f64,
    );
    let mut text: *mut libc::c_char = Box::leak(
        (0..checked_array_size_20(((size) + (1)) as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    )
    .as_mut_ptr();
    __charconv_print_7(
        text,
        ((size) + (1)) as usize,
        letter,
        precision,
        value as f64,
    );
    let mut p: *const libc::c_char = (text).cast_const();
    'loop_: while (((*p) as i32) != (('\0' as libc::c_char) as i32))
        && (((zeros) == (0)) || (((*p) as i32) != (('e' as libc::c_char) as i32)))
    {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), *p);
        }
        p.prefix_inc();
    }
    'loop_: while ((zeros) > (0)) && (!(out.failed)) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), '0' as libc::c_char);
        }
        zeros.prefix_dec();
    }
    std___charconv_output::put_2(LvalueRef::bind(&raw mut out), p);
    {
        let __p = text;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<libc::c_char>(),
            )))
        }
    };
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn to_chars_26(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
) -> std_to_chars_result {
    return __charconv_to_chars_19(first, last, value, 0_i32, true);
}
pub unsafe fn to_chars_27(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return __charconv_to_chars_19(first, last, value, format, false);
}
pub unsafe fn to_chars_28(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return __charconv_to_chars_23(first, last, value, format, precision);
}
pub unsafe fn to_chars_29(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
) -> std_to_chars_result {
    return __charconv_to_chars_21(first, last, value, 0_i32, true);
}
pub unsafe fn to_chars_30(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return __charconv_to_chars_21(first, last, value, format, false);
}
pub unsafe fn to_chars_31(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return __charconv_to_chars_24(first, last, value, format, precision);
}
pub unsafe fn to_chars_32(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
) -> std_to_chars_result {
    return __charconv_to_chars_22(first, last, value, 0_i32, true);
}
pub unsafe fn to_chars_33(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return __charconv_to_chars_22(first, last, value, format, false);
}
pub unsafe fn to_chars_34(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return __charconv_to_chars_25(first, last, value, format, precision);
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
    ) {
        (&raw mut (*this).data_).write(if (first) == (last) {
            std::ptr::null()
        } else {
            &(*first) as *const libc::c_char
        });
        (&raw mut (*this).size_).write(
            (((last as usize).wrapping_sub(first as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as usize,
        );
    }
}
pub static mut npos_35: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    data_: *const libc::c_char,
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const libc::c_char, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn constructor_4(this: *mut Self, mut chars: *const libc::c_char) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_)
            .write(std_basic_string_view_char__std_char_traits_char__::__length(chars));
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_.offset(((*this).size_) as isize);
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).size_;
    }
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
    ) -> LvalueRef<Const<libc::c_char>> {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return LvalueRef::bind(&(*(*this).data_.offset((pos) as isize)));
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
    }
    pub unsafe fn substr(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        if (pos) > ((*this).size_) {
            throwing___throw_out_of_range_36(c"basic_string_view::substr".as_ptr());
        }
        return {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                &raw mut __v,
                (*this).data_.offset((pos) as isize),
                if (n) < (((*this).size_).wrapping_sub(pos)) {
                    n
                } else {
                    ((*this).size_).wrapping_sub(pos)
                },
            );
            __v
        };
    }
    pub unsafe fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if {
                        let _a: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        char_traits_lt_37(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_37(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if ((*this).size_) < (other.size_) {
            -1_i32
        } else {
            if ((*this).size_) > (other.size_) {
                1
            } else {
                0
            }
        };
    }
    pub unsafe fn find_45(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        mut pos: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        'loop_: while (pos) < ((*this).size_) {
            'for_body: {
                if char_traits_eq_38(
                    LvalueRef::bind(&(*(*this).data_.offset((pos) as isize))),
                    LvalueRef::bind(&c),
                ) {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return 18446744073709551615 as usize;
    }
    unsafe fn __length(mut chars: *const libc::c_char) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_2: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_2 = 0 as libc::c_char);
                char_traits_eq_38(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_2),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
impl Default for std_basic_string_view_char__std_char_traits_char__ {
    fn default() -> Self {
        unsafe {
            std_basic_string_view_char__std_char_traits_char__ {
                data_: std::ptr::null(),
                size_: 0_usize,
            }
        }
    }
}
pub unsafe fn operator_eq_39(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return ((std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const a,
    ))) == (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const b,
    )))) && ((std_basic_string_view_char__std_char_traits_char__::compare_29(
        LvalueRef::bind(&raw const a),
        b,
    )) == (0));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_logic_error {
    pub __base: std_exception,
    __what: Vec<libc::c_char>,
}
impl std_logic_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_logic_error>(c"St11logic_error"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_logic_error,
                __base
            ) as *const std_logic_error))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_logic_error>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_logic_error,
            __base
        ) as *const std_exception))
    }
}
impl std_logic_error {
    unsafe fn delete_virtual(__p: *mut std_logic_error) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_logic_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_logic_error>) {
        let __p = this.as_ptr() as *mut std_logic_error;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_logic_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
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
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_logic_error>>) {
        let _a0 = _a0.as_ptr() as *const std_logic_error;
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
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_logic_error>) {
        let _a0 = _a0.as_ptr() as *mut std_logic_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace(&mut (*_a0).__what, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_logic_error;
        return ((*this).__what).as_ptr();
    }
}
impl Destructible for std_logic_error {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_logic_error;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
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
pub struct std_length_error {
    pub __base: std_logic_error,
}
impl std_length_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_length_error>(c"St12length_error"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_length_error, __base.__base) as *mut std_length_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_length_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_length_error, __base.__base) as *mut std_length_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_length_error, __base.__base) as *mut std_length_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_logic_error,
                __base
            ) as *const std_logic_error))
        },
    };
}
impl std_length_error {
    unsafe fn delete_virtual(__p: *mut std_length_error) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_length_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_length_error>) {
        let __p = this.as_ptr() as *mut std_length_error;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_length_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_logic_error::constructor_1(&raw mut (*this).__base, LvalueRef::bind(what));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_logic_error::constructor_2(&raw mut (*this).__base, what);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_length_error>>) {
        let _a0 = _a0.as_ptr() as *const std_length_error;
        std_logic_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_length_error>) {
        let _a0 = _a0.as_ptr() as *mut std_length_error;
        std_logic_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_length_error::__VTABLE_0));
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
                derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_out_of_range>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_logic_error,
                __base
            ) as *const std_logic_error))
        },
    };
}
impl std_out_of_range {
    unsafe fn delete_virtual(__p: *mut std_out_of_range) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_out_of_range {
    unsafe fn destroy_virtual(this: LvalueRef<std_out_of_range>) {
        let __p = this.as_ptr() as *mut std_out_of_range;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_out_of_range {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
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
        let _a0 = _a0.as_ptr() as *const std_out_of_range;
        std_logic_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_out_of_range>) {
        let _a0 = _a0.as_ptr() as *mut std_out_of_range;
        std_logic_error::constructor_4(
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
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_runtime_error>>) {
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
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_runtime_error>) {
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
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_monostate {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_format_error {
    pub __base: std_runtime_error,
}
impl std_format_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_format_error>(c"St12format_error"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_format_error, __base.__base) as *mut std_format_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_format_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base) as *mut std_runtime_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_format_error, __base.__base) as *mut std_format_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_format_error, __base.__base) as *mut std_format_error;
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
impl std_format_error {
    unsafe fn delete_virtual(__p: *mut std_format_error) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_format_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_format_error>) {
        let __p = this.as_ptr() as *mut std_format_error;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_format_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_runtime_error::constructor_1(&raw mut (*this).__base, LvalueRef::bind(what));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_format_error::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_runtime_error::constructor_2(&raw mut (*this).__base, what);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_format_error::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_format_error>>) {
        let _a0 = _a0.as_ptr() as *const std_format_error;
        std_runtime_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_format_error::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_format_error>) {
        let _a0 = _a0.as_ptr() as *mut std_format_error;
        std_runtime_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_format_error::__VTABLE_0));
    }
}
pub unsafe fn __throw_format_error_41(mut what: *const libc::c_char) {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_format_error = Box::leak(Box::new(<std_format_error>::zero_init()));
            std_format_error::constructor_2(__p, what);
            __p
        },
        "format_error",
        [
            ("St12format_error", |__p| Box::new(__p)),
            ("St13runtime_error", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
            }),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
            }),
        ],
    );
}
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_basic_format_parse_context_char_ {
    _M_begin: *const libc::c_char,
    _M_end: *const libc::c_char,
    _M_next: usize,
    _M_indexing: i32,
}
impl std_basic_format_parse_context_char_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut format: std_basic_string_view_char__std_char_traits_char__,
        mut _a1: usize,
    ) {
        (&raw mut (*this)._M_begin).write(
            std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                &raw const format,
            )),
        );
        (&raw mut (*this)._M_end).write(std_basic_string_view_char__std_char_traits_char__::end(
            LvalueRef::bind(&raw const format),
        ));
        (&raw mut (*this)._M_next).write(0_usize);
        (&raw mut (*this)._M_indexing).write(0);
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_format_parse_context_char_;
        return (*this)._M_begin;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_format_parse_context_char_;
        return (*this)._M_end;
    }
    pub unsafe fn advance_to(this: LvalueRef<Self>, mut it: *const libc::c_char) {
        let this = this.as_ptr() as *mut std_basic_format_parse_context_char_;
        (*this)._M_begin = it;
    }
    pub unsafe fn next_arg_id(this: LvalueRef<Self>) -> usize {
        let this = this.as_ptr() as *mut std_basic_format_parse_context_char_;
        std_basic_format_parse_context_char_::_M_set_indexing(LvalueRef::bind(this), 1);
        return (*this)._M_next.postfix_inc();
    }
    pub unsafe fn check_arg_id(this: LvalueRef<Self>, mut _a0: usize) {
        let this = this.as_ptr() as *mut std_basic_format_parse_context_char_;
        std_basic_format_parse_context_char_::_M_set_indexing(LvalueRef::bind(this), 2);
    }
    unsafe fn _M_set_indexing(this: LvalueRef<Self>, mut indexing: i32) {
        let this = this.as_ptr() as *mut std_basic_format_parse_context_char_;
        if (((*this)._M_indexing) != (0)) && (((*this)._M_indexing) != (indexing)) {
            __throw_format_error_41(
                c"format error: conflicting indexing style in format string".as_ptr(),
            );
        }
        (*this)._M_indexing = indexing;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_bool__char_ {
    pub __base: std___format___integer_formatter_char___s__,
}
impl std_formatter_bool__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: bool,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_bool__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        if (((*this).__base._M_spec.type_ as i32) != (('s' as libc::c_char) as i32))
            && (((*this).__base._M_spec.type_ as i32) != (0))
        {
            return std___format___integer_formatter_char___s__::_M_format_value_5_unsigned_int_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) ,   value as u32   , LvalueRef ::bind ( context ) , ) ;
        }
        object!(
            name,
            std_basic_string_view_char__std_char_traits_char__::constructor_4(if value {
                c"true".as_ptr()
            } else {
                c"false".as_ptr()
            })
        );
        object!(text, Vec<libc::c_char>, |text| {
            temporary!(__tmp_3: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                let _first: *const libc::c_char =
                    std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                        &raw const name,
                    ));
                let _last: *const libc::c_char =
                    std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                        &raw const name,
                    ));
                temporary!(__tmp_3 = CxxAllocator::zero_init());
                basic_string_construct_42(text, _first, _last, LvalueRef::bind(&mut __tmp_3))
            }
        });
        return std___format___integer_formatter_char___s__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , basic_string_convert_43 ( LvalueRef ::bind ( & text ) , ) , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_bool__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_bool__char_ {
                __base: <std___format___integer_formatter_char___s__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_char__char_ {
    pub __base: std___format___integer_formatter_char___c__,
}
impl std_formatter_char__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_char__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        if (((*this).__base._M_spec.type_ as i32) == (('c' as libc::c_char) as i32))
            || (((*this).__base._M_spec.type_ as i32) == (('?' as libc::c_char) as i32))
            || (((*this).__base._M_spec.type_ as i32) == (0))
        {
            return std___format___integer_formatter_char___c__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , c , LvalueRef ::bind ( context ) , ) ;
        }
        return std___format___integer_formatter_char___c__::_M_format_value_5_unsigned_char_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) ,   c as u8   , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_char__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_char__char_ {
                __base: <std___format___integer_formatter_char___c__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter___int128__char_ {
    pub __base: std___format___integer_formatter_char___d__,
}
impl std_formatter___int128__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: i128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter___int128__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___integer_formatter_char___d__::_M_format_value_5___int128_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter___int128__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter___int128__char_ {
                __base: <std___format___integer_formatter_char___d__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_unsigned___int128__char_ {
    pub __base: std___format___integer_formatter_char___d__,
}
impl std_formatter_unsigned___int128__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_unsigned___int128__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___integer_formatter_char___d__::_M_format_value_5_unsigned___int128_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_unsigned___int128__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_unsigned___int128__char_ {
                __base: <std___format___integer_formatter_char___d__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_float__char_ {
    pub __base: std___format___float_formatter_char_,
}
impl std_formatter_float__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_float__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___float_formatter_char_::_M_format_value_2_float_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_float__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_float__char_ {
                __base: <std___format___float_formatter_char_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_double__char_ {
    pub __base: std___format___float_formatter_char_,
}
impl std_formatter_double__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_double__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___float_formatter_char_::_M_format_value_2_double_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_double__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_double__char_ {
                __base: <std___format___float_formatter_char_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_long_double__char_ {
    pub __base: std___format___float_formatter_char_,
}
impl std_formatter_long_double__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_long_double__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___float_formatter_char_::_M_format_value_2_long_double_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_long_double__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_long_double__char_ {
                __base: <std___format___float_formatter_char_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
    pub __base: std___format___string_formatter_char_,
}
impl std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr()
            as *const std_formatter_std_basic_string_view_char__std_char_traits_char____char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___string_formatter_char_::format_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, std_basic_string_view_char__std_char_traits_char__::data ( LvalueRef::bind(&raw const text ) , ) , std_basic_string_view_char__std_char_traits_char__::size ( LvalueRef::bind(&raw const text ) , ) ) ;
__v } , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
                __base: <std___format___string_formatter_char_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_const_void_ptr__char_ {
    _M_spec: std___format___spec,
}
impl std_formatter_const_void_ptr__char_ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *mut std_formatter_const_void_ptr__char_;
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        parser.spec.zero = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '0' as libc::c_char,
        );
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::type_(LvalueRef::bind(&raw mut parser), c"pP".as_ptr());
        (*this)._M_spec = parser.spec;
        return parser.first;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_2_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut pointer: *const ::libc::c_void,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_const_void_ptr__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut buffer: [libc::c_char; 18] = [0 as libc::c_char; 18];
        let mut end: *mut libc::c_char = buffer
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 18]>()) as isize);
        let mut begin: *mut libc::c_char = __write_digits_44(
            end,
            (pointer as u64) as u128,
            16_u32,
            ((*this)._M_spec.type_ as i32) == (('P' as libc::c_char) as i32),
        );
        (*(*begin.prefix_dec())) =
            if ((*this)._M_spec.type_ as i32) == (('P' as libc::c_char) as i32) {
                'X' as libc::c_char
            } else {
                'x' as libc::c_char
            };
        (*(*begin.prefix_dec())) = '0' as libc::c_char;
        return __write_number_45(
            {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_3(
                    &raw mut __v,
                    (begin).cast_const(),
                    (((end as usize).wrapping_sub(begin as usize).cast_signed()
                        / ::std::mem::size_of::<libc::c_char>().cast_signed())
                        as i64) as usize,
                );
                __v
            },
            2_usize,
            true,
            LvalueRef::bind(context),
            LvalueRef::bind(&(*this)._M_spec),
        );
    }
}
impl Default for std_formatter_const_void_ptr__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_const_void_ptr__char_ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { _M_object : *const ::libc::c_void , _M_format : Option<unsafe fn(LvalueRef<std_basic_format_parse_context_char_ >,LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,*const ::libc::c_void ,)> , }
impl std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { pub unsafe fn format ( this: LvalueRef<Const<Self>> , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let this =  this.as_ptr() as *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle  ; let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;   { let _arg2: *const ::libc::c_void  = ( * this ) . _M_object ; (   ( * this ) . _M_format   ) .unwrap() ( LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , _arg2 , ) }   ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { fn default() -> Self { unsafe { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { _M_object : std::ptr::null() , _M_format : None , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { _M_kind : std___format___kind , _M_char : libc::c_char , _M_signed : i128 , _M_unsigned : u128 , _M_real : f64 , _M_text : std_basic_string_view_char__std_char_traits_char__ , _M_pointer : *const ::libc::c_void , _M_handle : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle , }
impl std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn _M_format ( this: LvalueRef<Const<Self>> , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let this =  this.as_ptr() as *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  ; let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; ;
;
switch! ( match ( * this ) . _M_kind { __v if __v == std___format___kind_none  => { __invalid_arg_id_46 ( ) ;
}, __v if __v == std___format___kind_boolean  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6__Bool (   ( ( * this ) . _M_unsigned ) != ( 0_u128 )   , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_character  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_char ( ( * this ) . _M_char , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_integer || __v == std___format___kind_long_integer || __v == std___format___kind_widest_integer  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6___int128 ( ( * this ) . _M_signed , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_unsigned_integer || __v == std___format___kind_unsigned_long_integer || __v == std___format___kind_unsigned_widest_integer  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_unsigned___int128 ( ( * this ) . _M_unsigned , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_single  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_float (   ( * this ) . _M_real as f32   , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_real  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_double ( ( * this ) . _M_real , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_long_real  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_long_double ( ( * this ) . _M_real , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_c_string || __v == std___format___kind_string  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_class_std_basic_string_view_char_ ( ( * this ) . _M_text , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_pointer  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_const_void_ptr ( ( * this ) . _M_pointer , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_handle  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle::format ( LvalueRef::bind(&raw const ( * this ) . _M_handle ) , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
},  _ => {} } ) ;
} pub unsafe fn _S_make_3_int ( value: LvalueRef<i32 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value =  value.as_ptr() as *mut i32  ; ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if   ( ::std::mem::size_of::<i32>() ) <= ( ::std::mem::size_of::<i32>() )   { std___format___kind_integer } else { if   ( ::std::mem::size_of::<i32>() ) <= ( ::std::mem::size_of::<i64>() )   { std___format___kind_long_integer } else { std___format___kind_widest_integer } } ;
arg . _M_signed =   ( * value ) as i128   ;
} } } } } return arg ;
} pub unsafe fn _S_make_3_const_char_ptr ( value: LvalueRef<*const libc::c_char >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value =  value.as_ptr() as *mut *const libc::c_char  ; ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { arg . _M_kind = std___format___kind_c_string ;
arg . _M_text = { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __v,   * value   ) ;
__v } ;
} } } } } } } } return arg ;
} pub unsafe fn _S_make_3__Bool ( value: LvalueRef<bool >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value =  value.as_ptr() as *mut bool  ; ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ arg . _M_kind = std___format___kind_boolean ;
arg . _M_unsigned =   ( * value ) as u128   ;
} return arg ;
} pub unsafe fn _S_make_3_char ( value: LvalueRef<libc::c_char >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value =  value.as_ptr() as *mut libc::c_char  ; ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { arg . _M_kind = std___format___kind_character ;
arg . _M_char =   * value   ;
} } return arg ;
} pub unsafe fn _S_make_3_double ( value: LvalueRef<f64 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value =  value.as_ptr() as *mut f64  ; ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { arg . _M_kind = std___format___kind_real ;
arg . _M_real =   * value   ;
} } } } } } return arg ;
} pub unsafe fn _M_visit_4_class__lambda_at_format_1314_23_ ( this: LvalueRef<Const<Self>> , visitor: RvalueRef<FnPtr<Generic> >, ) -> usize { let this =  this.as_ptr() as *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  ; let visitor =  visitor.as_ptr() as *mut FnPtr<Generic>  ; ;
;
'switch: { match { ( * this ) . _M_kind  } { __v if __v == std___format___kind_none  => { break 'switch ;
}, __v if __v == std___format___kind_boolean  => { return ( * visitor ) .spec::<fn(bool ,) -> usize >(0) .call (   ( ( * this ) . _M_unsigned ) != ( 0_u128 )   , ) ;
}, __v if __v == std___format___kind_character  => { return ( * visitor ) .spec::<fn(libc::c_char ,) -> usize >(1) .call ( ( * this ) . _M_char , ) ;
}, __v if __v == std___format___kind_integer  => { return ( * visitor ) .spec::<fn(i32 ,) -> usize >(2) .call (   ( * this ) . _M_signed as i32   , ) ;
}, __v if __v == std___format___kind_unsigned_integer  => { return ( * visitor ) .spec::<fn(u32 ,) -> usize >(3) .call (   ( * this ) . _M_unsigned as u32   , ) ;
}, __v if __v == std___format___kind_long_integer  => { return ( * visitor ) .spec::<fn(i64 ,) -> usize >(4) .call (   ( * this ) . _M_signed as i64   , ) ;
}, __v if __v == std___format___kind_unsigned_long_integer  => { return ( * visitor ) .spec::<fn(u64 ,) -> usize >(5) .call (   ( * this ) . _M_unsigned as u64   , ) ;
}, __v if __v == std___format___kind_widest_integer  => { return ( * visitor ) .spec::<fn(i128 ,) -> usize >(6) .call ( ( * this ) . _M_signed , ) ;
}, __v if __v == std___format___kind_unsigned_widest_integer  => { return ( * visitor ) .spec::<fn(u128 ,) -> usize >(7) .call ( ( * this ) . _M_unsigned , ) ;
}, __v if __v == std___format___kind_single  => { return ( * visitor ) .spec::<fn(f32 ,) -> usize >(8) .call (   ( * this ) . _M_real as f32   , ) ;
}, __v if __v == std___format___kind_real  => { return ( * visitor ) .spec::<fn(f64 ,) -> usize >(9) .call ( ( * this ) . _M_real , ) ;
}, __v if __v == std___format___kind_long_real  => { return ( * visitor ) .spec::<fn(f64 ,) -> usize >(10) .call ( ( * this ) . _M_real , ) ;
}, __v if __v == std___format___kind_c_string  => { return ( * visitor ) .spec::<fn(*const libc::c_char ,) -> usize >(11) .call ( std_basic_string_view_char__std_char_traits_char__::data ( LvalueRef::bind(&raw const ( * this ) . _M_text ) , ) , ) ;
}, __v if __v == std___format___kind_string  => { return ( * visitor ) .spec::<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> usize >(12) .call ( ( * this ) . _M_text , ) ;
}, __v if __v == std___format___kind_pointer  => { return ( * visitor ) .spec::<fn(*const ::libc::c_void ,) -> usize >(13) .call ( ( * this ) . _M_pointer , ) ;
}, __v if __v == std___format___kind_handle  => { return ( * visitor ) .spec::<fn(std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle ,) -> usize >(14) .call ( ( * this ) . _M_handle , ) ;
},  _ => {} } } ;
return ( * visitor ) .spec::<fn(std_monostate ,) -> usize >(15) .call ( <std_monostate >::default() , ) ;
} unsafe fn _S_format_6__Bool ( mut value : bool , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_bool__char_ = <std_formatter_bool__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___integer_formatter_char___s__::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_bool__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_char ( mut value : libc::c_char , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_char__char_ = <std_formatter_char__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___integer_formatter_char___c__::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_char__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6___int128 ( mut value : i128 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter___int128__char_ = <std_formatter___int128__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___integer_formatter_char___d__::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter___int128__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_unsigned___int128 ( mut value : u128 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_unsigned___int128__char_ = <std_formatter_unsigned___int128__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___integer_formatter_char___d__::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_unsigned___int128__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_float ( mut value : f32 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_float__char_ = <std_formatter_float__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___float_formatter_char_::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_float__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_double ( mut value : f64 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_double__char_ = <std_formatter_double__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___float_formatter_char_::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_double__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_long_double ( mut value : f64 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_long_double__char_ = <std_formatter_long_double__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___float_formatter_char_::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_long_double__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_class_std_basic_string_view_char_ ( mut value : std_basic_string_view_char__std_char_traits_char__ , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_std_basic_string_view_char__std_char_traits_char____char_ = <std_formatter_std_basic_string_view_char__std_char_traits_char____char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___string_formatter_char_::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_std_basic_string_view_char__std_char_traits_char____char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_const_void_ptr ( mut value : *const ::libc::c_void , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_const_void_ptr__char_ = <std_formatter_const_void_ptr__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std_formatter_const_void_ptr__char_::parse ( LvalueRef::bind(&raw mut formatter ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_const_void_ptr__char_::format_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} }
impl Default for std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { fn default() -> Self { unsafe { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { _M_kind : std___format___kind_none , _M_char : (0 as libc::c_char) , _M_signed : 0_i128 , _M_unsigned : 0_u128 , _M_real : 0_f64 , _M_text : <std_basic_string_view_char__std_char_traits_char__ >::default() , _M_pointer : std::ptr::null() , _M_handle : <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle >::default() , } } } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_2_1(this: *mut Self, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ >>, ) { let store =  store.as_ptr() as *const std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_  ; (&raw mut (*this)._M_args).write(( * store ) . _M_args .as_ptr() ); (&raw mut (*this)._M_size).write(  2_u64 as usize   ); } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_2_2(this: *mut Self, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ >>, ) { let store =  store.as_ptr() as *const std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_  ; (&raw mut (*this)._M_args).write(( * store ) . _M_args .as_ptr() ); (&raw mut (*this)._M_size).write(  1_u64 as usize   ); } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_2_3(this: *mut Self, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ >>, ) { let store =  store.as_ptr() as *const std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_  ; (&raw mut (*this)._M_args).write(( * store ) . _M_args .as_ptr() ); (&raw mut (*this)._M_size).write(  0_u64 as usize   ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { _M_args : *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ , _M_size : usize , }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn get ( this: LvalueRef<Const<Self>> , mut i : usize , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let this =  this.as_ptr() as *const std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  ; return if   ( i ) < ( ( * this ) . _M_size )   {   * ( * this ) . _M_args . offset ( ( i ) as isize )   } else { <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() } ;
} }
impl Default for std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { fn default() -> Self { unsafe { std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { _M_args : std::ptr::null() , _M_size : 0_usize , } } } }
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ { _M_args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ , _M_out : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ , _M_locale : *const libc::c_char , }
impl std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ { pub unsafe fn constructor_1(this: *mut Self, mut args: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ , mut out: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ , mut loc: *const libc::c_char , ) { (&raw mut (*this)._M_args).write(args ); (&raw mut (*this)._M_out).write(out ); (&raw mut (*this)._M_locale).write(loc ); } pub unsafe fn arg ( this: LvalueRef<Const<Self>> , mut id : usize , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let this =  this.as_ptr() as *const std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; return std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::get ( LvalueRef::bind(&raw const ( * this ) . _M_args ) , id , ) ;
} pub unsafe fn out ( this: LvalueRef<Self> , ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this =  this.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; return ( * this ) . _M_out ;
} pub unsafe fn advance_to ( this: LvalueRef<Self> , mut it : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { let this =  this.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; ( * this ) . _M_out = it ;
} }
pub unsafe fn __unmatched_left_brace_47() {
    __throw_format_error_41(c"format error: unmatched \'{\' in format string".as_ptr());
}
pub unsafe fn __invalid_arg_id_46() {
    __throw_format_error_41(c"format error: invalid arg-id in format string".as_ptr());
}
pub unsafe fn __invalid_spec_48() {
    __throw_format_error_41(c"format error: failed to parse format-spec".as_ptr());
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___format___code_point {
    pub value: u32,
    pub size: i32,
}
pub unsafe fn __decode_49(
    mut text: std_basic_string_view_char__std_char_traits_char__,
    mut i: usize,
) -> std___format___code_point {
    let mut unit: FnPtr<fn(usize) -> u32> = lambda!(
        {
            let text: *mut std_basic_string_view_char__std_char_traits_char__ = &mut text;
        },
        |mut j: usize| -> u32 {
            return if (j)
                < (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    &raw const (*text),
                ))) {
                ((*((std_basic_string_view_char__std_char_traits_char__::operator_index(
                    LvalueRef::bind(&raw const (*text)),
                    j,
                ))
                .as_ptr() as *const libc::c_char)) as u8) as u32
            } else {
                0_u32
            };
        }
    );
    let mut first: u32 = unit.call(i);
    {
        let mut size: i32 = if (first) < (194_u32) {
            1
        } else {
            if (first) < (224_u32) {
                2
            } else {
                if (first) < (240_u32) {
                    3
                } else {
                    if (first) < (245_u32) { 4 } else { 1 }
                }
            }
        };
        if (size) == (1) {
            return std___format___code_point {
                value: if (first) < (128_u32) {
                    first
                } else {
                    65533_u32
                },
                size: 1,
            };
        }
        let mut value: u32 = (first) & (((127) >> (size)) as u32);
        {
            let mut j: i32 = 1;
            'loop_: while (j) < (size) {
                'for_body: {
                    let mut next: u32 = unit.call((i).wrapping_add(j as usize));
                    if ((next) & (192_u32)) != (128_u32) {
                        return std___format___code_point {
                            value: 65533_u32,
                            size: j,
                        };
                    }
                    value = ((value) << (6)) | ((next) & (63_u32));
                }
                j.prefix_inc();
            }
        }
        let mut valid: bool = ((size) == (2))
            || (((size) == (3))
                && ((value) >= (2048_u32))
                && (((value) < (55296_u32)) || ((value) > (57343_u32))))
            || (((size) == (4)) && ((value) >= (65536_u32)) && ((value) <= (1114111_u32)));
        return std___format___code_point {
            value: if valid { value } else { 65533_u32 },
            size: size,
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __append_50(out: LvalueRef<Vec<libc::c_char>>, mut c: u32) {
    let out = out.as_ptr() as *mut Vec<libc::c_char>;
    if ((c) < (128_u32)) || ((::std::mem::size_of::<libc::c_char>()) != (1_usize)) {
        {
            let mut __tmp_4 = { c as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_4);
            (*out).push(0)
        };
    } else if (c) < (2048_u32) {
        {
            let mut __tmp_5 = { ((192_u32) | ((c) >> (6))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_5);
            (*out).push(0)
        };
        {
            let mut __tmp_6 = { ((128_u32) | ((c) & (63_u32))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_6);
            (*out).push(0)
        };
    } else if (c) < (65536_u32) {
        {
            let mut __tmp_7 = { ((224_u32) | ((c) >> (12))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_7);
            (*out).push(0)
        };
        {
            let mut __tmp_8 = { ((128_u32) | (((c) >> (6)) & (63_u32))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_8);
            (*out).push(0)
        };
        {
            let mut __tmp_9 = { ((128_u32) | ((c) & (63_u32))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_9);
            (*out).push(0)
        };
    } else {
        {
            let mut __tmp_10 = { ((240_u32) | ((c) >> (18))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_10);
            (*out).push(0)
        };
        {
            let mut __tmp_11 = { ((128_u32) | (((c) >> (12)) & (63_u32))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_11);
            (*out).push(0)
        };
        {
            let mut __tmp_12 = { ((128_u32) | (((c) >> (6)) & (63_u32))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_12);
            (*out).push(0)
        };
        {
            let mut __tmp_13 = { ((128_u32) | ((c) & (63_u32))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_13);
            (*out).push(0)
        };
    }
}
pub unsafe fn __is_wide_51(mut c: u32) -> bool {
    return ((c) >= (4352_u32))
        && (((c) <= (4447_u32))
            || (((c) >= (8986_u32)) && ((c) <= (8987_u32)))
            || ((c) == (9001_u32))
            || ((c) == (9002_u32))
            || (((c) >= (9193_u32)) && ((c) <= (9196_u32)))
            || ((c) == (9200_u32))
            || ((c) == (9203_u32))
            || (((c) >= (9725_u32)) && ((c) <= (9726_u32)))
            || (((c) >= (9748_u32)) && ((c) <= (9749_u32)))
            || (((c) >= (9800_u32)) && ((c) <= (9811_u32)))
            || ((c) == (9855_u32))
            || ((c) == (9875_u32))
            || ((c) == (9889_u32))
            || (((c) >= (9898_u32)) && ((c) <= (9899_u32)))
            || (((c) >= (9917_u32)) && ((c) <= (9918_u32)))
            || (((c) >= (9924_u32)) && ((c) <= (9925_u32)))
            || ((c) == (9934_u32))
            || ((c) == (9940_u32))
            || ((c) == (9962_u32))
            || (((c) >= (9970_u32)) && ((c) <= (9971_u32)))
            || ((c) == (9973_u32))
            || ((c) == (9978_u32))
            || ((c) == (9981_u32))
            || ((c) == (9989_u32))
            || (((c) >= (9994_u32)) && ((c) <= (9995_u32)))
            || ((c) == (10024_u32))
            || ((c) == (10060_u32))
            || ((c) == (10062_u32))
            || (((c) >= (10067_u32)) && ((c) <= (10069_u32)))
            || ((c) == (10071_u32))
            || (((c) >= (10133_u32)) && ((c) <= (10135_u32)))
            || ((c) == (10160_u32))
            || ((c) == (10175_u32))
            || (((c) >= (11035_u32)) && ((c) <= (11036_u32)))
            || ((c) == (11088_u32))
            || ((c) == (11093_u32))
            || (((c) >= (11904_u32)) && ((c) <= (12350_u32)))
            || (((c) >= (12353_u32)) && ((c) <= (19903_u32)))
            || (((c) >= (19968_u32)) && ((c) <= (42191_u32)))
            || (((c) >= (43360_u32)) && ((c) <= (43391_u32)))
            || (((c) >= (44032_u32)) && ((c) <= (55203_u32)))
            || (((c) >= (63744_u32)) && ((c) <= (64255_u32)))
            || (((c) >= (65040_u32)) && ((c) <= (65049_u32)))
            || (((c) >= (65072_u32)) && ((c) <= (65135_u32)))
            || (((c) >= (65280_u32)) && ((c) <= (65376_u32)))
            || (((c) >= (65504_u32)) && ((c) <= (65510_u32)))
            || (((c) >= (94176_u32)) && ((c) <= (101631_u32)))
            || (((c) >= (110576_u32)) && ((c) <= (111359_u32)))
            || ((c) == (126980_u32))
            || ((c) == (127183_u32))
            || ((c) == (127374_u32))
            || (((c) >= (127377_u32)) && ((c) <= (127386_u32)))
            || (((c) >= (127488_u32)) && ((c) <= (127776_u32)))
            || (((c) >= (127789_u32)) && ((c) <= (127797_u32)))
            || (((c) >= (127799_u32)) && ((c) <= (127868_u32)))
            || (((c) >= (127870_u32)) && ((c) <= (127891_u32)))
            || (((c) >= (127904_u32)) && ((c) <= (127946_u32)))
            || (((c) >= (127951_u32)) && ((c) <= (127955_u32)))
            || (((c) >= (127968_u32)) && ((c) <= (127984_u32)))
            || ((c) == (127988_u32))
            || (((c) >= (127992_u32)) && ((c) <= (128062_u32)))
            || ((c) == (128064_u32))
            || (((c) >= (128066_u32)) && ((c) <= (128252_u32)))
            || (((c) >= (128255_u32)) && ((c) <= (128317_u32)))
            || (((c) >= (128331_u32)) && ((c) <= (128334_u32)))
            || (((c) >= (128336_u32)) && ((c) <= (128359_u32)))
            || ((c) == (128378_u32))
            || (((c) >= (128405_u32)) && ((c) <= (128406_u32)))
            || ((c) == (128420_u32))
            || (((c) >= (128507_u32)) && ((c) <= (128591_u32)))
            || (((c) >= (128640_u32)) && ((c) <= (128709_u32)))
            || ((c) == (128716_u32))
            || (((c) >= (128720_u32)) && ((c) <= (128722_u32)))
            || (((c) >= (128725_u32)) && ((c) <= (128727_u32)))
            || (((c) >= (128732_u32)) && ((c) <= (128735_u32)))
            || (((c) >= (128747_u32)) && ((c) <= (128748_u32)))
            || (((c) >= (128756_u32)) && ((c) <= (128764_u32)))
            || (((c) >= (128992_u32)) && ((c) <= (129003_u32)))
            || ((c) == (129008_u32))
            || (((c) >= (129292_u32)) && ((c) <= (129338_u32)))
            || (((c) >= (129340_u32)) && ((c) <= (129349_u32)))
            || (((c) >= (129351_u32)) && ((c) <= (129535_u32)))
            || (((c) >= (129648_u32)) && ((c) <= (129791_u32)))
            || (((c) >= (131072_u32)) && ((c) <= (196605_u32)))
            || (((c) >= (196608_u32)) && ((c) <= (262141_u32))));
}
pub unsafe fn __extends_grapheme_52(mut c: u32) -> bool {
    return ((c) >= (768_u32))
        && (((c) <= (879_u32))
            || (((c) >= (1155_u32)) && ((c) <= (1161_u32)))
            || (((c) >= (1425_u32)) && ((c) <= (1469_u32)))
            || ((c) == (1471_u32))
            || ((c) == (1473_u32))
            || ((c) == (1474_u32))
            || ((c) == (1476_u32))
            || ((c) == (1477_u32))
            || ((c) == (1479_u32))
            || (((c) >= (1552_u32)) && ((c) <= (1562_u32)))
            || (((c) >= (1611_u32)) && ((c) <= (1631_u32)))
            || ((c) == (1648_u32))
            || (((c) >= (1750_u32)) && ((c) <= (1756_u32)))
            || (((c) >= (1759_u32)) && ((c) <= (1764_u32)))
            || (((c) >= (2304_u32)) && ((c) <= (2307_u32)))
            || (((c) >= (2362_u32)) && ((c) <= (2364_u32)))
            || (((c) >= (2366_u32)) && ((c) <= (2383_u32)))
            || ((c) == (3633_u32))
            || (((c) >= (3636_u32)) && ((c) <= (3642_u32)))
            || (((c) >= (3655_u32)) && ((c) <= (3662_u32)))
            || (((c) >= (4448_u32)) && ((c) <= (4607_u32)))
            || (((c) >= (6832_u32)) && ((c) <= (6862_u32)))
            || (((c) >= (7616_u32)) && ((c) <= (7679_u32)))
            || ((c) == (8204_u32))
            || ((c) == (8205_u32))
            || (((c) >= (8400_u32)) && ((c) <= (8432_u32)))
            || (((c) >= (12330_u32)) && ((c) <= (12335_u32)))
            || ((c) == (12441_u32))
            || ((c) == (12442_u32))
            || (((c) >= (65024_u32)) && ((c) <= (65039_u32)))
            || (((c) >= (65056_u32)) && ((c) <= (65071_u32)))
            || (((c) >= (127995_u32)) && ((c) <= (127999_u32)))
            || (((c) >= (917536_u32)) && ((c) <= (917631_u32)))
            || (((c) >= (917760_u32)) && ((c) <= (917999_u32))));
}
pub unsafe fn __truncate_53(
    text: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    mut limit: usize,
) -> usize {
    let text = text.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
    let mut width: usize = 0_usize;
    let mut i: usize = 0_usize;
    let mut joined: bool = false;
    let mut flag: bool = false;
    'loop_: while (i)
        < (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
            &raw const (*text),
        )))
    {
        let mut c: std___format___code_point = __decode_49(*text, i);
        let mut region: bool = ((c.value) >= (127462_u32)) && ((c.value) <= (127487_u32));
        if ((i) == (0_usize))
            || (!((__extends_grapheme_52(c.value)) || (joined) || ((region) && (flag))))
        {
            let mut added: usize = if __is_wide_51(c.value) { 2 } else { 1 } as usize;
            if (added) > ((limit).wrapping_sub(width)) {
                (*text) = std_basic_string_view_char__std_char_traits_char__::substr(
                    LvalueRef::bind(&raw const (*text)),
                    0_usize,
                    i,
                );
                break;
            }
            width = (width).wrapping_add(added);
            flag = region;
        } else {
            flag = false;
        }
        joined = (c.value) == (8205_u32);
        i = (i).wrapping_add(c.size as usize);
    }
    return width;
}
pub unsafe fn __pad_54(out: LvalueRef<Vec<libc::c_char>>, mut n: usize, mut fill: u32) {
    let out = out.as_ptr() as *mut Vec<libc::c_char>;
    'loop_: while (n) != (0_usize) {
        'for_body: {
            __append_50(LvalueRef::bind(out), fill);
        }
        n.prefix_dec();
    }
}
pub unsafe fn __int_from_arg_55(
    arg: LvalueRef<Const<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >>,
) -> usize {
    let arg =  arg.as_ptr() as *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  ;
    return {
        temporary!(__tmp_14: FnPtr<Generic> = ZeroInitialization::zero_init());
        {
            let __object = &raw const (*arg);
            temporary!(__tmp_14 = lambda! ( Generic , { } , | mut value : bool , | -> usize { ;
;
{ { } } __throw_format_error_41 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : libc::c_char , | -> usize { ;
;
{ { } } __throw_format_error_41 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i32 , | -> usize { ;
;
{ { if   ( value ) >= ( 0 )   { return   value as usize   ;
} } } __throw_format_error_41 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u32 , | -> usize { ;
;
{ { if   ( value ) >= ( 0_u32 )   { return   value as usize   ;
} } } __throw_format_error_41 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i64 , | -> usize { ;
;
{ { if   ( value ) >= ( 0_i64 )   { return   value as usize   ;
} } } __throw_format_error_41 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u64 , | -> usize { ;
;
{ { if   ( value ) >= ( 0_u64 )   { return   value as usize   ;
} } } __throw_format_error_41 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i128 , | -> usize { ;
;
{ { } } __throw_format_error_41 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u128 , | -> usize { ;
;
{ { } } __throw_format_error_41 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f32 , | -> usize { ;
;
{ { } } __throw_format_error_41 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f64 , | -> usize { ;
;
{ { } } __throw_format_error_41 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f64 , | -> usize { ;
;
{ { } } __throw_format_error_41 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : *const libc::c_char , | -> usize { ;
;
{ { } } __throw_format_error_41 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_basic_string_view_char__std_char_traits_char__ , | -> usize { ;
;
{ { } } __throw_format_error_41 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : *const ::libc::c_void , | -> usize { ;
;
{ { } } __throw_format_error_41 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle , | -> usize { ;
;
{ { } } __throw_format_error_41 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_monostate , | -> usize { ;
;
{ __invalid_arg_id_46 ( ) ;
} __throw_format_error_41 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } ) );
            std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_M_visit_4_class__lambda_at_format_1314_23_ ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_14 ) , )
        }
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___spec {
    pub fill: u32,
    pub align: libc::c_char,
    pub sign: libc::c_char,
    pub alternate: bool,
    pub zero: bool,
    pub localized: bool,
    pub width_is_arg: bool,
    pub has_width: bool,
    pub precision_is_arg: bool,
    pub has_precision: bool,
    pub width: usize,
    pub precision: usize,
    pub type_: libc::c_char,
}
impl std___format___spec {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn _M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_(
        this: LvalueRef<Const<Self>>,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> usize {
        let this = this.as_ptr() as *const std___format___spec;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return {
            temporary!(__tmp_15: std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = ZeroInitialization::zero_init());
            if (*this).width_is_arg {
                {
                    temporary!(__tmp_15 = std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::arg ( LvalueRef::bind(&raw const ( * context ) ) , ( * this ) . width , ) );
                    __int_from_arg_55(LvalueRef::bind(&mut __tmp_15))
                }
            } else {
                (*this).width
            }
        };
    }
    pub unsafe fn _M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_(
        this: LvalueRef<Const<Self>>,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> usize {
        let this = this.as_ptr() as *const std___format___spec;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return {
            temporary!(__tmp_16: std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = ZeroInitialization::zero_init());
            if (*this).precision_is_arg {
                {
                    temporary!(__tmp_16 = std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::arg ( LvalueRef::bind(&raw const ( * context ) ) , ( * this ) . precision , ) );
                    __int_from_arg_55(LvalueRef::bind(&mut __tmp_16))
                }
            } else {
                (*this).precision
            }
        };
    }
}
impl Default for std___format___spec {
    fn default() -> Self {
        unsafe {
            std___format___spec {
                fill: ((' ' as libc::c_char) as u32),
                align: (0 as libc::c_char),
                sign: (0 as libc::c_char),
                alternate: false,
                zero: false,
                localized: false,
                width_is_arg: false,
                has_width: false,
                precision_is_arg: false,
                has_precision: false,
                width: 0_usize,
                precision: 0_usize,
                type_: (0 as libc::c_char),
            }
        }
    }
}
pub unsafe fn __is_digit_56(mut c: libc::c_char) -> bool {
    return ((c as i32) >= (('0' as libc::c_char) as i32))
        && ((c as i32) <= (('9' as libc::c_char) as i32));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___spec_parser_char_ {
    pub context: *mut std_basic_format_parse_context_char_,
    pub first: *const libc::c_char,
    pub last: *const libc::c_char,
    pub spec: std___format___spec,
}
impl std___format___spec_parser_char_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) {
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        (&raw mut (*this).context).write(context);
        (&raw mut (*this).first).write(std_basic_format_parse_context_char_::begin(
            LvalueRef::bind(&raw const (*context)),
        ));
        (&raw mut (*this).last).write(std_basic_format_parse_context_char_::end(LvalueRef::bind(
            &raw const (*context),
        )));
        (&raw mut (*this).spec).write(<std___format___spec>::default());
    }
    pub unsafe fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std___format___spec_parser_char_;
        return (((*this).first) == ((*this).last))
            || (((*(*this).first) as i32) == (('}' as libc::c_char) as i32));
    }
    pub unsafe fn to_align(mut c: libc::c_char) -> libc::c_char {
        return if ((c as i32) == (('<' as libc::c_char) as i32))
            || ((c as i32) == (('>' as libc::c_char) as i32))
            || ((c as i32) == (('^' as libc::c_char) as i32))
        {
            c as libc::c_char
        } else {
            '\0' as libc::c_char
        };
    }
    pub unsafe fn fill_and_align(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        if (std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const())))
            || (((*(*this).first) as i32) == (('{' as libc::c_char) as i32))
        {
            return;
        }
        object!(
            text,
            std_basic_string_view_char__std_char_traits_char__::constructor_5_1(
                (*this).first,
                (*this).last
            )
        );
        let mut c: std___format___code_point = __decode_49(text, 0_usize);
        let mut size: usize = c.size as usize;
        if ((size)
            < (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const text,
            ))))
            && (std___format___spec_parser_char_::to_align(
                *((std_basic_string_view_char__std_char_traits_char__::operator_index(
                    LvalueRef::bind(&raw const text),
                    size,
                ))
                .as_ptr() as *const libc::c_char),
            ) != 0)
        {
            (*this).spec.fill = c.value;
            (*this).spec.align = std___format___spec_parser_char_::to_align(
                *((std_basic_string_view_char__std_char_traits_char__::operator_index(
                    LvalueRef::bind(&raw const text),
                    size,
                ))
                .as_ptr() as *const libc::c_char),
            );
            (*this).first = ((*this).first).wrapping_add((size).wrapping_add(1_usize) as usize);
        } else if std___format___spec_parser_char_::to_align(*(*this).first) != 0 {
            (*this).spec.align = std___format___spec_parser_char_::to_align(*(*this).first);
            (*this).first.prefix_inc();
        }
    }
    pub unsafe fn sign(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        if (!(std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const()))))
            && ((((*(*this).first) as i32) == (('+' as libc::c_char) as i32))
                || (((*(*this).first) as i32) == (('-' as libc::c_char) as i32))
                || (((*(*this).first) as i32) == ((' ' as libc::c_char) as i32)))
        {
            (*this).spec.sign = (*(*this).first) as libc::c_char;
            (*this).first.prefix_inc();
        }
    }
    pub unsafe fn flag(this: LvalueRef<Self>, mut c: libc::c_char) -> bool {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        if (std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const())))
            || (((*(*this).first) as i32) != (c as i32))
        {
            return false;
        }
        (*this).first.prefix_inc();
        return true;
    }
    pub unsafe fn integer(this: LvalueRef<Self>) -> usize {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        let mut value: usize = 0_usize;
        'loop_: while (((*this).first) != ((*this).last)) && (__is_digit_56(*(*this).first)) {
            'for_body: {
                value = ((value).wrapping_mul(10_usize)).wrapping_add(
                    (((*(*this).first) as i32) - (('0' as libc::c_char) as i32)) as usize,
                );
                if (value) > (65535_usize) {
                    __throw_format_error_41(
                        c"format error: invalid width or precision in format-spec".as_ptr(),
                    );
                }
            }
            (*this).first.prefix_inc();
        }
        return value;
    }
    pub unsafe fn width_or_precision(
        this: LvalueRef<Self>,
        value: LvalueRef<usize>,
        is_arg: LvalueRef<bool>,
    ) -> bool {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        let value = value.as_ptr() as *mut usize;
        let is_arg = is_arg.as_ptr() as *mut bool;
        if ((*this).first) == ((*this).last) {
            return false;
        }
        if __is_digit_56(*(*this).first) {
            (*value) = std___format___spec_parser_char_::integer(LvalueRef::bind(this));
            return true;
        }
        if ((*(*this).first) as i32) != (('{' as libc::c_char) as i32) {
            return false;
        }
        (*is_arg) = true;
        (*this).first.prefix_inc();
        if ((*this).first) == ((*this).last) {
            __unmatched_left_brace_47();
        }
        if ((*(*this).first) as i32) == (('}' as libc::c_char) as i32) {
            (*value) = std_basic_format_parse_context_char_::next_arg_id(LvalueRef::bind(
                &raw mut (*(*this).context),
            ));
        } else {
            (*value) = std___format___spec_parser_char_::arg_id(LvalueRef::bind(this));
            if (((*this).first) == ((*this).last))
                || (((*(*this).first) as i32) != (('}' as libc::c_char) as i32))
            {
                __invalid_arg_id_46();
            }
        }
        (*this).first.prefix_inc();
        return true;
    }
    pub unsafe fn arg_id(this: LvalueRef<Self>) -> usize {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        let mut id: usize = 0_usize;
        if (((*this).first) == ((*this).last)) || (!(__is_digit_56(*(*this).first))) {
            __invalid_arg_id_46();
        }
        if ((*(*this).first) as i32) == (('0' as libc::c_char) as i32) {
            (*this).first.prefix_inc();
        } else {
            'loop_: while (((*this).first) != ((*this).last)) && (__is_digit_56(*(*this).first)) {
                'for_body: {
                    id = ((id).wrapping_mul(10_usize)).wrapping_add(
                        (((*(*this).first) as i32) - (('0' as libc::c_char) as i32)) as usize,
                    );
                    if (id) > (65535_usize) {
                        __invalid_arg_id_46();
                    }
                }
                (*this).first.prefix_inc();
            }
        }
        std_basic_format_parse_context_char_::check_arg_id(
            LvalueRef::bind(&raw mut (*(*this).context)),
            id,
        );
        return id;
    }
    pub unsafe fn width(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        if std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const())) {
            return;
        }
        if ((*(*this).first) as i32) == (('0' as libc::c_char) as i32) {
            __throw_format_error_41(
                c"format error: width must be non-zero in format string".as_ptr(),
            );
        }
        (*this).spec.has_width = {
            let _value: *mut usize = &mut (*this).spec.width;
            let _is_arg: *mut bool = &mut (*this).spec.width_is_arg;
            std___format___spec_parser_char_::width_or_precision(
                LvalueRef::bind(this),
                LvalueRef::bind(_value),
                LvalueRef::bind(_is_arg),
            )
        };
    }
    pub unsafe fn precision(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        if !(std___format___spec_parser_char_::flag(LvalueRef::bind(this), '.' as libc::c_char)) {
            return;
        }
        if !({
            let _value: *mut usize = &mut (*this).spec.precision;
            let _is_arg: *mut bool = &mut (*this).spec.precision_is_arg;
            std___format___spec_parser_char_::width_or_precision(
                LvalueRef::bind(this),
                LvalueRef::bind(_value),
                LvalueRef::bind(_is_arg),
            )
        }) {
            __throw_format_error_41(
                c"format error: missing precision after \'.\' in format string".as_ptr(),
            );
        }
        (*this).spec.has_precision = true;
    }
    pub unsafe fn type_(this: LvalueRef<Self>, mut types: *const libc::c_char) {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        if std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const())) {
            return;
        }
        'loop_: while ((*types) as i32) != (('\0' as libc::c_char) as i32) {
            'for_body: {
                if ((*(*this).first) as i32) == ((*types) as i32) {
                    (*this).spec.type_ = *types;
                    (*this).first.prefix_inc();
                    break 'loop_;
                }
            }
            types.prefix_inc();
        }
        if !(std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const()))) {
            __invalid_spec_48();
        }
    }
}
pub unsafe fn __write_padded_57(
    mut text: std_basic_string_view_char__std_char_traits_char__,
    mut text_width: usize,
    context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    spec: LvalueRef<Const<std___format___spec>>,
    mut align: libc::c_char,
    mut fill: u32,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
    let spec = spec.as_ptr() as *const std___format___spec;
    let mut width : usize = std___format___spec::_M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * spec ) ) , LvalueRef ::bind ( context ) , ) ;
    let mut out : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ = std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::out ( LvalueRef::bind(&raw mut ( * context ) ) , ) ;
    if (width) <= (text_width) {
        {
            let mut __begin0: *const libc::c_char =
                std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                    &raw const text,
                ));
            let mut __end0: *const libc::c_char =
                std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                    &raw const text,
                ));
            'loop_: for _ in Iterator::new(
                (&mut __begin0).bind_lvalue(),
                (&mut __end0).bind_lvalue_const(),
            ) {
                let mut c: libc::c_char = *__begin0;
                {
                    temporary!(__tmp_17: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());
                    std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref ( LvalueRef::bind(&mut ( * (temporary!(__tmp_17 = std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_post_inc_6 ( LvalueRef::bind(&raw mut out ) , 0 , ) ) ) ) ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) ) , LvalueRef ::bind ( & c ) , )
                };
            }
        }
        return out;
    }
    let mut padding: usize = (width).wrapping_sub(text_width);
    let mut before: usize = if (align as i32) == (('>' as libc::c_char) as i32) {
        padding
    } else {
        if (align as i32) == (('^' as libc::c_char) as i32) {
            (padding).wrapping_div(2_usize)
        } else {
            0_usize
        }
    };
    let mut padded: Vec<libc::c_char> = vec![0];
    let _dtor_padded = DestroyGuard::new(&raw mut padded);
    __pad_54(LvalueRef::bind(&mut padded), before, fill);
    basic_string_append_58(LvalueRef::bind(&mut padded), LvalueRef::bind(&text));
    __pad_54(
        LvalueRef::bind(&mut padded),
        (padding).wrapping_sub(before),
        fill,
    );
    {
        let mut __begin0: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((padded).as_mut_ptr());
        let mut __end0: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((padded).as_mut_ptr().add((padded).len() - 1));
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let mut c: libc::c_char =
                *((Indirection::indirection((&mut __begin0).bind_lvalue_const())).as_ptr()
                    as *mut libc::c_char);
            {
                temporary!(__tmp_18: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());
                std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref ( LvalueRef::bind(&mut ( * (temporary!(__tmp_18 = std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_post_inc_6 ( LvalueRef::bind(&raw mut out ) , 0 , ) ) ) ) ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) ) , LvalueRef ::bind ( & c ) , )
            };
        }
    }
    return out;
}
pub unsafe fn __write_number_45(
    mut number: std_basic_string_view_char__std_char_traits_char__,
    mut prefix: usize,
    mut pads_with_zeros: bool,
    context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    spec: LvalueRef<Const<std___format___spec>>,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
    let spec = spec.as_ptr() as *const std___format___spec;
    object!(text, Vec<libc::c_char>, |text| {
        temporary!(__tmp_19: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            let _first: *const libc::c_char =
                std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                    &raw const number,
                ));
            let _last: *const libc::c_char =
                std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                    &raw const number,
                ));
            temporary!(__tmp_19 = CxxAllocator::zero_init());
            basic_string_construct_42(text, _first, _last, LvalueRef::bind(&mut __tmp_19))
        }
    });
    if (!((*spec).align != 0)) && ((*spec).zero) && (pads_with_zeros) {
        let mut width : usize = std___format___spec::_M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * spec ) ) , LvalueRef ::bind ( context ) , ) ;
        if (width) > ((text).len() - 1) {
            {
                let _self_: *mut Vec<libc::c_char> = &mut text;
                let _n: usize = (width).wrapping_sub((text).len() - 1);
                throwing_basic_string_insert_59(
                    LvalueRef::bind(_self_),
                    prefix,
                    _n,
                    ('0' as libc::c_char) as libc::c_char,
                )
            };
        }
    }
    return {
        let _text: std_basic_string_view_char__std_char_traits_char__ =
            basic_string_convert_43(LvalueRef::bind(&text));
        let _text_width: usize = (text).len() - 1;
        let _spec: *const std___format___spec = spec;
        let _align: libc::c_char = if (*spec).align != 0 {
            (*spec).align
        } else {
            '>' as libc::c_char
        };
        let _fill: u32 = if (*spec).align != 0 {
            (*spec).fill
        } else {
            32 as u32
        };
        __write_padded_57(
            _text,
            _text_width,
            LvalueRef::bind(context),
            LvalueRef::bind(_spec),
            _align,
            _fill,
        )
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___string_formatter_char_ {
    _M_spec: std___format___spec,
}
impl std___format___string_formatter_char_ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *mut std___format___string_formatter_char_;
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::precision(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::type_(LvalueRef::bind(&raw mut parser), c"s".as_ptr());
        (*this)._M_spec = parser.spec;
        return parser.first;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_2_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___string_formatter_char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___string_formatter_char_::_M_format_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , text , LvalueRef ::bind ( context ) , ) ;
    }
    unsafe fn _M_format_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___string_formatter_char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut width: usize = 0_usize;
        if ((*this)._M_spec.has_width) || ((*this)._M_spec.has_precision) {
            width = __truncate_53(
                LvalueRef::bind(&mut text),
                if (*this)._M_spec.has_precision {
                    std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * this ) . _M_spec ) , LvalueRef ::bind ( context ) , )
                } else {
                    -1_i32 as usize
                },
            );
        }
        return {
            let _spec: *const std___format___spec = &(*this)._M_spec;
            let _align: libc::c_char = if (*this)._M_spec.align != 0 {
                (*this)._M_spec.align
            } else {
                '<' as libc::c_char
            };
            let _fill: u32 = (*this)._M_spec.fill;
            __write_padded_57(
                text,
                width,
                LvalueRef::bind(context),
                LvalueRef::bind(_spec),
                _align,
                _fill,
            )
        };
    }
}
impl Default for std___format___string_formatter_char_ {
    fn default() -> Self {
        unsafe {
            std___format___string_formatter_char_ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
pub unsafe fn __write_digits_44(
    mut end: *mut libc::c_char,
    mut value: u128,
    mut base: u32,
    mut upper: bool,
) -> *mut libc::c_char {
    let mut digit: FnPtr<fn(u32) -> libc::c_char> = lambda!(
        {
            let upper: *mut bool = &mut upper;
        },
        |mut n: u32| -> libc::c_char {
            return if (n) < (10_u32) {
                (('0' as libc::c_char) as u32).wrapping_add(n)
            } else {
                (((if *upper {
                    'A' as libc::c_char
                } else {
                    'a' as libc::c_char
                }) as u32)
                    .wrapping_add(n))
                .wrapping_sub(10_u32)
            } as libc::c_char;
        }
    );
    'loop_: while (value) > ((<u64>::MAX) as u128) {
        (*(*end.prefix_dec())) = digit.call(((value).wrapping_rem(base as u128)) as u32);
        value = (value).wrapping_div(base as u128);
    }
    let mut rest: u64 = value as u64;
    let mut __do_while = true;
    'loop_: while __do_while || ((rest) != (0_u64)) {
        __do_while = false;
        (*(*end.prefix_dec())) = digit.call(((rest).wrapping_rem(base as u64)) as u32);
        rest = (rest).wrapping_div(base as u64);
    }
    return end;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___integer_formatter_char___s__ {
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_char___s__ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *mut std___format___integer_formatter_char___s__;
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::sign(LvalueRef::bind(&raw mut parser));
        parser.spec.alternate = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '#' as libc::c_char,
        );
        parser.spec.zero = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '0' as libc::c_char,
        );
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        parser.spec.localized = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            'L' as libc::c_char,
        );
        std___format___spec_parser_char_::type_(
            LvalueRef::bind(&raw mut parser),
            (*if (('s' as libc::c_char) as i32) == (('s' as libc::c_char) as i32) {
                c"bBdoxXs".as_ptr().cast::<[libc::c_char; 8]>()
            } else {
                c"bBcdoxX".as_ptr().cast::<[libc::c_char; 8]>()
            })
            .as_ptr(),
        );
        (*this)._M_spec = parser.spec;
        if ((*this)._M_spec.type_ as i32) == (0) {
            (*this)._M_spec.type_ = 's' as libc::c_char;
        }
        if ((('s' as libc::c_char) as i32) != (('d' as libc::c_char) as i32))
            && ((((*this)._M_spec.type_ as i32) == (('s' as libc::c_char) as i32))
                || (((*this)._M_spec.type_ as i32) == (('?' as libc::c_char) as i32)))
            && (((*this)._M_spec.sign != 0)
                || ((*this)._M_spec.alternate)
                || ((*this)._M_spec.zero))
        {
            __throw_format_error_41(
                if (('s' as libc::c_char) as i32) == (('s' as libc::c_char) as i32) {
                    c"format error: format-spec contains invalid formatting options for \'bool\'"
                        .as_ptr()
                } else {
                    c"format error: format-spec contains invalid formatting options for \'charT\'"
                        .as_ptr()
                },
            );
        }
        return parser.first;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn _M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___s__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return {
            let _text: std_basic_string_view_char__std_char_traits_char__ = text;
            let _text_width: usize = std_basic_string_view_char__std_char_traits_char__::size(
                LvalueRef::bind(&raw const text),
            );
            let _spec: *const std___format___spec = &(*this)._M_spec;
            let _align: libc::c_char = if (*this)._M_spec.align != 0 {
                (*this)._M_spec.align
            } else {
                '<' as libc::c_char
            };
            let _fill: u32 = (*this)._M_spec.fill;
            __write_padded_57(
                _text,
                _text_width,
                LvalueRef::bind(context),
                LvalueRef::bind(_spec),
                _align,
                _fill,
            )
        };
    }
    pub unsafe fn _M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___s__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___integer_formatter_char___s__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, (   &raw mut c as *mut libc::c_char   ) .cast_const() , 1_usize ) ;
__v } , LvalueRef ::bind ( context ) , ) ;
    }
    pub unsafe fn _M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut negative: bool,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___s__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut type_: libc::c_char = (*this)._M_spec.type_;
        if (type_ as i32) == (('c' as libc::c_char) as i32) {
            let mut limit: u128 = (<libc::c_char>::MAX) as u128;
            if if negative {
                (!(true)) || ((value) > ((limit).wrapping_add(1_u128)))
            } else {
                (value) > (limit)
            } {
                __throw_format_error_41(
                    c"format error: integer not representable as character".as_ptr(),
                );
            }
            let mut c: libc::c_char = value as libc::c_char;
            return std___format___integer_formatter_char___s__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , if negative {   - ( c as i32 ) as libc::c_char   } else { c } , LvalueRef ::bind ( context ) , ) ;
        }
        let mut buffer: [libc::c_char; 131] = [0 as libc::c_char; 131];
        let mut end: *mut libc::c_char = buffer
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 131]>()) as isize);
        let mut base: u32 = if ((type_ as i32) == (('b' as libc::c_char) as i32))
            || ((type_ as i32) == (('B' as libc::c_char) as i32))
        {
            2
        } else {
            if (type_ as i32) == (('o' as libc::c_char) as i32) {
                8
            } else {
                if ((type_ as i32) == (('x' as libc::c_char) as i32))
                    || ((type_ as i32) == (('X' as libc::c_char) as i32))
                {
                    16
                } else {
                    10
                }
            }
        } as u32;
        let mut digits: *mut libc::c_char = __write_digits_44(
            end,
            value,
            base,
            (type_ as i32) == (('X' as libc::c_char) as i32),
        );
        let mut begin: *mut libc::c_char = digits;
        if ((*this)._M_spec.alternate)
            && ((base) != (10_u32))
            && (!(((base) == (8_u32)) && ((value) == (0_u128))))
        {
            if (base) != (8_u32) {
                (*(*begin.prefix_dec())) = type_;
            }
            (*(*begin.prefix_dec())) = '0' as libc::c_char;
        }
        if negative {
            (*(*begin.prefix_dec())) = '-' as libc::c_char;
        } else if (((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
            || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32))
        {
            (*(*begin.prefix_dec())) = (*this)._M_spec.sign;
        }
        return {
            let _number: std_basic_string_view_char__std_char_traits_char__ = {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_3(
                    &raw mut __v,
                    (begin).cast_const(),
                    (((end as usize).wrapping_sub(begin as usize).cast_signed()
                        / ::std::mem::size_of::<libc::c_char>().cast_signed())
                        as i64) as usize,
                );
                __v
            };
            let _prefix: usize = (((digits as usize).wrapping_sub(begin as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                as i64) as usize;
            __write_number_45(
                _number,
                _prefix,
                true,
                LvalueRef::bind(context),
                LvalueRef::bind(&(*this)._M_spec),
            )
        };
    }
    pub unsafe fn _M_format_value_5_unsigned_int_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___s__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut magnitude: u128 = value as u128;
        let mut negative: bool = (value) < (0_u32);
        return {
            let _negative: bool = negative;
            let _value: u128 = if negative {
                (0_u128).wrapping_sub(magnitude)
            } else {
                magnitude
            };
            std___format___integer_formatter_char___s__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , _negative , _value , LvalueRef ::bind ( context ) , )
        };
    }
}
impl Default for std___format___integer_formatter_char___s__ {
    fn default() -> Self {
        unsafe {
            std___format___integer_formatter_char___s__ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___integer_formatter_char___c__ {
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_char___c__ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *mut std___format___integer_formatter_char___c__;
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::sign(LvalueRef::bind(&raw mut parser));
        parser.spec.alternate = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '#' as libc::c_char,
        );
        parser.spec.zero = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '0' as libc::c_char,
        );
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        parser.spec.localized = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            'L' as libc::c_char,
        );
        std___format___spec_parser_char_::type_(
            LvalueRef::bind(&raw mut parser),
            (*if (('c' as libc::c_char) as i32) == (('s' as libc::c_char) as i32) {
                c"bBdoxXs".as_ptr().cast::<[libc::c_char; 8]>()
            } else {
                c"bBcdoxX".as_ptr().cast::<[libc::c_char; 8]>()
            })
            .as_ptr(),
        );
        (*this)._M_spec = parser.spec;
        if ((*this)._M_spec.type_ as i32) == (0) {
            (*this)._M_spec.type_ = 'c' as libc::c_char;
        }
        if ((('c' as libc::c_char) as i32) != (('d' as libc::c_char) as i32))
            && ((((*this)._M_spec.type_ as i32) == (('c' as libc::c_char) as i32))
                || (((*this)._M_spec.type_ as i32) == (('?' as libc::c_char) as i32)))
            && (((*this)._M_spec.sign != 0)
                || ((*this)._M_spec.alternate)
                || ((*this)._M_spec.zero))
        {
            __throw_format_error_41(
                if (('c' as libc::c_char) as i32) == (('s' as libc::c_char) as i32) {
                    c"format error: format-spec contains invalid formatting options for \'bool\'"
                        .as_ptr()
                } else {
                    c"format error: format-spec contains invalid formatting options for \'charT\'"
                        .as_ptr()
                },
            );
        }
        return parser.first;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn _M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___c__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return {
            let _text: std_basic_string_view_char__std_char_traits_char__ = text;
            let _text_width: usize = std_basic_string_view_char__std_char_traits_char__::size(
                LvalueRef::bind(&raw const text),
            );
            let _spec: *const std___format___spec = &(*this)._M_spec;
            let _align: libc::c_char = if (*this)._M_spec.align != 0 {
                (*this)._M_spec.align
            } else {
                '<' as libc::c_char
            };
            let _fill: u32 = (*this)._M_spec.fill;
            __write_padded_57(
                _text,
                _text_width,
                LvalueRef::bind(context),
                LvalueRef::bind(_spec),
                _align,
                _fill,
            )
        };
    }
    pub unsafe fn _M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___c__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___integer_formatter_char___c__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, (   &raw mut c as *mut libc::c_char   ) .cast_const() , 1_usize ) ;
__v } , LvalueRef ::bind ( context ) , ) ;
    }
    pub unsafe fn _M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut negative: bool,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___c__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut type_: libc::c_char = (*this)._M_spec.type_;
        if (type_ as i32) == (('c' as libc::c_char) as i32) {
            let mut limit: u128 = (<libc::c_char>::MAX) as u128;
            if if negative {
                (!(true)) || ((value) > ((limit).wrapping_add(1_u128)))
            } else {
                (value) > (limit)
            } {
                __throw_format_error_41(
                    c"format error: integer not representable as character".as_ptr(),
                );
            }
            let mut c: libc::c_char = value as libc::c_char;
            return std___format___integer_formatter_char___c__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , if negative {   - ( c as i32 ) as libc::c_char   } else { c } , LvalueRef ::bind ( context ) , ) ;
        }
        let mut buffer: [libc::c_char; 131] = [0 as libc::c_char; 131];
        let mut end: *mut libc::c_char = buffer
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 131]>()) as isize);
        let mut base: u32 = if ((type_ as i32) == (('b' as libc::c_char) as i32))
            || ((type_ as i32) == (('B' as libc::c_char) as i32))
        {
            2
        } else {
            if (type_ as i32) == (('o' as libc::c_char) as i32) {
                8
            } else {
                if ((type_ as i32) == (('x' as libc::c_char) as i32))
                    || ((type_ as i32) == (('X' as libc::c_char) as i32))
                {
                    16
                } else {
                    10
                }
            }
        } as u32;
        let mut digits: *mut libc::c_char = __write_digits_44(
            end,
            value,
            base,
            (type_ as i32) == (('X' as libc::c_char) as i32),
        );
        let mut begin: *mut libc::c_char = digits;
        if ((*this)._M_spec.alternate)
            && ((base) != (10_u32))
            && (!(((base) == (8_u32)) && ((value) == (0_u128))))
        {
            if (base) != (8_u32) {
                (*(*begin.prefix_dec())) = type_;
            }
            (*(*begin.prefix_dec())) = '0' as libc::c_char;
        }
        if negative {
            (*(*begin.prefix_dec())) = '-' as libc::c_char;
        } else if (((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
            || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32))
        {
            (*(*begin.prefix_dec())) = (*this)._M_spec.sign;
        }
        return {
            let _number: std_basic_string_view_char__std_char_traits_char__ = {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_3(
                    &raw mut __v,
                    (begin).cast_const(),
                    (((end as usize).wrapping_sub(begin as usize).cast_signed()
                        / ::std::mem::size_of::<libc::c_char>().cast_signed())
                        as i64) as usize,
                );
                __v
            };
            let _prefix: usize = (((digits as usize).wrapping_sub(begin as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                as i64) as usize;
            __write_number_45(
                _number,
                _prefix,
                true,
                LvalueRef::bind(context),
                LvalueRef::bind(&(*this)._M_spec),
            )
        };
    }
    pub unsafe fn _M_format_value_5_unsigned_char_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u8,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___c__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut magnitude: u128 = value as u128;
        let mut negative: bool = (value as i32) < (0);
        return {
            let _negative: bool = negative;
            let _value: u128 = if negative {
                (0_u128).wrapping_sub(magnitude)
            } else {
                magnitude
            };
            std___format___integer_formatter_char___c__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , _negative , _value , LvalueRef ::bind ( context ) , )
        };
    }
}
impl Default for std___format___integer_formatter_char___c__ {
    fn default() -> Self {
        unsafe {
            std___format___integer_formatter_char___c__ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___integer_formatter_char___d__ {
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_char___d__ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *mut std___format___integer_formatter_char___d__;
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::sign(LvalueRef::bind(&raw mut parser));
        parser.spec.alternate = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '#' as libc::c_char,
        );
        parser.spec.zero = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '0' as libc::c_char,
        );
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        parser.spec.localized = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            'L' as libc::c_char,
        );
        std___format___spec_parser_char_::type_(
            LvalueRef::bind(&raw mut parser),
            (*if (('d' as libc::c_char) as i32) == (('s' as libc::c_char) as i32) {
                c"bBdoxXs".as_ptr().cast::<[libc::c_char; 8]>()
            } else {
                c"bBcdoxX".as_ptr().cast::<[libc::c_char; 8]>()
            })
            .as_ptr(),
        );
        (*this)._M_spec = parser.spec;
        if ((*this)._M_spec.type_ as i32) == (0) {
            (*this)._M_spec.type_ = 'd' as libc::c_char;
        }
        {}
        return parser.first;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn _M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___d__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return {
            let _text: std_basic_string_view_char__std_char_traits_char__ = text;
            let _text_width: usize = std_basic_string_view_char__std_char_traits_char__::size(
                LvalueRef::bind(&raw const text),
            );
            let _spec: *const std___format___spec = &(*this)._M_spec;
            let _align: libc::c_char = if (*this)._M_spec.align != 0 {
                (*this)._M_spec.align
            } else {
                '<' as libc::c_char
            };
            let _fill: u32 = (*this)._M_spec.fill;
            __write_padded_57(
                _text,
                _text_width,
                LvalueRef::bind(context),
                LvalueRef::bind(_spec),
                _align,
                _fill,
            )
        };
    }
    pub unsafe fn _M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___d__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___integer_formatter_char___d__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, (   &raw mut c as *mut libc::c_char   ) .cast_const() , 1_usize ) ;
__v } , LvalueRef ::bind ( context ) , ) ;
    }
    pub unsafe fn _M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut negative: bool,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___d__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut type_: libc::c_char = (*this)._M_spec.type_;
        if (type_ as i32) == (('c' as libc::c_char) as i32) {
            let mut limit: u128 = (<libc::c_char>::MAX) as u128;
            if if negative {
                (!(true)) || ((value) > ((limit).wrapping_add(1_u128)))
            } else {
                (value) > (limit)
            } {
                __throw_format_error_41(
                    c"format error: integer not representable as character".as_ptr(),
                );
            }
            let mut c: libc::c_char = value as libc::c_char;
            return std___format___integer_formatter_char___d__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , if negative {   - ( c as i32 ) as libc::c_char   } else { c } , LvalueRef ::bind ( context ) , ) ;
        }
        let mut buffer: [libc::c_char; 131] = [0 as libc::c_char; 131];
        let mut end: *mut libc::c_char = buffer
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 131]>()) as isize);
        let mut base: u32 = if ((type_ as i32) == (('b' as libc::c_char) as i32))
            || ((type_ as i32) == (('B' as libc::c_char) as i32))
        {
            2
        } else {
            if (type_ as i32) == (('o' as libc::c_char) as i32) {
                8
            } else {
                if ((type_ as i32) == (('x' as libc::c_char) as i32))
                    || ((type_ as i32) == (('X' as libc::c_char) as i32))
                {
                    16
                } else {
                    10
                }
            }
        } as u32;
        let mut digits: *mut libc::c_char = __write_digits_44(
            end,
            value,
            base,
            (type_ as i32) == (('X' as libc::c_char) as i32),
        );
        let mut begin: *mut libc::c_char = digits;
        if ((*this)._M_spec.alternate)
            && ((base) != (10_u32))
            && (!(((base) == (8_u32)) && ((value) == (0_u128))))
        {
            if (base) != (8_u32) {
                (*(*begin.prefix_dec())) = type_;
            }
            (*(*begin.prefix_dec())) = '0' as libc::c_char;
        }
        if negative {
            (*(*begin.prefix_dec())) = '-' as libc::c_char;
        } else if (((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
            || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32))
        {
            (*(*begin.prefix_dec())) = (*this)._M_spec.sign;
        }
        return {
            let _number: std_basic_string_view_char__std_char_traits_char__ = {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_3(
                    &raw mut __v,
                    (begin).cast_const(),
                    (((end as usize).wrapping_sub(begin as usize).cast_signed()
                        / ::std::mem::size_of::<libc::c_char>().cast_signed())
                        as i64) as usize,
                );
                __v
            };
            let _prefix: usize = (((digits as usize).wrapping_sub(begin as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                as i64) as usize;
            __write_number_45(
                _number,
                _prefix,
                true,
                LvalueRef::bind(context),
                LvalueRef::bind(&(*this)._M_spec),
            )
        };
    }
    pub unsafe fn _M_format_value_5___int128_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: i128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___d__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut magnitude: u128 = value as u128;
        let mut negative: bool = (value) < (0_i128);
        return {
            let _negative: bool = negative;
            let _value: u128 = if negative {
                (0_u128).wrapping_sub(magnitude)
            } else {
                magnitude
            };
            std___format___integer_formatter_char___d__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , _negative , _value , LvalueRef ::bind ( context ) , )
        };
    }
    pub unsafe fn _M_format_value_5_unsigned___int128_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___d__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut magnitude: u128 = value as u128;
        let mut negative: bool = (value) < (0_u128);
        return {
            let _negative: bool = negative;
            let _value: u128 = if negative {
                (0_u128).wrapping_sub(magnitude)
            } else {
                magnitude
            };
            std___format___integer_formatter_char___d__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , _negative , _value , LvalueRef ::bind ( context ) , )
        };
    }
}
impl Default for std___format___integer_formatter_char___d__ {
    fn default() -> Self {
        unsafe {
            std___format___integer_formatter_char___d__ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___float_formatter_char_ {
    _M_spec: std___format___spec,
}
impl std___format___float_formatter_char_ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *mut std___format___float_formatter_char_;
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::sign(LvalueRef::bind(&raw mut parser));
        parser.spec.alternate = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '#' as libc::c_char,
        );
        parser.spec.zero = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '0' as libc::c_char,
        );
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::precision(LvalueRef::bind(&raw mut parser));
        parser.spec.localized = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            'L' as libc::c_char,
        );
        std___format___spec_parser_char_::type_(
            LvalueRef::bind(&raw mut parser),
            c"aAeEfFgG".as_ptr(),
        );
        (*this)._M_spec = parser.spec;
        return parser.first;
    }
    unsafe fn _M_type(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        return if (((*this)._M_spec.type_ as i32) >= (('A' as libc::c_char) as i32))
            && (((*this)._M_spec.type_ as i32) <= (('G' as libc::c_char) as i32))
        {
            ((((*this)._M_spec.type_ as i32) - (('A' as libc::c_char) as i32))
                + (('a' as libc::c_char) as i32)) as libc::c_char
        } else {
            (*this)._M_spec.type_
        };
    }
    unsafe fn _M_complete(
        this: LvalueRef<Const<Self>>,
        text: LvalueRef<Vec<libc::c_char>>,
        mut prefix: usize,
        mut precision: usize,
    ) {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let text = text.as_ptr() as *mut Vec<libc::c_char>;
        let mut exponent: usize = {
            let mut __tmp_20 = {
                if (std___format___float_formatter_char_::_M_type(LvalueRef::bind(this)) as i32)
                    == (('a' as libc::c_char) as i32)
                {
                    'p' as libc::c_char
                } else {
                    'e' as libc::c_char
                }
            };
            (*text).find_chars(&[__tmp_20], 0_usize)
        };
        if (exponent) == (usize::MAX) {
            exponent = {
                let mut __tmp_21 = {
                    if (std___format___float_formatter_char_::_M_type(LvalueRef::bind(this)) as i32)
                        == (('a' as libc::c_char) as i32)
                    {
                        'P' as libc::c_char
                    } else {
                        'E' as libc::c_char
                    }
                };
                (*text).find_chars(&[__tmp_21], 0_usize)
            };
        }
        if (exponent) == (usize::MAX) {
            exponent = (*text).len() - 1;
        }
        let mut digits: usize = 0_usize;
        let mut significant: bool = false;
        let mut point: bool = false;
        {
            let mut i: usize = prefix;
            'loop_: while (i) < (exponent) {
                'for_body: {
                    if ((&mut (*text))[i] as i32) == (('.' as libc::c_char) as i32) {
                        point = true;
                    } else {
                        significant = (significant)
                            || (((&mut (*text))[i] as i32) != (('0' as libc::c_char) as i32));
                        digits = (digits).wrapping_add(significant as usize);
                    }
                }
                i.prefix_inc();
            }
        }
        if !(significant) {
            digits = 1_usize;
        }
        let mut added: Vec<libc::c_char> = vec![0];
        let _dtor_added = DestroyGuard::new(&raw mut added);
        if !(point) {
            {
                (added).pop();
                (added).push('.' as libc::c_char);
                (added).push(0)
            };
        }
        if (std___format___float_formatter_char_::_M_type(LvalueRef::bind(this)) as i32)
            == (('g' as libc::c_char) as i32)
        {
            'loop_: while (digits) < (precision) {
                'for_body: {
                    {
                        (added).pop();
                        (added).push('0' as libc::c_char);
                        (added).push(0)
                    };
                }
                digits.prefix_inc();
            }
        }
        throwing_basic_string_insert_60(LvalueRef::bind(text), exponent, LvalueRef::bind(&added));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn _M_format_value_2_float_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut precision: usize = if (*this)._M_spec.has_precision {
            std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * this ) . _M_spec ) , LvalueRef ::bind ( context ) , )
        } else {
            6_usize
        };
        object!(text, Vec<libc::c_char>, |text| {
            std___format___float_formatter_char_::_M_convert_4_float(
                LvalueRef::bind(this),
                text,
                value,
                precision as i32,
            )
        });
        if (((*this)._M_spec.type_ as i32) >= (('A' as libc::c_char) as i32))
            && (((*this)._M_spec.type_ as i32) <= (('G' as libc::c_char) as i32))
        {
            {
                let mut __begin4: RandomAccessIterator<libc::c_char> =
                    RandomAccessIterator::Vec((text).as_mut_ptr());
                let mut __end4: RandomAccessIterator<libc::c_char> =
                    RandomAccessIterator::Vec((text).as_mut_ptr().add((text).len() - 1));
                'loop_: for _ in Iterator::new(
                    (&mut __begin4).bind_lvalue(),
                    (&mut __end4).bind_lvalue_const(),
                ) {
                    let c: *mut libc::c_char =
                        &mut (*((Indirection::indirection((&mut __begin4).bind_lvalue_const()))
                            .as_ptr() as *mut libc::c_char));
                    if (((*c) as i32) >= (('a' as libc::c_char) as i32))
                        && (((*c) as i32) <= (('z' as libc::c_char) as i32))
                    {
                        (*c) = ((((*c) as i32) - (('a' as libc::c_char) as i32))
                            + (('A' as libc::c_char) as i32))
                            as libc::c_char;
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && ((((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
                || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32)))
        {
            {
                temporary!(__tmp_23: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_22: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    let mut __v: RandomAccessIterator<libc::c_char> =
                        ZeroInitialization::zero_init();
                    {
                        let _self_: *mut Vec<libc::c_char> = &mut text;
                        temporary!(
                            __tmp_22,
                            Constructor::construct(
                                &raw mut __tmp_22,
                                ((temporary!(
                                    __tmp_23 = RandomAccessIterator::Vec((text).as_mut_ptr())
                                ))
                                .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_61(
                            &raw mut __v,
                            LvalueRef::bind(_self_),
                            ParameterObject::bind(&mut __tmp_22),
                            (*this)._M_spec.sign,
                        )
                    };
                }
            };
        }
        let mut prefix: usize = ((!((text).len() <= 1))
            && (((text[0_usize] as i32) == (('-' as libc::c_char) as i32))
                || ((text[0_usize] as i32) == (('+' as libc::c_char) as i32))
                || ((text[0_usize] as i32) == ((' ' as libc::c_char) as i32))))
            as usize;
        if ((*this)._M_spec.alternate) && ((value).is_finite()) {
            std___format___float_formatter_char_::_M_complete(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut text),
                prefix,
                precision,
            );
        }
        return __write_number_45(
            basic_string_convert_43(LvalueRef::bind(&text)),
            prefix,
            (value).is_finite(),
            LvalueRef::bind(context),
            LvalueRef::bind(&(*this)._M_spec),
        );
    }
    pub unsafe fn _M_format_value_2_double_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut precision: usize = if (*this)._M_spec.has_precision {
            std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * this ) . _M_spec ) , LvalueRef ::bind ( context ) , )
        } else {
            6_usize
        };
        object!(text, Vec<libc::c_char>, |text| {
            std___format___float_formatter_char_::_M_convert_4_double(
                LvalueRef::bind(this),
                text,
                value,
                precision as i32,
            )
        });
        if (((*this)._M_spec.type_ as i32) >= (('A' as libc::c_char) as i32))
            && (((*this)._M_spec.type_ as i32) <= (('G' as libc::c_char) as i32))
        {
            {
                let mut __begin4: RandomAccessIterator<libc::c_char> =
                    RandomAccessIterator::Vec((text).as_mut_ptr());
                let mut __end4: RandomAccessIterator<libc::c_char> =
                    RandomAccessIterator::Vec((text).as_mut_ptr().add((text).len() - 1));
                'loop_: for _ in Iterator::new(
                    (&mut __begin4).bind_lvalue(),
                    (&mut __end4).bind_lvalue_const(),
                ) {
                    let c: *mut libc::c_char =
                        &mut (*((Indirection::indirection((&mut __begin4).bind_lvalue_const()))
                            .as_ptr() as *mut libc::c_char));
                    if (((*c) as i32) >= (('a' as libc::c_char) as i32))
                        && (((*c) as i32) <= (('z' as libc::c_char) as i32))
                    {
                        (*c) = ((((*c) as i32) - (('a' as libc::c_char) as i32))
                            + (('A' as libc::c_char) as i32))
                            as libc::c_char;
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && ((((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
                || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32)))
        {
            {
                temporary!(__tmp_25: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_24: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    let mut __v: RandomAccessIterator<libc::c_char> =
                        ZeroInitialization::zero_init();
                    {
                        let _self_: *mut Vec<libc::c_char> = &mut text;
                        temporary!(
                            __tmp_24,
                            Constructor::construct(
                                &raw mut __tmp_24,
                                ((temporary!(
                                    __tmp_25 = RandomAccessIterator::Vec((text).as_mut_ptr())
                                ))
                                .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_61(
                            &raw mut __v,
                            LvalueRef::bind(_self_),
                            ParameterObject::bind(&mut __tmp_24),
                            (*this)._M_spec.sign,
                        )
                    };
                }
            };
        }
        let mut prefix: usize = ((!((text).len() <= 1))
            && (((text[0_usize] as i32) == (('-' as libc::c_char) as i32))
                || ((text[0_usize] as i32) == (('+' as libc::c_char) as i32))
                || ((text[0_usize] as i32) == ((' ' as libc::c_char) as i32))))
            as usize;
        if ((*this)._M_spec.alternate) && ((value).is_finite()) {
            std___format___float_formatter_char_::_M_complete(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut text),
                prefix,
                precision,
            );
        }
        return __write_number_45(
            basic_string_convert_43(LvalueRef::bind(&text)),
            prefix,
            (value).is_finite(),
            LvalueRef::bind(context),
            LvalueRef::bind(&(*this)._M_spec),
        );
    }
    pub unsafe fn _M_format_value_2_long_double_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut precision: usize = if (*this)._M_spec.has_precision {
            std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * this ) . _M_spec ) , LvalueRef ::bind ( context ) , )
        } else {
            6_usize
        };
        object!(text, Vec<libc::c_char>, |text| {
            std___format___float_formatter_char_::_M_convert_4_long_double(
                LvalueRef::bind(this),
                text,
                value,
                precision as i32,
            )
        });
        if (((*this)._M_spec.type_ as i32) >= (('A' as libc::c_char) as i32))
            && (((*this)._M_spec.type_ as i32) <= (('G' as libc::c_char) as i32))
        {
            {
                let mut __begin4: RandomAccessIterator<libc::c_char> =
                    RandomAccessIterator::Vec((text).as_mut_ptr());
                let mut __end4: RandomAccessIterator<libc::c_char> =
                    RandomAccessIterator::Vec((text).as_mut_ptr().add((text).len() - 1));
                'loop_: for _ in Iterator::new(
                    (&mut __begin4).bind_lvalue(),
                    (&mut __end4).bind_lvalue_const(),
                ) {
                    let c: *mut libc::c_char =
                        &mut (*((Indirection::indirection((&mut __begin4).bind_lvalue_const()))
                            .as_ptr() as *mut libc::c_char));
                    if (((*c) as i32) >= (('a' as libc::c_char) as i32))
                        && (((*c) as i32) <= (('z' as libc::c_char) as i32))
                    {
                        (*c) = ((((*c) as i32) - (('a' as libc::c_char) as i32))
                            + (('A' as libc::c_char) as i32))
                            as libc::c_char;
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && ((((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
                || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32)))
        {
            {
                temporary!(__tmp_27: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_26: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    let mut __v: RandomAccessIterator<libc::c_char> =
                        ZeroInitialization::zero_init();
                    {
                        let _self_: *mut Vec<libc::c_char> = &mut text;
                        temporary!(
                            __tmp_26,
                            Constructor::construct(
                                &raw mut __tmp_26,
                                ((temporary!(
                                    __tmp_27 = RandomAccessIterator::Vec((text).as_mut_ptr())
                                ))
                                .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_61(
                            &raw mut __v,
                            LvalueRef::bind(_self_),
                            ParameterObject::bind(&mut __tmp_26),
                            (*this)._M_spec.sign,
                        )
                    };
                }
            };
        }
        let mut prefix: usize = ((!((text).len() <= 1))
            && (((text[0_usize] as i32) == (('-' as libc::c_char) as i32))
                || ((text[0_usize] as i32) == (('+' as libc::c_char) as i32))
                || ((text[0_usize] as i32) == ((' ' as libc::c_char) as i32))))
            as usize;
        if ((*this)._M_spec.alternate) && ((value).is_finite()) {
            std___format___float_formatter_char_::_M_complete(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut text),
                prefix,
                precision,
            );
        }
        return __write_number_45(
            basic_string_convert_43(LvalueRef::bind(&text)),
            prefix,
            (value).is_finite(),
            LvalueRef::bind(context),
            LvalueRef::bind(&(*this)._M_spec),
        );
    }
    unsafe fn _M_convert_4_float(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut value: f32,
        mut precision: i32,
    ) {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let mut type_: libc::c_char =
            std___format___float_formatter_char_::_M_type(LvalueRef::bind(this));
        let mut format: std_chars_format = if (type_ as i32) == (('a' as libc::c_char) as i32) {
            std_chars_format_hex
        } else {
            if (type_ as i32) == (('e' as libc::c_char) as i32) {
                std_chars_format_scientific
            } else {
                if (type_ as i32) == (('f' as libc::c_char) as i32) {
                    std_chars_format_fixed
                } else {
                    std_chars_format_general
                }
            }
        };
        let mut text: Vec<libc::c_char> = vec![0];
        let _dtor_text = DestroyGuard::new(&raw mut text);
        {
            let mut size: usize = 64_usize;
            'loop_: while true {
                'for_body: {
                    throwing_basic_string_resize_62(LvalueRef::bind(&mut text), size);
                    let mut begin: *mut libc::c_char = (text).as_mut_ptr();
                    let mut end: *mut libc::c_char = begin.offset((size) as isize);
                    let mut result: std_to_chars_result = if ((*this)._M_spec.has_precision)
                        || (((type_ as i32) != (0))
                            && ((type_ as i32) != (('a' as libc::c_char) as i32)))
                    {
                        to_chars_28(begin, end, value, format, precision)
                    } else {
                        if (type_ as i32) == (('a' as libc::c_char) as i32) {
                            to_chars_27(begin, end, value, format)
                        } else {
                            to_chars_26(begin, end, value)
                        }
                    };
                    if (result.ec) == (0_i32) {
                        throwing_basic_string_resize_62(
                            LvalueRef::bind(&mut text),
                            (((result.ptr as usize)
                                .wrapping_sub(begin as usize)
                                .cast_signed()
                                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                                as i64) as usize,
                        );
                        __return.write(std::mem::replace(&mut text, vec![0]));
                        return;
                    }
                }
                size = (size).wrapping_mul(4_usize);
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _M_convert_4_double(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut value: f64,
        mut precision: i32,
    ) {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let mut type_: libc::c_char =
            std___format___float_formatter_char_::_M_type(LvalueRef::bind(this));
        let mut format: std_chars_format = if (type_ as i32) == (('a' as libc::c_char) as i32) {
            std_chars_format_hex
        } else {
            if (type_ as i32) == (('e' as libc::c_char) as i32) {
                std_chars_format_scientific
            } else {
                if (type_ as i32) == (('f' as libc::c_char) as i32) {
                    std_chars_format_fixed
                } else {
                    std_chars_format_general
                }
            }
        };
        let mut text: Vec<libc::c_char> = vec![0];
        let _dtor_text = DestroyGuard::new(&raw mut text);
        {
            let mut size: usize = 64_usize;
            'loop_: while true {
                'for_body: {
                    throwing_basic_string_resize_62(LvalueRef::bind(&mut text), size);
                    let mut begin: *mut libc::c_char = (text).as_mut_ptr();
                    let mut end: *mut libc::c_char = begin.offset((size) as isize);
                    let mut result: std_to_chars_result = if ((*this)._M_spec.has_precision)
                        || (((type_ as i32) != (0))
                            && ((type_ as i32) != (('a' as libc::c_char) as i32)))
                    {
                        to_chars_31(begin, end, value, format, precision)
                    } else {
                        if (type_ as i32) == (('a' as libc::c_char) as i32) {
                            to_chars_30(begin, end, value, format)
                        } else {
                            to_chars_29(begin, end, value)
                        }
                    };
                    if (result.ec) == (0_i32) {
                        throwing_basic_string_resize_62(
                            LvalueRef::bind(&mut text),
                            (((result.ptr as usize)
                                .wrapping_sub(begin as usize)
                                .cast_signed()
                                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                                as i64) as usize,
                        );
                        __return.write(std::mem::replace(&mut text, vec![0]));
                        return;
                    }
                }
                size = (size).wrapping_mul(4_usize);
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _M_convert_4_long_double(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut value: f64,
        mut precision: i32,
    ) {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let mut type_: libc::c_char =
            std___format___float_formatter_char_::_M_type(LvalueRef::bind(this));
        let mut format: std_chars_format = if (type_ as i32) == (('a' as libc::c_char) as i32) {
            std_chars_format_hex
        } else {
            if (type_ as i32) == (('e' as libc::c_char) as i32) {
                std_chars_format_scientific
            } else {
                if (type_ as i32) == (('f' as libc::c_char) as i32) {
                    std_chars_format_fixed
                } else {
                    std_chars_format_general
                }
            }
        };
        let mut text: Vec<libc::c_char> = vec![0];
        let _dtor_text = DestroyGuard::new(&raw mut text);
        {
            let mut size: usize = 64_usize;
            'loop_: while true {
                'for_body: {
                    throwing_basic_string_resize_62(LvalueRef::bind(&mut text), size);
                    let mut begin: *mut libc::c_char = (text).as_mut_ptr();
                    let mut end: *mut libc::c_char = begin.offset((size) as isize);
                    let mut result: std_to_chars_result = if ((*this)._M_spec.has_precision)
                        || (((type_ as i32) != (0))
                            && ((type_ as i32) != (('a' as libc::c_char) as i32)))
                    {
                        to_chars_34(begin, end, value, format, precision)
                    } else {
                        if (type_ as i32) == (('a' as libc::c_char) as i32) {
                            to_chars_33(begin, end, value, format)
                        } else {
                            to_chars_32(begin, end, value)
                        }
                    };
                    if (result.ec) == (0_i32) {
                        throwing_basic_string_resize_62(
                            LvalueRef::bind(&mut text),
                            (((result.ptr as usize)
                                .wrapping_sub(begin as usize)
                                .cast_signed()
                                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                                as i64) as usize,
                        );
                        __return.write(std::mem::replace(&mut text, vec![0]));
                        return;
                    }
                }
                size = (size).wrapping_mul(4_usize);
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl Default for std___format___float_formatter_char_ {
    fn default() -> Self {
        unsafe {
            std___format___float_formatter_char_ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
pub type std___format___kind = i32;
pub const std___format___kind_none: std___format___kind = 0;
pub const std___format___kind_boolean: std___format___kind = 1;
pub const std___format___kind_character: std___format___kind = 2;
pub const std___format___kind_integer: std___format___kind = 3;
pub const std___format___kind_unsigned_integer: std___format___kind = 4;
pub const std___format___kind_long_integer: std___format___kind = 5;
pub const std___format___kind_unsigned_long_integer: std___format___kind = 6;
pub const std___format___kind_widest_integer: std___format___kind = 7;
pub const std___format___kind_unsigned_widest_integer: std___format___kind = 8;
pub const std___format___kind_single: std___format___kind = 9;
pub const std___format___kind_real: std___format___kind = 10;
pub const std___format___kind_long_real: std___format___kind = 11;
pub const std___format___kind_c_string: std___format___kind = 12;
pub const std___format___kind_string: std___format___kind = 13;
pub const std___format___kind_pointer: std___format___kind = 14;
pub const std___format___kind_handle: std___format___kind = 15;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { pub _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ; 2] , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { fn default() -> Self { unsafe { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : [<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default(); 2] , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { pub _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ; 1] , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { fn default() -> Self { unsafe { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : [<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default(); 1] , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ { pub _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ; 1] , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ { fn default() -> Self { unsafe { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ { _M_args : [<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default(); 1] , } } } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { }pub unsafe fn make_format_args_63 ( args_0: LvalueRef<i32 >, args_1: LvalueRef<i32 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = args_0.as_ptr() as *mut i32;
    let args_1 = args_1.as_ptr() as *mut i32;
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_1 ) , ) , ] , } ;
}pub unsafe fn make_format_args_64 ( args_0: LvalueRef<i32 >, args_1: LvalueRef<*const libc::c_char >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = args_0.as_ptr() as *mut i32;
    let args_1 = args_1.as_ptr() as *mut *const libc::c_char;
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_char_ptr ( LvalueRef ::bind ( args_1 ) , ) , ] , } ;
}pub unsafe fn make_format_args_65 ( args: LvalueRef<i32 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = args.as_ptr() as *mut i32;
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args ) , ) , ] , } ;
}pub unsafe fn make_format_args_66 ( args: LvalueRef<bool >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = args.as_ptr() as *mut bool;
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3__Bool ( LvalueRef ::bind ( args ) , ) , ] , } ;
}pub unsafe fn make_format_args_67 ( args: LvalueRef<libc::c_char >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = args.as_ptr() as *mut libc::c_char;
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_char ( LvalueRef ::bind ( args ) , ) , ] , } ;
}pub unsafe fn make_format_args_68 ( args: LvalueRef<f64 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = args.as_ptr() as *mut f64;
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args ) , ) , ] , } ;
}pub unsafe fn make_format_args_69 ( ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_{
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ { _M_args : [ <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() , ] , } ;
}pub unsafe fn make_format_args_70 ( args_0: LvalueRef<*const libc::c_char >, args_1: LvalueRef<f64 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = args_0.as_ptr() as *mut *const libc::c_char;
    let args_1 = args_1.as_ptr() as *mut f64;
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_char_ptr ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_1 ) , ) , ] , } ;
}pub unsafe fn make_format_args_71 ( args: LvalueRef<*const libc::c_char >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = args.as_ptr() as *mut *const libc::c_char;
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_char_ptr ( LvalueRef ::bind ( args ) , ) , ] , } ;
}
pub unsafe fn __format_to_72(
    out: LvalueRef<Vec<libc::c_char>>,
    mut format: std_basic_string_view_char__std_char_traits_char__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
    mut loc: *const libc::c_char,
) {
    let out = out.as_ptr() as *mut Vec<libc::c_char>;
    object!(
        parse,
        std_basic_format_parse_context_char_::constructor_1(format, 0_usize)
    );
    object!(context, std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::constructor_1(args , back_inserter_0 ( LvalueRef ::bind ( out ) , ) , loc ));
    'loop_: while (std_basic_format_parse_context_char_::begin(LvalueRef::bind(&raw const parse)))
        != (std_basic_format_parse_context_char_::end(LvalueRef::bind(&raw const parse)))
    {
        let mut it: *const libc::c_char =
            std_basic_format_parse_context_char_::begin(LvalueRef::bind(&raw const parse));
        let mut c: libc::c_char = *it;
        if ((c as i32) != (('{' as libc::c_char) as i32))
            && ((c as i32) != (('}' as libc::c_char) as i32))
        {
            {
                let mut __tmp_28 = { c };
                (*out).pop();
                (*out).push(__tmp_28);
                (*out).push(0)
            };
            std_basic_format_parse_context_char_::advance_to(
                LvalueRef::bind(&raw mut parse),
                it.offset((1) as isize),
            );
            continue 'loop_;
        }
        it.prefix_inc();
        if ((it) != (std_basic_format_parse_context_char_::end(LvalueRef::bind(&raw const parse))))
            && (((*it) as i32) == (c as i32))
        {
            {
                let mut __tmp_29 = { c };
                (*out).pop();
                (*out).push(__tmp_29);
                (*out).push(0)
            };
            std_basic_format_parse_context_char_::advance_to(
                LvalueRef::bind(&raw mut parse),
                it.offset((1) as isize),
            );
            continue 'loop_;
        }
        if (c as i32) == (('}' as libc::c_char) as i32) {
            __throw_format_error_41(c"format error: unmatched \'}\' in format string".as_ptr());
        }
        if {
            temporary!(__tmp_30: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
            (std_basic_string_view_char__std_char_traits_char__::find_45(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_30,
                        std_basic_string_view_char__std_char_traits_char__::constructor_5_1(
                            &raw mut __tmp_30,
                            it,
                            std_basic_format_parse_context_char_::end(LvalueRef::bind(
                                &raw const parse
                            ),)
                        )
                    ))),
                ),
                '}' as libc::c_char,
                0_usize,
            )) == (18446744073709551615 as usize)
        } {
            __unmatched_left_brace_47();
        }
        let mut id: usize = 0_usize;
        if (((*it) as i32) == (('}' as libc::c_char) as i32))
            || (((*it) as i32) == ((':' as libc::c_char) as i32))
        {
            id = std_basic_format_parse_context_char_::next_arg_id(LvalueRef::bind(&raw mut parse));
        } else {
            std_basic_format_parse_context_char_::advance_to(LvalueRef::bind(&raw mut parse), it);
            object!(
                parser,
                std___format___spec_parser_char_::constructor_1(LvalueRef::bind(&mut parse))
            );
            id = std___format___spec_parser_char_::arg_id(LvalueRef::bind(&raw mut parser));
            it = parser.first;
            if ((it)
                == (std_basic_format_parse_context_char_::end(LvalueRef::bind(&raw const parse))))
                || ((((*it) as i32) != (('}' as libc::c_char) as i32))
                    && (((*it) as i32) != ((':' as libc::c_char) as i32)))
            {
                __invalid_arg_id_46();
            }
        }
        if ((*it) as i32) == ((':' as libc::c_char) as i32) {
            it.prefix_inc();
        }
        std_basic_format_parse_context_char_::advance_to(LvalueRef::bind(&raw mut parse), it);
        {
            temporary!(__tmp_31: std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = ZeroInitialization::zero_init());
            {
                let __object = & ( * (temporary!(__tmp_31 = std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::arg ( LvalueRef::bind(&raw const context ) , id , ) ) ) ) ;
                let _context: *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  = & mut context ;
                std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_M_format ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut parse ) , LvalueRef ::bind ( _context ) , )
            }
        };
        if ((std_basic_format_parse_context_char_::begin(LvalueRef::bind(&raw const parse)))
            == (std_basic_format_parse_context_char_::end(LvalueRef::bind(&raw const parse))))
            || (((*std_basic_format_parse_context_char_::begin(LvalueRef::bind(&raw const parse)))
                as i32)
                != (('}' as libc::c_char) as i32))
        {
            __unmatched_left_brace_47();
        }
        ({
            let __object = &raw mut parse;
            let _it: *const libc::c_char =
                std_basic_format_parse_context_char_::begin(LvalueRef::bind(&raw const parse))
                    .offset((1) as isize);
            std_basic_format_parse_context_char_::advance_to(LvalueRef::bind(__object), _it)
        });
    }
}
pub unsafe fn vformat_73(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_string_view_char__std_char_traits_char__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
) {
    let mut out: Vec<libc::c_char> = vec![0];
    let _dtor_out = DestroyGuard::new(&raw mut out);
    __format_to_72(LvalueRef::bind(&mut out), format, args, std::ptr::null());
    __return.write(std::mem::replace(&mut out, vec![0]));
    return;
}
pub unsafe fn bad_74(
    mut f: std_basic_string_view_char__std_char_traits_char__,
    mut a_1: i32,
    mut a_2: i32,
) {
    match ::libcc2rs::catch::<()>(&["St12format_error"], || unsafe {
        object!(s, Vec<libc::c_char>, |s| {
            temporary!(__tmp_32: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ = ZeroInitialization::zero_init());
            vformat_73(s, f, {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_32 = make_format_args_63 ( LvalueRef ::bind ( & mut a_1 ) , LvalueRef ::bind ( & mut a_2 ) , ) ) )) ;
                __v
            })
        });
        libc::printf(
            c"%s: no error %s\n".as_ptr() as *const libc::c_char,
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(&raw const f)),
            (s).as_ptr(),
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_format_error>("St12format_error") {
                let e: *const std_format_error = __thrown;
                libc::printf(
                    c"%s: [%s]\n".as_ptr() as *const libc::c_char,
                    std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                        &raw const f,
                    )),
                    std_runtime_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn bad_75(
    mut f: std_basic_string_view_char__std_char_traits_char__,
    mut a_1: i32,
    mut a_2: *const libc::c_char,
) {
    match ::libcc2rs::catch::<()>(&["St12format_error"], || unsafe {
        object!(s, Vec<libc::c_char>, |s| {
            temporary!(__tmp_33: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ = ZeroInitialization::zero_init());
            vformat_73(s, f, {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_33 = make_format_args_64 ( LvalueRef ::bind ( & mut a_1 ) , LvalueRef ::bind ( & mut a_2 ) , ) ) )) ;
                __v
            })
        });
        libc::printf(
            c"%s: no error %s\n".as_ptr() as *const libc::c_char,
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(&raw const f)),
            (s).as_ptr(),
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_format_error>("St12format_error") {
                let e: *const std_format_error = __thrown;
                libc::printf(
                    c"%s: [%s]\n".as_ptr() as *const libc::c_char,
                    std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                        &raw const f,
                    )),
                    std_runtime_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn bad_76(mut f: std_basic_string_view_char__std_char_traits_char__, mut a: i32) {
    match ::libcc2rs::catch::<()>(&["St12format_error"], || unsafe {
        object!(s, Vec<libc::c_char>, |s| {
            temporary!(__tmp_34: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
            vformat_73(s, f, {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_34 = make_format_args_65 ( LvalueRef ::bind ( & mut a ) , ) ) )) ;
                __v
            })
        });
        libc::printf(
            c"%s: no error %s\n".as_ptr() as *const libc::c_char,
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(&raw const f)),
            (s).as_ptr(),
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_format_error>("St12format_error") {
                let e: *const std_format_error = __thrown;
                libc::printf(
                    c"%s: [%s]\n".as_ptr() as *const libc::c_char,
                    std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                        &raw const f,
                    )),
                    std_runtime_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn bad_77(mut f: std_basic_string_view_char__std_char_traits_char__, mut a: bool) {
    match ::libcc2rs::catch::<()>(&["St12format_error"], || unsafe {
        object!(s, Vec<libc::c_char>, |s| {
            temporary!(__tmp_35: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
            vformat_73(s, f, {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_35 = make_format_args_66 ( LvalueRef ::bind ( & mut a ) , ) ) )) ;
                __v
            })
        });
        libc::printf(
            c"%s: no error %s\n".as_ptr() as *const libc::c_char,
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(&raw const f)),
            (s).as_ptr(),
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_format_error>("St12format_error") {
                let e: *const std_format_error = __thrown;
                libc::printf(
                    c"%s: [%s]\n".as_ptr() as *const libc::c_char,
                    std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                        &raw const f,
                    )),
                    std_runtime_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn bad_78(
    mut f: std_basic_string_view_char__std_char_traits_char__,
    mut a: libc::c_char,
) {
    match ::libcc2rs::catch::<()>(&["St12format_error"], || unsafe {
        object!(s, Vec<libc::c_char>, |s| {
            temporary!(__tmp_36: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
            vformat_73(s, f, {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_36 = make_format_args_67 ( LvalueRef ::bind ( & mut a ) , ) ) )) ;
                __v
            })
        });
        libc::printf(
            c"%s: no error %s\n".as_ptr() as *const libc::c_char,
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(&raw const f)),
            (s).as_ptr(),
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_format_error>("St12format_error") {
                let e: *const std_format_error = __thrown;
                libc::printf(
                    c"%s: [%s]\n".as_ptr() as *const libc::c_char,
                    std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                        &raw const f,
                    )),
                    std_runtime_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn bad_79(mut f: std_basic_string_view_char__std_char_traits_char__, mut a: f64) {
    match ::libcc2rs::catch::<()>(&["St12format_error"], || unsafe {
        object!(s, Vec<libc::c_char>, |s| {
            temporary!(__tmp_37: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
            vformat_73(s, f, {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_37 = make_format_args_68 ( LvalueRef ::bind ( & mut a ) , ) ) )) ;
                __v
            })
        });
        libc::printf(
            c"%s: no error %s\n".as_ptr() as *const libc::c_char,
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(&raw const f)),
            (s).as_ptr(),
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_format_error>("St12format_error") {
                let e: *const std_format_error = __thrown;
                libc::printf(
                    c"%s: [%s]\n".as_ptr() as *const libc::c_char,
                    std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                        &raw const f,
                    )),
                    std_runtime_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn bad_80(mut f: std_basic_string_view_char__std_char_traits_char__) {
    match ::libcc2rs::catch::<()>(&["St12format_error"], || unsafe {
        object!(s, Vec<libc::c_char>, |s| {
            temporary!(__tmp_38: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ = ZeroInitialization::zero_init());
            vformat_73(s, f, {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_3(&raw mut __v, LvalueRef::bind(temporary!(__tmp_38 = make_format_args_69 ( ) ) )) ;
                __v
            })
        });
        libc::printf(
            c"%s: no error %s\n".as_ptr() as *const libc::c_char,
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(&raw const f)),
            (s).as_ptr(),
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_format_error>("St12format_error") {
                let e: *const std_format_error = __thrown;
                libc::printf(
                    c"%s: [%s]\n".as_ptr() as *const libc::c_char,
                    std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                        &raw const f,
                    )),
                    std_runtime_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn bad_81(
    mut f: std_basic_string_view_char__std_char_traits_char__,
    mut a_1: *const libc::c_char,
    mut a_2: f64,
) {
    match ::libcc2rs::catch::<()>(&["St12format_error"], || unsafe {
        object!(s, Vec<libc::c_char>, |s| {
            temporary!(__tmp_39: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ = ZeroInitialization::zero_init());
            vformat_73(s, f, {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_39 = make_format_args_70 ( LvalueRef ::bind ( & mut a_1 ) , LvalueRef ::bind ( & mut a_2 ) , ) ) )) ;
                __v
            })
        });
        libc::printf(
            c"%s: no error %s\n".as_ptr() as *const libc::c_char,
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(&raw const f)),
            (s).as_ptr(),
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_format_error>("St12format_error") {
                let e: *const std_format_error = __thrown;
                libc::printf(
                    c"%s: [%s]\n".as_ptr() as *const libc::c_char,
                    std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                        &raw const f,
                    )),
                    std_runtime_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn bad_82(
    mut f: std_basic_string_view_char__std_char_traits_char__,
    mut a: *const libc::c_char,
) {
    match ::libcc2rs::catch::<()>(&["St12format_error"], || unsafe {
        object!(s, Vec<libc::c_char>, |s| {
            temporary!(__tmp_40: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
            vformat_73(s, f, {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_40 = make_format_args_71 ( LvalueRef ::bind ( & mut a ) , ) ) )) ;
                __v
            })
        });
        libc::printf(
            c"%s: no error %s\n".as_ptr() as *const libc::c_char,
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(&raw const f)),
            (s).as_ptr(),
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_format_error>("St12format_error") {
                let e: *const std_format_error = __thrown;
                libc::printf(
                    c"%s: [%s]\n".as_ptr() as *const libc::c_char,
                    std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                        &raw const f,
                    )),
                    std_runtime_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    bad_74(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{:{}}".as_ptr(),
            );
            __v
        },
        1,
        -1_i32,
    );
    bad_75(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{:{}}".as_ptr(),
            );
            __v
        },
        1,
        c"a".as_ptr(),
    );
    bad_76(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{:c}".as_ptr(),
            );
            __v
        },
        1000,
    );
    bad_77(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{:+}".as_ptr(),
            );
            __v
        },
        true,
    );
    bad_78(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{:#}".as_ptr(),
            );
            __v
        },
        'a' as libc::c_char,
    );
    bad_79(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{:.99999f}".as_ptr(),
            );
            __v
        },
        1_f64,
    );
    bad_76(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{x}".as_ptr(),
            );
            __v
        },
        1,
    );
    bad_76(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{:".as_ptr(),
            );
            __v
        },
        1,
    );
    bad_76(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{:5".as_ptr(),
            );
            __v
        },
        1,
    );
    bad_76(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{0".as_ptr(),
            );
            __v
        },
        1,
    );
    bad_76(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{:00}".as_ptr(),
            );
            __v
        },
        1,
    );
    bad_76(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{:{".as_ptr(),
            );
            __v
        },
        1,
    );
    bad_80({
        let mut __v: std_basic_string_view_char__std_char_traits_char__ =
            ZeroInitialization::zero_init();
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut __v,
            c"a}b".as_ptr(),
        );
        __v
    });
    bad_76(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{ }".as_ptr(),
            );
            __v
        },
        1,
    );
    bad_76(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{0:{1}}".as_ptr(),
            );
            __v
        },
        1,
    );
    bad_74(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{:{1}}".as_ptr(),
            );
            __v
        },
        1,
        2,
    );
    bad_74(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{0:{}}".as_ptr(),
            );
            __v
        },
        1,
        2,
    );
    bad_76(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{01}".as_ptr(),
            );
            __v
        },
        1,
    );
    bad_81(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{:.{}}".as_ptr(),
            );
            __v
        },
        c"abc".as_ptr(),
        2_f64,
    );
    bad_76(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{".as_ptr(),
            );
            __v
        },
        1,
    );
    bad_82(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{:L}".as_ptr(),
            );
            __v
        },
        c"a".as_ptr(),
    );
    bad_74(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{:{:}}".as_ptr(),
            );
            __v
        },
        1,
        2,
    );
    bad_76(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{:0<5}".as_ptr(),
            );
            __v
        },
        1,
    );
    bad_76(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{:}}".as_ptr(),
            );
            __v
        },
        1,
    );
    bad_76(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{:}<5}".as_ptr(),
            );
            __v
        },
        1,
    );
    bad_76(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{:{<5}".as_ptr(),
            );
            __v
        },
        1,
    );
    bad_76(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{99999999}".as_ptr(),
            );
            __v
        },
        1,
    );
    bad_76(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{:\xc3\xa9}".as_ptr(),
            );
            __v
        },
        1,
    );
    bad_82(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{:5s".as_ptr(),
            );
            __v
        },
        c"a".as_ptr(),
    );
    bad_82(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{0:".as_ptr(),
            );
            __v
        },
        c"a".as_ptr(),
    );
    bad_76(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{1}".as_ptr(),
            );
            __v
        },
        1,
    );
    0
}
pub unsafe fn throwing___throw_length_error_83(mut what: *const libc::c_char) {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_length_error = Box::leak(Box::new(<std_length_error>::zero_init()));
            std_length_error::constructor_2(__p, what);
            __p
        },
        "std::length_error",
        [
            ("St12length_error", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
            }),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn throwing___throw_out_of_range_36(mut what: *const libc::c_char) {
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
                Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
            }),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn throwing___throw_bad_alloc_84() {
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
pub unsafe fn throwing___throw_bad_array_new_length_85() {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_bad_array_new_length =
                Box::leak(Box::new(<std_bad_array_new_length>::zero_init()));
            std_bad_array_new_length::constructor_1(__p);
            __p
        },
        "std::bad_array_new_length",
        [
            ("St20bad_array_new_length", |__p| Box::new(__p)),
            ("St9bad_alloc", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_bad_alloc)
            }),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn checked_array_size_20(mut n: usize) -> usize {
    if (n)
        > (((-1_i32 as usize) as u64).wrapping_div(::std::mem::size_of::<libc::c_char>() as u64)
            as usize)
    {
        throwing___throw_bad_array_new_length_85();
    }
    if (((n as u64).wrapping_mul(::std::mem::size_of::<libc::c_char>() as u64)) >> (47)) != (0_u64)
    {
        throwing___throw_bad_alloc_84();
    }
    return n;
}
pub unsafe fn basic_string_construct_42(
    __return: *mut Vec<libc::c_char>,
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    _a2: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let _a2 = _a2.as_ptr() as *const CxxAllocator<libc::c_char>;
    let mut string: Vec<libc::c_char> = vec![0];
    let _dtor_string = DestroyGuard::new(&raw mut string);
    'loop_: while (first) != (last) {
        'for_body: {
            {
                let mut __tmp_41 = { *first };
                (string).pop();
                (string).push(__tmp_41);
                (string).push(0)
            };
        }
        first.prefix_inc();
    }
    __return.write(std::mem::replace(&mut string, vec![0]));
    return;
}
pub unsafe fn basic_string_max_size_86(_a0: LvalueRef<Const<Vec<libc::c_char>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const Vec<libc::c_char>;
    return ((((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as u64)
        .wrapping_sub(1_u64) as usize;
}
pub unsafe fn basic_string_insert_87(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut pos: usize,
    mut n: usize,
    mut c: libc::c_char,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    return LvalueRef::bind({
        temporary!(__tmp_43: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_42: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_42, {
                temporary!(__tmp_43 = CxxAllocator::zero_init());
                throwing_basic_string_construct_88(
                    &raw mut __tmp_42,
                    n,
                    c,
                    LvalueRef::bind(&mut __tmp_43),
                )
            });
            throwing_basic_string_insert_60(
                LvalueRef::bind(self_),
                pos,
                LvalueRef::bind(&mut __tmp_42),
            )
        })
        .as_ptr() as *mut Vec<libc::c_char>
    });
}
pub unsafe fn basic_string_insert_61(
    __return: *mut RandomAccessIterator<libc::c_char>,
    self_: LvalueRef<Vec<libc::c_char>>,
    position: ParameterObject<RandomAccessIterator<libc::c_char>>,
    mut c: libc::c_char,
) {
    let position = position.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let mut pos: usize = {
        temporary!(__tmp_45: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        (match (
            temporary!(__tmp_45 = RandomAccessIterator::Vec((*self_).as_ptr().cast_mut()))
                as *const RandomAccessIterator<libc::c_char>,
        ) {
            (__tmp_44,) => {
                let mut __r: isize = 0;
                Subtraction::subtraction(
                    &raw mut __r,
                    (position).bind_lvalue_const(),
                    (__tmp_44).bind_lvalue_const(),
                );
                __r
            }
        }) as usize
    };
    {
        temporary!(__tmp_46: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_46 = vec![c; (1_usize) as usize]
                    .iter()
                    .cloned()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>()
            );
            throwing_basic_string_insert_60(
                LvalueRef::bind(self_),
                pos,
                LvalueRef::bind(&mut __tmp_46),
            )
        }
    };
    Addition::addition(
        __return,
        (&mut (RandomAccessIterator::Vec((*self_).as_mut_ptr()))).bind_lvalue_const(),
        (&(pos as isize)).bind_lvalue_const(),
    );
    return;
}
pub unsafe fn basic_string_convert_43(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
) -> std_basic_string_view_char__std_char_traits_char__ {
    let self_ = self_.as_ptr() as *const Vec<libc::c_char>;
    return {
        let mut __v: std_basic_string_view_char__std_char_traits_char__ =
            ZeroInitialization::zero_init();
        std_basic_string_view_char__std_char_traits_char__::constructor_3(
            &raw mut __v,
            (*self_).as_ptr(),
            (*self_).len() - 1,
        );
        __v
    };
}
pub unsafe fn basic_string_append_58(
    self_: LvalueRef<Vec<libc::c_char>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let view = view.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
    return LvalueRef::bind({
        let mut __tmp_47 = {
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        let mut __tmp_48 = {
            std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        {
            (*self_).splice((*self_).len().saturating_sub(1)..(*self_).len(), {
                let mut v = ::std::slice::from_raw_parts(__tmp_47, __tmp_48).to_vec();
                v.push(0);
                v
            });
            &raw mut (*self_)
        }
    });
}
pub unsafe fn char_traits_eq_38(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn char_traits_lt_37(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    {
        return (((*a) as u8) as i32) < (((*b) as u8) as i32);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn check_position_89(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut pos: usize,
    mut name: *const libc::c_char,
) {
    let self_ = self_.as_ptr() as *const Vec<libc::c_char>;
    if (pos) > ((*self_).len() - 1) {
        {
            temporary!(__tmp_50: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_51: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_49: Vec<libc::c_char> = ZeroInitialization::zero_init());
            throwing___throw_out_of_range_36(
                (*temporary!(
                    __tmp_49 = {
                        let mut __tmp2 = {
                            let mut __s = {
                                let mut __tmp2 = {
                                    let mut __s = {
                                        let mut __tmp2 = {
                                            let mut __tmp2 = std::slice::from_raw_parts(
                                                c"basic_string::".as_ptr(),
                                                (0..)
                                                    .take_while(|&i| {
                                                        *(c"basic_string::".as_ptr()).add(i) != 0
                                                    })
                                                    .count()
                                                    + 1,
                                            )
                                            .to_vec();
                                            __tmp2.pop();
                                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                                name,
                                                (0..).position(|i| *(name).add(i) == 0).unwrap(),
                                            ));
                                            __tmp2.push(0);
                                            __tmp2
                                        };
                                        __tmp2.pop();
                                        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                            c": __pos (which is ".as_ptr(),
                                            (0..)
                                                .position(|i| {
                                                    *(c": __pos (which is ".as_ptr()).add(i) == 0
                                                })
                                                .unwrap(),
                                        ));
                                        __tmp2.push(0);
                                        __tmp2
                                    };
                                    __s.append_chars(
                                        (*temporary!(
                                            __tmp_50 = u64::format_into(
                                                pos as u64,
                                                &mut std::fmt::NumBuffer::new()
                                            )
                                            .bytes()
                                            .map(|__b| __b as libc::c_char)
                                            .chain([0])
                                            .collect::<Vec<_>>()
                                        ))
                                        .chars(),
                                    );
                                    __s
                                };
                                __tmp2.pop();
                                __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                    c") > this->size() (which is ".as_ptr(),
                                    (0..)
                                        .position(|i| {
                                            *(c") > this->size() (which is ".as_ptr()).add(i) == 0
                                        })
                                        .unwrap(),
                                ));
                                __tmp2.push(0);
                                __tmp2
                            };
                            __s.append_chars(
                                (*temporary!(
                                    __tmp_51 = u64::format_into(
                                        ((*self_).len() - 1) as u64,
                                        &mut std::fmt::NumBuffer::new()
                                    )
                                    .bytes()
                                    .map(|__b| __b as libc::c_char)
                                    .chain([0])
                                    .collect::<Vec<_>>()
                                ))
                                .chars(),
                            );
                            __s
                        };
                        __tmp2.pop();
                        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                            c")".as_ptr(),
                            (0..).position(|i| *(c")".as_ptr()).add(i) == 0).unwrap(),
                        ));
                        __tmp2.push(0);
                        __tmp2
                    }
                ))
                .as_ptr(),
            )
        };
    }
}
pub unsafe fn throwing_basic_string_insert_60(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut pos: usize,
    other: LvalueRef<Const<Vec<libc::c_char>>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let other = other.as_ptr() as *const Vec<libc::c_char>;
    check_position_89(LvalueRef::bind(self_), pos, c"insert".as_ptr());
    return LvalueRef::bind({
        (*self_).insert_chars(pos, (*other).chars());
        &raw mut (*self_)
    });
}
pub unsafe fn throwing_basic_string_insert_59(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut pos: usize,
    mut n: usize,
    mut c: libc::c_char,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    check_position_89(LvalueRef::bind(self_), pos, c"insert".as_ptr());
    return LvalueRef::bind(
        (basic_string_insert_87(LvalueRef::bind(self_), pos, n, c)).as_ptr()
            as *mut Vec<libc::c_char>,
    );
}
pub unsafe fn check_memory_of_string_90(mut n: usize) {
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<libc::c_char>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_84();
    }
}
pub unsafe fn throwing_basic_string_construct_88(
    __return: *mut Vec<libc::c_char>,
    mut n: usize,
    mut c: libc::c_char,
    allocator: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<libc::c_char>;
    if (n)
        >= ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as usize)
    {
        throwing___throw_length_error_83(c"basic_string::_M_create".as_ptr());
    }
    check_memory_of_string_90(n);
    __return.write(
        vec![c; (n) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    );
    return;
}
pub unsafe fn throwing_basic_string_resize_62(self_: LvalueRef<Vec<libc::c_char>>, mut n: usize) {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    if (n) > (basic_string_max_size_86(LvalueRef::bind(self_)) as usize) {
        throwing___throw_length_error_83(c"basic_string::_M_replace_aux".as_ptr());
    }
    check_memory_of_string_90(n);
    {
        let mut __tmp_52 = { n };
        (*self_).pop();
        (*self_).resize((__tmp_52) as usize, 0);
        (*self_).push(0)
    };
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const npos_35);
}
