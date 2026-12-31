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
pub struct std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    container_: *mut Vec<libc::c_char>,
}
impl std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1(this: *mut Self, container: LvalueRef<Vec<libc::c_char>>) {
        let container = (container.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).container_).write((container));
    }    pub unsafe fn operator_assign_2 ( this: LvalueRef<Self> , value: LvalueRef<Const<libc::c_char >>, ) -> LvalueRef<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ >{
        let this = (this.as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let value = (value.as_ptr() as *const libc::c_char);
        {
            let mut __tmp_0 = { (*this).container_ };
            let mut __tmp_1 = { (*value) };
            (*__tmp_0).pop();
            (*__tmp_0).push((__tmp_1));
            (*__tmp_0).push(0)
        };
        return LvalueRef::bind(&mut (*this));
    }    pub unsafe fn operator_assign_3 ( this: LvalueRef<Self> , value: RvalueRef<libc::c_char >, ) -> LvalueRef<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ >{
        let this = (this.as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let value = (value.as_ptr() as *mut libc::c_char);
        {
            let mut __tmp_2 = { (*this).container_ };
            let mut __tmp_3 = { (*value) };
            (*__tmp_2).pop();
            (*__tmp_2).push((__tmp_3));
            (*__tmp_2).push(0)
        };
        return LvalueRef::bind(&mut (*this));
    }    pub unsafe fn operator_deref ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ >{
        let this = (this.as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        return LvalueRef::bind(&mut (*this));
    }    pub unsafe fn operator_inc_5 ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ >{
        let this = (this.as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_6(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = (this.as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        return (*this);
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___
{
    container_: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
}
impl std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ { pub unsafe fn constructor_1(this: *mut Self, container: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) { let container = (container.as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ); (&raw mut (*this).container_).write(( container ) ); } pub unsafe fn operator_assign_2 ( this: LvalueRef<Self> , value: LvalueRef<Const<i32 >>, ) -> LvalueRef<std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > { let this = (this.as_ptr() as *mut std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ ); let value = (value.as_ptr() as *const i32 ); std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut ( * ( * this ) . container_ ) ) , ( * value ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > { let this = (this.as_ptr() as *mut std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ ); return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_6 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ { let this = (this.as_ptr() as *mut std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ ); return ( * this ) ;
} }
impl IteratorTraits for std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ { type DifferenceType = isize ; type ValueType = () ; type Pointer = () ; type Reference = () ; type IteratorCategory = OutputIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    container_: *mut CxxVector<libc::c_char>,
}
impl std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    pub unsafe fn constructor_1(this: *mut Self, container: LvalueRef<CxxVector<libc::c_char>>) {
        let container = (container.as_ptr() as *mut CxxVector<libc::c_char>);
        (&raw mut (*this).container_).write((container));
    }
    pub unsafe fn operator_assign_2(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<libc::c_char>>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_char__std_allocator_char___> {
        let this =
            (this.as_ptr() as *mut std_back_insert_iterator_std_vector_char__std_allocator_char___);
        let value = (value.as_ptr() as *const libc::c_char);
        CxxVector::push_back(((*this).container_).bind_lvalue(), (*value));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_char__std_allocator_char___> {
        let this =
            (this.as_ptr() as *mut std_back_insert_iterator_std_vector_char__std_allocator_char___);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_char__std_allocator_char___> {
        let this =
            (this.as_ptr() as *mut std_back_insert_iterator_std_vector_char__std_allocator_char___);
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    type DifferenceType = isize;
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub unsafe fn back_inserter_0(
    container: LvalueRef<Vec<libc::c_char>>,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let container = (container.as_ptr() as *mut Vec<libc::c_char>);
    return {
        let mut __v: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = ZeroInitialization::zero_init();
        std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(&raw mut __v, LvalueRef::bind(container )) ;
        __v
    };
}
pub unsafe fn back_inserter_1(
    container: LvalueRef<CxxVector<libc::c_char>>,
) -> std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    let container = (container.as_ptr() as *mut CxxVector<libc::c_char>);
    return {
        let mut __v: std_back_insert_iterator_std_vector_char__std_allocator_char___ =
            ZeroInitialization::zero_init();
        std_back_insert_iterator_std_vector_char__std_allocator_char___::constructor_1(
            &raw mut __v,
            LvalueRef::bind(container),
        );
        __v
    };
}pub unsafe fn back_inserter_2 ( container: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
    let container = (container.as_ptr()
        as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
    return {
        let mut __v: std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___  = ZeroInitialization::zero_init();
        std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___::constructor_1(&raw mut __v, LvalueRef::bind(container )) ;
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_const_wchar_t_ptr_ {
    base_: *const i32,
}
impl std_reverse_iterator_const_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_wchar_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_wchar_t_ptr_ {
    base_: *mut i32,
}
impl std_reverse_iterator_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_wchar_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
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
pub unsafe fn operator_eq_3(
    _a0: LvalueRef<Const<std_to_chars_result>>,
    _a1: LvalueRef<Const<std_to_chars_result>>,
) -> bool {
    let _a0 = (_a0.as_ptr() as *const std_to_chars_result);
    let _a1 = (_a1.as_ptr() as *const std_to_chars_result);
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
pub unsafe fn to_chars_4(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: i32,
    mut base: i32,
) -> std_to_chars_result {
    let mut digits: [libc::c_char; 33] = [(0 as libc::c_char); 33];
    let mut size: i32 = 0;
    let mut negative: bool = ((value) < (0));
    let mut __do_while = true;
    'loop_: while __do_while || ((value) != (0)) {
        __do_while = false;
        let mut digit: i32 = ((value) % (base));
        if ((digit) < (0)) {
            digit = -digit;
        }
        digits[(size.postfix_inc()) as usize] = (if ((digit) < (10)) {
            ((('0' as libc::c_char) as i32) + (digit))
        } else {
            (((('a' as libc::c_char) as i32) + (digit)) - (10))
        } as libc::c_char);
        value = (((value) / (base)) as i32);
    }
    if negative {
        digits[(size.postfix_inc()) as usize] = ('-' as libc::c_char);
    }
    if ((((last as usize).wrapping_sub(first as usize).cast_signed()
        / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
        < (size as i64))
    {
        return std_to_chars_result {
            ptr: last,
            ec: std_errc_value_too_large,
        };
    }
    'loop_: while ((size) > (0)) {
        (*first.postfix_inc()) = digits[(*size.prefix_dec()) as usize];
    }
    return std_to_chars_result {
        ptr: first,
        ec: 0_i32,
    };
}
pub unsafe fn __charconv_parse_5(
    mut s: *const libc::c_char,
    mut end: *mut *mut libc::c_char,
    mut _a2: f32,
) -> f32 {
    return libc::strtof((s), (end));
}
pub unsafe fn __charconv_parse_6(
    mut s: *const libc::c_char,
    mut end: *mut *mut libc::c_char,
    mut _a2: f64,
) -> f64 {
    return libc::strtod((s), (end));
}
pub unsafe fn __charconv_parse_7(
    mut s: *const libc::c_char,
    mut end: *mut *mut libc::c_char,
    mut _a2: f64,
) -> f64 {
    return libc::strtod((s), (end));
}
pub unsafe fn __charconv_print_8(
    mut s: *mut libc::c_char,
    mut n: usize,
    mut format: libc::c_char,
    mut precision: i32,
    mut value: f64,
) -> i32 {
    let spec: [libc::c_char; 5] = [
        ('%' as libc::c_char),
        ('.' as libc::c_char),
        ('*' as libc::c_char),
        format,
        ('\0' as libc::c_char),
    ];
    return libc::snprintf(
        s as *mut libc::c_char,
        n as usize,
        spec.as_ptr() as *const libc::c_char,
        (precision),
        (value),
    );
}
pub unsafe fn __charconv_print_9(
    mut s: *mut libc::c_char,
    mut n: usize,
    mut format: libc::c_char,
    mut precision: i32,
    mut value: f64,
) -> i32 {
    let spec: [libc::c_char; 6] = [
        ('%' as libc::c_char),
        ('.' as libc::c_char),
        ('*' as libc::c_char),
        ('L' as libc::c_char),
        format,
        ('\0' as libc::c_char),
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
pub unsafe fn __charconv_next_10(mut text: *mut libc::c_char) -> bool {
    let mut p: *mut libc::c_char = text;
    'loop_: while (((*p) as i32) != (('e' as libc::c_char) as i32)) {
        p.prefix_inc();
    }
    'loop_: while ((p) != (text)) {
        p.prefix_dec();
        if (((*p) as i32) == (('.' as libc::c_char) as i32)) {
            continue 'loop_;
        }
        if (((*p) as i32) != (('9' as libc::c_char) as i32)) {
            (*p).prefix_inc();
            return true;
        }
        (*p) = ('0' as libc::c_char);
    }
    return false;
}
pub unsafe fn __charconv_shortest_11(mut value: f32) -> std___charconv_decimal {
    let mut result: std___charconv_decimal = <std___charconv_decimal>::default();
    let mut text: [libc::c_char; 64] = [(0 as libc::c_char); 64];
    let mut exponent: i32 = 0;
    let mut power: bool = (({
        let (__result, __out) = libcc2rs::math::frexpf((value));
        *(&mut exponent as *mut i32) = __out;
        __result
    }) == (0.5_f64 as f32));
    {
        let mut precision: i32 = 0;
        'loop_: while true {
            'for_body: {
                ({
                    let _s: *mut libc::c_char = text.as_mut_ptr();
                    let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
                    __charconv_print_8(_s, _n, ('e' as libc::c_char), precision, (value as f64))
                });
                if ((precision) >= (36))
                    || ((__charconv_parse_5(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f32,
                    )) == (value))
                {
                    break 'loop_;
                }
                if (power)
                    && (__charconv_next_10(text.as_mut_ptr()))
                    && ((__charconv_parse_5(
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
    'loop_: while (((*p) as i32) != (('e' as libc::c_char) as i32)) {
        'for_body: {
            if (((*p) as i32) >= (('0' as libc::c_char) as i32))
                && (((*p) as i32) <= (('9' as libc::c_char) as i32))
            {
                result.digits[(result.size.postfix_inc()) as usize] = (*p);
            }
        }
        p.prefix_inc();
    }
    result.exponent = ((libc::atoi((p.offset((1) as isize)))) + (1));
    'loop_: while ((result.size) > (1))
        && ((result.digits[((result.size) - (1)) as usize] as i32)
            == (('0' as libc::c_char) as i32))
    {
        result.size.prefix_dec();
    }
    return result;
}
pub unsafe fn __charconv_shortest_12(mut value: f64) -> std___charconv_decimal {
    let mut result: std___charconv_decimal = <std___charconv_decimal>::default();
    let mut text: [libc::c_char; 64] = [(0 as libc::c_char); 64];
    let mut exponent: i32 = 0;
    let mut power: bool = (({
        let (__result, __out) = libcc2rs::math::frexp((value));
        *(&mut exponent as *mut i32) = __out;
        __result
    }) == (0.5_f64));
    {
        let mut precision: i32 = 0;
        'loop_: while true {
            'for_body: {
                ({
                    let _s: *mut libc::c_char = text.as_mut_ptr();
                    let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
                    __charconv_print_8(_s, _n, ('e' as libc::c_char), precision, (value as f64))
                });
                if ((precision) >= (36))
                    || ((__charconv_parse_6(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f64,
                    )) == (value))
                {
                    break 'loop_;
                }
                if (power)
                    && (__charconv_next_10(text.as_mut_ptr()))
                    && ((__charconv_parse_6(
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
    'loop_: while (((*p) as i32) != (('e' as libc::c_char) as i32)) {
        'for_body: {
            if (((*p) as i32) >= (('0' as libc::c_char) as i32))
                && (((*p) as i32) <= (('9' as libc::c_char) as i32))
            {
                result.digits[(result.size.postfix_inc()) as usize] = (*p);
            }
        }
        p.prefix_inc();
    }
    result.exponent = ((libc::atoi((p.offset((1) as isize)))) + (1));
    'loop_: while ((result.size) > (1))
        && ((result.digits[((result.size) - (1)) as usize] as i32)
            == (('0' as libc::c_char) as i32))
    {
        result.size.prefix_dec();
    }
    return result;
}
pub unsafe fn __charconv_shortest_13(mut value: f64) -> std___charconv_decimal {
    let mut result: std___charconv_decimal = <std___charconv_decimal>::default();
    let mut text: [libc::c_char; 64] = [(0 as libc::c_char); 64];
    let mut exponent: i32 = 0;
    let mut power: bool = (({
        let (__result, __out) = libcc2rs::math::frexp((value));
        *(&mut exponent as *mut i32) = __out;
        __result
    }) == (0.5_f64));
    {
        let mut precision: i32 = 0;
        'loop_: while true {
            'for_body: {
                ({
                    let _s: *mut libc::c_char = text.as_mut_ptr();
                    let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
                    __charconv_print_9(_s, _n, ('e' as libc::c_char), precision, (value as f64))
                });
                if ((precision) >= (36))
                    || ((__charconv_parse_7(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f64,
                    )) == (value))
                {
                    break 'loop_;
                }
                if (power)
                    && (__charconv_next_10(text.as_mut_ptr()))
                    && ((__charconv_parse_7(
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
    'loop_: while (((*p) as i32) != (('e' as libc::c_char) as i32)) {
        'for_body: {
            if (((*p) as i32) >= (('0' as libc::c_char) as i32))
                && (((*p) as i32) <= (('9' as libc::c_char) as i32))
            {
                result.digits[(result.size.postfix_inc()) as usize] = (*p);
            }
        }
        p.prefix_inc();
    }
    result.exponent = ((libc::atoi((p.offset((1) as isize)))) + (1));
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
        let this = (this.as_ptr() as *mut std___charconv_output);
        if (((*this).first) == ((*this).last)) {
            (*this).failed = true;
        } else {
            (*(*this).first.postfix_inc()) = c;
        }
    }
    pub unsafe fn put_2(this: LvalueRef<Self>, mut s: *const libc::c_char) {
        let this = (this.as_ptr() as *mut std___charconv_output);
        'loop_: while (((*s) as i32) != (('\0' as libc::c_char) as i32)) {
            'for_body: {
                std___charconv_output::put_1(LvalueRef::bind(this), (*s));
            }
            s.prefix_inc();
        }
    }
    pub unsafe fn result(this: LvalueRef<Const<Self>>) -> std_to_chars_result {
        let this = (this.as_ptr() as *const std___charconv_output);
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
pub unsafe fn __charconv_put_special_14(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f32>,
) -> bool {
    let out = (out.as_ptr() as *mut std___charconv_output);
    let value = (value.as_ptr() as *mut f32);
    if (*value).is_sign_negative() {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), ('-' as libc::c_char));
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
pub unsafe fn __charconv_put_special_15(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f64>,
) -> bool {
    let out = (out.as_ptr() as *mut std___charconv_output);
    let value = (value.as_ptr() as *mut f64);
    if (*value).is_sign_negative() {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), ('-' as libc::c_char));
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
pub unsafe fn __charconv_put_special_16(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f64>,
) -> bool {
    let out = (out.as_ptr() as *mut std___charconv_output);
    let value = (value.as_ptr() as *mut f64);
    if (*value).is_sign_negative() {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), ('-' as libc::c_char));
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
pub unsafe fn __charconv_put_exponent_17(
    out: LvalueRef<std___charconv_output>,
    mut letter: libc::c_char,
    mut exponent: i32,
    mut min_digits: i32,
) {
    let out = (out.as_ptr() as *mut std___charconv_output);
    std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), letter);
    std___charconv_output::put_1(
        LvalueRef::bind(&raw mut (*out)),
        if ((exponent) < (0)) {
            ('-' as libc::c_char)
        } else {
            ('+' as libc::c_char)
        },
    );
    let mut digits: [libc::c_char; 8] = [(0 as libc::c_char); 8];
    let mut end: *mut libc::c_char = ({
        let _first: *mut libc::c_char = digits.as_mut_ptr();
        let _last: *mut libc::c_char = digits
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 8]>()) as isize);
        to_chars_4(
            _first,
            _last,
            if ((exponent) < (0)) {
                -exponent
            } else {
                exponent
            },
            10,
        )
    })
    .ptr;
    if ((((end as usize)
        .wrapping_sub(digits.as_mut_ptr() as usize)
        .cast_signed()
        / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
        < (min_digits as i64))
    {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), ('0' as libc::c_char));
    }
    {
        let mut p: *const libc::c_char = (digits.as_mut_ptr()).cast_const();
        'loop_: while ((p) != ((end).cast_const())) {
            'for_body: {
                std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), (*p));
            }
            p.prefix_inc();
        }
    }
}
pub unsafe fn __charconv_put_hex_18(
    out: LvalueRef<std___charconv_output>,
    mut value: f32,
    mut precision: i32,
) {
    let out = (out.as_ptr() as *mut std___charconv_output);
    let mut scale: i32 = 0;
    if ((precision) < (0)) && ((value) != (0_f32)) && ((value) < (f32::MIN_POSITIVE)) {
        scale = 200;
        value = libcc2rs::math::scalbnf((value), (scale));
    }
    let mut text: [libc::c_char; 64] = [(0 as libc::c_char); 64];
    let mut format: *const libc::c_char = if false {
        c"%La".as_ptr()
    } else {
        c"%a".as_ptr()
    };
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    let mut exponent: i32 = 0;
    if ((precision) > (40)) {
        precision = 40;
    }
    if ((precision) < (0)) {
        libc::snprintf(
            text.as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
            format as *const libc::c_char,
            (value as f64),
        );
    } else {
        ({
            let _s: *mut libc::c_char = text.as_mut_ptr();
            let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
            __charconv_print_8(_s, _n, ('a' as libc::c_char), precision, (value as f64))
        });
    }
    if (true) && ((precision) >= (0)) && ((value) != (0_f32)) && ((value) < (f32::MIN_POSITIVE)) {
        ({
            let _s: *mut libc::c_char = text.as_mut_ptr();
            let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
            __charconv_print_8(
                _s,
                _n,
                ('a' as libc::c_char),
                precision,
                ((1_f64) + (libcc2rs::math::scalbn((value as f64), (126)))),
            )
        });
        text[(2) as usize] = ((text[(2) as usize] as i32) - 1) as libc::c_char;
        scale = 126;
    }
    p = (p).wrapping_add((2 as i32) as usize);
    'loop_: while (((*p) as i32) != (('p' as libc::c_char) as i32)) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), (*p));
        }
        p.prefix_inc();
    }
    exponent = ((libc::atoi((p.offset((1) as isize)))) - (scale));
    __charconv_put_exponent_17(LvalueRef::bind(out), ('p' as libc::c_char), exponent, 1);
}
pub unsafe fn __charconv_put_hex_19(
    out: LvalueRef<std___charconv_output>,
    mut value: f64,
    mut precision: i32,
) {
    let out = (out.as_ptr() as *mut std___charconv_output);
    let mut scale: i32 = 0;
    if ((precision) < (0)) && ((value) != (0_f64)) && ((value) < (f64::MIN_POSITIVE)) {
        scale = 200;
        value = libcc2rs::math::scalbn((value), (scale));
    }
    let mut text: [libc::c_char; 64] = [(0 as libc::c_char); 64];
    let mut format: *const libc::c_char = if false {
        c"%La".as_ptr()
    } else {
        c"%a".as_ptr()
    };
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    let mut exponent: i32 = 0;
    if ((precision) > (40)) {
        precision = 40;
    }
    if ((precision) < (0)) {
        libc::snprintf(
            text.as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
            format as *const libc::c_char,
            (value as f64),
        );
    } else {
        ({
            let _s: *mut libc::c_char = text.as_mut_ptr();
            let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
            __charconv_print_8(_s, _n, ('a' as libc::c_char), precision, (value as f64))
        });
    }
    {}
    p = (p).wrapping_add((2 as i32) as usize);
    'loop_: while (((*p) as i32) != (('p' as libc::c_char) as i32)) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), (*p));
        }
        p.prefix_inc();
    }
    exponent = ((libc::atoi((p.offset((1) as isize)))) - (scale));
    __charconv_put_exponent_17(LvalueRef::bind(out), ('p' as libc::c_char), exponent, 1);
}
pub unsafe fn __charconv_put_hex_20(
    out: LvalueRef<std___charconv_output>,
    mut value: f64,
    mut precision: i32,
) {
    let out = (out.as_ptr() as *mut std___charconv_output);
    let mut scale: i32 = 0;
    if ((precision) < (0)) && ((value) != (0_f64)) && ((value) < (f64::MIN_POSITIVE)) {
        scale = 200;
        value = libcc2rs::math::scalbn((value), (scale));
    }
    let mut text: [libc::c_char; 64] = [(0 as libc::c_char); 64];
    let mut format: *const libc::c_char = if true {
        c"%La".as_ptr()
    } else {
        c"%a".as_ptr()
    };
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    let mut exponent: i32 = 0;
    if ((precision) > (40)) {
        precision = 40;
    }
    if ((precision) < (0)) {
        libcc2rs::unsafe_va::vsnprintf(
            text.as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
            format as *const libc::c_char,
            [(value as f64).into()].as_ptr(),
        );
    } else {
        ({
            let _s: *mut libc::c_char = text.as_mut_ptr();
            let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
            __charconv_print_9(_s, _n, ('a' as libc::c_char), precision, (value as f64))
        });
    }
    {}
    p = (p).wrapping_add((2 as i32) as usize);
    'loop_: while (((*p) as i32) != (('p' as libc::c_char) as i32)) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), (*p));
        }
        p.prefix_inc();
    }
    exponent = ((libc::atoi((p.offset((1) as isize)))) - (scale));
    __charconv_put_exponent_17(LvalueRef::bind(out), ('p' as libc::c_char), exponent, 1);
}
pub unsafe fn __charconv_to_chars_21(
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
    if __charconv_put_special_14(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if ((format) == (std_chars_format_hex)) {
        __charconv_put_hex_18(LvalueRef::bind(&mut out), value, -1_i32);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    let mut decimal: std___charconv_decimal = __charconv_shortest_11(value);
    let mut exponent: i32 = if ((value) == (0_f32)) {
        0
    } else {
        ((decimal.exponent) - (1))
    };
    let mut scientific: bool = ((format) == (std_chars_format_scientific));
    if plain {
        let mut point: i32 = (((decimal.size) > (1)) as i32);
        let mut with_exponent: i32 = (((decimal.size) + (point))
            + (if ((exponent) >= (100)) || ((exponent) <= (-100_i32)) {
                5
            } else {
                4
            }));
        let mut without: i32 = if ((exponent) < (0)) {
            (((decimal.size) + (1)) - (exponent))
        } else {
            if (((exponent) + (1)) >= (decimal.size)) {
                ((exponent) + (1))
            } else {
                ((decimal.size) + (1))
            }
        };
        scientific = ((with_exponent) < (without));
    } else if ((format) == (std_chars_format_general)) {
        scientific = ((exponent) < (-4_i32)) || ((exponent) >= (6));
    }
    if scientific {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut out), decimal.digits[(0) as usize]);
        if ((decimal.size) > (1)) {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), ('.' as libc::c_char));
            {
                let mut i: i32 = 1;
                'loop_: while ((i) < (decimal.size)) {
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
        __charconv_put_exponent_17(
            LvalueRef::bind(&mut out),
            ('e' as libc::c_char),
            exponent,
            2,
        );
    } else if ((exponent) < (0)) {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), c"0.".as_ptr());
        {
            let mut i: i32 = -1_i32;
            'loop_: while ((i) > (exponent)) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        ('0' as libc::c_char),
                    );
                }
                i.prefix_dec();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (decimal.size)) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    } else if (((exponent) + (1)) > (decimal.size)) {
        let mut size: i32 = __charconv_print_8(
            std::ptr::null_mut(),
            0_usize,
            ('f' as libc::c_char),
            0,
            (value as f64),
        );
        let mut text: *mut libc::c_char = Box::leak(
            (0..(((size) + (1)) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        )
        .as_mut_ptr();
        __charconv_print_8(
            text,
            (((size) + (1)) as usize),
            ('f' as libc::c_char),
            0,
            (value as f64),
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
            'loop_: while ((i) < (decimal.size)) {
                'for_body: {
                    if ((i) == ((exponent) + (1))) {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            ('.' as libc::c_char),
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
    if __charconv_put_special_15(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if ((format) == (std_chars_format_hex)) {
        __charconv_put_hex_19(LvalueRef::bind(&mut out), value, -1_i32);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    let mut decimal: std___charconv_decimal = __charconv_shortest_12(value);
    let mut exponent: i32 = if ((value) == (0_f64)) {
        0
    } else {
        ((decimal.exponent) - (1))
    };
    let mut scientific: bool = ((format) == (std_chars_format_scientific));
    if plain {
        let mut point: i32 = (((decimal.size) > (1)) as i32);
        let mut with_exponent: i32 = (((decimal.size) + (point))
            + (if ((exponent) >= (100)) || ((exponent) <= (-100_i32)) {
                5
            } else {
                4
            }));
        let mut without: i32 = if ((exponent) < (0)) {
            (((decimal.size) + (1)) - (exponent))
        } else {
            if (((exponent) + (1)) >= (decimal.size)) {
                ((exponent) + (1))
            } else {
                ((decimal.size) + (1))
            }
        };
        scientific = ((with_exponent) < (without));
    } else if ((format) == (std_chars_format_general)) {
        scientific = ((exponent) < (-4_i32)) || ((exponent) >= (6));
    }
    if scientific {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut out), decimal.digits[(0) as usize]);
        if ((decimal.size) > (1)) {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), ('.' as libc::c_char));
            {
                let mut i: i32 = 1;
                'loop_: while ((i) < (decimal.size)) {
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
        __charconv_put_exponent_17(
            LvalueRef::bind(&mut out),
            ('e' as libc::c_char),
            exponent,
            2,
        );
    } else if ((exponent) < (0)) {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), c"0.".as_ptr());
        {
            let mut i: i32 = -1_i32;
            'loop_: while ((i) > (exponent)) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        ('0' as libc::c_char),
                    );
                }
                i.prefix_dec();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (decimal.size)) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    } else if (((exponent) + (1)) > (decimal.size)) {
        let mut size: i32 = __charconv_print_8(
            std::ptr::null_mut(),
            0_usize,
            ('f' as libc::c_char),
            0,
            (value as f64),
        );
        let mut text: *mut libc::c_char = Box::leak(
            (0..(((size) + (1)) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        )
        .as_mut_ptr();
        __charconv_print_8(
            text,
            (((size) + (1)) as usize),
            ('f' as libc::c_char),
            0,
            (value as f64),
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
            'loop_: while ((i) < (decimal.size)) {
                'for_body: {
                    if ((i) == ((exponent) + (1))) {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            ('.' as libc::c_char),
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
    mut value: f64,
    mut format: std_chars_format,
    mut plain: bool,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_16(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if ((format) == (std_chars_format_hex)) {
        __charconv_put_hex_20(LvalueRef::bind(&mut out), value, -1_i32);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    let mut decimal: std___charconv_decimal = __charconv_shortest_13(value);
    let mut exponent: i32 = if ((value) == (0_f64)) {
        0
    } else {
        ((decimal.exponent) - (1))
    };
    let mut scientific: bool = ((format) == (std_chars_format_scientific));
    if plain {
        let mut point: i32 = (((decimal.size) > (1)) as i32);
        let mut with_exponent: i32 = (((decimal.size) + (point))
            + (if ((exponent) >= (100)) || ((exponent) <= (-100_i32)) {
                5
            } else {
                4
            }));
        let mut without: i32 = if ((exponent) < (0)) {
            (((decimal.size) + (1)) - (exponent))
        } else {
            if (((exponent) + (1)) >= (decimal.size)) {
                ((exponent) + (1))
            } else {
                ((decimal.size) + (1))
            }
        };
        scientific = ((with_exponent) < (without));
    } else if ((format) == (std_chars_format_general)) {
        scientific = ((exponent) < (-4_i32)) || ((exponent) >= (6));
    }
    if scientific {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut out), decimal.digits[(0) as usize]);
        if ((decimal.size) > (1)) {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), ('.' as libc::c_char));
            {
                let mut i: i32 = 1;
                'loop_: while ((i) < (decimal.size)) {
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
        __charconv_put_exponent_17(
            LvalueRef::bind(&mut out),
            ('e' as libc::c_char),
            exponent,
            2,
        );
    } else if ((exponent) < (0)) {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), c"0.".as_ptr());
        {
            let mut i: i32 = -1_i32;
            'loop_: while ((i) > (exponent)) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        ('0' as libc::c_char),
                    );
                }
                i.prefix_dec();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (decimal.size)) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    } else if (((exponent) + (1)) > (decimal.size)) {
        let mut size: i32 = __charconv_print_9(
            std::ptr::null_mut(),
            0_usize,
            ('f' as libc::c_char),
            0,
            (value as f64),
        );
        let mut text: *mut libc::c_char = Box::leak(
            (0..(((size) + (1)) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        )
        .as_mut_ptr();
        __charconv_print_9(
            text,
            (((size) + (1)) as usize),
            ('f' as libc::c_char),
            0,
            (value as f64),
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
            'loop_: while ((i) < (decimal.size)) {
                'for_body: {
                    if ((i) == ((exponent) + (1))) {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            ('.' as libc::c_char),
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
pub unsafe fn __charconv_to_chars_24(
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
    if __charconv_put_special_14(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if ((precision) < (0)) {
        precision = 6;
    }
    if ((format) == (std_chars_format_hex)) {
        __charconv_put_hex_18(LvalueRef::bind(&mut out), value, precision);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    };
    let mut letter: libc::c_char = if ((format) == (std_chars_format_scientific)) {
        ('e' as libc::c_char)
    } else {
        if ((format) == (std_chars_format_fixed)) {
            ('f' as libc::c_char)
        } else {
            ('g' as libc::c_char)
        }
    };
    let mut size: i32 = __charconv_print_8(
        std::ptr::null_mut(),
        0_usize,
        letter,
        precision,
        (value as f64),
    );
    let mut text: *mut libc::c_char = Box::leak(
        (0..(((size) + (1)) as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    )
    .as_mut_ptr();
    __charconv_print_8(
        text,
        (((size) + (1)) as usize),
        letter,
        precision,
        (value as f64),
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
    if __charconv_put_special_15(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if ((precision) < (0)) {
        precision = 6;
    }
    if ((format) == (std_chars_format_hex)) {
        __charconv_put_hex_19(LvalueRef::bind(&mut out), value, precision);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    };
    let mut letter: libc::c_char = if ((format) == (std_chars_format_scientific)) {
        ('e' as libc::c_char)
    } else {
        if ((format) == (std_chars_format_fixed)) {
            ('f' as libc::c_char)
        } else {
            ('g' as libc::c_char)
        }
    };
    let mut size: i32 = __charconv_print_8(
        std::ptr::null_mut(),
        0_usize,
        letter,
        precision,
        (value as f64),
    );
    let mut text: *mut libc::c_char = Box::leak(
        (0..(((size) + (1)) as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    )
    .as_mut_ptr();
    __charconv_print_8(
        text,
        (((size) + (1)) as usize),
        letter,
        precision,
        (value as f64),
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
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn __charconv_to_chars_26(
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
    if __charconv_put_special_16(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if ((precision) < (0)) {
        precision = 6;
    }
    if ((format) == (std_chars_format_hex)) {
        __charconv_put_hex_20(LvalueRef::bind(&mut out), value, precision);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    };
    let mut letter: libc::c_char = if ((format) == (std_chars_format_scientific)) {
        ('e' as libc::c_char)
    } else {
        if ((format) == (std_chars_format_fixed)) {
            ('f' as libc::c_char)
        } else {
            ('g' as libc::c_char)
        }
    };
    let mut size: i32 = __charconv_print_9(
        std::ptr::null_mut(),
        0_usize,
        letter,
        precision,
        (value as f64),
    );
    let mut text: *mut libc::c_char = Box::leak(
        (0..(((size) + (1)) as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    )
    .as_mut_ptr();
    __charconv_print_9(
        text,
        (((size) + (1)) as usize),
        letter,
        precision,
        (value as f64),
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
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn to_chars_27(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
) -> std_to_chars_result {
    return __charconv_to_chars_21(first, last, value, 0_i32, true);
}
pub unsafe fn to_chars_28(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return __charconv_to_chars_21(first, last, value, format, false);
}
pub unsafe fn to_chars_29(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return __charconv_to_chars_24(first, last, value, format, precision);
}
pub unsafe fn to_chars_30(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
) -> std_to_chars_result {
    return __charconv_to_chars_22(first, last, value, 0_i32, true);
}
pub unsafe fn to_chars_31(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return __charconv_to_chars_22(first, last, value, format, false);
}
pub unsafe fn to_chars_32(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return __charconv_to_chars_25(first, last, value, format, precision);
}
pub unsafe fn to_chars_33(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
) -> std_to_chars_result {
    return __charconv_to_chars_23(first, last, value, 0_i32, true);
}
pub unsafe fn to_chars_34(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return __charconv_to_chars_23(first, last, value, format, false);
}
pub unsafe fn to_chars_35(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return __charconv_to_chars_26(first, last, value, format, precision);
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
impl std_basic_string_view_char__std_char_traits_char__ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
    ) {
        (&raw mut (*this).data_).write(if ((first) == (last)) {
            std::ptr::null()
        } else {
            (&(*first) as *const libc::c_char)
        });
        (&raw mut (*this).size_).write(
            ((((last as usize).wrapping_sub(first as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
                as usize),
        );
    }
}
pub static mut npos_36: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { (-1_i32 as usize) });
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
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return (*this).data_.offset(((*this).size_) as isize);
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return (*this).size_;
    }
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
    ) -> LvalueRef<Const<libc::c_char>> {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return LvalueRef::bind(&(*(*this).data_.offset((pos) as isize)));
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return (*this).data_;
    }
    pub unsafe fn substr(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        if ((pos) > ((*this).size_)) {
            throwing___throw_out_of_range_37(c"basic_string_view::substr".as_ptr());
        }
        return {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                &raw mut __v,
                (*this).data_.offset((pos) as isize),
                if ((n) < (((*this).size_).wrapping_sub(pos))) {
                    n
                } else {
                    ((*this).size_).wrapping_sub(pos)
                },
            );
            __v
        };
    }
    pub unsafe fn find_45(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        mut pos: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        'loop_: while ((pos) < ((*this).size_)) {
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
        return (18446744073709551615 as usize);
    }
    unsafe fn __length(mut chars: *const libc::c_char) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_4: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_4 = (0 as libc::c_char));
                char_traits_eq_38(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_4),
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
impl std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    pub unsafe fn constructor_5_1(this: *mut Self, mut first: *const i32, mut last: *const i32) {
        (&raw mut (*this).data_).write(if ((first) == (last)) {
            std::ptr::null()
        } else {
            (&(*first) as *const i32)
        });
        (&raw mut (*this).size_).write(
            ((((last as usize).wrapping_sub(first as usize).cast_signed()
                / ::std::mem::size_of::<i32>().cast_signed()) as i64) as usize),
        );
    }
}
pub static mut npos_39: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { (-1_i32 as usize) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    data_: *const i32,
    size_: usize,
}
impl std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const i32, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn constructor_4(this: *mut Self, mut chars: *const i32) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_)
            .write(std_basic_string_view_wchar_t__std_char_traits_wchar_t__::__length(chars));
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this =
            (this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__);
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this =
            (this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__);
        return (*this).data_.offset(((*this).size_) as isize);
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this =
            (this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__);
        return (*this).size_;
    }
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
    ) -> LvalueRef<Const<i32>> {
        let this =
            (this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__);
        return LvalueRef::bind(&(*(*this).data_.offset((pos) as isize)));
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this =
            (this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__);
        return (*this).data_;
    }
    pub unsafe fn substr(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
    ) -> std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
        let this =
            (this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__);
        if ((pos) > ((*this).size_)) {
            throwing___throw_out_of_range_37(c"basic_string_view::substr".as_ptr());
        }
        return {
            let mut __v: std_basic_string_view_wchar_t__std_char_traits_wchar_t__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_3(
                &raw mut __v,
                (*this).data_.offset((pos) as isize),
                if ((n) < (((*this).size_).wrapping_sub(pos))) {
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
        mut other: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =
            (this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if ({
                        let _a: *const i32 = &(*(*this).data_.offset((i) as isize));
                        let _b: *const i32 = &(*other.data_.offset((i) as isize));
                        char_traits_lt_40(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }) {
                        return -1_i32;
                    }
                    if ({
                        let _a: *const i32 = &(*other.data_.offset((i) as isize));
                        let _b: *const i32 = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_40(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }) {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if (((*this).size_) < (other.size_)) {
            -1_i32
        } else {
            if (((*this).size_) > (other.size_)) {
                1
            } else {
                0
            }
        };
    }
    pub unsafe fn find_45(this: LvalueRef<Const<Self>>, mut c: i32, mut pos: usize) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =
            (this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__);
        'loop_: while ((pos) < ((*this).size_)) {
            'for_body: {
                if char_traits_eq_41(
                    LvalueRef::bind(&(*(*this).data_.offset((pos) as isize))),
                    LvalueRef::bind(&c),
                ) {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return (18446744073709551615 as usize);
    }
    unsafe fn __length(mut chars: *const i32) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_5 = 0_i32);
                char_traits_eq_41(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_5),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
impl Default for std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    fn default() -> Self {
        unsafe {
            std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
                data_: std::ptr::null(),
                size_: 0_usize,
            }
        }
    }
}
pub unsafe fn operator_cmp_42(
    mut a: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    mut b: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
) -> libcc2rs::StrongOrdering {
    let mut order: i32 = std_basic_string_view_wchar_t__std_char_traits_wchar_t__::compare_29(
        LvalueRef::bind(&raw const a),
        b,
    );
    return if ((order) < (0)) {
        (libcc2rs::STRONG_ORDERING_LESS)
    } else {
        if ((order) > (0)) {
            (libcc2rs::STRONG_ORDERING_GREATER)
        } else {
            (libcc2rs::STRONG_ORDERING_EQUIVALENT)
        }
    };
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub unsafe fn constructor_12_1(
        this: *mut Self,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_char_ptr_void ( LvalueRef::bind(this ) , first , last , ) ;
    }
}
pub static mut npos_43: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { (-1_i32 as usize) });
pub unsafe fn operator_cmp_44(
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
    let b = (b.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
    return ({
        let _a: std_basic_string_view_wchar_t__std_char_traits_wchar_t__  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind(&raw const ( * a ) ) , ) ;
        let _b: std_basic_string_view_wchar_t__std_char_traits_wchar_t__  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind(&raw const ( * b ) ) , ) ;
        operator_cmp_42(_a, _b)
    });
}
pub type anon_45 = usize;
pub const anon_45___local: anon_45 = 3;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    data_: *mut i32,
    size_: usize,
    capacity_: usize,
    empty_: i32,
    allocator_: CxxAllocator<i32>,
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_i32);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<i32>>>) {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_i32);
        (&raw mut (*this).allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: RvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = (other.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        (&raw mut (*this).data_).write((*other).data_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).empty_).write(0_i32);
        (&raw mut (*this).allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release(
            LvalueRef::bind(&raw mut (*other)),
        );
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        mut chars: *const i32,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
            LvalueRef::bind(this),
            chars,
            n,
        );
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        mut n: usize,
        mut c: i32,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
            LvalueRef::bind(this),
            n,
            c,
        );
    }
    pub unsafe fn to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return {
            let mut __v: std_basic_string_view_wchar_t__std_char_traits_wchar_t__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_3(&raw mut __v, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) , ( * this ) . size_ ) ;
            __v
        };
    }
    pub unsafe fn begin_24(this: LvalueRef<Self>) -> *mut i32 {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn begin_25(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn end_26(this: LvalueRef<Self>) -> *mut i32 {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data ( LvalueRef::bind(this ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
    }
    pub unsafe fn end_27(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return (*this).size_;
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return ((((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div((::std::mem::size_of::<i32>() as u64)) as u64)
            .wrapping_sub(1_u64) as usize);
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return if (((*this).capacity_) > (anon_45___local as usize)) {
            (*this).capacity_
        } else {
            (anon_45___local as usize)
        };
    }
    pub unsafe fn resize_41(this: LvalueRef<Self>, mut n: usize, mut c: i32) {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        if ((n) > ((*this).size_)) {
            ({
                let _n: usize = (n).wrapping_sub((*this).size_);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60 ( LvalueRef::bind(this ) , _n , c , )
            });
        } else {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
                LvalueRef::bind(this),
                n,
            );
        }
    }
    pub unsafe fn resize_42(this: LvalueRef<Self>, mut n: usize) {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::resize_41(
            LvalueRef::bind(this),
            n,
            0_i32,
        );
    }
    pub unsafe fn append_56(
        this: LvalueRef<Self>,
        mut chars: *const i32,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        if ((n) > (((*this).capacity_).wrapping_sub((*this).size_))) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut i32 = ({
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__grow(
                    LvalueRef::bind(this),
                    _n,
                )
            });
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , old , old_capacity , ) ;
        } else {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
        }
        if ((n) != (0_usize)) {
            ({
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            });
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let other = (other.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return LvalueRef ::bind ( ((( { let _chars: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this ) , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
    pub unsafe fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        if ((n) > (((*this).capacity_).wrapping_sub((*this).size_))) {
            ({
                let _n: usize = ({
                    let _n: usize = ((*this).size_).wrapping_add(n);
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , _n , )
                });
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__reallocate ( LvalueRef::bind(this ) , _n , )
            });
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (n)) {
                'for_body: {
                    (*(*this)
                        .data_
                        .offset((((*this).size_).wrapping_add(i)) as isize)) = c;
                }
                i.prefix_inc();
            }
        }
        if ((n) != (0_usize)) {
            ({
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            });
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn push_back(this: LvalueRef<Self>, mut c: i32) {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
            LvalueRef::bind(this),
            1_usize,
            c,
        );
    }
    pub unsafe fn insert_82(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut chars: *const i32,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::insert".as_ptr(),
        );
        return LvalueRef ::bind ( ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::replace_96 ( LvalueRef::bind(this ) , pos , 0_usize , chars , n , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
    pub unsafe fn insert_84(
        this: LvalueRef<Self>,
        mut pos: usize,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let other = (other.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return LvalueRef ::bind ( ((( { let _chars: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_82 ( LvalueRef::bind(this ) , pos , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
    pub unsafe fn insert_86(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return LvalueRef::bind({
            temporary!(__tmp_7: CxxAllocator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_6: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            ((( { temporary!(__tmp_6, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(&raw mut __tmp_6, n , c , LvalueRef::bind(temporary!(__tmp_7 = CxxAllocator::zero_init() ) )) ); std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_84 ( LvalueRef::bind(this ) , pos , LvalueRef ::bind ( & mut __tmp_6 ) , ) } ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ )
        });
    }
    pub unsafe fn erase_93(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::erase".as_ptr(),
        );
        n = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit(
            LvalueRef::bind((this).cast_const()),
            pos,
            n,
        );
        if ((n) != (0_usize)) {
            ({
                let _to: *mut i32 = (*this).data_.offset((pos) as isize);
                let _from: *const i32 =
                    ((*this).data_.offset((pos) as isize).offset((n) as isize)).cast_const();
                let _n: usize = (((*this).size_).wrapping_sub(pos)).wrapping_sub(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    _to, _from, _n,
                )
            });
            ({
                let _n: usize = ((*this).size_).wrapping_sub(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            });
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn replace_96(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: *const i32,
        mut chars_n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::replace".as_ptr(),
        );
        n = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit(
            LvalueRef::bind((this).cast_const()),
            pos,
            n,
        );
        if ((chars_n) == (0_usize)) {
            return LvalueRef ::bind ( ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::erase_93 ( LvalueRef::bind(this ) , pos , n , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
        }
        let mut size: usize = (((*this).size_).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if ((size) > ((*this).capacity_)) {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , size , )
        } else {
            (*this).capacity_
        };
        let mut replaced: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this),
                capacity,
            );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
            replaced,
            (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114(
                LvalueRef::bind(this),
            ))
            .cast_const(),
            pos,
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
            replaced.offset((pos) as isize),
            chars,
            chars_n,
        );
        ({
            let _to: *mut i32 = replaced.offset((pos) as isize).offset((chars_n) as isize);
            let _from: *const i32  = ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) ) .cast_const() ;
            let _n: usize = (((*this).size_).wrapping_sub(pos)).wrapping_sub(n);
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                _to, _from, _n,
            )
        });
        ({
            let _allocated: *mut i32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        });
        (*this).capacity_ = capacity;
        (*this).data_ = replaced;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
            LvalueRef::bind(this),
            size,
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn c_str(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            (&(*this).empty_ as *const i32)
        };
    }
    pub unsafe fn data_114(this: LvalueRef<Self>) -> *mut i32 {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
            LvalueRef::bind(this),
        );
    }
    unsafe fn __copy(mut to: *mut i32, mut from: *const i32, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (n)) {
                'for_body: {
                    (*to.offset((i) as isize)) = (*from.offset((i) as isize));
                }
                i.prefix_inc();
            }
        }
    }
    unsafe fn __data(this: LvalueRef<Self>) -> *mut i32 {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return if !((*this).data_).is_null() {
            (*this).data_
        } else {
            (&mut (*this).empty_ as *mut i32)
        };
    }
    unsafe fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: *const libc::c_char) {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        if ((pos) > ((*this).size_)) {
            throwing___throw_out_of_range_37(what);
        }
    }
    unsafe fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return if ((n) < (((*this).size_).wrapping_sub(pos))) {
            n
        } else {
            ((*this).size_).wrapping_sub(pos)
        };
    }
    unsafe fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = 0_i32;
        }
    }
    unsafe fn __release(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        (*this).data_ = std::ptr::null_mut();
        (*this).size_ = 0_usize;
        (*this).capacity_ = 0_usize;
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut i32 {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        {
            return Box::leak(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_i32)
                    .collect::<Box<[i32]>>(),
            )
            .as_mut_ptr();
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __deallocate(this: LvalueRef<Self>, mut allocated: *mut i32, mut n: usize) {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        {
            {
                let __p = allocated;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<i32>(),
                    )))
                }
            };
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        if ( ( n ) > ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::max_size ( LvalueRef::bind(this ) , ) ) ) { throwing___throw_length_error_46 ( c"basic_string::_M_create" .as_ptr() , ) ;
}
        return if ((n) < ((2_usize).wrapping_mul(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity(
                LvalueRef::bind(this),
            ),
        ))) && ((n) > (anon_45___local as usize))
        {
            ( 2_usize ) . wrapping_mul ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity ( LvalueRef::bind(this ) , ) )
        } else {
            n
        };
    }
    unsafe fn __grow(this: LvalueRef<Self>, mut n: usize) -> *mut i32 {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let mut capacity : usize = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , n , ) ;
        let mut grown: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this),
                capacity,
            );
        ({
            let _from: *const i32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                grown, _from, _n,
            )
        });
        (*this).capacity_ = capacity;
        let mut old: *mut i32 = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
    unsafe fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let mut moved: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this),
                n,
            );
        ({
            let _from: *const i32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                moved, _from, _n,
            )
        });
        ({
            let _allocated: *mut i32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        });
        (*this).data_ = moved;
        (*this).capacity_ = n;
    }
    pub unsafe fn __resize_and_overwrite_43_class__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_bits_basic_string_h_4535_9_(
        this: LvalueRef<Self>,
        mut n: usize,
        mut f: FnPtr<fn(*mut i32, i32) -> i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::resize_42(
            LvalueRef::bind(this),
            n,
        );
        ({
            let _n: usize = (f.call(
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                    LvalueRef::bind(this),
                ),
                (n as i32),
            ) as usize);
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
                LvalueRef::bind(this),
                _n,
            )
        });
    }
    pub unsafe fn append_61_const_char_ptr_void(
        this: LvalueRef<Self>,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while ((first) != (last)) {
            'for_body: {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut chars ) , ( ( * first ) as i32 ) , ) ;
            }
            first.prefix_inc();
        }
        return LvalueRef ::bind ( ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & chars ) , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
    pub unsafe fn append_63_class_std_basic_string_view_wchar_t_(
        this: LvalueRef<Self>,
        chars: LvalueRef<Const<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let chars =
            (chars.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__);
        let mut view: std_basic_string_view_wchar_t__std_char_traits_wchar_t__ = (*chars);
        return LvalueRef ::bind ( ((( { let _chars: *const i32  = std_basic_string_view_wchar_t__std_char_traits_wchar_t__::data ( LvalueRef::bind(&raw const view ) , ) ; let _n: usize  = std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size ( LvalueRef::bind(&raw const view ) , ) ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this ) , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
}
impl Destructible for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        ({
            let _allocated: *mut i32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        });
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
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
pub struct std_length_error {
    pub __base: std_logic_error,
}
impl std_length_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_length_error>(c"St12length_error"),
        __cast: |__this, __type| unsafe {
            let __p =
                (derived_ptr!(__this, std_length_error, __base.__base) as *mut std_length_error);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_length_error>() {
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
                (derived_ptr!(__this, std_length_error, __base.__base) as *mut std_length_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_length_error, __base.__base) as *mut std_length_error);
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
impl Upcast<std_logic_error> for std_length_error {
    unsafe fn upcast(__p: *mut std_length_error) -> *mut std_logic_error {
        (base_ptr!(__p, __base) as *mut std_logic_error)
    }
}
impl Downcast<std_length_error> for std_logic_error {
    unsafe fn downcast(__p: *mut std_logic_error) -> *mut std_length_error {
        (derived_ptr!(__p, std_length_error, __base) as *mut std_length_error)
    }
}
impl Upcast<std_exception> for std_length_error {
    unsafe fn upcast(__p: *mut std_length_error) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<std_length_error> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_length_error {
        (derived_ptr!(__p, std_length_error, __base.__base) as *mut std_length_error)
    }
}
impl Polymorphic for std_length_error {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_length_error) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_length_error {
    unsafe fn delete_virtual(__p: *mut std_length_error) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_length_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_length_error>) {
        let __p = (this.as_ptr() as *mut std_length_error);
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_length_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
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
        let _a0 = (_a0.as_ptr() as *const std_length_error);
        std_logic_error::constructor_4(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_length_error>) {
        let _a0 = (_a0.as_ptr() as *mut std_length_error);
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
pub struct std_monostate {
    __empty: u8,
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
                (derived_ptr!(__this, std_format_error, __base.__base) as *mut std_format_error);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_format_error>() {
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
                (derived_ptr!(__this, std_format_error, __base.__base) as *mut std_format_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_format_error, __base.__base) as *mut std_format_error);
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
impl Upcast<std_runtime_error> for std_format_error {
    unsafe fn upcast(__p: *mut std_format_error) -> *mut std_runtime_error {
        (base_ptr!(__p, __base) as *mut std_runtime_error)
    }
}
impl Downcast<std_format_error> for std_runtime_error {
    unsafe fn downcast(__p: *mut std_runtime_error) -> *mut std_format_error {
        (derived_ptr!(__p, std_format_error, __base) as *mut std_format_error)
    }
}
impl Upcast<std_exception> for std_format_error {
    unsafe fn upcast(__p: *mut std_format_error) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<std_format_error> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_format_error {
        (derived_ptr!(__p, std_format_error, __base.__base) as *mut std_format_error)
    }
}
impl Polymorphic for std_format_error {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_format_error) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_format_error {
    unsafe fn delete_virtual(__p: *mut std_format_error) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_format_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_format_error>) {
        let __p = (this.as_ptr() as *mut std_format_error);
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_format_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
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
        let _a0 = (_a0.as_ptr() as *const std_format_error);
        std_runtime_error::constructor_4(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_format_error::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_format_error>) {
        let _a0 = (_a0.as_ptr() as *mut std_format_error);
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
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_format_error::__VTABLE_0));
    }
}
pub unsafe fn __throw_format_error_47(mut what: *const libc::c_char) {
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
                Box::new((base_ptr!(__p, __base) as *mut std_runtime_error))
            }),
            ("St9exception", |__p| {
                Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
            }),
        ],
    );
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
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
        let this = (this.as_ptr() as *const std_basic_format_parse_context_char_);
        return (*this)._M_begin;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_basic_format_parse_context_char_);
        return (*this)._M_end;
    }
    pub unsafe fn advance_to(this: LvalueRef<Self>, mut it: *const libc::c_char) {
        let this = (this.as_ptr() as *mut std_basic_format_parse_context_char_);
        (*this)._M_begin = it;
    }
    pub unsafe fn next_arg_id(this: LvalueRef<Self>) -> usize {
        let this = (this.as_ptr() as *mut std_basic_format_parse_context_char_);
        std_basic_format_parse_context_char_::_M_set_indexing(LvalueRef::bind(this), 1);
        return (*this)._M_next.postfix_inc();
    }
    pub unsafe fn check_arg_id(this: LvalueRef<Self>, mut _a0: usize) {
        let this = (this.as_ptr() as *mut std_basic_format_parse_context_char_);
        std_basic_format_parse_context_char_::_M_set_indexing(LvalueRef::bind(this), 2);
    }
    unsafe fn _M_set_indexing(this: LvalueRef<Self>, mut indexing: i32) {
        let this = (this.as_ptr() as *mut std_basic_format_parse_context_char_);
        if (((*this)._M_indexing) != (0)) && (((*this)._M_indexing) != (indexing)) {
            __throw_format_error_47(
                c"format error: conflicting indexing style in format string".as_ptr(),
            );
        }
        (*this)._M_indexing = indexing;
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_basic_format_parse_context_wchar_t_ {
    _M_begin: *const i32,
    _M_end: *const i32,
    _M_next: usize,
    _M_indexing: i32,
}
impl std_basic_format_parse_context_wchar_t_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut format: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
        mut _a1: usize,
    ) {
        (&raw mut (*this)._M_begin).write(
            std_basic_string_view_wchar_t__std_char_traits_wchar_t__::begin(LvalueRef::bind(
                &raw const format,
            )),
        );
        (&raw mut (*this)._M_end).write(
            std_basic_string_view_wchar_t__std_char_traits_wchar_t__::end(LvalueRef::bind(
                &raw const format,
            )),
        );
        (&raw mut (*this)._M_next).write(0_usize);
        (&raw mut (*this)._M_indexing).write(0);
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = (this.as_ptr() as *const std_basic_format_parse_context_wchar_t_);
        return (*this)._M_begin;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = (this.as_ptr() as *const std_basic_format_parse_context_wchar_t_);
        return (*this)._M_end;
    }
    pub unsafe fn advance_to(this: LvalueRef<Self>, mut it: *const i32) {
        let this = (this.as_ptr() as *mut std_basic_format_parse_context_wchar_t_);
        (*this)._M_begin = it;
    }
    pub unsafe fn next_arg_id(this: LvalueRef<Self>) -> usize {
        let this = (this.as_ptr() as *mut std_basic_format_parse_context_wchar_t_);
        std_basic_format_parse_context_wchar_t_::_M_set_indexing(LvalueRef::bind(this), 1);
        return (*this)._M_next.postfix_inc();
    }
    pub unsafe fn check_arg_id(this: LvalueRef<Self>, mut _a0: usize) {
        let this = (this.as_ptr() as *mut std_basic_format_parse_context_wchar_t_);
        std_basic_format_parse_context_wchar_t_::_M_set_indexing(LvalueRef::bind(this), 2);
    }
    unsafe fn _M_set_indexing(this: LvalueRef<Self>, mut indexing: i32) {
        let this = (this.as_ptr() as *mut std_basic_format_parse_context_wchar_t_);
        if (((*this)._M_indexing) != (0)) && (((*this)._M_indexing) != (indexing)) {
            __throw_format_error_47(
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
pub struct std_formatter_Point__char_ {
    pub kind: libc::c_char,
}
impl std_formatter_Point__char_ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        c: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> *const libc::c_char {
        let this = (this.as_ptr() as *mut std_formatter_Point__char_);
        let c = (c.as_ptr() as *mut std_basic_format_parse_context_char_);
        let mut it: *const libc::c_char =
            std_basic_format_parse_context_char_::begin(LvalueRef::bind(&raw const (*c)));
        if ((it) != (std_basic_format_parse_context_char_::end(LvalueRef::bind(&raw const (*c)))))
            && (((*it) as i32) != (('}' as libc::c_char) as i32))
        {
            (*this).kind = (*it.postfix_inc());
        }
        return it;
    }
    pub unsafe fn format(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<Point>>,
        c: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = (this.as_ptr() as *const std_formatter_Point__char_);
        let p = (p.as_ptr() as *const Point);
        let c = (c.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        return if (((*this).kind as i32) == (('p' as libc::c_char) as i32)) {
            ({
                let _args_2: *const i32 = &(*p).x;
                let _args_3: *const i32 = &(*p).y;
                format_to_48 ( std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::out ( LvalueRef::bind(&raw mut ( * c ) ) , ) , { let mut __v: std_basic_format_string_char__const_int_ref__const_int_ref_  = ZeroInitialization::zero_init(); std_basic_format_string_char__const_int_ref__const_int_ref_::constructor_1_1(&raw mut __v, & std::mem::transmute(*b"({}, {})\0") ) ;
__v } , LvalueRef ::bind ( _args_2 ) , LvalueRef ::bind ( _args_3 ) , )
            })
        } else {
            ({
                let _args_2: *const i32 = &(*p).x;
                let _args_3: *const i32 = &(*p).y;
                format_to_48 ( std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::out ( LvalueRef::bind(&raw mut ( * c ) ) , ) , { let mut __v: std_basic_format_string_char__const_int_ref__const_int_ref_  = ZeroInitialization::zero_init(); std_basic_format_string_char__const_int_ref__const_int_ref_::constructor_1_2(&raw mut __v, & std::mem::transmute(*b"x={} y={}\0") ) ;
__v } , LvalueRef ::bind ( _args_2 ) , LvalueRef ::bind ( _args_3 ) , )
            })
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_formatter_Point__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_Point__char_ {
                kind: ('p' as libc::c_char),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_Color__char_ {
    pub __base: std_formatter_std_basic_string_view_char__std_char_traits_char____char_,
}
impl Upcast<std_formatter_std_basic_string_view_char__std_char_traits_char____char_>
    for std_formatter_Color__char_
{
    unsafe fn upcast(
        __p: *mut std_formatter_Color__char_,
    ) -> *mut std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
        (base_ptr!(__p, __base)
            as *mut std_formatter_std_basic_string_view_char__std_char_traits_char____char_)
    }
}
impl Downcast<std_formatter_Color__char_>
    for std_formatter_std_basic_string_view_char__std_char_traits_char____char_
{
    unsafe fn downcast(
        __p: *mut std_formatter_std_basic_string_view_char__std_char_traits_char____char_,
    ) -> *mut std_formatter_Color__char_ {
        (derived_ptr!(__p, std_formatter_Color__char_, __base) as *mut std_formatter_Color__char_)
    }
}
impl Upcast<std___format___string_formatter_char_> for std_formatter_Color__char_ {
    unsafe fn upcast(
        __p: *mut std_formatter_Color__char_,
    ) -> *mut std___format___string_formatter_char_ {
        (base_ptr!(__p, __base.__base) as *mut std___format___string_formatter_char_)
    }
}
impl Downcast<std_formatter_Color__char_> for std___format___string_formatter_char_ {
    unsafe fn downcast(
        __p: *mut std___format___string_formatter_char_,
    ) -> *mut std_formatter_Color__char_ {
        (derived_ptr!(__p, std_formatter_Color__char_, __base.__base)
            as *mut std_formatter_Color__char_)
    }
}
impl std_formatter_Color__char_ {
    pub unsafe fn format(
        this: LvalueRef<Const<Self>>,
        mut c: Color,
        ctx: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = (this.as_ptr() as *const std_formatter_Color__char_);
        let ctx = (ctx.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        return std_formatter_std_basic_string_view_char__std_char_traits_char____char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __v, if ( ( c ) == ( Color_Red ) ) { c"red" .as_ptr() } else { c"green" .as_ptr() } ) ;
__v } , LvalueRef ::bind ( ctx ) , ) ;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_formatter_Color__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_Color__char_ { __base : <std_formatter_std_basic_string_view_char__std_char_traits_char____char_ >::default() , }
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
impl Upcast<std___format___string_formatter_char_>
    for std_formatter_std_basic_string_view_char__std_char_traits_char____char_
{
    unsafe fn upcast(
        __p: *mut std_formatter_std_basic_string_view_char__std_char_traits_char____char_,
    ) -> *mut std___format___string_formatter_char_ {
        (base_ptr!(__p, __base) as *mut std___format___string_formatter_char_)
    }
}
impl Downcast<std_formatter_std_basic_string_view_char__std_char_traits_char____char_>
    for std___format___string_formatter_char_
{
    unsafe fn downcast(
        __p: *mut std___format___string_formatter_char_,
    ) -> *mut std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
        (derived_ptr!(
            __p,
            std_formatter_std_basic_string_view_char__std_char_traits_char____char_,
            __base
        ) as *mut std_formatter_std_basic_string_view_char__std_char_traits_char____char_)
    }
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
        let this = (this.as_ptr()
            as *const std_formatter_std_basic_string_view_char__std_char_traits_char____char_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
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
pub struct std_formatter_Hex__char_ {
    pub __base: std_formatter_int__char_,
}
impl Upcast<std_formatter_int__char_> for std_formatter_Hex__char_ {
    unsafe fn upcast(__p: *mut std_formatter_Hex__char_) -> *mut std_formatter_int__char_ {
        (base_ptr!(__p, __base) as *mut std_formatter_int__char_)
    }
}
impl Downcast<std_formatter_Hex__char_> for std_formatter_int__char_ {
    unsafe fn downcast(__p: *mut std_formatter_int__char_) -> *mut std_formatter_Hex__char_ {
        (derived_ptr!(__p, std_formatter_Hex__char_, __base) as *mut std_formatter_Hex__char_)
    }
}
impl Upcast<std___format___integer_formatter_char___d__> for std_formatter_Hex__char_ {
    unsafe fn upcast(
        __p: *mut std_formatter_Hex__char_,
    ) -> *mut std___format___integer_formatter_char___d__ {
        (base_ptr!(__p, __base.__base) as *mut std___format___integer_formatter_char___d__)
    }
}
impl Downcast<std_formatter_Hex__char_> for std___format___integer_formatter_char___d__ {
    unsafe fn downcast(
        __p: *mut std___format___integer_formatter_char___d__,
    ) -> *mut std_formatter_Hex__char_ {
        (derived_ptr!(__p, std_formatter_Hex__char_, __base.__base)
            as *mut std_formatter_Hex__char_)
    }
}
impl std_formatter_Hex__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_(
        this: LvalueRef<Const<Self>>,
        h: LvalueRef<Const<Hex>>,
        ctx: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = (this.as_ptr() as *const std_formatter_Hex__char_);
        let h = (h.as_ptr() as *const Hex);
        let ctx = (ctx.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        let mut out : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ = std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::out ( LvalueRef::bind(&raw mut ( * ctx ) ) , ) ;
        {
            temporary!(__tmp_8: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());
            temporary!(__tmp_9: libc::c_char = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_9 = ('<' as libc::c_char));
                std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_3 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref ( LvalueRef::bind(&mut ( * (temporary!(__tmp_8 = std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_post_inc_6 ( LvalueRef::bind(&raw mut out ) , 0 , ) ) ) ) ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) ) , RvalueRef ::bind ( & mut __tmp_9 ) , )
            })
        };
        std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(&raw mut ( * ctx ) ) , out , ) ;
        out = std_formatter_int__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , ( * h ) . v , LvalueRef ::bind ( ctx ) , ) ;
        {
            temporary!(__tmp_10: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());
            temporary!(__tmp_11: libc::c_char = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_11 = ('>' as libc::c_char));
                std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_3 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref ( LvalueRef::bind(&mut ( * (temporary!(__tmp_10 = std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_post_inc_6 ( LvalueRef::bind(&raw mut out ) , 0 , ) ) ) ) ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) ) , RvalueRef ::bind ( & mut __tmp_11 ) , )
            })
        };
        return out;
    }
}
impl Default for std_formatter_Hex__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_Hex__char_ {
                __base: <std_formatter_int__char_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_int__char_ {
    pub __base: std___format___integer_formatter_char___d__,
}
impl Upcast<std___format___integer_formatter_char___d__> for std_formatter_int__char_ {
    unsafe fn upcast(
        __p: *mut std_formatter_int__char_,
    ) -> *mut std___format___integer_formatter_char___d__ {
        (base_ptr!(__p, __base) as *mut std___format___integer_formatter_char___d__)
    }
}
impl Downcast<std_formatter_int__char_> for std___format___integer_formatter_char___d__ {
    unsafe fn downcast(
        __p: *mut std___format___integer_formatter_char___d__,
    ) -> *mut std_formatter_int__char_ {
        (derived_ptr!(__p, std_formatter_int__char_, __base) as *mut std_formatter_int__char_)
    }
}
impl std_formatter_int__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: i32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = (this.as_ptr() as *const std_formatter_int__char_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        return std___format___integer_formatter_char___d__::_M_format_value_5_int_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_int__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_int__char_ {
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
pub struct std_formatter_bool__char_ {
    pub __base: std___format___integer_formatter_char___s__,
}
impl Upcast<std___format___integer_formatter_char___s__> for std_formatter_bool__char_ {
    unsafe fn upcast(
        __p: *mut std_formatter_bool__char_,
    ) -> *mut std___format___integer_formatter_char___s__ {
        (base_ptr!(__p, __base) as *mut std___format___integer_formatter_char___s__)
    }
}
impl Downcast<std_formatter_bool__char_> for std___format___integer_formatter_char___s__ {
    unsafe fn downcast(
        __p: *mut std___format___integer_formatter_char___s__,
    ) -> *mut std_formatter_bool__char_ {
        (derived_ptr!(__p, std_formatter_bool__char_, __base) as *mut std_formatter_bool__char_)
    }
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
        let this = (this.as_ptr() as *const std_formatter_bool__char_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        if (((*this).__base._M_spec.type_ as i32) != (('s' as libc::c_char) as i32))
            && (((*this).__base._M_spec.type_ as i32) != (0))
        {
            return std___format___integer_formatter_char___s__::_M_format_value_5_unsigned_int_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , ( value as u32 ) , LvalueRef ::bind ( context ) , ) ;
        }
        object!(
            name,
            std_basic_string_view_char__std_char_traits_char__::constructor_4(if value {
                c"true".as_ptr()
            } else {
                c"false".as_ptr()
            })
        );
        object!(text, (Vec<libc::c_char>), |text| {
            temporary!(__tmp_12: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            ({
                let _first: *const libc::c_char =
                    std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                        &raw const name,
                    ));
                let _last: *const libc::c_char =
                    std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                        &raw const name,
                    ));
                temporary!(__tmp_12 = CxxAllocator::zero_init());
                basic_string_construct_49(text, _first, _last, LvalueRef::bind(&mut __tmp_12))
            })
        });
        return std___format___integer_formatter_char___s__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , basic_string_convert_50 ( LvalueRef ::bind ( & text ) , ) , LvalueRef ::bind ( context ) , ) ;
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
impl Upcast<std___format___integer_formatter_char___c__> for std_formatter_char__char_ {
    unsafe fn upcast(
        __p: *mut std_formatter_char__char_,
    ) -> *mut std___format___integer_formatter_char___c__ {
        (base_ptr!(__p, __base) as *mut std___format___integer_formatter_char___c__)
    }
}
impl Downcast<std_formatter_char__char_> for std___format___integer_formatter_char___c__ {
    unsafe fn downcast(
        __p: *mut std___format___integer_formatter_char___c__,
    ) -> *mut std_formatter_char__char_ {
        (derived_ptr!(__p, std_formatter_char__char_, __base) as *mut std_formatter_char__char_)
    }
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
        let this = (this.as_ptr() as *const std_formatter_char__char_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        if (((*this).__base._M_spec.type_ as i32) == (('c' as libc::c_char) as i32))
            || (((*this).__base._M_spec.type_ as i32) == (('?' as libc::c_char) as i32))
            || (((*this).__base._M_spec.type_ as i32) == (0))
        {
            return std___format___integer_formatter_char___c__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , c , LvalueRef ::bind ( context ) , ) ;
        }
        return std___format___integer_formatter_char___c__::_M_format_value_5_unsigned_char_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , ( c as u8 ) , LvalueRef ::bind ( context ) , ) ;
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
impl Upcast<std___format___integer_formatter_char___d__> for std_formatter___int128__char_ {
    unsafe fn upcast(
        __p: *mut std_formatter___int128__char_,
    ) -> *mut std___format___integer_formatter_char___d__ {
        (base_ptr!(__p, __base) as *mut std___format___integer_formatter_char___d__)
    }
}
impl Downcast<std_formatter___int128__char_> for std___format___integer_formatter_char___d__ {
    unsafe fn downcast(
        __p: *mut std___format___integer_formatter_char___d__,
    ) -> *mut std_formatter___int128__char_ {
        (derived_ptr!(__p, std_formatter___int128__char_, __base)
            as *mut std_formatter___int128__char_)
    }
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
        let this = (this.as_ptr() as *const std_formatter___int128__char_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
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
impl Upcast<std___format___integer_formatter_char___d__>
    for std_formatter_unsigned___int128__char_
{
    unsafe fn upcast(
        __p: *mut std_formatter_unsigned___int128__char_,
    ) -> *mut std___format___integer_formatter_char___d__ {
        (base_ptr!(__p, __base) as *mut std___format___integer_formatter_char___d__)
    }
}
impl Downcast<std_formatter_unsigned___int128__char_>
    for std___format___integer_formatter_char___d__
{
    unsafe fn downcast(
        __p: *mut std___format___integer_formatter_char___d__,
    ) -> *mut std_formatter_unsigned___int128__char_ {
        (derived_ptr!(__p, std_formatter_unsigned___int128__char_, __base)
            as *mut std_formatter_unsigned___int128__char_)
    }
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
        let this = (this.as_ptr() as *const std_formatter_unsigned___int128__char_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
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
impl Upcast<std___format___float_formatter_char_> for std_formatter_float__char_ {
    unsafe fn upcast(
        __p: *mut std_formatter_float__char_,
    ) -> *mut std___format___float_formatter_char_ {
        (base_ptr!(__p, __base) as *mut std___format___float_formatter_char_)
    }
}
impl Downcast<std_formatter_float__char_> for std___format___float_formatter_char_ {
    unsafe fn downcast(
        __p: *mut std___format___float_formatter_char_,
    ) -> *mut std_formatter_float__char_ {
        (derived_ptr!(__p, std_formatter_float__char_, __base) as *mut std_formatter_float__char_)
    }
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
        let this = (this.as_ptr() as *const std_formatter_float__char_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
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
impl Upcast<std___format___float_formatter_char_> for std_formatter_double__char_ {
    unsafe fn upcast(
        __p: *mut std_formatter_double__char_,
    ) -> *mut std___format___float_formatter_char_ {
        (base_ptr!(__p, __base) as *mut std___format___float_formatter_char_)
    }
}
impl Downcast<std_formatter_double__char_> for std___format___float_formatter_char_ {
    unsafe fn downcast(
        __p: *mut std___format___float_formatter_char_,
    ) -> *mut std_formatter_double__char_ {
        (derived_ptr!(__p, std_formatter_double__char_, __base) as *mut std_formatter_double__char_)
    }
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
        let this = (this.as_ptr() as *const std_formatter_double__char_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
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
impl Upcast<std___format___float_formatter_char_> for std_formatter_long_double__char_ {
    unsafe fn upcast(
        __p: *mut std_formatter_long_double__char_,
    ) -> *mut std___format___float_formatter_char_ {
        (base_ptr!(__p, __base) as *mut std___format___float_formatter_char_)
    }
}
impl Downcast<std_formatter_long_double__char_> for std___format___float_formatter_char_ {
    unsafe fn downcast(
        __p: *mut std___format___float_formatter_char_,
    ) -> *mut std_formatter_long_double__char_ {
        (derived_ptr!(__p, std_formatter_long_double__char_, __base)
            as *mut std_formatter_long_double__char_)
    }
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
        let this = (this.as_ptr() as *const std_formatter_long_double__char_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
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
pub struct std_formatter_const_void_ptr__char_ {
    _M_spec: std___format___spec,
}
impl std_formatter_const_void_ptr__char_ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> *const libc::c_char {
        let this = (this.as_ptr() as *mut std_formatter_const_void_ptr__char_);
        let context = (context.as_ptr() as *mut std_basic_format_parse_context_char_);
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        parser.spec.zero = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            ('0' as libc::c_char),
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
        let this = (this.as_ptr() as *const std_formatter_const_void_ptr__char_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        let mut buffer: [libc::c_char; 18] = [(0 as libc::c_char); 18];
        let mut end: *mut libc::c_char = buffer
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 18]>()) as isize);
        let mut begin: *mut libc::c_char = __write_digits_51(
            end,
            ((pointer as u64) as u128),
            16_u32,
            (((*this)._M_spec.type_ as i32) == (('P' as libc::c_char) as i32)),
        );
        (*(*begin.prefix_dec())) =
            if (((*this)._M_spec.type_ as i32) == (('P' as libc::c_char) as i32)) {
                ('X' as libc::c_char)
            } else {
                ('x' as libc::c_char)
            };
        (*(*begin.prefix_dec())) = ('0' as libc::c_char);
        return __write_number_52(
            {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_3(
                    &raw mut __v,
                    (begin).cast_const(),
                    ((((end as usize).wrapping_sub(begin as usize).cast_signed()
                        / ::std::mem::size_of::<libc::c_char>().cast_signed())
                        as i64) as usize),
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
pub struct std_formatter_bool__wchar_t_ {
    pub __base: std___format___integer_formatter_wchar_t___s__,
}
impl Upcast<std___format___integer_formatter_wchar_t___s__> for std_formatter_bool__wchar_t_ {
    unsafe fn upcast(
        __p: *mut std_formatter_bool__wchar_t_,
    ) -> *mut std___format___integer_formatter_wchar_t___s__ {
        (base_ptr!(__p, __base) as *mut std___format___integer_formatter_wchar_t___s__)
    }
}
impl Downcast<std_formatter_bool__wchar_t_> for std___format___integer_formatter_wchar_t___s__ {
    unsafe fn downcast(
        __p: *mut std___format___integer_formatter_wchar_t___s__,
    ) -> *mut std_formatter_bool__wchar_t_ {
        (derived_ptr!(__p, std_formatter_bool__wchar_t_, __base)
            as *mut std_formatter_bool__wchar_t_)
    }
}
impl std_formatter_bool__wchar_t_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : bool , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = (this.as_ptr() as *const std_formatter_bool__wchar_t_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        if (((*this).__base._M_spec.type_ as i32) != (('s' as libc::c_char) as i32))
            && (((*this).__base._M_spec.type_ as i32) != (0))
        {
            return std___format___integer_formatter_wchar_t___s__::_M_format_value_5_unsigned_int_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , ( value as u32 ) , LvalueRef ::bind ( context ) , ) ;
        }
        object!(
            name,
            std_basic_string_view_char__std_char_traits_char__::constructor_4(if value {
                c"true".as_ptr()
            } else {
                c"false".as_ptr()
            })
        );
        object!(
            text,
            (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__),
            |text| {
                temporary!(__tmp_13: CxxAllocator<i32> = ZeroInitialization::zero_init());
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_12_1(text, std_basic_string_view_char__std_char_traits_char__::begin ( LvalueRef::bind(&raw const name ) , ) , std_basic_string_view_char__std_char_traits_char__::end ( LvalueRef::bind(&raw const name ) , ) , LvalueRef::bind(temporary!(__tmp_13 = CxxAllocator::zero_init() ) ))
            }
        );
        return std___format___integer_formatter_wchar_t___s__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind(&raw const text ) , ) , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_bool__wchar_t_ {
    fn default() -> Self {
        unsafe {
            std_formatter_bool__wchar_t_ {
                __base: <std___format___integer_formatter_wchar_t___s__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_wchar_t__wchar_t_ {
    pub __base: std___format___integer_formatter_wchar_t___c__,
}
impl Upcast<std___format___integer_formatter_wchar_t___c__> for std_formatter_wchar_t__wchar_t_ {
    unsafe fn upcast(
        __p: *mut std_formatter_wchar_t__wchar_t_,
    ) -> *mut std___format___integer_formatter_wchar_t___c__ {
        (base_ptr!(__p, __base) as *mut std___format___integer_formatter_wchar_t___c__)
    }
}
impl Downcast<std_formatter_wchar_t__wchar_t_> for std___format___integer_formatter_wchar_t___c__ {
    unsafe fn downcast(
        __p: *mut std___format___integer_formatter_wchar_t___c__,
    ) -> *mut std_formatter_wchar_t__wchar_t_ {
        (derived_ptr!(__p, std_formatter_wchar_t__wchar_t_, __base)
            as *mut std_formatter_wchar_t__wchar_t_)
    }
}
impl std_formatter_wchar_t__wchar_t_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut c : i32 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = (this.as_ptr() as *const std_formatter_wchar_t__wchar_t_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        if (((*this).__base._M_spec.type_ as i32) == (('c' as libc::c_char) as i32))
            || (((*this).__base._M_spec.type_ as i32) == (('?' as libc::c_char) as i32))
            || (((*this).__base._M_spec.type_ as i32) == (0))
        {
            return std___format___integer_formatter_wchar_t___c__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , c , LvalueRef ::bind ( context ) , ) ;
        }
        return std___format___integer_formatter_wchar_t___c__::_M_format_value_5_unsigned_int_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , ( c as u32 ) , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_wchar_t__wchar_t_ {
    fn default() -> Self {
        unsafe {
            std_formatter_wchar_t__wchar_t_ {
                __base: <std___format___integer_formatter_wchar_t___c__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter___int128__wchar_t_ {
    pub __base: std___format___integer_formatter_wchar_t___d__,
}
impl Upcast<std___format___integer_formatter_wchar_t___d__> for std_formatter___int128__wchar_t_ {
    unsafe fn upcast(
        __p: *mut std_formatter___int128__wchar_t_,
    ) -> *mut std___format___integer_formatter_wchar_t___d__ {
        (base_ptr!(__p, __base) as *mut std___format___integer_formatter_wchar_t___d__)
    }
}
impl Downcast<std_formatter___int128__wchar_t_> for std___format___integer_formatter_wchar_t___d__ {
    unsafe fn downcast(
        __p: *mut std___format___integer_formatter_wchar_t___d__,
    ) -> *mut std_formatter___int128__wchar_t_ {
        (derived_ptr!(__p, std_formatter___int128__wchar_t_, __base)
            as *mut std_formatter___int128__wchar_t_)
    }
}
impl std_formatter___int128__wchar_t_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : i128 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = (this.as_ptr() as *const std_formatter___int128__wchar_t_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        return std___format___integer_formatter_wchar_t___d__::_M_format_value_5___int128_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter___int128__wchar_t_ {
    fn default() -> Self {
        unsafe {
            std_formatter___int128__wchar_t_ {
                __base: <std___format___integer_formatter_wchar_t___d__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_unsigned___int128__wchar_t_ {
    pub __base: std___format___integer_formatter_wchar_t___d__,
}
impl Upcast<std___format___integer_formatter_wchar_t___d__>
    for std_formatter_unsigned___int128__wchar_t_
{
    unsafe fn upcast(
        __p: *mut std_formatter_unsigned___int128__wchar_t_,
    ) -> *mut std___format___integer_formatter_wchar_t___d__ {
        (base_ptr!(__p, __base) as *mut std___format___integer_formatter_wchar_t___d__)
    }
}
impl Downcast<std_formatter_unsigned___int128__wchar_t_>
    for std___format___integer_formatter_wchar_t___d__
{
    unsafe fn downcast(
        __p: *mut std___format___integer_formatter_wchar_t___d__,
    ) -> *mut std_formatter_unsigned___int128__wchar_t_ {
        (derived_ptr!(__p, std_formatter_unsigned___int128__wchar_t_, __base)
            as *mut std_formatter_unsigned___int128__wchar_t_)
    }
}
impl std_formatter_unsigned___int128__wchar_t_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : u128 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = (this.as_ptr() as *const std_formatter_unsigned___int128__wchar_t_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        return std___format___integer_formatter_wchar_t___d__::_M_format_value_5_unsigned___int128_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_unsigned___int128__wchar_t_ {
    fn default() -> Self {
        unsafe {
            std_formatter_unsigned___int128__wchar_t_ {
                __base: <std___format___integer_formatter_wchar_t___d__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_float__wchar_t_ {
    pub __base: std___format___float_formatter_wchar_t_,
}
impl Upcast<std___format___float_formatter_wchar_t_> for std_formatter_float__wchar_t_ {
    unsafe fn upcast(
        __p: *mut std_formatter_float__wchar_t_,
    ) -> *mut std___format___float_formatter_wchar_t_ {
        (base_ptr!(__p, __base) as *mut std___format___float_formatter_wchar_t_)
    }
}
impl Downcast<std_formatter_float__wchar_t_> for std___format___float_formatter_wchar_t_ {
    unsafe fn downcast(
        __p: *mut std___format___float_formatter_wchar_t_,
    ) -> *mut std_formatter_float__wchar_t_ {
        (derived_ptr!(__p, std_formatter_float__wchar_t_, __base)
            as *mut std_formatter_float__wchar_t_)
    }
}
impl std_formatter_float__wchar_t_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : f32 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = (this.as_ptr() as *const std_formatter_float__wchar_t_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        return std___format___float_formatter_wchar_t_::_M_format_value_2_float_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_float__wchar_t_ {
    fn default() -> Self {
        unsafe {
            std_formatter_float__wchar_t_ {
                __base: <std___format___float_formatter_wchar_t_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_double__wchar_t_ {
    pub __base: std___format___float_formatter_wchar_t_,
}
impl Upcast<std___format___float_formatter_wchar_t_> for std_formatter_double__wchar_t_ {
    unsafe fn upcast(
        __p: *mut std_formatter_double__wchar_t_,
    ) -> *mut std___format___float_formatter_wchar_t_ {
        (base_ptr!(__p, __base) as *mut std___format___float_formatter_wchar_t_)
    }
}
impl Downcast<std_formatter_double__wchar_t_> for std___format___float_formatter_wchar_t_ {
    unsafe fn downcast(
        __p: *mut std___format___float_formatter_wchar_t_,
    ) -> *mut std_formatter_double__wchar_t_ {
        (derived_ptr!(__p, std_formatter_double__wchar_t_, __base)
            as *mut std_formatter_double__wchar_t_)
    }
}
impl std_formatter_double__wchar_t_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : f64 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = (this.as_ptr() as *const std_formatter_double__wchar_t_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        return std___format___float_formatter_wchar_t_::_M_format_value_2_double_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_double__wchar_t_ {
    fn default() -> Self {
        unsafe {
            std_formatter_double__wchar_t_ {
                __base: <std___format___float_formatter_wchar_t_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_long_double__wchar_t_ {
    pub __base: std___format___float_formatter_wchar_t_,
}
impl Upcast<std___format___float_formatter_wchar_t_> for std_formatter_long_double__wchar_t_ {
    unsafe fn upcast(
        __p: *mut std_formatter_long_double__wchar_t_,
    ) -> *mut std___format___float_formatter_wchar_t_ {
        (base_ptr!(__p, __base) as *mut std___format___float_formatter_wchar_t_)
    }
}
impl Downcast<std_formatter_long_double__wchar_t_> for std___format___float_formatter_wchar_t_ {
    unsafe fn downcast(
        __p: *mut std___format___float_formatter_wchar_t_,
    ) -> *mut std_formatter_long_double__wchar_t_ {
        (derived_ptr!(__p, std_formatter_long_double__wchar_t_, __base)
            as *mut std_formatter_long_double__wchar_t_)
    }
}
impl std_formatter_long_double__wchar_t_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : f64 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = (this.as_ptr() as *const std_formatter_long_double__wchar_t_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        return std___format___float_formatter_wchar_t_::_M_format_value_2_long_double_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_long_double__wchar_t_ {
    fn default() -> Self {
        unsafe {
            std_formatter_long_double__wchar_t_ {
                __base: <std___format___float_formatter_wchar_t_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_std_basic_string_view_wchar_t__std_char_traits_wchar_t____wchar_t_ {
    pub __base: std___format___string_formatter_wchar_t_,
}
impl Upcast<std___format___string_formatter_wchar_t_>
    for std_formatter_std_basic_string_view_wchar_t__std_char_traits_wchar_t____wchar_t_
{
    unsafe fn upcast(
        __p: *mut std_formatter_std_basic_string_view_wchar_t__std_char_traits_wchar_t____wchar_t_,
    ) -> *mut std___format___string_formatter_wchar_t_ {
        (base_ptr!(__p, __base) as *mut std___format___string_formatter_wchar_t_)
    }
}
impl Downcast<std_formatter_std_basic_string_view_wchar_t__std_char_traits_wchar_t____wchar_t_>
    for std___format___string_formatter_wchar_t_
{
    unsafe fn downcast(
        __p: *mut std___format___string_formatter_wchar_t_,
    ) -> *mut std_formatter_std_basic_string_view_wchar_t__std_char_traits_wchar_t____wchar_t_ {
        (derived_ptr!(__p, std_formatter_std_basic_string_view_wchar_t__std_char_traits_wchar_t____wchar_t_, __base) as *mut std_formatter_std_basic_string_view_wchar_t__std_char_traits_wchar_t____wchar_t_ )
    }
}
impl std_formatter_std_basic_string_view_wchar_t__std_char_traits_wchar_t____wchar_t_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut text : std_basic_string_view_wchar_t__std_char_traits_wchar_t__ , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = (this.as_ptr() as *const std_formatter_std_basic_string_view_wchar_t__std_char_traits_wchar_t____wchar_t_ );
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        return std___format___string_formatter_wchar_t_::format_2_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , { let mut __v: std_basic_string_view_wchar_t__std_char_traits_wchar_t__  = ZeroInitialization::zero_init(); std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_3(&raw mut __v, std_basic_string_view_wchar_t__std_char_traits_wchar_t__::data ( LvalueRef::bind(&raw const text ) , ) , std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size ( LvalueRef::bind(&raw const text ) , ) ) ;
__v } , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_std_basic_string_view_wchar_t__std_char_traits_wchar_t____wchar_t_ {
    fn default() -> Self {
        unsafe {
            std_formatter_std_basic_string_view_wchar_t__std_char_traits_wchar_t____wchar_t_ {
                __base: <std___format___string_formatter_wchar_t_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_const_void_ptr__wchar_t_ {
    _M_spec: std___format___spec,
}
impl std_formatter_const_void_ptr__wchar_t_ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_wchar_t_>,
    ) -> *const i32 {
        let this = (this.as_ptr() as *mut std_formatter_const_void_ptr__wchar_t_);
        let context = (context.as_ptr() as *mut std_basic_format_parse_context_wchar_t_);
        object!(
            parser,
            std___format___spec_parser_wchar_t_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_wchar_t_::fill_and_align(LvalueRef::bind(&raw mut parser));
        parser.spec.zero = std___format___spec_parser_wchar_t_::flag(
            LvalueRef::bind(&raw mut parser),
            ('0' as libc::c_char),
        );
        std___format___spec_parser_wchar_t_::width(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_wchar_t_::type_(
            LvalueRef::bind(&raw mut parser),
            c"pP".as_ptr(),
        );
        (*this)._M_spec = parser.spec;
        return parser.first;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }    pub unsafe fn format_2_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut pointer : *const ::libc::c_void , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = (this.as_ptr() as *const std_formatter_const_void_ptr__wchar_t_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        let mut buffer: [libc::c_char; 18] = [(0 as libc::c_char); 18];
        let mut end: *mut libc::c_char = buffer
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 18]>()) as isize);
        let mut begin: *mut libc::c_char = __write_digits_51(
            end,
            ((pointer as u64) as u128),
            16_u32,
            (((*this)._M_spec.type_ as i32) == (('P' as libc::c_char) as i32)),
        );
        (*(*begin.prefix_dec())) =
            if (((*this)._M_spec.type_ as i32) == (('P' as libc::c_char) as i32)) {
                ('X' as libc::c_char)
            } else {
                ('x' as libc::c_char)
            };
        (*(*begin.prefix_dec())) = ('0' as libc::c_char);
        return __write_number_53(
            {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_3(
                    &raw mut __v,
                    (begin).cast_const(),
                    ((((end as usize).wrapping_sub(begin as usize).cast_signed()
                        / ::std::mem::size_of::<libc::c_char>().cast_signed())
                        as i64) as usize),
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
impl Default for std_formatter_const_void_ptr__wchar_t_ {
    fn default() -> Self {
        unsafe {
            std_formatter_const_void_ptr__wchar_t_ {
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
pub struct std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t____wchar_t___handle { _M_object : *const ::libc::c_void , _M_format : Option<unsafe fn(LvalueRef<std_basic_format_parse_context_wchar_t_ >,LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >,*const ::libc::c_void ,)> , }
impl std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t____wchar_t___handle { pub unsafe fn format ( this: LvalueRef<Const<Self>> , parse: LvalueRef<std_basic_format_parse_context_wchar_t_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) { let this = (this.as_ptr() as *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t____wchar_t___handle ); let parse = (parse.as_ptr() as *mut std_basic_format_parse_context_wchar_t_ ); let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ ); ( { let _arg2: *const ::libc::c_void  = ( * this ) . _M_object ; ( ( ( * this ) . _M_format ) ) .unwrap() ( LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , _arg2 , ) } ) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t____wchar_t___handle { fn default() -> Self { unsafe { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t____wchar_t___handle { _M_object : std::ptr::null() , _M_format : None , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { _M_kind : std___format___kind , _M_char : i32 , _M_signed : i128 , _M_unsigned : u128 , _M_real : f64 , _M_text : std_basic_string_view_wchar_t__std_char_traits_wchar_t__ , _M_pointer : *const ::libc::c_void , _M_handle : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t____wchar_t___handle , }
impl std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn _M_format ( this: LvalueRef<Const<Self>> , parse: LvalueRef<std_basic_format_parse_context_wchar_t_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) { let this = (this.as_ptr() as *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ ); let parse = (parse.as_ptr() as *mut std_basic_format_parse_context_wchar_t_ ); let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ ); ;
;
switch! ( match ( * this ) . _M_kind { __v if __v == std___format___kind_none  => { __invalid_arg_id_54 ( ) ;
}, __v if __v == std___format___kind_boolean  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_S_format_6__Bool ( ( ( ( * this ) . _M_unsigned ) != ( 0_u128 ) ) , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_character  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_S_format_6_wchar_t ( ( * this ) . _M_char , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_integer || __v == std___format___kind_long_integer || __v == std___format___kind_widest_integer  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_S_format_6___int128 ( ( * this ) . _M_signed , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_unsigned_integer || __v == std___format___kind_unsigned_long_integer || __v == std___format___kind_unsigned_widest_integer  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_S_format_6_unsigned___int128 ( ( * this ) . _M_unsigned , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_single  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_S_format_6_float ( ( ( * this ) . _M_real as f32 ) , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_real  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_S_format_6_double ( ( * this ) . _M_real , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_long_real  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_S_format_6_long_double ( ( * this ) . _M_real , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_c_string || __v == std___format___kind_string  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_S_format_6_class_std_basic_string_view_wchar_t_ ( ( * this ) . _M_text , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_pointer  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_S_format_6_const_void_ptr ( ( * this ) . _M_pointer , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_handle  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t____wchar_t___handle::format ( LvalueRef::bind(&raw const ( * this ) . _M_handle ) , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
},  _ => {} } ) ;
} pub unsafe fn _S_make_3_int ( value: LvalueRef<i32 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { let value = (value.as_ptr() as *mut i32 ); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ >::default() ;
;
;
{ { { { { arg . _M_kind = if ( ( ::std::mem::size_of::<i32>() ) <= ( ::std::mem::size_of::<i32>() ) ) { std___format___kind_integer } else { if ( ( ::std::mem::size_of::<i32>() ) <= ( ::std::mem::size_of::<i64>() ) ) { std___format___kind_long_integer } else { std___format___kind_widest_integer } } ;
arg . _M_signed = ( ( * value ) as i128 ) ;
} } } } } return arg ;
} pub unsafe fn _S_make_3_const_wchar_tarr3arr ( value : *const [ i32 ; 3] , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ >::default() ;
;
;
{ { { { { { { { arg . _M_kind = std___format___kind_c_string ;
arg . _M_text = { let mut __v: std_basic_string_view_wchar_t__std_char_traits_wchar_t__  = ZeroInitialization::zero_init(); std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_4(&raw mut __v, ( * value ) .as_ptr() ) ;
__v } ;
} } } } } } } } return arg ;
} pub unsafe fn _S_make_3_double ( value: LvalueRef<f64 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { let value = (value.as_ptr() as *mut f64 ); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ >::default() ;
;
;
{ { { { { { arg . _M_kind = std___format___kind_real ;
arg . _M_real = ( * value ) ;
} } } } } } return arg ;
} pub unsafe fn _M_visit_4_class__lambda_at_format_1267_23_ ( this: LvalueRef<Const<Self>> , visitor: RvalueRef<FnPtr<Generic> >, ) -> usize { let this = (this.as_ptr() as *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ ); let visitor = (visitor.as_ptr() as *mut FnPtr<Generic> ); ;
;
'switch: { match { ( * this ) . _M_kind  } { __v if __v == std___format___kind_none  => { break 'switch ;
}, __v if __v == std___format___kind_boolean  => { return ( * visitor ) .spec::<fn(bool ,) -> usize >(0) .call ( ( ( ( * this ) . _M_unsigned ) != ( 0_u128 ) ) , ) ;
}, __v if __v == std___format___kind_character  => { return ( * visitor ) .spec::<fn(i32 ,) -> usize >(1) .call ( ( * this ) . _M_char , ) ;
}, __v if __v == std___format___kind_integer  => { return ( * visitor ) .spec::<fn(i32 ,) -> usize >(2) .call ( ( ( * this ) . _M_signed as i32 ) , ) ;
}, __v if __v == std___format___kind_unsigned_integer  => { return ( * visitor ) .spec::<fn(u32 ,) -> usize >(3) .call ( ( ( * this ) . _M_unsigned as u32 ) , ) ;
}, __v if __v == std___format___kind_long_integer  => { return ( * visitor ) .spec::<fn(i64 ,) -> usize >(4) .call ( ( ( * this ) . _M_signed as i64 ) , ) ;
}, __v if __v == std___format___kind_unsigned_long_integer  => { return ( * visitor ) .spec::<fn(u64 ,) -> usize >(5) .call ( ( ( * this ) . _M_unsigned as u64 ) , ) ;
}, __v if __v == std___format___kind_widest_integer  => { return ( * visitor ) .spec::<fn(i128 ,) -> usize >(6) .call ( ( * this ) . _M_signed , ) ;
}, __v if __v == std___format___kind_unsigned_widest_integer  => { return ( * visitor ) .spec::<fn(u128 ,) -> usize >(7) .call ( ( * this ) . _M_unsigned , ) ;
}, __v if __v == std___format___kind_single  => { return ( * visitor ) .spec::<fn(f32 ,) -> usize >(8) .call ( ( ( * this ) . _M_real as f32 ) , ) ;
}, __v if __v == std___format___kind_real  => { return ( * visitor ) .spec::<fn(f64 ,) -> usize >(9) .call ( ( * this ) . _M_real , ) ;
}, __v if __v == std___format___kind_long_real  => { return ( * visitor ) .spec::<fn(f64 ,) -> usize >(10) .call ( ( * this ) . _M_real , ) ;
}, __v if __v == std___format___kind_c_string  => { return ( * visitor ) .spec::<fn(*const i32 ,) -> usize >(11) .call ( std_basic_string_view_wchar_t__std_char_traits_wchar_t__::data ( LvalueRef::bind(&raw const ( * this ) . _M_text ) , ) , ) ;
}, __v if __v == std___format___kind_string  => { return ( * visitor ) .spec::<fn(std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ,) -> usize >(12) .call ( ( * this ) . _M_text , ) ;
}, __v if __v == std___format___kind_pointer  => { return ( * visitor ) .spec::<fn(*const ::libc::c_void ,) -> usize >(13) .call ( ( * this ) . _M_pointer , ) ;
}, __v if __v == std___format___kind_handle  => { return ( * visitor ) .spec::<fn(std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t____wchar_t___handle ,) -> usize >(14) .call ( ( * this ) . _M_handle , ) ;
},  _ => {} } } ;
return ( * visitor ) .spec::<fn(std_monostate ,) -> usize >(15) .call ( <std_monostate >::default() , ) ;
} unsafe fn _S_format_6__Bool ( mut value : bool , parse: LvalueRef<std_basic_format_parse_context_wchar_t_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) { let parse = (parse.as_ptr() as *mut std_basic_format_parse_context_wchar_t_ ); let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ ); let mut formatter : std_formatter_bool__wchar_t_ = <std_formatter_bool__wchar_t_ >::default() ;
;
;
( { let _it: *const i32  = std___format___integer_formatter_wchar_t___s__::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_wchar_t_::advance_to ( LvalueRef::bind(&raw mut ( * parse ) ) , _it , ) } ) ;
( { let _it: std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___  = std_formatter_bool__wchar_t_::format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::advance_to ( LvalueRef::bind(&raw mut ( * context ) ) , _it , ) } ) ;
} unsafe fn _S_format_6_wchar_t ( mut value : i32 , parse: LvalueRef<std_basic_format_parse_context_wchar_t_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) { let parse = (parse.as_ptr() as *mut std_basic_format_parse_context_wchar_t_ ); let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ ); let mut formatter : std_formatter_wchar_t__wchar_t_ = <std_formatter_wchar_t__wchar_t_ >::default() ;
;
;
( { let _it: *const i32  = std___format___integer_formatter_wchar_t___c__::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_wchar_t_::advance_to ( LvalueRef::bind(&raw mut ( * parse ) ) , _it , ) } ) ;
( { let _it: std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___  = std_formatter_wchar_t__wchar_t_::format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::advance_to ( LvalueRef::bind(&raw mut ( * context ) ) , _it , ) } ) ;
} unsafe fn _S_format_6___int128 ( mut value : i128 , parse: LvalueRef<std_basic_format_parse_context_wchar_t_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) { let parse = (parse.as_ptr() as *mut std_basic_format_parse_context_wchar_t_ ); let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ ); let mut formatter : std_formatter___int128__wchar_t_ = <std_formatter___int128__wchar_t_ >::default() ;
;
;
( { let _it: *const i32  = std___format___integer_formatter_wchar_t___d__::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_wchar_t_::advance_to ( LvalueRef::bind(&raw mut ( * parse ) ) , _it , ) } ) ;
( { let _it: std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___  = std_formatter___int128__wchar_t_::format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::advance_to ( LvalueRef::bind(&raw mut ( * context ) ) , _it , ) } ) ;
} unsafe fn _S_format_6_unsigned___int128 ( mut value : u128 , parse: LvalueRef<std_basic_format_parse_context_wchar_t_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) { let parse = (parse.as_ptr() as *mut std_basic_format_parse_context_wchar_t_ ); let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ ); let mut formatter : std_formatter_unsigned___int128__wchar_t_ = <std_formatter_unsigned___int128__wchar_t_ >::default() ;
;
;
( { let _it: *const i32  = std___format___integer_formatter_wchar_t___d__::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_wchar_t_::advance_to ( LvalueRef::bind(&raw mut ( * parse ) ) , _it , ) } ) ;
( { let _it: std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___  = std_formatter_unsigned___int128__wchar_t_::format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::advance_to ( LvalueRef::bind(&raw mut ( * context ) ) , _it , ) } ) ;
} unsafe fn _S_format_6_float ( mut value : f32 , parse: LvalueRef<std_basic_format_parse_context_wchar_t_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) { let parse = (parse.as_ptr() as *mut std_basic_format_parse_context_wchar_t_ ); let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ ); let mut formatter : std_formatter_float__wchar_t_ = <std_formatter_float__wchar_t_ >::default() ;
;
;
( { let _it: *const i32  = std___format___float_formatter_wchar_t_::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_wchar_t_::advance_to ( LvalueRef::bind(&raw mut ( * parse ) ) , _it , ) } ) ;
( { let _it: std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___  = std_formatter_float__wchar_t_::format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::advance_to ( LvalueRef::bind(&raw mut ( * context ) ) , _it , ) } ) ;
} unsafe fn _S_format_6_double ( mut value : f64 , parse: LvalueRef<std_basic_format_parse_context_wchar_t_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) { let parse = (parse.as_ptr() as *mut std_basic_format_parse_context_wchar_t_ ); let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ ); let mut formatter : std_formatter_double__wchar_t_ = <std_formatter_double__wchar_t_ >::default() ;
;
;
( { let _it: *const i32  = std___format___float_formatter_wchar_t_::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_wchar_t_::advance_to ( LvalueRef::bind(&raw mut ( * parse ) ) , _it , ) } ) ;
( { let _it: std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___  = std_formatter_double__wchar_t_::format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::advance_to ( LvalueRef::bind(&raw mut ( * context ) ) , _it , ) } ) ;
} unsafe fn _S_format_6_long_double ( mut value : f64 , parse: LvalueRef<std_basic_format_parse_context_wchar_t_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) { let parse = (parse.as_ptr() as *mut std_basic_format_parse_context_wchar_t_ ); let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ ); let mut formatter : std_formatter_long_double__wchar_t_ = <std_formatter_long_double__wchar_t_ >::default() ;
;
;
( { let _it: *const i32  = std___format___float_formatter_wchar_t_::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_wchar_t_::advance_to ( LvalueRef::bind(&raw mut ( * parse ) ) , _it , ) } ) ;
( { let _it: std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___  = std_formatter_long_double__wchar_t_::format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::advance_to ( LvalueRef::bind(&raw mut ( * context ) ) , _it , ) } ) ;
} unsafe fn _S_format_6_class_std_basic_string_view_wchar_t_ ( mut value : std_basic_string_view_wchar_t__std_char_traits_wchar_t__ , parse: LvalueRef<std_basic_format_parse_context_wchar_t_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) { let parse = (parse.as_ptr() as *mut std_basic_format_parse_context_wchar_t_ ); let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ ); let mut formatter : std_formatter_std_basic_string_view_wchar_t__std_char_traits_wchar_t____wchar_t_ = <std_formatter_std_basic_string_view_wchar_t__std_char_traits_wchar_t____wchar_t_ >::default() ;
;
;
( { let _it: *const i32  = std___format___string_formatter_wchar_t_::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_wchar_t_::advance_to ( LvalueRef::bind(&raw mut ( * parse ) ) , _it , ) } ) ;
( { let _it: std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___  = std_formatter_std_basic_string_view_wchar_t__std_char_traits_wchar_t____wchar_t_::format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::advance_to ( LvalueRef::bind(&raw mut ( * context ) ) , _it , ) } ) ;
} unsafe fn _S_format_6_const_void_ptr ( mut value : *const ::libc::c_void , parse: LvalueRef<std_basic_format_parse_context_wchar_t_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) { let parse = (parse.as_ptr() as *mut std_basic_format_parse_context_wchar_t_ ); let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ ); let mut formatter : std_formatter_const_void_ptr__wchar_t_ = <std_formatter_const_void_ptr__wchar_t_ >::default() ;
;
;
( { let _it: *const i32  = std_formatter_const_void_ptr__wchar_t_::parse ( LvalueRef::bind(&raw mut formatter ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_wchar_t_::advance_to ( LvalueRef::bind(&raw mut ( * parse ) ) , _it , ) } ) ;
( { let _it: std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___  = std_formatter_const_void_ptr__wchar_t_::format_2_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::advance_to ( LvalueRef::bind(&raw mut ( * context ) ) , _it , ) } ) ;
} }
impl Default for std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { fn default() -> Self { unsafe { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { _M_kind : std___format___kind_none , _M_char : 0_i32 , _M_signed : 0_i128 , _M_unsigned : 0_u128 , _M_real : 0_f64 , _M_text : <std_basic_string_view_wchar_t__std_char_traits_wchar_t__ >::default() , _M_pointer : std::ptr::null() , _M_handle : <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t____wchar_t___handle >::default() , } } } }
static mut _S_is_string_55: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { true });
static mut _S_is_string_56: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { false });
static mut _S_is_string_57: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { false });
static mut _S_is_string_58: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { false });
static mut _S_is_string_59: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { false });
static mut _S_is_string_60: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { false });
static mut _S_is_string_61: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { _M_object : *const ::libc::c_void , _M_format : Option<unsafe fn(LvalueRef<std_basic_format_parse_context_char_ >,LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,*const ::libc::c_void ,)> , }
impl std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { pub unsafe fn format ( this: LvalueRef<Const<Self>> , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let this = (this.as_ptr() as *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle ); let parse = (parse.as_ptr() as *mut std_basic_format_parse_context_char_ ); let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ ); ( { let _arg2: *const ::libc::c_void  = ( * this ) . _M_object ; ( ( ( * this ) . _M_format ) ) .unwrap() ( LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , _arg2 , ) } ) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } unsafe fn _S_format_2_struct_Point ( parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, mut object : *const ::libc::c_void , ) { let parse = (parse.as_ptr() as *mut std_basic_format_parse_context_char_ ); let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ ); ;
;
let mut formatter : std_formatter_Point__char_ = <std_formatter_Point__char_ >::default() ;
;
;
( { let _it: *const libc::c_char  = std_formatter_Point__char_::parse ( LvalueRef::bind(&raw mut formatter ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(&raw mut ( * parse ) ) , _it , ) } ) ;
( { let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_Point__char_::format ( LvalueRef::bind(&raw const formatter ) , LvalueRef ::bind ( & ( * ( object as *const Point ) ) ) , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(&raw mut ( * context ) ) , _it , ) } ) ;
} unsafe fn _S_format_2_enum_Color ( parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, mut object : *const ::libc::c_void , ) { let parse = (parse.as_ptr() as *mut std_basic_format_parse_context_char_ ); let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ ); ;
;
let mut formatter : std_formatter_Color__char_ = <std_formatter_Color__char_ >::default() ;
;
;
( { let _it: *const libc::c_char  = std___format___string_formatter_char_::parse ( LvalueRef::bind(&raw mut formatter . __base . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(&raw mut ( * parse ) ) , _it , ) } ) ;
( { let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_Color__char_::format ( LvalueRef::bind(&raw const formatter ) , ( * ( object as *const Color ) ) , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(&raw mut ( * context ) ) , _it , ) } ) ;
} unsafe fn _S_format_2_struct_Hex ( parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, mut object : *const ::libc::c_void , ) { let parse = (parse.as_ptr() as *mut std_basic_format_parse_context_char_ ); let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ ); ;
;
let mut formatter : std_formatter_Hex__char_ = <std_formatter_Hex__char_ >::default() ;
;
;
( { let _it: *const libc::c_char  = std___format___integer_formatter_char___d__::parse ( LvalueRef::bind(&raw mut formatter . __base . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(&raw mut ( * parse ) ) , _it , ) } ) ;
( { let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_Hex__char_::format_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const formatter ) , LvalueRef ::bind ( & ( * ( object as *const Hex ) ) ) , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(&raw mut ( * context ) ) , _it , ) } ) ;
} }
impl Default for std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { fn default() -> Self { unsafe { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { _M_object : std::ptr::null() , _M_format : None , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { _M_kind : std___format___kind , _M_char : libc::c_char , _M_signed : i128 , _M_unsigned : u128 , _M_real : f64 , _M_text : std_basic_string_view_char__std_char_traits_char__ , _M_pointer : *const ::libc::c_void , _M_handle : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle , }
impl std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn _M_format ( this: LvalueRef<Const<Self>> , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let this = (this.as_ptr() as *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ); let parse = (parse.as_ptr() as *mut std_basic_format_parse_context_char_ ); let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ ); ;
;
switch! ( match ( * this ) . _M_kind { __v if __v == std___format___kind_none  => { __invalid_arg_id_54 ( ) ;
}, __v if __v == std___format___kind_boolean  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6__Bool ( ( ( ( * this ) . _M_unsigned ) != ( 0_u128 ) ) , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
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
}, __v if __v == std___format___kind_single  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_float ( ( ( * this ) . _M_real as f32 ) , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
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
} pub unsafe fn _S_make_3_const_int ( value: LvalueRef<Const<i32 >>, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = (value.as_ptr() as *const i32 ); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if ( ( ::std::mem::size_of::<i32>() ) <= ( ::std::mem::size_of::<i32>() ) ) { std___format___kind_integer } else { if ( ( ::std::mem::size_of::<i32>() ) <= ( ::std::mem::size_of::<i64>() ) ) { std___format___kind_long_integer } else { std___format___kind_widest_integer } } ;
arg . _M_signed = ( ( * value ) as i128 ) ;
} } } } } return arg ;
} pub unsafe fn _S_make_3_int ( value: LvalueRef<i32 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = (value.as_ptr() as *mut i32 ); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if ( ( ::std::mem::size_of::<i32>() ) <= ( ::std::mem::size_of::<i32>() ) ) { std___format___kind_integer } else { if ( ( ::std::mem::size_of::<i32>() ) <= ( ::std::mem::size_of::<i64>() ) ) { std___format___kind_long_integer } else { std___format___kind_widest_integer } } ;
arg . _M_signed = ( ( * value ) as i128 ) ;
} } } } } return arg ;
} pub unsafe fn _S_make_3_const_chararr2arr ( value : *const [ libc::c_char ; 2] , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { arg . _M_kind = std___format___kind_c_string ;
arg . _M_text = { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __v, ( * value ) .as_ptr() ) ;
__v } ;
} } } } } } } } return arg ;
} pub unsafe fn _S_make_3_char ( value: LvalueRef<libc::c_char >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = (value.as_ptr() as *mut libc::c_char ); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { arg . _M_kind = std___format___kind_character ;
arg . _M_char = ( * value ) ;
} } return arg ;
} pub unsafe fn _S_make_3__Bool ( value: LvalueRef<bool >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = (value.as_ptr() as *mut bool ); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ arg . _M_kind = std___format___kind_boolean ;
arg . _M_unsigned = ( ( * value ) as u128 ) ;
} return arg ;
} pub unsafe fn _S_make_3_const_chararr4arr ( value : *const [ libc::c_char ; 4] , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { arg . _M_kind = std___format___kind_c_string ;
arg . _M_text = { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __v, ( * value ) .as_ptr() ) ;
__v } ;
} } } } } } } } return arg ;
} pub unsafe fn _S_make_3_class_std_basic_string_char_ ( value: LvalueRef<Vec<libc::c_char> >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = (value.as_ptr() as *mut Vec<libc::c_char> ); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { { arg . _M_kind = std___format___kind_string ;
arg . _M_text = { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, ( (( * value ) ).as_mut_ptr() ) .cast_const() , ((( * value ) ).len() - 1) ) ;
__v } ;
} } } } } } } } } return arg ;
} pub unsafe fn _S_make_3_long_long ( value: LvalueRef<i64 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = (value.as_ptr() as *mut i64 ); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if ( ( ::std::mem::size_of::<i64>() ) <= ( ::std::mem::size_of::<i32>() ) ) { std___format___kind_integer } else { if ( ( ::std::mem::size_of::<i64>() ) <= ( ::std::mem::size_of::<i64>() ) ) { std___format___kind_long_integer } else { std___format___kind_widest_integer } } ;
arg . _M_signed = ( ( * value ) as i128 ) ;
} } } } } return arg ;
} pub unsafe fn _S_make_3_unsigned_long_long ( value: LvalueRef<u64 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = (value.as_ptr() as *mut u64 ); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if ( ( ::std::mem::size_of::<u64>() ) <= ( ::std::mem::size_of::<i32>() ) ) { std___format___kind_unsigned_integer } else { if ( ( ::std::mem::size_of::<u64>() ) <= ( ::std::mem::size_of::<i64>() ) ) { std___format___kind_unsigned_long_integer } else { std___format___kind_unsigned_widest_integer } } ;
arg . _M_unsigned = ( ( * value ) as u128 ) ;
} } } } } return arg ;
} pub unsafe fn _S_make_3_short ( value: LvalueRef<i16 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = (value.as_ptr() as *mut i16 ); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if ( ( ::std::mem::size_of::<i16>() ) <= ( ::std::mem::size_of::<i32>() ) ) { std___format___kind_integer } else { if ( ( ::std::mem::size_of::<i16>() ) <= ( ::std::mem::size_of::<i64>() ) ) { std___format___kind_long_integer } else { std___format___kind_widest_integer } } ;
arg . _M_signed = ( ( * value ) as i128 ) ;
} } } } } return arg ;
} pub unsafe fn _S_make_3_unsigned_char ( value: LvalueRef<u8 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = (value.as_ptr() as *mut u8 ); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if ( ( ::std::mem::size_of::<u8>() ) <= ( ::std::mem::size_of::<i32>() ) ) { std___format___kind_unsigned_integer } else { if ( ( ::std::mem::size_of::<u8>() ) <= ( ::std::mem::size_of::<i64>() ) ) { std___format___kind_unsigned_long_integer } else { std___format___kind_unsigned_widest_integer } } ;
arg . _M_unsigned = ( ( * value ) as u128 ) ;
} } } } } return arg ;
} pub unsafe fn _S_make_3_signed_char ( value: LvalueRef<i8 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = (value.as_ptr() as *mut i8 ); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if ( ( ::std::mem::size_of::<i8>() ) <= ( ::std::mem::size_of::<i32>() ) ) { std___format___kind_integer } else { if ( ( ::std::mem::size_of::<i8>() ) <= ( ::std::mem::size_of::<i64>() ) ) { std___format___kind_long_integer } else { std___format___kind_widest_integer } } ;
arg . _M_signed = ( ( * value ) as i128 ) ;
} } } } } return arg ;
} pub unsafe fn _S_make_3_double ( value: LvalueRef<f64 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = (value.as_ptr() as *mut f64 ); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { arg . _M_kind = std___format___kind_real ;
arg . _M_real = ( * value ) ;
} } } } } } return arg ;
} pub unsafe fn _S_make_3_float ( value: LvalueRef<f32 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = (value.as_ptr() as *mut f32 ); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = std___format___kind_single ;
arg . _M_real = ( ( * value ) as f64 ) ;
} } } } } return arg ;
} pub unsafe fn _S_make_3_const_chararr7arr ( value : *const [ libc::c_char ; 7] , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { arg . _M_kind = std___format___kind_c_string ;
arg . _M_text = { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __v, ( * value ) .as_ptr() ) ;
__v } ;
} } } } } } } } return arg ;
} pub unsafe fn _S_make_3_nullptr_t ( value: LvalueRef<*mut ::libc::c_void >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = (value.as_ptr() as *mut *mut ::libc::c_void ); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { { { arg . _M_kind = std___format___kind_pointer ;
} } } } } } } } } } return arg ;
} pub unsafe fn _S_make_3_void_ptr ( value: LvalueRef<*mut ::libc::c_void >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = (value.as_ptr() as *mut *mut ::libc::c_void ); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { { { { arg . _M_kind = std___format___kind_pointer ;
arg . _M_pointer = ( ( * value ) ) .cast_const() ;
} } } } } } } } } } } return arg ;
} pub unsafe fn _S_make_3_struct_Point ( value: LvalueRef<Point >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = (value.as_ptr() as *mut Point ); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { { { { arg . _M_kind = std___format___kind_handle ;
arg . _M_handle . _M_object = ( (value ) as *const ::libc::c_void ) ;
( arg . _M_handle . _M_format ) = ( Some(std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle::_S_format_2_struct_Point as unsafe fn(LvalueRef<std_basic_format_parse_context_char_ >,LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,*const ::libc::c_void ,)) ) ;
} } } } } } } } } } } return arg ;
} pub unsafe fn _S_make_3_enum_Color ( value: LvalueRef<Color >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = (value.as_ptr() as *mut Color ); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { { { { arg . _M_kind = std___format___kind_handle ;
arg . _M_handle . _M_object = ( (value ) as *const ::libc::c_void ) ;
( arg . _M_handle . _M_format ) = ( Some(std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle::_S_format_2_enum_Color as unsafe fn(LvalueRef<std_basic_format_parse_context_char_ >,LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,*const ::libc::c_void ,)) ) ;
} } } } } } } } } } } return arg ;
} pub unsafe fn _S_make_3_struct_Hex ( value: LvalueRef<Hex >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = (value.as_ptr() as *mut Hex ); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { { { { arg . _M_kind = std___format___kind_handle ;
arg . _M_handle . _M_object = ( (value ) as *const ::libc::c_void ) ;
( arg . _M_handle . _M_format ) = ( Some(std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle::_S_format_2_struct_Hex as unsafe fn(LvalueRef<std_basic_format_parse_context_char_ >,LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,*const ::libc::c_void ,)) ) ;
} } } } } } } } } } } return arg ;
} pub unsafe fn _S_make_3_const_chararr3arr ( value : *const [ libc::c_char ; 3] , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { arg . _M_kind = std___format___kind_c_string ;
arg . _M_text = { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __v, ( * value ) .as_ptr() ) ;
__v } ;
} } } } } } } } return arg ;
} pub unsafe fn _S_make_3_const_chararr10arr ( value : *const [ libc::c_char ; 10] , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { arg . _M_kind = std___format___kind_c_string ;
arg . _M_text = { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __v, ( * value ) .as_ptr() ) ;
__v } ;
} } } } } } } } return arg ;
} pub unsafe fn _S_make_3___int128 ( value: LvalueRef<i128 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = (value.as_ptr() as *mut i128 ); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if ( ( ::std::mem::size_of::<i128>() ) <= ( ::std::mem::size_of::<i32>() ) ) { std___format___kind_integer } else { if ( ( ::std::mem::size_of::<i128>() ) <= ( ::std::mem::size_of::<i64>() ) ) { std___format___kind_long_integer } else { std___format___kind_widest_integer } } ;
arg . _M_signed = ( * value ) ;
} } } } } return arg ;
} pub unsafe fn _S_make_3_unsigned___int128 ( value: LvalueRef<u128 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = (value.as_ptr() as *mut u128 ); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if ( ( ::std::mem::size_of::<u128>() ) <= ( ::std::mem::size_of::<i32>() ) ) { std___format___kind_unsigned_integer } else { if ( ( ::std::mem::size_of::<u128>() ) <= ( ::std::mem::size_of::<i64>() ) ) { std___format___kind_unsigned_long_integer } else { std___format___kind_unsigned_widest_integer } } ;
arg . _M_unsigned = ( * value ) ;
} } } } } return arg ;
} pub unsafe fn _S_make_3_class_std_basic_string_view_char_ ( value: LvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = (value.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__ ); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { { arg . _M_kind = std___format___kind_string ;
arg . _M_text = { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, std_basic_string_view_char__std_char_traits_char__::data ( LvalueRef::bind(&raw const ( * value ) ) , ) , std_basic_string_view_char__std_char_traits_char__::size ( LvalueRef::bind(&raw const ( * value ) ) , ) ) ;
__v } ;
} } } } } } } } } return arg ;
} pub unsafe fn _S_make_3_const_char_ptr ( value: LvalueRef<*const libc::c_char >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = (value.as_ptr() as *mut *const libc::c_char ); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { arg . _M_kind = std___format___kind_c_string ;
arg . _M_text = { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __v, ( * value ) ) ;
__v } ;
} } } } } } } } return arg ;
} pub unsafe fn _M_visit_4_class__lambda_at_format_library_cpp_138_7_ ( this: LvalueRef<Const<Self>> , visitor: RvalueRef<FnPtr<Generic> >, ) { let this = (this.as_ptr() as *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ); let visitor = (visitor.as_ptr() as *mut FnPtr<Generic> ); ;
;
'switch: { match { ( * this ) . _M_kind  } { __v if __v == std___format___kind_none  => { break 'switch ;
}, __v if __v == std___format___kind_boolean  => { ( * visitor ) .spec::<fn(bool ,)>(0) .call ( ( ( ( * this ) . _M_unsigned ) != ( 0_u128 ) ) , ) ;
return ;
;
}, __v if __v == std___format___kind_character  => { ( * visitor ) .spec::<fn(libc::c_char ,)>(1) .call ( ( * this ) . _M_char , ) ;
return ;
;
}, __v if __v == std___format___kind_integer  => { ( * visitor ) .spec::<fn(i32 ,)>(2) .call ( ( ( * this ) . _M_signed as i32 ) , ) ;
return ;
;
}, __v if __v == std___format___kind_unsigned_integer  => { ( * visitor ) .spec::<fn(u32 ,)>(3) .call ( ( ( * this ) . _M_unsigned as u32 ) , ) ;
return ;
;
}, __v if __v == std___format___kind_long_integer  => { ( * visitor ) .spec::<fn(i64 ,)>(4) .call ( ( ( * this ) . _M_signed as i64 ) , ) ;
return ;
;
}, __v if __v == std___format___kind_unsigned_long_integer  => { ( * visitor ) .spec::<fn(u64 ,)>(5) .call ( ( ( * this ) . _M_unsigned as u64 ) , ) ;
return ;
;
}, __v if __v == std___format___kind_widest_integer  => { ( * visitor ) .spec::<fn(i128 ,)>(6) .call ( ( * this ) . _M_signed , ) ;
return ;
;
}, __v if __v == std___format___kind_unsigned_widest_integer  => { ( * visitor ) .spec::<fn(u128 ,)>(7) .call ( ( * this ) . _M_unsigned , ) ;
return ;
;
}, __v if __v == std___format___kind_single  => { ( * visitor ) .spec::<fn(f32 ,)>(8) .call ( ( ( * this ) . _M_real as f32 ) , ) ;
return ;
;
}, __v if __v == std___format___kind_real  => { ( * visitor ) .spec::<fn(f64 ,)>(9) .call ( ( * this ) . _M_real , ) ;
return ;
;
}, __v if __v == std___format___kind_long_real  => { ( * visitor ) .spec::<fn(f64 ,)>(10) .call ( ( * this ) . _M_real , ) ;
return ;
;
}, __v if __v == std___format___kind_c_string  => { ( * visitor ) .spec::<fn(*const libc::c_char ,)>(11) .call ( std_basic_string_view_char__std_char_traits_char__::data ( LvalueRef::bind(&raw const ( * this ) . _M_text ) , ) , ) ;
return ;
;
}, __v if __v == std___format___kind_string  => { ( * visitor ) .spec::<fn(std_basic_string_view_char__std_char_traits_char__ ,)>(12) .call ( ( * this ) . _M_text , ) ;
return ;
;
}, __v if __v == std___format___kind_pointer  => { ( * visitor ) .spec::<fn(*const ::libc::c_void ,)>(13) .call ( ( * this ) . _M_pointer , ) ;
return ;
;
}, __v if __v == std___format___kind_handle  => { ( * visitor ) .spec::<fn(std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle ,)>(14) .call ( ( * this ) . _M_handle , ) ;
return ;
;
},  _ => {} } } ;
( * visitor ) .spec::<fn(std_monostate ,)>(15) .call ( <std_monostate >::default() , ) ;
return ;
;
} pub unsafe fn _M_visit_4_class__lambda_at_format_1267_23_ ( this: LvalueRef<Const<Self>> , visitor: RvalueRef<FnPtr<Generic> >, ) -> usize { let this = (this.as_ptr() as *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ); let visitor = (visitor.as_ptr() as *mut FnPtr<Generic> ); ;
;
'switch: { match { ( * this ) . _M_kind  } { __v if __v == std___format___kind_none  => { break 'switch ;
}, __v if __v == std___format___kind_boolean  => { return ( * visitor ) .spec::<fn(bool ,) -> usize >(0) .call ( ( ( ( * this ) . _M_unsigned ) != ( 0_u128 ) ) , ) ;
}, __v if __v == std___format___kind_character  => { return ( * visitor ) .spec::<fn(libc::c_char ,) -> usize >(1) .call ( ( * this ) . _M_char , ) ;
}, __v if __v == std___format___kind_integer  => { return ( * visitor ) .spec::<fn(i32 ,) -> usize >(2) .call ( ( ( * this ) . _M_signed as i32 ) , ) ;
}, __v if __v == std___format___kind_unsigned_integer  => { return ( * visitor ) .spec::<fn(u32 ,) -> usize >(3) .call ( ( ( * this ) . _M_unsigned as u32 ) , ) ;
}, __v if __v == std___format___kind_long_integer  => { return ( * visitor ) .spec::<fn(i64 ,) -> usize >(4) .call ( ( ( * this ) . _M_signed as i64 ) , ) ;
}, __v if __v == std___format___kind_unsigned_long_integer  => { return ( * visitor ) .spec::<fn(u64 ,) -> usize >(5) .call ( ( ( * this ) . _M_unsigned as u64 ) , ) ;
}, __v if __v == std___format___kind_widest_integer  => { return ( * visitor ) .spec::<fn(i128 ,) -> usize >(6) .call ( ( * this ) . _M_signed , ) ;
}, __v if __v == std___format___kind_unsigned_widest_integer  => { return ( * visitor ) .spec::<fn(u128 ,) -> usize >(7) .call ( ( * this ) . _M_unsigned , ) ;
}, __v if __v == std___format___kind_single  => { return ( * visitor ) .spec::<fn(f32 ,) -> usize >(8) .call ( ( ( * this ) . _M_real as f32 ) , ) ;
}, __v if __v == std___format___kind_real  => { return ( * visitor ) .spec::<fn(f64 ,) -> usize >(9) .call ( ( * this ) . _M_real , ) ;
}, __v if __v == std___format___kind_long_real  => { return ( * visitor ) .spec::<fn(f64 ,) -> usize >(10) .call ( ( * this ) . _M_real , ) ;
}, __v if __v == std___format___kind_c_string  => { return ( * visitor ) .spec::<fn(*const libc::c_char ,) -> usize >(11) .call ( std_basic_string_view_char__std_char_traits_char__::data ( LvalueRef::bind(&raw const ( * this ) . _M_text ) , ) , ) ;
}, __v if __v == std___format___kind_string  => { return ( * visitor ) .spec::<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> usize >(12) .call ( ( * this ) . _M_text , ) ;
}, __v if __v == std___format___kind_pointer  => { return ( * visitor ) .spec::<fn(*const ::libc::c_void ,) -> usize >(13) .call ( ( * this ) . _M_pointer , ) ;
}, __v if __v == std___format___kind_handle  => { return ( * visitor ) .spec::<fn(std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle ,) -> usize >(14) .call ( ( * this ) . _M_handle , ) ;
},  _ => {} } } ;
return ( * visitor ) .spec::<fn(std_monostate ,) -> usize >(15) .call ( <std_monostate >::default() , ) ;
} unsafe fn _S_format_6__Bool ( mut value : bool , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = (parse.as_ptr() as *mut std_basic_format_parse_context_char_ ); let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ ); let mut formatter : std_formatter_bool__char_ = <std_formatter_bool__char_ >::default() ;
;
;
( { let _it: *const libc::c_char  = std___format___integer_formatter_char___s__::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(&raw mut ( * parse ) ) , _it , ) } ) ;
( { let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_bool__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(&raw mut ( * context ) ) , _it , ) } ) ;
} unsafe fn _S_format_6_char ( mut value : libc::c_char , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = (parse.as_ptr() as *mut std_basic_format_parse_context_char_ ); let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ ); let mut formatter : std_formatter_char__char_ = <std_formatter_char__char_ >::default() ;
;
;
( { let _it: *const libc::c_char  = std___format___integer_formatter_char___c__::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(&raw mut ( * parse ) ) , _it , ) } ) ;
( { let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_char__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(&raw mut ( * context ) ) , _it , ) } ) ;
} unsafe fn _S_format_6___int128 ( mut value : i128 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = (parse.as_ptr() as *mut std_basic_format_parse_context_char_ ); let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ ); let mut formatter : std_formatter___int128__char_ = <std_formatter___int128__char_ >::default() ;
;
;
( { let _it: *const libc::c_char  = std___format___integer_formatter_char___d__::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(&raw mut ( * parse ) ) , _it , ) } ) ;
( { let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter___int128__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(&raw mut ( * context ) ) , _it , ) } ) ;
} unsafe fn _S_format_6_unsigned___int128 ( mut value : u128 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = (parse.as_ptr() as *mut std_basic_format_parse_context_char_ ); let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ ); let mut formatter : std_formatter_unsigned___int128__char_ = <std_formatter_unsigned___int128__char_ >::default() ;
;
;
( { let _it: *const libc::c_char  = std___format___integer_formatter_char___d__::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(&raw mut ( * parse ) ) , _it , ) } ) ;
( { let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_unsigned___int128__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(&raw mut ( * context ) ) , _it , ) } ) ;
} unsafe fn _S_format_6_float ( mut value : f32 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = (parse.as_ptr() as *mut std_basic_format_parse_context_char_ ); let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ ); let mut formatter : std_formatter_float__char_ = <std_formatter_float__char_ >::default() ;
;
;
( { let _it: *const libc::c_char  = std___format___float_formatter_char_::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(&raw mut ( * parse ) ) , _it , ) } ) ;
( { let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_float__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(&raw mut ( * context ) ) , _it , ) } ) ;
} unsafe fn _S_format_6_double ( mut value : f64 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = (parse.as_ptr() as *mut std_basic_format_parse_context_char_ ); let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ ); let mut formatter : std_formatter_double__char_ = <std_formatter_double__char_ >::default() ;
;
;
( { let _it: *const libc::c_char  = std___format___float_formatter_char_::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(&raw mut ( * parse ) ) , _it , ) } ) ;
( { let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_double__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(&raw mut ( * context ) ) , _it , ) } ) ;
} unsafe fn _S_format_6_long_double ( mut value : f64 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = (parse.as_ptr() as *mut std_basic_format_parse_context_char_ ); let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ ); let mut formatter : std_formatter_long_double__char_ = <std_formatter_long_double__char_ >::default() ;
;
;
( { let _it: *const libc::c_char  = std___format___float_formatter_char_::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(&raw mut ( * parse ) ) , _it , ) } ) ;
( { let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_long_double__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(&raw mut ( * context ) ) , _it , ) } ) ;
} unsafe fn _S_format_6_class_std_basic_string_view_char_ ( mut value : std_basic_string_view_char__std_char_traits_char__ , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = (parse.as_ptr() as *mut std_basic_format_parse_context_char_ ); let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ ); let mut formatter : std_formatter_std_basic_string_view_char__std_char_traits_char____char_ = <std_formatter_std_basic_string_view_char__std_char_traits_char____char_ >::default() ;
;
;
( { let _it: *const libc::c_char  = std___format___string_formatter_char_::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(&raw mut ( * parse ) ) , _it , ) } ) ;
( { let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_std_basic_string_view_char__std_char_traits_char____char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(&raw mut ( * context ) ) , _it , ) } ) ;
} unsafe fn _S_format_6_const_void_ptr ( mut value : *const ::libc::c_void , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = (parse.as_ptr() as *mut std_basic_format_parse_context_char_ ); let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ ); let mut formatter : std_formatter_const_void_ptr__char_ = <std_formatter_const_void_ptr__char_ >::default() ;
;
;
( { let _it: *const libc::c_char  = std_formatter_const_void_ptr__char_::parse ( LvalueRef::bind(&raw mut formatter ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(&raw mut ( * parse ) ) , _it , ) } ) ;
( { let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_const_void_ptr__char_::format_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(&raw mut ( * context ) ) , _it , ) } ) ;
} }
impl Default for std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { fn default() -> Self { unsafe { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { _M_kind : std___format___kind_none , _M_char : (0 as libc::c_char) , _M_signed : 0_i128 , _M_unsigned : 0_u128 , _M_real : 0_f64 , _M_text : <std_basic_string_view_char__std_char_traits_char__ >::default() , _M_pointer : std::ptr::null() , _M_handle : <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle >::default() , } } } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_2_1(this: *mut Self, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ >>, ) { let store = (store.as_ptr() as *const std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ ); (&raw mut (*this)._M_args).write(( * store ) . _M_args .as_ptr() ); (&raw mut (*this)._M_size).write(( 2_u64 as usize ) ); } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_2_2(this: *mut Self, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ >>, ) { let store = (store.as_ptr() as *const std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ ); (&raw mut (*this)._M_args).write(( * store ) . _M_args .as_ptr() ); (&raw mut (*this)._M_size).write(( 0_u64 as usize ) ); } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_2_3(this: *mut Self, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ >>, ) { let store = (store.as_ptr() as *const std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ ); (&raw mut (*this)._M_args).write(( * store ) . _M_args .as_ptr() ); (&raw mut (*this)._M_size).write(( 4_u64 as usize ) ); } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_2_4(this: *mut Self, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___9_ >>, ) { let store = (store.as_ptr() as *const std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___9_ ); (&raw mut (*this)._M_args).write(( * store ) . _M_args .as_ptr() ); (&raw mut (*this)._M_size).write(( 9_u64 as usize ) ); } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_2_5(this: *mut Self, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___11_ >>, ) { let store = (store.as_ptr() as *const std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___11_ ); (&raw mut (*this)._M_args).write(( * store ) . _M_args .as_ptr() ); (&raw mut (*this)._M_size).write(( 11_u64 as usize ) ); } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_2_6(this: *mut Self, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_ >>, ) { let store = (store.as_ptr() as *const std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_ ); (&raw mut (*this)._M_args).write(( * store ) . _M_args .as_ptr() ); (&raw mut (*this)._M_size).write(( 5_u64 as usize ) ); } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_2_7(this: *mut Self, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___6_ >>, ) { let store = (store.as_ptr() as *const std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___6_ ); (&raw mut (*this)._M_args).write(( * store ) . _M_args .as_ptr() ); (&raw mut (*this)._M_size).write(( 6_u64 as usize ) ); } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_2_8(this: *mut Self, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___7_ >>, ) { let store = (store.as_ptr() as *const std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___7_ ); (&raw mut (*this)._M_args).write(( * store ) . _M_args .as_ptr() ); (&raw mut (*this)._M_size).write(( 7_u64 as usize ) ); } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_2_9(this: *mut Self, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___3_ >>, ) { let store = (store.as_ptr() as *const std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___3_ ); (&raw mut (*this)._M_args).write(( * store ) . _M_args .as_ptr() ); (&raw mut (*this)._M_size).write(( 3_u64 as usize ) ); } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_2_10(this: *mut Self, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ >>, ) { let store = (store.as_ptr() as *const std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ ); (&raw mut (*this)._M_args).write(( * store ) . _M_args .as_ptr() ); (&raw mut (*this)._M_size).write(( 1_u64 as usize ) ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { _M_args : *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ , _M_size : usize , }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn get ( this: LvalueRef<Const<Self>> , mut i : usize , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let this = (this.as_ptr() as *const std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ); return if ( ( i ) < ( ( * this ) . _M_size ) ) { ( * ( * this ) . _M_args . offset ( ( i ) as isize ) ) } else { <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() } ;
} }
impl Default for std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { fn default() -> Self { unsafe { std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { _M_args : std::ptr::null() , _M_size : 0_usize , } } } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { pub unsafe fn constructor_2_1(this: *mut Self, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t___3_ >>, ) { let store = (store.as_ptr() as *const std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t___3_ ); (&raw mut (*this)._M_args).write(( * store ) . _M_args .as_ptr() ); (&raw mut (*this)._M_size).write(( 3_u64 as usize ) ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { _M_args : *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ , _M_size : usize , }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn get ( this: LvalueRef<Const<Self>> , mut i : usize , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { let this = (this.as_ptr() as *const std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ ); return if ( ( i ) < ( ( * this ) . _M_size ) ) { ( * ( * this ) . _M_args . offset ( ( i ) as isize ) ) } else { <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ >::default() } ;
} }
impl Default for std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { fn default() -> Self { unsafe { std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { _M_args : std::ptr::null() , _M_size : 0_usize , } } } }
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ { _M_args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ , _M_out : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ , }
impl std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ { pub unsafe fn constructor_1(this: *mut Self, mut args: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ , mut out: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { (&raw mut (*this)._M_args).write(args ); (&raw mut (*this)._M_out).write(out ); } pub unsafe fn arg ( this: LvalueRef<Const<Self>> , mut id : usize , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let this = (this.as_ptr() as *const std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ ); return std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::get ( LvalueRef::bind(&raw const ( * this ) . _M_args ) , id , ) ;
} pub unsafe fn out ( this: LvalueRef<Self> , ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this = (this.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ ); return ( * this ) . _M_out ;
} pub unsafe fn advance_to ( this: LvalueRef<Self> , mut it : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { let this = (this.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ ); ( * this ) . _M_out = it ;
} }
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ { _M_args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ , _M_out : std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ , }
impl std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ { pub unsafe fn constructor_1(this: *mut Self, mut args: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ , mut out: std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ , ) { (&raw mut (*this)._M_args).write(args ); (&raw mut (*this)._M_out).write(out ); } pub unsafe fn arg ( this: LvalueRef<Const<Self>> , mut id : usize , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { let this = (this.as_ptr() as *const std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ ); return std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::get ( LvalueRef::bind(&raw const ( * this ) . _M_args ) , id , ) ;
} pub unsafe fn out ( this: LvalueRef<Self> , ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ { let this = (this.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ ); return ( * this ) . _M_out ;
} pub unsafe fn advance_to ( this: LvalueRef<Self> , mut it : std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ , ) { let this = (this.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ ); ( * this ) . _M_out = it ;
} }
pub unsafe fn __unmatched_left_brace_62() {
    __throw_format_error_47(c"format error: unmatched \'{\' in format string".as_ptr());
}
pub unsafe fn __invalid_arg_id_54() {
    __throw_format_error_47(c"format error: invalid arg-id in format string".as_ptr());
}
pub unsafe fn __invalid_spec_63() {
    __throw_format_error_47(c"format error: failed to parse format-spec".as_ptr());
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
pub unsafe fn __decode_64(
    mut text: std_basic_string_view_char__std_char_traits_char__,
    mut i: usize,
) -> std___format___code_point {
    let mut unit: FnPtr<fn(usize) -> u32> = lambda!(
        {
            let text: *mut std_basic_string_view_char__std_char_traits_char__ = &mut text;
        },
        |mut j: usize| -> u32 {
            return if ((j)
                < (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    &raw const (*text),
                )))) {
                (((*((std_basic_string_view_char__std_char_traits_char__::operator_index(
                    LvalueRef::bind(&raw const (*text)),
                    j,
                ))
                .as_ptr() as *const libc::c_char)) as u8) as u32)
            } else {
                0_u32
            };
        }
    );
    let mut first: u32 = unit.call(i);
    {
        let mut size: i32 = if ((first) < (194_u32)) {
            1
        } else {
            if ((first) < (224_u32)) {
                2
            } else {
                if ((first) < (240_u32)) {
                    3
                } else {
                    if ((first) < (245_u32)) { 4 } else { 1 }
                }
            }
        };
        if ((size) == (1)) {
            return std___format___code_point {
                value: if ((first) < (128_u32)) {
                    first
                } else {
                    65533_u32
                },
                size: 1,
            };
        }
        let mut value: u32 = ((first) & (((127) >> (size)) as u32));
        {
            let mut j: i32 = 1;
            'loop_: while ((j) < (size)) {
                'for_body: {
                    let mut next: u32 = unit.call((i).wrapping_add((j as usize)));
                    if (((next) & (192_u32)) != (128_u32)) {
                        return std___format___code_point {
                            value: 65533_u32,
                            size: j,
                        };
                    }
                    value = (((value) << (6)) | ((next) & (63_u32)));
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
pub unsafe fn __decode_65(
    mut text: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    mut i: usize,
) -> std___format___code_point {
    let mut unit: FnPtr<fn(usize) -> u32> = lambda!(
        {
            let text: *mut std_basic_string_view_wchar_t__std_char_traits_wchar_t__ = &mut text;
        },
        |mut j: usize| -> u32 {
            return if ((j)
                < (std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size(
                    LvalueRef::bind(&raw const (*text)),
                ))) {
                ((*((std_basic_string_view_wchar_t__std_char_traits_wchar_t__::operator_index(
                    LvalueRef::bind(&raw const (*text)),
                    j,
                ))
                .as_ptr() as *const i32)) as u32)
            } else {
                0_u32
            };
        }
    );
    let mut first: u32 = unit.call(i);
    {
        return std___format___code_point {
            value: first,
            size: 1,
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __append_66(out: LvalueRef<Vec<libc::c_char>>, mut c: u32) {
    let out = (out.as_ptr() as *mut Vec<libc::c_char>);
    if ((c) < (128_u32)) || ((::std::mem::size_of::<libc::c_char>()) != (1_usize)) {
        {
            let mut __tmp_14 = { (c as libc::c_char) };
            (*out).pop();
            (*out).push((__tmp_14));
            (*out).push(0)
        };
    } else if ((c) < (2048_u32)) {
        {
            let mut __tmp_15 = { (((192_u32) | ((c) >> (6))) as libc::c_char) };
            (*out).pop();
            (*out).push((__tmp_15));
            (*out).push(0)
        };
        {
            let mut __tmp_16 = { (((128_u32) | ((c) & (63_u32))) as libc::c_char) };
            (*out).pop();
            (*out).push((__tmp_16));
            (*out).push(0)
        };
    } else if ((c) < (65536_u32)) {
        {
            let mut __tmp_17 = { (((224_u32) | ((c) >> (12))) as libc::c_char) };
            (*out).pop();
            (*out).push((__tmp_17));
            (*out).push(0)
        };
        {
            let mut __tmp_18 = { (((128_u32) | (((c) >> (6)) & (63_u32))) as libc::c_char) };
            (*out).pop();
            (*out).push((__tmp_18));
            (*out).push(0)
        };
        {
            let mut __tmp_19 = { (((128_u32) | ((c) & (63_u32))) as libc::c_char) };
            (*out).pop();
            (*out).push((__tmp_19));
            (*out).push(0)
        };
    } else {
        {
            let mut __tmp_20 = { (((240_u32) | ((c) >> (18))) as libc::c_char) };
            (*out).pop();
            (*out).push((__tmp_20));
            (*out).push(0)
        };
        {
            let mut __tmp_21 = { (((128_u32) | (((c) >> (12)) & (63_u32))) as libc::c_char) };
            (*out).pop();
            (*out).push((__tmp_21));
            (*out).push(0)
        };
        {
            let mut __tmp_22 = { (((128_u32) | (((c) >> (6)) & (63_u32))) as libc::c_char) };
            (*out).pop();
            (*out).push((__tmp_22));
            (*out).push(0)
        };
        {
            let mut __tmp_23 = { (((128_u32) | ((c) & (63_u32))) as libc::c_char) };
            (*out).pop();
            (*out).push((__tmp_23));
            (*out).push(0)
        };
    }
}
pub unsafe fn __append_67(
    out: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    mut c: u32,
) {
    let out = (out.as_ptr()
        as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
    {
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
            LvalueRef::bind(&raw mut (*out)),
            (c as i32),
        );
    }
}
pub unsafe fn __is_wide_68(mut c: u32) -> bool {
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
pub unsafe fn __extends_grapheme_69(mut c: u32) -> bool {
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
pub unsafe fn __truncate_70(
    text: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    mut limit: usize,
) -> usize {
    let text = (text.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__);
    let mut width: usize = 0_usize;
    let mut i: usize = 0_usize;
    let mut joined: bool = false;
    let mut flag: bool = false;
    'loop_: while ((i)
        < (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
            &raw const (*text),
        ))))
    {
        let mut c: std___format___code_point = __decode_64((*text), i);
        let mut region: bool = ((c.value) >= (127462_u32)) && ((c.value) <= (127487_u32));
        if ((i) == (0_usize))
            || (!((__extends_grapheme_69(c.value)) || (joined) || ((region) && (flag))))
        {
            let mut added: usize = (if __is_wide_68(c.value) { 2 } else { 1 } as usize);
            if ((added) > ((limit).wrapping_sub(width))) {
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
        joined = ((c.value) == (8205_u32));
        i = (i).wrapping_add((c.size as usize));
    }
    return width;
}
pub unsafe fn __truncate_71(
    text: LvalueRef<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>,
    mut limit: usize,
) -> usize {
    let text = (text.as_ptr() as *mut std_basic_string_view_wchar_t__std_char_traits_wchar_t__);
    let mut width: usize = 0_usize;
    let mut i: usize = 0_usize;
    let mut joined: bool = false;
    let mut flag: bool = false;
    'loop_: while ((i)
        < (std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size(LvalueRef::bind(
            &raw const (*text),
        ))))
    {
        let mut c: std___format___code_point = __decode_65((*text), i);
        let mut region: bool = ((c.value) >= (127462_u32)) && ((c.value) <= (127487_u32));
        if ((i) == (0_usize))
            || (!((__extends_grapheme_69(c.value)) || (joined) || ((region) && (flag))))
        {
            let mut added: usize = (if __is_wide_68(c.value) { 2 } else { 1 } as usize);
            if ((added) > ((limit).wrapping_sub(width))) {
                (*text) = std_basic_string_view_wchar_t__std_char_traits_wchar_t__::substr(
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
        joined = ((c.value) == (8205_u32));
        i = (i).wrapping_add((c.size as usize));
    }
    return width;
}
pub unsafe fn __pad_72(out: LvalueRef<Vec<libc::c_char>>, mut n: usize, mut fill: u32) {
    let out = (out.as_ptr() as *mut Vec<libc::c_char>);
    'loop_: while ((n) != (0_usize)) {
        'for_body: {
            __append_66(LvalueRef::bind(out), fill);
        }
        n.prefix_dec();
    }
}
pub unsafe fn __pad_73(
    out: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    mut n: usize,
    mut fill: u32,
) {
    let out = (out.as_ptr()
        as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
    'loop_: while ((n) != (0_usize)) {
        'for_body: {
            __append_67(LvalueRef::bind(out), fill);
        }
        n.prefix_dec();
    }
}
pub unsafe fn __int_from_arg_74(
    arg: LvalueRef<Const<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >>,
) -> usize {
    let arg = (arg.as_ptr() as *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ );
    return {
        temporary!(__tmp_24: FnPtr<Generic> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_24 = lambda! ( Generic , { } , | mut value : bool , | -> usize { ;
;
{ { } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : libc::c_char , | -> usize { ;
;
{ { } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i32 , | -> usize { ;
;
{ { if ( ( value ) >= ( 0 ) ) { return ( value as usize ) ;
} } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u32 , | -> usize { ;
;
{ { if ( ( value ) >= ( 0_u32 ) ) { return ( value as usize ) ;
} } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i64 , | -> usize { ;
;
{ { if ( ( value ) >= ( 0_i64 ) ) { return ( value as usize ) ;
} } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u64 , | -> usize { ;
;
{ { if ( ( value ) >= ( 0_u64 ) ) { return ( value as usize ) ;
} } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i128 , | -> usize { ;
;
{ { } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u128 , | -> usize { ;
;
{ { } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f32 , | -> usize { ;
;
{ { } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f64 , | -> usize { ;
;
{ { } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f64 , | -> usize { ;
;
{ { } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : *const libc::c_char , | -> usize { ;
;
{ { } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_basic_string_view_char__std_char_traits_char__ , | -> usize { ;
;
{ { } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : *const ::libc::c_void , | -> usize { ;
;
{ { } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle , | -> usize { ;
;
{ { } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_monostate , | -> usize { ;
;
{ __invalid_arg_id_54 ( ) ;
} __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } ) );
            std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_M_visit_4_class__lambda_at_format_1267_23_ ( LvalueRef::bind(&raw const ( * arg ) ) , RvalueRef ::bind ( & mut __tmp_24 ) , )
        })
    };
}
pub unsafe fn __int_from_arg_75(
    arg: LvalueRef<Const<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ >>,
) -> usize {
    let arg = (arg.as_ptr() as *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ );
    return {
        temporary!(__tmp_25: FnPtr<Generic> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_25 = lambda! ( Generic , { } , | mut value : bool , | -> usize { ;
;
{ { } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i32 , | -> usize { ;
;
{ { } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i32 , | -> usize { ;
;
{ { if ( ( value ) >= ( 0 ) ) { return ( value as usize ) ;
} } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u32 , | -> usize { ;
;
{ { if ( ( value ) >= ( 0_u32 ) ) { return ( value as usize ) ;
} } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i64 , | -> usize { ;
;
{ { if ( ( value ) >= ( 0_i64 ) ) { return ( value as usize ) ;
} } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u64 , | -> usize { ;
;
{ { if ( ( value ) >= ( 0_u64 ) ) { return ( value as usize ) ;
} } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i128 , | -> usize { ;
;
{ { } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u128 , | -> usize { ;
;
{ { } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f32 , | -> usize { ;
;
{ { } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f64 , | -> usize { ;
;
{ { } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f64 , | -> usize { ;
;
{ { } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : *const i32 , | -> usize { ;
;
{ { } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_basic_string_view_wchar_t__std_char_traits_wchar_t__ , | -> usize { ;
;
{ { } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : *const ::libc::c_void , | -> usize { ;
;
{ { } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t____wchar_t___handle , | -> usize { ;
;
{ { } } __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_monostate , | -> usize { ;
;
{ __invalid_arg_id_54 ( ) ;
} __throw_format_error_47 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } ) );
            std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_M_visit_4_class__lambda_at_format_1267_23_ ( LvalueRef::bind(&raw const ( * arg ) ) , RvalueRef ::bind ( & mut __tmp_25 ) , )
        })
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
        let this = (this.as_ptr() as *const std___format___spec);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        return {
            temporary!(__tmp_26: std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = ZeroInitialization::zero_init());
            if (*this).width_is_arg {
                ({
                    temporary!(__tmp_26 = std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::arg ( LvalueRef::bind(&raw const ( * context ) ) , ( * this ) . width , ) );
                    __int_from_arg_74(LvalueRef::bind(&mut __tmp_26))
                })
            } else {
                (*this).width
            }
        };
    }
    pub unsafe fn _M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_wchar_t_____wchar_t_(
        this: LvalueRef<Const<Self>>,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >,
    ) -> usize {
        let this = (this.as_ptr() as *const std___format___spec);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        return {
            temporary!(__tmp_27: std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ = ZeroInitialization::zero_init());
            if (*this).width_is_arg {
                ({
                    temporary!(__tmp_27 = std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::arg ( LvalueRef::bind(&raw const ( * context ) ) , ( * this ) . width , ) );
                    __int_from_arg_75(LvalueRef::bind(&mut __tmp_27))
                })
            } else {
                (*this).width
            }
        };
    }
    pub unsafe fn _M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_(
        this: LvalueRef<Const<Self>>,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> usize {
        let this = (this.as_ptr() as *const std___format___spec);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        return {
            temporary!(__tmp_28: std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = ZeroInitialization::zero_init());
            if (*this).precision_is_arg {
                ({
                    temporary!(__tmp_28 = std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::arg ( LvalueRef::bind(&raw const ( * context ) ) , ( * this ) . precision , ) );
                    __int_from_arg_74(LvalueRef::bind(&mut __tmp_28))
                })
            } else {
                (*this).precision
            }
        };
    }
    pub unsafe fn _M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_wchar_t_____wchar_t_(
        this: LvalueRef<Const<Self>>,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >,
    ) -> usize {
        let this = (this.as_ptr() as *const std___format___spec);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        return {
            temporary!(__tmp_29: std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ = ZeroInitialization::zero_init());
            if (*this).precision_is_arg {
                ({
                    temporary!(__tmp_29 = std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::arg ( LvalueRef::bind(&raw const ( * context ) ) , ( * this ) . precision , ) );
                    __int_from_arg_75(LvalueRef::bind(&mut __tmp_29))
                })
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
pub unsafe fn __is_digit_76(mut c: libc::c_char) -> bool {
    return ((c as i32) >= (('0' as libc::c_char) as i32))
        && ((c as i32) <= (('9' as libc::c_char) as i32));
}
pub unsafe fn __is_digit_77(mut c: i32) -> bool {
    return ((c) >= (('0' as libc::c_char) as i32)) && ((c) <= (('9' as libc::c_char) as i32));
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
        let context = (context.as_ptr() as *mut std_basic_format_parse_context_char_);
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
        let this = (this.as_ptr() as *const std___format___spec_parser_char_);
        return (((*this).first) == ((*this).last))
            || (((*(*this).first) as i32) == (('}' as libc::c_char) as i32));
    }
    pub unsafe fn to_align(mut c: libc::c_char) -> libc::c_char {
        return if ((c as i32) == (('<' as libc::c_char) as i32))
            || ((c as i32) == (('>' as libc::c_char) as i32))
            || ((c as i32) == (('^' as libc::c_char) as i32))
        {
            (c as libc::c_char)
        } else {
            ('\0' as libc::c_char)
        };
    }
    pub unsafe fn fill_and_align(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___format___spec_parser_char_);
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
        let mut c: std___format___code_point = __decode_64(text, 0_usize);
        let mut size: usize = (c.size as usize);
        if ((size)
            < (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const text,
            ))))
            && (std___format___spec_parser_char_::to_align(
                (*((std_basic_string_view_char__std_char_traits_char__::operator_index(
                    LvalueRef::bind(&raw const text),
                    size,
                ))
                .as_ptr() as *const libc::c_char)),
            ) != 0)
        {
            (*this).spec.fill = c.value;
            (*this).spec.align = std___format___spec_parser_char_::to_align(
                (*((std_basic_string_view_char__std_char_traits_char__::operator_index(
                    LvalueRef::bind(&raw const text),
                    size,
                ))
                .as_ptr() as *const libc::c_char)),
            );
            (*this).first = ((*this).first).wrapping_add((size).wrapping_add(1_usize) as usize);
        } else if (std___format___spec_parser_char_::to_align((*(*this).first)) != 0) {
            (*this).spec.align = std___format___spec_parser_char_::to_align((*(*this).first));
            (*this).first.prefix_inc();
        }
    }
    pub unsafe fn sign(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___format___spec_parser_char_);
        if (!(std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const()))))
            && ((((*(*this).first) as i32) == (('+' as libc::c_char) as i32))
                || (((*(*this).first) as i32) == (('-' as libc::c_char) as i32))
                || (((*(*this).first) as i32) == ((' ' as libc::c_char) as i32)))
        {
            (*this).spec.sign = ((*(*this).first) as libc::c_char);
            (*this).first.prefix_inc();
        }
    }
    pub unsafe fn flag(this: LvalueRef<Self>, mut c: libc::c_char) -> bool {
        let this = (this.as_ptr() as *mut std___format___spec_parser_char_);
        if (std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const())))
            || (((*(*this).first) as i32) != (c as i32))
        {
            return false;
        }
        (*this).first.prefix_inc();
        return true;
    }
    pub unsafe fn integer(this: LvalueRef<Self>) -> usize {
        let this = (this.as_ptr() as *mut std___format___spec_parser_char_);
        let mut value: usize = 0_usize;
        'loop_: while (((*this).first) != ((*this).last)) && (__is_digit_76((*(*this).first))) {
            'for_body: {
                value = ((value).wrapping_mul(10_usize)).wrapping_add(
                    ((((*(*this).first) as i32) - (('0' as libc::c_char) as i32)) as usize),
                );
                if ((value) > (65535_usize)) {
                    __throw_format_error_47(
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
        let this = (this.as_ptr() as *mut std___format___spec_parser_char_);
        let value = (value.as_ptr() as *mut usize);
        let is_arg = (is_arg.as_ptr() as *mut bool);
        if (((*this).first) == ((*this).last)) {
            return false;
        }
        if __is_digit_76((*(*this).first)) {
            (*value) = std___format___spec_parser_char_::integer(LvalueRef::bind(this));
            return true;
        }
        if (((*(*this).first) as i32) != (('{' as libc::c_char) as i32)) {
            return false;
        }
        (*is_arg) = true;
        (*this).first.prefix_inc();
        if (((*this).first) == ((*this).last)) {
            __unmatched_left_brace_62();
        }
        if (((*(*this).first) as i32) == (('}' as libc::c_char) as i32)) {
            (*value) = std_basic_format_parse_context_char_::next_arg_id(LvalueRef::bind(
                &raw mut (*(*this).context),
            ));
        } else {
            (*value) = std___format___spec_parser_char_::arg_id(LvalueRef::bind(this));
            if (((*this).first) == ((*this).last))
                || (((*(*this).first) as i32) != (('}' as libc::c_char) as i32))
            {
                __invalid_arg_id_54();
            }
        }
        (*this).first.prefix_inc();
        return true;
    }
    pub unsafe fn arg_id(this: LvalueRef<Self>) -> usize {
        let this = (this.as_ptr() as *mut std___format___spec_parser_char_);
        let mut id: usize = 0_usize;
        if (((*this).first) == ((*this).last)) || (!(__is_digit_76((*(*this).first)))) {
            __invalid_arg_id_54();
        }
        if (((*(*this).first) as i32) == (('0' as libc::c_char) as i32)) {
            (*this).first.prefix_inc();
        } else {
            'loop_: while (((*this).first) != ((*this).last)) && (__is_digit_76((*(*this).first))) {
                'for_body: {
                    id = ((id).wrapping_mul(10_usize)).wrapping_add(
                        ((((*(*this).first) as i32) - (('0' as libc::c_char) as i32)) as usize),
                    );
                    if ((id) > (65535_usize)) {
                        __invalid_arg_id_54();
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
        let this = (this.as_ptr() as *mut std___format___spec_parser_char_);
        if std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const())) {
            return;
        }
        if (((*(*this).first) as i32) == (('0' as libc::c_char) as i32)) {
            __throw_format_error_47(
                c"format error: width must be non-zero in format string".as_ptr(),
            );
        }
        (*this).spec.has_width = ({
            let _value: *mut usize = &mut (*this).spec.width;
            let _is_arg: *mut bool = &mut (*this).spec.width_is_arg;
            std___format___spec_parser_char_::width_or_precision(
                LvalueRef::bind(this),
                LvalueRef::bind(_value),
                LvalueRef::bind(_is_arg),
            )
        });
    }
    pub unsafe fn precision(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___format___spec_parser_char_);
        if !(std___format___spec_parser_char_::flag(LvalueRef::bind(this), ('.' as libc::c_char))) {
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
            __throw_format_error_47(
                c"format error: missing precision after \'.\' in format string".as_ptr(),
            );
        }
        (*this).spec.has_precision = true;
    }
    pub unsafe fn type_(this: LvalueRef<Self>, mut types: *const libc::c_char) {
        let this = (this.as_ptr() as *mut std___format___spec_parser_char_);
        if std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const())) {
            return;
        }
        'loop_: while (((*types) as i32) != (('\0' as libc::c_char) as i32)) {
            'for_body: {
                if (((*(*this).first) as i32) == ((*types) as i32)) {
                    (*this).spec.type_ = (*types);
                    (*this).first.prefix_inc();
                    break 'loop_;
                }
            }
            types.prefix_inc();
        }
        if !(std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const()))) {
            __invalid_spec_63();
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___spec_parser_wchar_t_ {
    pub context: *mut std_basic_format_parse_context_wchar_t_,
    pub first: *const i32,
    pub last: *const i32,
    pub spec: std___format___spec,
}
impl std___format___spec_parser_wchar_t_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        context: LvalueRef<std_basic_format_parse_context_wchar_t_>,
    ) {
        let context = (context.as_ptr() as *mut std_basic_format_parse_context_wchar_t_);
        (&raw mut (*this).context).write(context);
        (&raw mut (*this).first).write(std_basic_format_parse_context_wchar_t_::begin(
            LvalueRef::bind(&raw const (*context)),
        ));
        (&raw mut (*this).last).write(std_basic_format_parse_context_wchar_t_::end(
            LvalueRef::bind(&raw const (*context)),
        ));
        (&raw mut (*this).spec).write(<std___format___spec>::default());
    }
    pub unsafe fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std___format___spec_parser_wchar_t_);
        return (((*this).first) == ((*this).last))
            || ((*(*this).first) == (('}' as libc::c_char) as i32));
    }
    pub unsafe fn to_align(mut c: i32) -> libc::c_char {
        return if ((c) == (('<' as libc::c_char) as i32))
            || ((c) == (('>' as libc::c_char) as i32))
            || ((c) == (('^' as libc::c_char) as i32))
        {
            (c as libc::c_char)
        } else {
            ('\0' as libc::c_char)
        };
    }
    pub unsafe fn fill_and_align(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___format___spec_parser_wchar_t_);
        if (std___format___spec_parser_wchar_t_::done(LvalueRef::bind((this).cast_const())))
            || ((*(*this).first) == (('{' as libc::c_char) as i32))
        {
            return;
        }
        object!(
            text,
            std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_5_1(
                (*this).first,
                (*this).last
            )
        );
        let mut c: std___format___code_point = __decode_65(text, 0_usize);
        let mut size: usize = (c.size as usize);
        if ((size)
            < (std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size(LvalueRef::bind(
                &raw const text,
            ))))
            && (std___format___spec_parser_wchar_t_::to_align(
                (*((std_basic_string_view_wchar_t__std_char_traits_wchar_t__::operator_index(
                    LvalueRef::bind(&raw const text),
                    size,
                ))
                .as_ptr() as *const i32)),
            ) != 0)
        {
            (*this).spec.fill = c.value;
            (*this).spec.align = std___format___spec_parser_wchar_t_::to_align(
                (*((std_basic_string_view_wchar_t__std_char_traits_wchar_t__::operator_index(
                    LvalueRef::bind(&raw const text),
                    size,
                ))
                .as_ptr() as *const i32)),
            );
            (*this).first = ((*this).first).wrapping_add((size).wrapping_add(1_usize) as usize);
        } else if (std___format___spec_parser_wchar_t_::to_align((*(*this).first)) != 0) {
            (*this).spec.align = std___format___spec_parser_wchar_t_::to_align((*(*this).first));
            (*this).first.prefix_inc();
        }
    }
    pub unsafe fn sign(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___format___spec_parser_wchar_t_);
        if (!(std___format___spec_parser_wchar_t_::done(LvalueRef::bind((this).cast_const()))))
            && (((*(*this).first) == (('+' as libc::c_char) as i32))
                || ((*(*this).first) == (('-' as libc::c_char) as i32))
                || ((*(*this).first) == ((' ' as libc::c_char) as i32)))
        {
            (*this).spec.sign = ((*(*this).first) as libc::c_char);
            (*this).first.prefix_inc();
        }
    }
    pub unsafe fn flag(this: LvalueRef<Self>, mut c: libc::c_char) -> bool {
        let this = (this.as_ptr() as *mut std___format___spec_parser_wchar_t_);
        if (std___format___spec_parser_wchar_t_::done(LvalueRef::bind((this).cast_const())))
            || ((*(*this).first) != (c as i32))
        {
            return false;
        }
        (*this).first.prefix_inc();
        return true;
    }
    pub unsafe fn integer(this: LvalueRef<Self>) -> usize {
        let this = (this.as_ptr() as *mut std___format___spec_parser_wchar_t_);
        let mut value: usize = 0_usize;
        'loop_: while (((*this).first) != ((*this).last)) && (__is_digit_77((*(*this).first))) {
            'for_body: {
                value = ((value).wrapping_mul(10_usize))
                    .wrapping_add((((*(*this).first) - (('0' as libc::c_char) as i32)) as usize));
                if ((value) > (65535_usize)) {
                    __throw_format_error_47(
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
        let this = (this.as_ptr() as *mut std___format___spec_parser_wchar_t_);
        let value = (value.as_ptr() as *mut usize);
        let is_arg = (is_arg.as_ptr() as *mut bool);
        if (((*this).first) == ((*this).last)) {
            return false;
        }
        if __is_digit_77((*(*this).first)) {
            (*value) = std___format___spec_parser_wchar_t_::integer(LvalueRef::bind(this));
            return true;
        }
        if ((*(*this).first) != (('{' as libc::c_char) as i32)) {
            return false;
        }
        (*is_arg) = true;
        (*this).first.prefix_inc();
        if (((*this).first) == ((*this).last)) {
            __unmatched_left_brace_62();
        }
        if ((*(*this).first) == (('}' as libc::c_char) as i32)) {
            (*value) = std_basic_format_parse_context_wchar_t_::next_arg_id(LvalueRef::bind(
                &raw mut (*(*this).context),
            ));
        } else {
            (*value) = std___format___spec_parser_wchar_t_::arg_id(LvalueRef::bind(this));
            if (((*this).first) == ((*this).last))
                || ((*(*this).first) != (('}' as libc::c_char) as i32))
            {
                __invalid_arg_id_54();
            }
        }
        (*this).first.prefix_inc();
        return true;
    }
    pub unsafe fn arg_id(this: LvalueRef<Self>) -> usize {
        let this = (this.as_ptr() as *mut std___format___spec_parser_wchar_t_);
        let mut id: usize = 0_usize;
        if (((*this).first) == ((*this).last)) || (!(__is_digit_77((*(*this).first)))) {
            __invalid_arg_id_54();
        }
        if ((*(*this).first) == (('0' as libc::c_char) as i32)) {
            (*this).first.prefix_inc();
        } else {
            'loop_: while (((*this).first) != ((*this).last)) && (__is_digit_77((*(*this).first))) {
                'for_body: {
                    id = ((id).wrapping_mul(10_usize)).wrapping_add(
                        (((*(*this).first) - (('0' as libc::c_char) as i32)) as usize),
                    );
                    if ((id) > (65535_usize)) {
                        __invalid_arg_id_54();
                    }
                }
                (*this).first.prefix_inc();
            }
        }
        std_basic_format_parse_context_wchar_t_::check_arg_id(
            LvalueRef::bind(&raw mut (*(*this).context)),
            id,
        );
        return id;
    }
    pub unsafe fn width(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___format___spec_parser_wchar_t_);
        if std___format___spec_parser_wchar_t_::done(LvalueRef::bind((this).cast_const())) {
            return;
        }
        if ((*(*this).first) == (('0' as libc::c_char) as i32)) {
            __throw_format_error_47(
                c"format error: width must be non-zero in format string".as_ptr(),
            );
        }
        (*this).spec.has_width = ({
            let _value: *mut usize = &mut (*this).spec.width;
            let _is_arg: *mut bool = &mut (*this).spec.width_is_arg;
            std___format___spec_parser_wchar_t_::width_or_precision(
                LvalueRef::bind(this),
                LvalueRef::bind(_value),
                LvalueRef::bind(_is_arg),
            )
        });
    }
    pub unsafe fn precision(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___format___spec_parser_wchar_t_);
        if !(std___format___spec_parser_wchar_t_::flag(
            LvalueRef::bind(this),
            ('.' as libc::c_char),
        )) {
            return;
        }
        if !({
            let _value: *mut usize = &mut (*this).spec.precision;
            let _is_arg: *mut bool = &mut (*this).spec.precision_is_arg;
            std___format___spec_parser_wchar_t_::width_or_precision(
                LvalueRef::bind(this),
                LvalueRef::bind(_value),
                LvalueRef::bind(_is_arg),
            )
        }) {
            __throw_format_error_47(
                c"format error: missing precision after \'.\' in format string".as_ptr(),
            );
        }
        (*this).spec.has_precision = true;
    }
    pub unsafe fn type_(this: LvalueRef<Self>, mut types: *const libc::c_char) {
        let this = (this.as_ptr() as *mut std___format___spec_parser_wchar_t_);
        if std___format___spec_parser_wchar_t_::done(LvalueRef::bind((this).cast_const())) {
            return;
        }
        'loop_: while (((*types) as i32) != (('\0' as libc::c_char) as i32)) {
            'for_body: {
                if ((*(*this).first) == ((*types) as i32)) {
                    (*this).spec.type_ = (*types);
                    (*this).first.prefix_inc();
                    break 'loop_;
                }
            }
            types.prefix_inc();
        }
        if !(std___format___spec_parser_wchar_t_::done(LvalueRef::bind((this).cast_const()))) {
            __invalid_spec_63();
        }
    }
}
pub unsafe fn __write_padded_78(
    mut text: std_basic_string_view_char__std_char_traits_char__,
    mut text_width: usize,
    context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    spec: LvalueRef<Const<std___format___spec>>,
    mut align: libc::c_char,
    mut fill: u32,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
    let spec = (spec.as_ptr() as *const std___format___spec);
    let mut width : usize = std___format___spec::_M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * spec ) ) , LvalueRef ::bind ( context ) , ) ;
    let mut out : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ = std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::out ( LvalueRef::bind(&raw mut ( * context ) ) , ) ;
    if ((width) <= (text_width)) {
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
                let mut c: libc::c_char = (*__begin0);
                {
                    temporary!(__tmp_30: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());
                    std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref ( LvalueRef::bind(&mut ( * (temporary!(__tmp_30 = std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_post_inc_6 ( LvalueRef::bind(&raw mut out ) , 0 , ) ) ) ) ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) ) , LvalueRef ::bind ( & c ) , )
                };
            }
        }
        return out;
    }
    let mut padding: usize = (width).wrapping_sub(text_width);
    let mut before: usize = if ((align as i32) == (('>' as libc::c_char) as i32)) {
        padding
    } else {
        if ((align as i32) == (('^' as libc::c_char) as i32)) {
            (padding).wrapping_div(2_usize)
        } else {
            0_usize
        }
    };
    let mut padded: Vec<libc::c_char> = vec![0];
    let _dtor_padded = DestroyGuard::new(&raw mut padded);
    __pad_72(LvalueRef::bind(&mut padded), before, fill);
    basic_string_append_79(LvalueRef::bind(&mut padded), LvalueRef::bind(&text));
    __pad_72(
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
                (*((Indirection::indirection((&mut __begin0).bind_lvalue_const())).as_ptr()
                    as *mut libc::c_char));
            {
                temporary!(__tmp_31: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());
                std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref ( LvalueRef::bind(&mut ( * (temporary!(__tmp_31 = std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_post_inc_6 ( LvalueRef::bind(&raw mut out ) , 0 , ) ) ) ) ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) ) , LvalueRef ::bind ( & c ) , )
            };
        }
    }
    return out;
}pub unsafe fn __write_padded_80 ( mut text : std_basic_string_view_wchar_t__std_char_traits_wchar_t__ , mut text_width : usize , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, spec: LvalueRef<Const<std___format___spec >>, mut align : libc::c_char , mut fill : u32 , ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
    let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
    let spec = (spec.as_ptr() as *const std___format___spec);
    let mut width : usize = std___format___spec::_M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_wchar_t_____wchar_t_ ( LvalueRef::bind(&raw const ( * spec ) ) , LvalueRef ::bind ( context ) , ) ;
    let mut out : std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ = std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::out ( LvalueRef::bind(&raw mut ( * context ) ) , ) ;
    if ((width) <= (text_width)) {
        {
            let mut __begin0: *const i32 =
                std_basic_string_view_wchar_t__std_char_traits_wchar_t__::begin(LvalueRef::bind(
                    &raw const text,
                ));
            let mut __end0: *const i32 =
                std_basic_string_view_wchar_t__std_char_traits_wchar_t__::end(LvalueRef::bind(
                    &raw const text,
                ));
            'loop_: for _ in Iterator::new(
                (&mut __begin0).bind_lvalue(),
                (&mut __end0).bind_lvalue_const(),
            ) {
                let mut c: i32 = (*__begin0);
                {
                    temporary!(__tmp_32: std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ = ZeroInitialization::zero_init());
                    std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_deref ( LvalueRef::bind(&mut ( * (temporary!(__tmp_32 = std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_post_inc_6 ( LvalueRef::bind(&raw mut out ) , 0 , ) ) ) ) ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ ) ) ) , LvalueRef ::bind ( & c ) , )
                };
            }
        }
        return out;
    }
    let mut padding: usize = (width).wrapping_sub(text_width);
    let mut before: usize = if ((align as i32) == (('>' as libc::c_char) as i32)) {
        padding
    } else {
        if ((align as i32) == (('^' as libc::c_char) as i32)) {
            (padding).wrapping_div(2_usize)
        } else {
            0_usize
        }
    };
    object!(
        padded,
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
        )
    );
    __pad_73(LvalueRef::bind(&mut padded), before, fill);
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_63_class_std_basic_string_view_wchar_t_ ( LvalueRef::bind(&raw mut padded ) , LvalueRef ::bind ( & text ) , ) ;
    __pad_73(
        LvalueRef::bind(&mut padded),
        (padding).wrapping_sub(before),
        fill,
    );
    {
        let mut __begin0: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24(
                LvalueRef::bind(&raw mut padded),
            );
        let mut __end0: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_26(
                LvalueRef::bind(&raw mut padded),
            );
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let mut c: i32 = (*__begin0);
            {
                temporary!(__tmp_33: std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ = ZeroInitialization::zero_init());
                std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_deref ( LvalueRef::bind(&mut ( * (temporary!(__tmp_33 = std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_post_inc_6 ( LvalueRef::bind(&raw mut out ) , 0 , ) ) ) ) ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ ) ) ) , LvalueRef ::bind ( & c ) , )
            };
        }
    }
    return out;
}
pub unsafe fn __write_number_52(
    mut number: std_basic_string_view_char__std_char_traits_char__,
    mut prefix: usize,
    mut pads_with_zeros: bool,
    context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    spec: LvalueRef<Const<std___format___spec>>,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
    let spec = (spec.as_ptr() as *const std___format___spec);
    object!(text, (Vec<libc::c_char>), |text| {
        temporary!(__tmp_34: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        ({
            let _first: *const libc::c_char =
                std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                    &raw const number,
                ));
            let _last: *const libc::c_char =
                std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                    &raw const number,
                ));
            temporary!(__tmp_34 = CxxAllocator::zero_init());
            basic_string_construct_49(text, _first, _last, LvalueRef::bind(&mut __tmp_34))
        })
    });
    if (!((*spec).align != 0)) && ((*spec).zero) && (pads_with_zeros) {
        let mut width : usize = std___format___spec::_M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * spec ) ) , LvalueRef ::bind ( context ) , ) ;
        if ((width) > ((text).len() - 1)) {
            ({
                let _self_: *mut Vec<libc::c_char> = &mut text;
                let _n: usize = (width).wrapping_sub(((text).len() - 1));
                throwing_basic_string_insert_81(
                    LvalueRef::bind(_self_),
                    prefix,
                    _n,
                    (('0' as libc::c_char) as libc::c_char),
                )
            });
        }
    }
    return ({
        let _text: std_basic_string_view_char__std_char_traits_char__ =
            basic_string_convert_50(LvalueRef::bind(&text));
        let _text_width: usize = ((text).len() - 1);
        let _spec: *const std___format___spec = spec;
        let _align: libc::c_char = if ((*spec).align != 0) {
            (*spec).align
        } else {
            ('>' as libc::c_char)
        };
        let _fill: u32 = if ((*spec).align != 0) {
            (*spec).fill
        } else {
            (32 as u32)
        };
        __write_padded_78(
            _text,
            _text_width,
            LvalueRef::bind(context),
            LvalueRef::bind(_spec),
            _align,
            _fill,
        )
    });
}pub unsafe fn __write_number_53 ( mut number : std_basic_string_view_char__std_char_traits_char__ , mut prefix : usize , mut pads_with_zeros : bool , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, spec: LvalueRef<Const<std___format___spec >>, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
    let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
    let spec = (spec.as_ptr() as *const std___format___spec);
    object!(
        text,
        (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__),
        |text| {
            temporary!(__tmp_35: CxxAllocator<i32> = ZeroInitialization::zero_init());
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_12_1(text, std_basic_string_view_char__std_char_traits_char__::begin ( LvalueRef::bind(&raw const number ) , ) , std_basic_string_view_char__std_char_traits_char__::end ( LvalueRef::bind(&raw const number ) , ) , LvalueRef::bind(temporary!(__tmp_35 = CxxAllocator::zero_init() ) ))
        }
    );
    if (!((*spec).align != 0)) && ((*spec).zero) && (pads_with_zeros) {
        let mut width : usize = std___format___spec::_M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_wchar_t_____wchar_t_ ( LvalueRef::bind(&raw const ( * spec ) ) , LvalueRef ::bind ( context ) , ) ;
        if ((width)
            > (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
                LvalueRef::bind(&raw const text),
            )))
        {
            ({
                let _n: usize  = ( width ) . wrapping_sub ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind(&raw const text ) , ) ) ;
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_86 ( LvalueRef::bind(&raw mut text ) , prefix , _n , ( ( '0' as libc::c_char ) as i32 ) , )
            });
        }
    }
    return ({
        let _text: std_basic_string_view_wchar_t__std_char_traits_wchar_t__  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind(&raw const text ) , ) ;
        let _text_width: usize =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
                LvalueRef::bind(&raw const text),
            );
        let _spec: *const std___format___spec = spec;
        let _align: libc::c_char = if ((*spec).align != 0) {
            (*spec).align
        } else {
            ('>' as libc::c_char)
        };
        let _fill: u32 = if ((*spec).align != 0) {
            (*spec).fill
        } else {
            (32 as u32)
        };
        __write_padded_80(
            _text,
            _text_width,
            LvalueRef::bind(context),
            LvalueRef::bind(_spec),
            _align,
            _fill,
        )
    });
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
        let this = (this.as_ptr() as *mut std___format___string_formatter_char_);
        let context = (context.as_ptr() as *mut std_basic_format_parse_context_char_);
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
        let this = (this.as_ptr() as *const std___format___string_formatter_char_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        return std___format___string_formatter_char_::_M_format_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , text , LvalueRef ::bind ( context ) , ) ;
    }
    unsafe fn _M_format_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = (this.as_ptr() as *const std___format___string_formatter_char_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        let mut width: usize = 0_usize;
        if ((*this)._M_spec.has_width) || ((*this)._M_spec.has_precision) {
            width = __truncate_70(
                LvalueRef::bind(&mut text),
                if (*this)._M_spec.has_precision {
                    std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * this ) . _M_spec ) , LvalueRef ::bind ( context ) , )
                } else {
                    (-1_i32 as usize)
                },
            );
        }
        return ({
            let _spec: *const std___format___spec = &(*this)._M_spec;
            let _align: libc::c_char = if ((*this)._M_spec.align != 0) {
                (*this)._M_spec.align
            } else {
                ('<' as libc::c_char)
            };
            let _fill: u32 = (*this)._M_spec.fill;
            __write_padded_78(
                text,
                width,
                LvalueRef::bind(context),
                LvalueRef::bind(_spec),
                _align,
                _fill,
            )
        });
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___string_formatter_wchar_t_ {
    _M_spec: std___format___spec,
}
impl std___format___string_formatter_wchar_t_ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_wchar_t_>,
    ) -> *const i32 {
        let this = (this.as_ptr() as *mut std___format___string_formatter_wchar_t_);
        let context = (context.as_ptr() as *mut std_basic_format_parse_context_wchar_t_);
        object!(
            parser,
            std___format___spec_parser_wchar_t_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_wchar_t_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_wchar_t_::width(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_wchar_t_::precision(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_wchar_t_::type_(LvalueRef::bind(&raw mut parser), c"s".as_ptr());
        (*this)._M_spec = parser.spec;
        return parser.first;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }    pub unsafe fn format_2_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut text : std_basic_string_view_wchar_t__std_char_traits_wchar_t__ , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = (this.as_ptr() as *const std___format___string_formatter_wchar_t_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        return std___format___string_formatter_wchar_t_::_M_format_3_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(this ) , text , LvalueRef ::bind ( context ) , ) ;
    }    unsafe fn _M_format_3_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut text : std_basic_string_view_wchar_t__std_char_traits_wchar_t__ , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = (this.as_ptr() as *const std___format___string_formatter_wchar_t_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        let mut width: usize = 0_usize;
        if ((*this)._M_spec.has_width) || ((*this)._M_spec.has_precision) {
            width = __truncate_71(
                LvalueRef::bind(&mut text),
                if (*this)._M_spec.has_precision {
                    std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_wchar_t_____wchar_t_ ( LvalueRef::bind(&raw const ( * this ) . _M_spec ) , LvalueRef ::bind ( context ) , )
                } else {
                    (-1_i32 as usize)
                },
            );
        }
        return ({
            let _spec: *const std___format___spec = &(*this)._M_spec;
            let _align: libc::c_char = if ((*this)._M_spec.align != 0) {
                (*this)._M_spec.align
            } else {
                ('<' as libc::c_char)
            };
            let _fill: u32 = (*this)._M_spec.fill;
            __write_padded_80(
                text,
                width,
                LvalueRef::bind(context),
                LvalueRef::bind(_spec),
                _align,
                _fill,
            )
        });
    }
}
impl Default for std___format___string_formatter_wchar_t_ {
    fn default() -> Self {
        unsafe {
            std___format___string_formatter_wchar_t_ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
pub unsafe fn __write_digits_51(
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
            return (if ((n) < (10_u32)) {
                (('0' as libc::c_char) as u32).wrapping_add(n)
            } else {
                (((if (*upper) {
                    ('A' as libc::c_char)
                } else {
                    ('a' as libc::c_char)
                }) as u32)
                    .wrapping_add(n))
                .wrapping_sub(10_u32)
            } as libc::c_char);
        }
    );
    'loop_: while ((value) > ((<u64>::MAX) as u128)) {
        (*(*end.prefix_dec())) = digit.call((((value).wrapping_rem((base as u128))) as u32));
        value = (value).wrapping_div((base as u128));
    }
    let mut rest: u64 = (value as u64);
    let mut __do_while = true;
    'loop_: while __do_while || ((rest) != (0_u64)) {
        __do_while = false;
        (*(*end.prefix_dec())) = digit.call((((rest).wrapping_rem((base as u64))) as u32));
        rest = (rest).wrapping_div((base as u64));
    }
    return end;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___integer_formatter_wchar_t___c__ {
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_wchar_t___c__ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_wchar_t_>,
    ) -> *const i32 {
        let this = (this.as_ptr() as *mut std___format___integer_formatter_wchar_t___c__);
        let context = (context.as_ptr() as *mut std_basic_format_parse_context_wchar_t_);
        object!(
            parser,
            std___format___spec_parser_wchar_t_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_wchar_t_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_wchar_t_::sign(LvalueRef::bind(&raw mut parser));
        parser.spec.alternate = std___format___spec_parser_wchar_t_::flag(
            LvalueRef::bind(&raw mut parser),
            ('#' as libc::c_char),
        );
        parser.spec.zero = std___format___spec_parser_wchar_t_::flag(
            LvalueRef::bind(&raw mut parser),
            ('0' as libc::c_char),
        );
        std___format___spec_parser_wchar_t_::width(LvalueRef::bind(&raw mut parser));
        parser.spec.localized = std___format___spec_parser_wchar_t_::flag(
            LvalueRef::bind(&raw mut parser),
            ('L' as libc::c_char),
        );
        std___format___spec_parser_wchar_t_::type_(
            LvalueRef::bind(&raw mut parser),
            (*if ((('c' as libc::c_char) as i32) == (('s' as libc::c_char) as i32)) {
                (c"bBdoxXs".as_ptr().cast::<[libc::c_char; 8]>())
            } else {
                (c"bBcdoxX".as_ptr().cast::<[libc::c_char; 8]>())
            })
            .as_ptr(),
        );
        (*this)._M_spec = parser.spec;
        if (((*this)._M_spec.type_ as i32) == (0)) {
            (*this)._M_spec.type_ = ('c' as libc::c_char);
        }
        if ((('c' as libc::c_char) as i32) != (('d' as libc::c_char) as i32))
            && ((((*this)._M_spec.type_ as i32) == (('c' as libc::c_char) as i32))
                || (((*this)._M_spec.type_ as i32) == (('?' as libc::c_char) as i32)))
            && (((*this)._M_spec.sign != 0)
                || ((*this)._M_spec.alternate)
                || ((*this)._M_spec.zero))
        {
            __throw_format_error_47(
                if ((('c' as libc::c_char) as i32) == (('s' as libc::c_char) as i32)) {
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
    }    pub unsafe fn _M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut text : std_basic_string_view_wchar_t__std_char_traits_wchar_t__ , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = (this.as_ptr() as *const std___format___integer_formatter_wchar_t___c__);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        return ({
            let _text: std_basic_string_view_wchar_t__std_char_traits_wchar_t__ = text;
            let _text_width: usize = std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size(
                LvalueRef::bind(&raw const text),
            );
            let _spec: *const std___format___spec = &(*this)._M_spec;
            let _align: libc::c_char = if ((*this)._M_spec.align != 0) {
                (*this)._M_spec.align
            } else {
                ('<' as libc::c_char)
            };
            let _fill: u32 = (*this)._M_spec.fill;
            __write_padded_80(
                _text,
                _text_width,
                LvalueRef::bind(context),
                LvalueRef::bind(_spec),
                _align,
                _fill,
            )
        });
    }    pub unsafe fn _M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut c : i32 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = (this.as_ptr() as *const std___format___integer_formatter_wchar_t___c__);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        return std___format___integer_formatter_wchar_t___c__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(this ) , { let mut __v: std_basic_string_view_wchar_t__std_char_traits_wchar_t__  = ZeroInitialization::zero_init(); std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_3(&raw mut __v, ( ( & mut c as *mut i32 ) ) .cast_const() , 1_usize ) ;
__v } , LvalueRef ::bind ( context ) , ) ;
    }    pub unsafe fn _M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut negative : bool , mut value : u128 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = (this.as_ptr() as *const std___format___integer_formatter_wchar_t___c__);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        let mut type_: libc::c_char = (*this)._M_spec.type_;
        if ((type_ as i32) == (('c' as libc::c_char) as i32)) {
            let mut limit: u128 = ((<i32>::MAX) as u128);
            if if negative {
                (!(true)) || ((value) > ((limit).wrapping_add(1_u128)))
            } else {
                ((value) > (limit))
            } {
                __throw_format_error_47(
                    c"format error: integer not representable as character".as_ptr(),
                );
            }
            let mut c: i32 = (value as i32);
            return std___format___integer_formatter_wchar_t___c__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(this ) , if negative { - c } else { c } , LvalueRef ::bind ( context ) , ) ;
        }
        let mut buffer: [libc::c_char; 131] = [(0 as libc::c_char); 131];
        let mut end: *mut libc::c_char = buffer
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 131]>()) as isize);
        let mut base: u32 = (if ((type_ as i32) == (('b' as libc::c_char) as i32))
            || ((type_ as i32) == (('B' as libc::c_char) as i32))
        {
            2
        } else {
            if ((type_ as i32) == (('o' as libc::c_char) as i32)) {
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
        } as u32);
        let mut digits: *mut libc::c_char = __write_digits_51(
            end,
            value,
            base,
            ((type_ as i32) == (('X' as libc::c_char) as i32)),
        );
        let mut begin: *mut libc::c_char = digits;
        if ((*this)._M_spec.alternate)
            && ((base) != (10_u32))
            && (!(((base) == (8_u32)) && ((value) == (0_u128))))
        {
            if ((base) != (8_u32)) {
                (*(*begin.prefix_dec())) = type_;
            }
            (*(*begin.prefix_dec())) = ('0' as libc::c_char);
        }
        if negative {
            (*(*begin.prefix_dec())) = ('-' as libc::c_char);
        } else if (((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
            || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32))
        {
            (*(*begin.prefix_dec())) = (*this)._M_spec.sign;
        }
        return ({
            let _number: std_basic_string_view_char__std_char_traits_char__ = {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_3(
                    &raw mut __v,
                    (begin).cast_const(),
                    ((((end as usize).wrapping_sub(begin as usize).cast_signed()
                        / ::std::mem::size_of::<libc::c_char>().cast_signed())
                        as i64) as usize),
                );
                __v
            };
            let _prefix: usize = ((((digits as usize).wrapping_sub(begin as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                as i64) as usize);
            __write_number_53(
                _number,
                _prefix,
                true,
                LvalueRef::bind(context),
                LvalueRef::bind(&(*this)._M_spec),
            )
        });
    }    pub unsafe fn _M_format_value_5_unsigned_int_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : u32 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = (this.as_ptr() as *const std___format___integer_formatter_wchar_t___c__);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        let mut magnitude: u128 = (value as u128);
        let mut negative: bool = ((value) < (0_u32));
        return ({
            let _negative: bool = negative;
            let _value: u128 = if negative {
                (0_u128).wrapping_sub(magnitude)
            } else {
                magnitude
            };
            std___format___integer_formatter_wchar_t___c__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(this ) , _negative , _value , LvalueRef ::bind ( context ) , )
        });
    }
}
impl Default for std___format___integer_formatter_wchar_t___c__ {
    fn default() -> Self {
        unsafe {
            std___format___integer_formatter_wchar_t___c__ {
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
        let this = (this.as_ptr() as *mut std___format___integer_formatter_char___d__);
        let context = (context.as_ptr() as *mut std_basic_format_parse_context_char_);
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::sign(LvalueRef::bind(&raw mut parser));
        parser.spec.alternate = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            ('#' as libc::c_char),
        );
        parser.spec.zero = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            ('0' as libc::c_char),
        );
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        parser.spec.localized = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            ('L' as libc::c_char),
        );
        std___format___spec_parser_char_::type_(
            LvalueRef::bind(&raw mut parser),
            (*if ((('d' as libc::c_char) as i32) == (('s' as libc::c_char) as i32)) {
                (c"bBdoxXs".as_ptr().cast::<[libc::c_char; 8]>())
            } else {
                (c"bBcdoxX".as_ptr().cast::<[libc::c_char; 8]>())
            })
            .as_ptr(),
        );
        (*this)._M_spec = parser.spec;
        if (((*this)._M_spec.type_ as i32) == (0)) {
            (*this)._M_spec.type_ = ('d' as libc::c_char);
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
        let this = (this.as_ptr() as *const std___format___integer_formatter_char___d__);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        return ({
            let _text: std_basic_string_view_char__std_char_traits_char__ = text;
            let _text_width: usize = std_basic_string_view_char__std_char_traits_char__::size(
                LvalueRef::bind(&raw const text),
            );
            let _spec: *const std___format___spec = &(*this)._M_spec;
            let _align: libc::c_char = if ((*this)._M_spec.align != 0) {
                (*this)._M_spec.align
            } else {
                ('<' as libc::c_char)
            };
            let _fill: u32 = (*this)._M_spec.fill;
            __write_padded_78(
                _text,
                _text_width,
                LvalueRef::bind(context),
                LvalueRef::bind(_spec),
                _align,
                _fill,
            )
        });
    }
    pub unsafe fn _M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = (this.as_ptr() as *const std___format___integer_formatter_char___d__);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        return std___format___integer_formatter_char___d__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, ( ( & mut c as *mut libc::c_char ) ) .cast_const() , 1_usize ) ;
__v } , LvalueRef ::bind ( context ) , ) ;
    }
    pub unsafe fn _M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut negative: bool,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = (this.as_ptr() as *const std___format___integer_formatter_char___d__);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        let mut type_: libc::c_char = (*this)._M_spec.type_;
        if ((type_ as i32) == (('c' as libc::c_char) as i32)) {
            let mut limit: u128 = ((<libc::c_char>::MAX) as u128);
            if if negative {
                (!(true)) || ((value) > ((limit).wrapping_add(1_u128)))
            } else {
                ((value) > (limit))
            } {
                __throw_format_error_47(
                    c"format error: integer not representable as character".as_ptr(),
                );
            }
            let mut c: libc::c_char = (value as libc::c_char);
            return std___format___integer_formatter_char___d__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , if negative { ( - ( c as i32 ) as libc::c_char ) } else { c } , LvalueRef ::bind ( context ) , ) ;
        }
        let mut buffer: [libc::c_char; 131] = [(0 as libc::c_char); 131];
        let mut end: *mut libc::c_char = buffer
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 131]>()) as isize);
        let mut base: u32 = (if ((type_ as i32) == (('b' as libc::c_char) as i32))
            || ((type_ as i32) == (('B' as libc::c_char) as i32))
        {
            2
        } else {
            if ((type_ as i32) == (('o' as libc::c_char) as i32)) {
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
        } as u32);
        let mut digits: *mut libc::c_char = __write_digits_51(
            end,
            value,
            base,
            ((type_ as i32) == (('X' as libc::c_char) as i32)),
        );
        let mut begin: *mut libc::c_char = digits;
        if ((*this)._M_spec.alternate)
            && ((base) != (10_u32))
            && (!(((base) == (8_u32)) && ((value) == (0_u128))))
        {
            if ((base) != (8_u32)) {
                (*(*begin.prefix_dec())) = type_;
            }
            (*(*begin.prefix_dec())) = ('0' as libc::c_char);
        }
        if negative {
            (*(*begin.prefix_dec())) = ('-' as libc::c_char);
        } else if (((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
            || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32))
        {
            (*(*begin.prefix_dec())) = (*this)._M_spec.sign;
        }
        return ({
            let _number: std_basic_string_view_char__std_char_traits_char__ = {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_3(
                    &raw mut __v,
                    (begin).cast_const(),
                    ((((end as usize).wrapping_sub(begin as usize).cast_signed()
                        / ::std::mem::size_of::<libc::c_char>().cast_signed())
                        as i64) as usize),
                );
                __v
            };
            let _prefix: usize = ((((digits as usize).wrapping_sub(begin as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                as i64) as usize);
            __write_number_52(
                _number,
                _prefix,
                true,
                LvalueRef::bind(context),
                LvalueRef::bind(&(*this)._M_spec),
            )
        });
    }
    pub unsafe fn _M_format_value_5___int128_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: i128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = (this.as_ptr() as *const std___format___integer_formatter_char___d__);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        let mut magnitude: u128 = (value as u128);
        let mut negative: bool = ((value) < (0_i128));
        return ({
            let _negative: bool = negative;
            let _value: u128 = if negative {
                (0_u128).wrapping_sub(magnitude)
            } else {
                magnitude
            };
            std___format___integer_formatter_char___d__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , _negative , _value , LvalueRef ::bind ( context ) , )
        });
    }
    pub unsafe fn _M_format_value_5_unsigned___int128_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = (this.as_ptr() as *const std___format___integer_formatter_char___d__);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        let mut magnitude: u128 = (value as u128);
        let mut negative: bool = ((value) < (0_u128));
        return ({
            let _negative: bool = negative;
            let _value: u128 = if negative {
                (0_u128).wrapping_sub(magnitude)
            } else {
                magnitude
            };
            std___format___integer_formatter_char___d__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , _negative , _value , LvalueRef ::bind ( context ) , )
        });
    }
    pub unsafe fn _M_format_value_5_int_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: i32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = (this.as_ptr() as *const std___format___integer_formatter_char___d__);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        let mut magnitude: u128 = (value as u128);
        let mut negative: bool = ((value) < (0));
        return ({
            let _negative: bool = negative;
            let _value: u128 = if negative {
                (0_u128).wrapping_sub(magnitude)
            } else {
                magnitude
            };
            std___format___integer_formatter_char___d__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , _negative , _value , LvalueRef ::bind ( context ) , )
        });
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
pub struct std___format___integer_formatter_char___s__ {
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_char___s__ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> *const libc::c_char {
        let this = (this.as_ptr() as *mut std___format___integer_formatter_char___s__);
        let context = (context.as_ptr() as *mut std_basic_format_parse_context_char_);
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::sign(LvalueRef::bind(&raw mut parser));
        parser.spec.alternate = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            ('#' as libc::c_char),
        );
        parser.spec.zero = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            ('0' as libc::c_char),
        );
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        parser.spec.localized = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            ('L' as libc::c_char),
        );
        std___format___spec_parser_char_::type_(
            LvalueRef::bind(&raw mut parser),
            (*if ((('s' as libc::c_char) as i32) == (('s' as libc::c_char) as i32)) {
                (c"bBdoxXs".as_ptr().cast::<[libc::c_char; 8]>())
            } else {
                (c"bBcdoxX".as_ptr().cast::<[libc::c_char; 8]>())
            })
            .as_ptr(),
        );
        (*this)._M_spec = parser.spec;
        if (((*this)._M_spec.type_ as i32) == (0)) {
            (*this)._M_spec.type_ = ('s' as libc::c_char);
        }
        if ((('s' as libc::c_char) as i32) != (('d' as libc::c_char) as i32))
            && ((((*this)._M_spec.type_ as i32) == (('s' as libc::c_char) as i32))
                || (((*this)._M_spec.type_ as i32) == (('?' as libc::c_char) as i32)))
            && (((*this)._M_spec.sign != 0)
                || ((*this)._M_spec.alternate)
                || ((*this)._M_spec.zero))
        {
            __throw_format_error_47(
                if ((('s' as libc::c_char) as i32) == (('s' as libc::c_char) as i32)) {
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
        let this = (this.as_ptr() as *const std___format___integer_formatter_char___s__);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        return ({
            let _text: std_basic_string_view_char__std_char_traits_char__ = text;
            let _text_width: usize = std_basic_string_view_char__std_char_traits_char__::size(
                LvalueRef::bind(&raw const text),
            );
            let _spec: *const std___format___spec = &(*this)._M_spec;
            let _align: libc::c_char = if ((*this)._M_spec.align != 0) {
                (*this)._M_spec.align
            } else {
                ('<' as libc::c_char)
            };
            let _fill: u32 = (*this)._M_spec.fill;
            __write_padded_78(
                _text,
                _text_width,
                LvalueRef::bind(context),
                LvalueRef::bind(_spec),
                _align,
                _fill,
            )
        });
    }
    pub unsafe fn _M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = (this.as_ptr() as *const std___format___integer_formatter_char___s__);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        return std___format___integer_formatter_char___s__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, ( ( & mut c as *mut libc::c_char ) ) .cast_const() , 1_usize ) ;
__v } , LvalueRef ::bind ( context ) , ) ;
    }
    pub unsafe fn _M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut negative: bool,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = (this.as_ptr() as *const std___format___integer_formatter_char___s__);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        let mut type_: libc::c_char = (*this)._M_spec.type_;
        if ((type_ as i32) == (('c' as libc::c_char) as i32)) {
            let mut limit: u128 = ((<libc::c_char>::MAX) as u128);
            if if negative {
                (!(true)) || ((value) > ((limit).wrapping_add(1_u128)))
            } else {
                ((value) > (limit))
            } {
                __throw_format_error_47(
                    c"format error: integer not representable as character".as_ptr(),
                );
            }
            let mut c: libc::c_char = (value as libc::c_char);
            return std___format___integer_formatter_char___s__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , if negative { ( - ( c as i32 ) as libc::c_char ) } else { c } , LvalueRef ::bind ( context ) , ) ;
        }
        let mut buffer: [libc::c_char; 131] = [(0 as libc::c_char); 131];
        let mut end: *mut libc::c_char = buffer
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 131]>()) as isize);
        let mut base: u32 = (if ((type_ as i32) == (('b' as libc::c_char) as i32))
            || ((type_ as i32) == (('B' as libc::c_char) as i32))
        {
            2
        } else {
            if ((type_ as i32) == (('o' as libc::c_char) as i32)) {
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
        } as u32);
        let mut digits: *mut libc::c_char = __write_digits_51(
            end,
            value,
            base,
            ((type_ as i32) == (('X' as libc::c_char) as i32)),
        );
        let mut begin: *mut libc::c_char = digits;
        if ((*this)._M_spec.alternate)
            && ((base) != (10_u32))
            && (!(((base) == (8_u32)) && ((value) == (0_u128))))
        {
            if ((base) != (8_u32)) {
                (*(*begin.prefix_dec())) = type_;
            }
            (*(*begin.prefix_dec())) = ('0' as libc::c_char);
        }
        if negative {
            (*(*begin.prefix_dec())) = ('-' as libc::c_char);
        } else if (((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
            || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32))
        {
            (*(*begin.prefix_dec())) = (*this)._M_spec.sign;
        }
        return ({
            let _number: std_basic_string_view_char__std_char_traits_char__ = {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_3(
                    &raw mut __v,
                    (begin).cast_const(),
                    ((((end as usize).wrapping_sub(begin as usize).cast_signed()
                        / ::std::mem::size_of::<libc::c_char>().cast_signed())
                        as i64) as usize),
                );
                __v
            };
            let _prefix: usize = ((((digits as usize).wrapping_sub(begin as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                as i64) as usize);
            __write_number_52(
                _number,
                _prefix,
                true,
                LvalueRef::bind(context),
                LvalueRef::bind(&(*this)._M_spec),
            )
        });
    }
    pub unsafe fn _M_format_value_5_unsigned_int_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = (this.as_ptr() as *const std___format___integer_formatter_char___s__);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        let mut magnitude: u128 = (value as u128);
        let mut negative: bool = ((value) < (0_u32));
        return ({
            let _negative: bool = negative;
            let _value: u128 = if negative {
                (0_u128).wrapping_sub(magnitude)
            } else {
                magnitude
            };
            std___format___integer_formatter_char___s__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , _negative , _value , LvalueRef ::bind ( context ) , )
        });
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
        let this = (this.as_ptr() as *mut std___format___integer_formatter_char___c__);
        let context = (context.as_ptr() as *mut std_basic_format_parse_context_char_);
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::sign(LvalueRef::bind(&raw mut parser));
        parser.spec.alternate = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            ('#' as libc::c_char),
        );
        parser.spec.zero = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            ('0' as libc::c_char),
        );
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        parser.spec.localized = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            ('L' as libc::c_char),
        );
        std___format___spec_parser_char_::type_(
            LvalueRef::bind(&raw mut parser),
            (*if ((('c' as libc::c_char) as i32) == (('s' as libc::c_char) as i32)) {
                (c"bBdoxXs".as_ptr().cast::<[libc::c_char; 8]>())
            } else {
                (c"bBcdoxX".as_ptr().cast::<[libc::c_char; 8]>())
            })
            .as_ptr(),
        );
        (*this)._M_spec = parser.spec;
        if (((*this)._M_spec.type_ as i32) == (0)) {
            (*this)._M_spec.type_ = ('c' as libc::c_char);
        }
        if ((('c' as libc::c_char) as i32) != (('d' as libc::c_char) as i32))
            && ((((*this)._M_spec.type_ as i32) == (('c' as libc::c_char) as i32))
                || (((*this)._M_spec.type_ as i32) == (('?' as libc::c_char) as i32)))
            && (((*this)._M_spec.sign != 0)
                || ((*this)._M_spec.alternate)
                || ((*this)._M_spec.zero))
        {
            __throw_format_error_47(
                if ((('c' as libc::c_char) as i32) == (('s' as libc::c_char) as i32)) {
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
        let this = (this.as_ptr() as *const std___format___integer_formatter_char___c__);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        return ({
            let _text: std_basic_string_view_char__std_char_traits_char__ = text;
            let _text_width: usize = std_basic_string_view_char__std_char_traits_char__::size(
                LvalueRef::bind(&raw const text),
            );
            let _spec: *const std___format___spec = &(*this)._M_spec;
            let _align: libc::c_char = if ((*this)._M_spec.align != 0) {
                (*this)._M_spec.align
            } else {
                ('<' as libc::c_char)
            };
            let _fill: u32 = (*this)._M_spec.fill;
            __write_padded_78(
                _text,
                _text_width,
                LvalueRef::bind(context),
                LvalueRef::bind(_spec),
                _align,
                _fill,
            )
        });
    }
    pub unsafe fn _M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = (this.as_ptr() as *const std___format___integer_formatter_char___c__);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        return std___format___integer_formatter_char___c__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, ( ( & mut c as *mut libc::c_char ) ) .cast_const() , 1_usize ) ;
__v } , LvalueRef ::bind ( context ) , ) ;
    }
    pub unsafe fn _M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut negative: bool,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = (this.as_ptr() as *const std___format___integer_formatter_char___c__);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        let mut type_: libc::c_char = (*this)._M_spec.type_;
        if ((type_ as i32) == (('c' as libc::c_char) as i32)) {
            let mut limit: u128 = ((<libc::c_char>::MAX) as u128);
            if if negative {
                (!(true)) || ((value) > ((limit).wrapping_add(1_u128)))
            } else {
                ((value) > (limit))
            } {
                __throw_format_error_47(
                    c"format error: integer not representable as character".as_ptr(),
                );
            }
            let mut c: libc::c_char = (value as libc::c_char);
            return std___format___integer_formatter_char___c__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , if negative { ( - ( c as i32 ) as libc::c_char ) } else { c } , LvalueRef ::bind ( context ) , ) ;
        }
        let mut buffer: [libc::c_char; 131] = [(0 as libc::c_char); 131];
        let mut end: *mut libc::c_char = buffer
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 131]>()) as isize);
        let mut base: u32 = (if ((type_ as i32) == (('b' as libc::c_char) as i32))
            || ((type_ as i32) == (('B' as libc::c_char) as i32))
        {
            2
        } else {
            if ((type_ as i32) == (('o' as libc::c_char) as i32)) {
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
        } as u32);
        let mut digits: *mut libc::c_char = __write_digits_51(
            end,
            value,
            base,
            ((type_ as i32) == (('X' as libc::c_char) as i32)),
        );
        let mut begin: *mut libc::c_char = digits;
        if ((*this)._M_spec.alternate)
            && ((base) != (10_u32))
            && (!(((base) == (8_u32)) && ((value) == (0_u128))))
        {
            if ((base) != (8_u32)) {
                (*(*begin.prefix_dec())) = type_;
            }
            (*(*begin.prefix_dec())) = ('0' as libc::c_char);
        }
        if negative {
            (*(*begin.prefix_dec())) = ('-' as libc::c_char);
        } else if (((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
            || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32))
        {
            (*(*begin.prefix_dec())) = (*this)._M_spec.sign;
        }
        return ({
            let _number: std_basic_string_view_char__std_char_traits_char__ = {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_3(
                    &raw mut __v,
                    (begin).cast_const(),
                    ((((end as usize).wrapping_sub(begin as usize).cast_signed()
                        / ::std::mem::size_of::<libc::c_char>().cast_signed())
                        as i64) as usize),
                );
                __v
            };
            let _prefix: usize = ((((digits as usize).wrapping_sub(begin as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                as i64) as usize);
            __write_number_52(
                _number,
                _prefix,
                true,
                LvalueRef::bind(context),
                LvalueRef::bind(&(*this)._M_spec),
            )
        });
    }
    pub unsafe fn _M_format_value_5_unsigned_char_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u8,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = (this.as_ptr() as *const std___format___integer_formatter_char___c__);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        let mut magnitude: u128 = (value as u128);
        let mut negative: bool = ((value as i32) < (0));
        return ({
            let _negative: bool = negative;
            let _value: u128 = if negative {
                (0_u128).wrapping_sub(magnitude)
            } else {
                magnitude
            };
            std___format___integer_formatter_char___c__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , _negative , _value , LvalueRef ::bind ( context ) , )
        });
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
pub struct std___format___integer_formatter_wchar_t___s__ {
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_wchar_t___s__ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_wchar_t_>,
    ) -> *const i32 {
        let this = (this.as_ptr() as *mut std___format___integer_formatter_wchar_t___s__);
        let context = (context.as_ptr() as *mut std_basic_format_parse_context_wchar_t_);
        object!(
            parser,
            std___format___spec_parser_wchar_t_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_wchar_t_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_wchar_t_::sign(LvalueRef::bind(&raw mut parser));
        parser.spec.alternate = std___format___spec_parser_wchar_t_::flag(
            LvalueRef::bind(&raw mut parser),
            ('#' as libc::c_char),
        );
        parser.spec.zero = std___format___spec_parser_wchar_t_::flag(
            LvalueRef::bind(&raw mut parser),
            ('0' as libc::c_char),
        );
        std___format___spec_parser_wchar_t_::width(LvalueRef::bind(&raw mut parser));
        parser.spec.localized = std___format___spec_parser_wchar_t_::flag(
            LvalueRef::bind(&raw mut parser),
            ('L' as libc::c_char),
        );
        std___format___spec_parser_wchar_t_::type_(
            LvalueRef::bind(&raw mut parser),
            (*if ((('s' as libc::c_char) as i32) == (('s' as libc::c_char) as i32)) {
                (c"bBdoxXs".as_ptr().cast::<[libc::c_char; 8]>())
            } else {
                (c"bBcdoxX".as_ptr().cast::<[libc::c_char; 8]>())
            })
            .as_ptr(),
        );
        (*this)._M_spec = parser.spec;
        if (((*this)._M_spec.type_ as i32) == (0)) {
            (*this)._M_spec.type_ = ('s' as libc::c_char);
        }
        if ((('s' as libc::c_char) as i32) != (('d' as libc::c_char) as i32))
            && ((((*this)._M_spec.type_ as i32) == (('s' as libc::c_char) as i32))
                || (((*this)._M_spec.type_ as i32) == (('?' as libc::c_char) as i32)))
            && (((*this)._M_spec.sign != 0)
                || ((*this)._M_spec.alternate)
                || ((*this)._M_spec.zero))
        {
            __throw_format_error_47(
                if ((('s' as libc::c_char) as i32) == (('s' as libc::c_char) as i32)) {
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
    }    pub unsafe fn _M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut text : std_basic_string_view_wchar_t__std_char_traits_wchar_t__ , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = (this.as_ptr() as *const std___format___integer_formatter_wchar_t___s__);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        return ({
            let _text: std_basic_string_view_wchar_t__std_char_traits_wchar_t__ = text;
            let _text_width: usize = std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size(
                LvalueRef::bind(&raw const text),
            );
            let _spec: *const std___format___spec = &(*this)._M_spec;
            let _align: libc::c_char = if ((*this)._M_spec.align != 0) {
                (*this)._M_spec.align
            } else {
                ('<' as libc::c_char)
            };
            let _fill: u32 = (*this)._M_spec.fill;
            __write_padded_80(
                _text,
                _text_width,
                LvalueRef::bind(context),
                LvalueRef::bind(_spec),
                _align,
                _fill,
            )
        });
    }    pub unsafe fn _M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut c : i32 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = (this.as_ptr() as *const std___format___integer_formatter_wchar_t___s__);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        return std___format___integer_formatter_wchar_t___s__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(this ) , { let mut __v: std_basic_string_view_wchar_t__std_char_traits_wchar_t__  = ZeroInitialization::zero_init(); std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_3(&raw mut __v, ( ( & mut c as *mut i32 ) ) .cast_const() , 1_usize ) ;
__v } , LvalueRef ::bind ( context ) , ) ;
    }    pub unsafe fn _M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut negative : bool , mut value : u128 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = (this.as_ptr() as *const std___format___integer_formatter_wchar_t___s__);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        let mut type_: libc::c_char = (*this)._M_spec.type_;
        if ((type_ as i32) == (('c' as libc::c_char) as i32)) {
            let mut limit: u128 = ((<i32>::MAX) as u128);
            if if negative {
                (!(true)) || ((value) > ((limit).wrapping_add(1_u128)))
            } else {
                ((value) > (limit))
            } {
                __throw_format_error_47(
                    c"format error: integer not representable as character".as_ptr(),
                );
            }
            let mut c: i32 = (value as i32);
            return std___format___integer_formatter_wchar_t___s__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(this ) , if negative { - c } else { c } , LvalueRef ::bind ( context ) , ) ;
        }
        let mut buffer: [libc::c_char; 131] = [(0 as libc::c_char); 131];
        let mut end: *mut libc::c_char = buffer
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 131]>()) as isize);
        let mut base: u32 = (if ((type_ as i32) == (('b' as libc::c_char) as i32))
            || ((type_ as i32) == (('B' as libc::c_char) as i32))
        {
            2
        } else {
            if ((type_ as i32) == (('o' as libc::c_char) as i32)) {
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
        } as u32);
        let mut digits: *mut libc::c_char = __write_digits_51(
            end,
            value,
            base,
            ((type_ as i32) == (('X' as libc::c_char) as i32)),
        );
        let mut begin: *mut libc::c_char = digits;
        if ((*this)._M_spec.alternate)
            && ((base) != (10_u32))
            && (!(((base) == (8_u32)) && ((value) == (0_u128))))
        {
            if ((base) != (8_u32)) {
                (*(*begin.prefix_dec())) = type_;
            }
            (*(*begin.prefix_dec())) = ('0' as libc::c_char);
        }
        if negative {
            (*(*begin.prefix_dec())) = ('-' as libc::c_char);
        } else if (((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
            || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32))
        {
            (*(*begin.prefix_dec())) = (*this)._M_spec.sign;
        }
        return ({
            let _number: std_basic_string_view_char__std_char_traits_char__ = {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_3(
                    &raw mut __v,
                    (begin).cast_const(),
                    ((((end as usize).wrapping_sub(begin as usize).cast_signed()
                        / ::std::mem::size_of::<libc::c_char>().cast_signed())
                        as i64) as usize),
                );
                __v
            };
            let _prefix: usize = ((((digits as usize).wrapping_sub(begin as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                as i64) as usize);
            __write_number_53(
                _number,
                _prefix,
                true,
                LvalueRef::bind(context),
                LvalueRef::bind(&(*this)._M_spec),
            )
        });
    }    pub unsafe fn _M_format_value_5_unsigned_int_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : u32 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = (this.as_ptr() as *const std___format___integer_formatter_wchar_t___s__);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        let mut magnitude: u128 = (value as u128);
        let mut negative: bool = ((value) < (0_u32));
        return ({
            let _negative: bool = negative;
            let _value: u128 = if negative {
                (0_u128).wrapping_sub(magnitude)
            } else {
                magnitude
            };
            std___format___integer_formatter_wchar_t___s__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(this ) , _negative , _value , LvalueRef ::bind ( context ) , )
        });
    }
}
impl Default for std___format___integer_formatter_wchar_t___s__ {
    fn default() -> Self {
        unsafe {
            std___format___integer_formatter_wchar_t___s__ {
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
pub struct std___format___integer_formatter_wchar_t___d__ {
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_wchar_t___d__ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_wchar_t_>,
    ) -> *const i32 {
        let this = (this.as_ptr() as *mut std___format___integer_formatter_wchar_t___d__);
        let context = (context.as_ptr() as *mut std_basic_format_parse_context_wchar_t_);
        object!(
            parser,
            std___format___spec_parser_wchar_t_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_wchar_t_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_wchar_t_::sign(LvalueRef::bind(&raw mut parser));
        parser.spec.alternate = std___format___spec_parser_wchar_t_::flag(
            LvalueRef::bind(&raw mut parser),
            ('#' as libc::c_char),
        );
        parser.spec.zero = std___format___spec_parser_wchar_t_::flag(
            LvalueRef::bind(&raw mut parser),
            ('0' as libc::c_char),
        );
        std___format___spec_parser_wchar_t_::width(LvalueRef::bind(&raw mut parser));
        parser.spec.localized = std___format___spec_parser_wchar_t_::flag(
            LvalueRef::bind(&raw mut parser),
            ('L' as libc::c_char),
        );
        std___format___spec_parser_wchar_t_::type_(
            LvalueRef::bind(&raw mut parser),
            (*if ((('d' as libc::c_char) as i32) == (('s' as libc::c_char) as i32)) {
                (c"bBdoxXs".as_ptr().cast::<[libc::c_char; 8]>())
            } else {
                (c"bBcdoxX".as_ptr().cast::<[libc::c_char; 8]>())
            })
            .as_ptr(),
        );
        (*this)._M_spec = parser.spec;
        if (((*this)._M_spec.type_ as i32) == (0)) {
            (*this)._M_spec.type_ = ('d' as libc::c_char);
        }
        {}
        return parser.first;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }    pub unsafe fn _M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut text : std_basic_string_view_wchar_t__std_char_traits_wchar_t__ , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = (this.as_ptr() as *const std___format___integer_formatter_wchar_t___d__);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        return ({
            let _text: std_basic_string_view_wchar_t__std_char_traits_wchar_t__ = text;
            let _text_width: usize = std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size(
                LvalueRef::bind(&raw const text),
            );
            let _spec: *const std___format___spec = &(*this)._M_spec;
            let _align: libc::c_char = if ((*this)._M_spec.align != 0) {
                (*this)._M_spec.align
            } else {
                ('<' as libc::c_char)
            };
            let _fill: u32 = (*this)._M_spec.fill;
            __write_padded_80(
                _text,
                _text_width,
                LvalueRef::bind(context),
                LvalueRef::bind(_spec),
                _align,
                _fill,
            )
        });
    }    pub unsafe fn _M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut c : i32 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = (this.as_ptr() as *const std___format___integer_formatter_wchar_t___d__);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        return std___format___integer_formatter_wchar_t___d__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(this ) , { let mut __v: std_basic_string_view_wchar_t__std_char_traits_wchar_t__  = ZeroInitialization::zero_init(); std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_3(&raw mut __v, ( ( & mut c as *mut i32 ) ) .cast_const() , 1_usize ) ;
__v } , LvalueRef ::bind ( context ) , ) ;
    }    pub unsafe fn _M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut negative : bool , mut value : u128 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = (this.as_ptr() as *const std___format___integer_formatter_wchar_t___d__);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        let mut type_: libc::c_char = (*this)._M_spec.type_;
        if ((type_ as i32) == (('c' as libc::c_char) as i32)) {
            let mut limit: u128 = ((<i32>::MAX) as u128);
            if if negative {
                (!(true)) || ((value) > ((limit).wrapping_add(1_u128)))
            } else {
                ((value) > (limit))
            } {
                __throw_format_error_47(
                    c"format error: integer not representable as character".as_ptr(),
                );
            }
            let mut c: i32 = (value as i32);
            return std___format___integer_formatter_wchar_t___d__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(this ) , if negative { - c } else { c } , LvalueRef ::bind ( context ) , ) ;
        }
        let mut buffer: [libc::c_char; 131] = [(0 as libc::c_char); 131];
        let mut end: *mut libc::c_char = buffer
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 131]>()) as isize);
        let mut base: u32 = (if ((type_ as i32) == (('b' as libc::c_char) as i32))
            || ((type_ as i32) == (('B' as libc::c_char) as i32))
        {
            2
        } else {
            if ((type_ as i32) == (('o' as libc::c_char) as i32)) {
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
        } as u32);
        let mut digits: *mut libc::c_char = __write_digits_51(
            end,
            value,
            base,
            ((type_ as i32) == (('X' as libc::c_char) as i32)),
        );
        let mut begin: *mut libc::c_char = digits;
        if ((*this)._M_spec.alternate)
            && ((base) != (10_u32))
            && (!(((base) == (8_u32)) && ((value) == (0_u128))))
        {
            if ((base) != (8_u32)) {
                (*(*begin.prefix_dec())) = type_;
            }
            (*(*begin.prefix_dec())) = ('0' as libc::c_char);
        }
        if negative {
            (*(*begin.prefix_dec())) = ('-' as libc::c_char);
        } else if (((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
            || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32))
        {
            (*(*begin.prefix_dec())) = (*this)._M_spec.sign;
        }
        return ({
            let _number: std_basic_string_view_char__std_char_traits_char__ = {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_3(
                    &raw mut __v,
                    (begin).cast_const(),
                    ((((end as usize).wrapping_sub(begin as usize).cast_signed()
                        / ::std::mem::size_of::<libc::c_char>().cast_signed())
                        as i64) as usize),
                );
                __v
            };
            let _prefix: usize = ((((digits as usize).wrapping_sub(begin as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                as i64) as usize);
            __write_number_53(
                _number,
                _prefix,
                true,
                LvalueRef::bind(context),
                LvalueRef::bind(&(*this)._M_spec),
            )
        });
    }    pub unsafe fn _M_format_value_5___int128_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : i128 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = (this.as_ptr() as *const std___format___integer_formatter_wchar_t___d__);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        let mut magnitude: u128 = (value as u128);
        let mut negative: bool = ((value) < (0_i128));
        return ({
            let _negative: bool = negative;
            let _value: u128 = if negative {
                (0_u128).wrapping_sub(magnitude)
            } else {
                magnitude
            };
            std___format___integer_formatter_wchar_t___d__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(this ) , _negative , _value , LvalueRef ::bind ( context ) , )
        });
    }    pub unsafe fn _M_format_value_5_unsigned___int128_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : u128 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = (this.as_ptr() as *const std___format___integer_formatter_wchar_t___d__);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        let mut magnitude: u128 = (value as u128);
        let mut negative: bool = ((value) < (0_u128));
        return ({
            let _negative: bool = negative;
            let _value: u128 = if negative {
                (0_u128).wrapping_sub(magnitude)
            } else {
                magnitude
            };
            std___format___integer_formatter_wchar_t___d__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(this ) , _negative , _value , LvalueRef ::bind ( context ) , )
        });
    }
}
impl Default for std___format___integer_formatter_wchar_t___d__ {
    fn default() -> Self {
        unsafe {
            std___format___integer_formatter_wchar_t___d__ {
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
        let this = (this.as_ptr() as *mut std___format___float_formatter_char_);
        let context = (context.as_ptr() as *mut std_basic_format_parse_context_char_);
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::sign(LvalueRef::bind(&raw mut parser));
        parser.spec.alternate = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            ('#' as libc::c_char),
        );
        parser.spec.zero = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            ('0' as libc::c_char),
        );
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::precision(LvalueRef::bind(&raw mut parser));
        parser.spec.localized = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            ('L' as libc::c_char),
        );
        std___format___spec_parser_char_::type_(
            LvalueRef::bind(&raw mut parser),
            c"aAeEfFgG".as_ptr(),
        );
        (*this)._M_spec = parser.spec;
        return parser.first;
    }
    unsafe fn _M_type(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = (this.as_ptr() as *const std___format___float_formatter_char_);
        return if (((*this)._M_spec.type_ as i32) >= (('A' as libc::c_char) as i32))
            && (((*this)._M_spec.type_ as i32) <= (('G' as libc::c_char) as i32))
        {
            (((((*this)._M_spec.type_ as i32) - (('A' as libc::c_char) as i32))
                + (('a' as libc::c_char) as i32)) as libc::c_char)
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
        let this = (this.as_ptr() as *const std___format___float_formatter_char_);
        let text = (text.as_ptr() as *mut Vec<libc::c_char>);
        let mut exponent: usize = {
            let mut __tmp_36 = {
                if ((std___format___float_formatter_char_::_M_type(LvalueRef::bind(this)) as i32)
                    == (('a' as libc::c_char) as i32))
                {
                    ('p' as libc::c_char)
                } else {
                    ('e' as libc::c_char)
                }
            };
            (*text).find_chars(&[(__tmp_36)], (0_usize))
        };
        if ((exponent) == (usize::MAX)) {
            exponent = {
                let mut __tmp_37 = {
                    if ((std___format___float_formatter_char_::_M_type(LvalueRef::bind(this))
                        as i32)
                        == (('a' as libc::c_char) as i32))
                    {
                        ('P' as libc::c_char)
                    } else {
                        ('E' as libc::c_char)
                    }
                };
                (*text).find_chars(&[(__tmp_37)], (0_usize))
            };
        }
        if ((exponent) == (usize::MAX)) {
            exponent = ((*text).len() - 1);
        }
        let mut digits: usize = 0_usize;
        let mut significant: bool = false;
        let mut point: bool = false;
        {
            let mut i: usize = prefix;
            'loop_: while ((i) < (exponent)) {
                'for_body: {
                    if (((&mut (*text))[(i)] as i32) == (('.' as libc::c_char) as i32)) {
                        point = true;
                    } else {
                        significant = (significant)
                            || (((&mut (*text))[(i)] as i32) != (('0' as libc::c_char) as i32));
                        digits = (digits).wrapping_add((significant as usize));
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
                (added).push(('.' as libc::c_char));
                (added).push(0)
            };
        }
        if ((std___format___float_formatter_char_::_M_type(LvalueRef::bind(this)) as i32)
            == (('g' as libc::c_char) as i32))
        {
            'loop_: while ((digits) < (precision)) {
                'for_body: {
                    {
                        (added).pop();
                        (added).push(('0' as libc::c_char));
                        (added).push(0)
                    };
                }
                digits.prefix_inc();
            }
        }
        throwing_basic_string_insert_82(LvalueRef::bind(text), exponent, LvalueRef::bind(&added));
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
        let this = (this.as_ptr() as *const std___format___float_formatter_char_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        let mut precision: usize = if (*this)._M_spec.has_precision {
            std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * this ) . _M_spec ) , LvalueRef ::bind ( context ) , )
        } else {
            6_usize
        };
        object!(text, (Vec<libc::c_char>), |text| {
            std___format___float_formatter_char_::_M_convert_4_float(
                LvalueRef::bind(this),
                text,
                value,
                (precision as i32),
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
                        (*c) = (((((*c) as i32) - (('a' as libc::c_char) as i32))
                            + (('A' as libc::c_char) as i32))
                            as libc::c_char);
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && ((((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
                || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32)))
        {
            {
                temporary!(__tmp_38: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    let mut __v: RandomAccessIterator<libc::c_char> =
                        ZeroInitialization::zero_init();
                    ({
                        let _self_: *mut Vec<libc::c_char> = &mut text;
                        temporary!(
                            __tmp_38,
                            Constructor::construct(
                                (&raw mut __tmp_38),
                                ((&mut (RandomAccessIterator::Vec((text).as_mut_ptr())))
                                    .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_83(
                            &raw mut __v,
                            LvalueRef::bind(_self_),
                            ParameterObject::bind(&mut __tmp_38),
                            (*this)._M_spec.sign,
                        )
                    });
                }
            };
        }
        let mut prefix: usize = (((!((text).len() <= 1))
            && (((text[(0_usize)] as i32) == (('-' as libc::c_char) as i32))
                || ((text[(0_usize)] as i32) == (('+' as libc::c_char) as i32))
                || ((text[(0_usize)] as i32) == ((' ' as libc::c_char) as i32))))
            as usize);
        if ((*this)._M_spec.alternate) && ((value).is_finite()) {
            std___format___float_formatter_char_::_M_complete(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut text),
                prefix,
                precision,
            );
        }
        return __write_number_52(
            basic_string_convert_50(LvalueRef::bind(&text)),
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
        let this = (this.as_ptr() as *const std___format___float_formatter_char_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        let mut precision: usize = if (*this)._M_spec.has_precision {
            std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * this ) . _M_spec ) , LvalueRef ::bind ( context ) , )
        } else {
            6_usize
        };
        object!(text, (Vec<libc::c_char>), |text| {
            std___format___float_formatter_char_::_M_convert_4_double(
                LvalueRef::bind(this),
                text,
                value,
                (precision as i32),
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
                        (*c) = (((((*c) as i32) - (('a' as libc::c_char) as i32))
                            + (('A' as libc::c_char) as i32))
                            as libc::c_char);
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && ((((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
                || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32)))
        {
            {
                temporary!(__tmp_39: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    let mut __v: RandomAccessIterator<libc::c_char> =
                        ZeroInitialization::zero_init();
                    ({
                        let _self_: *mut Vec<libc::c_char> = &mut text;
                        temporary!(
                            __tmp_39,
                            Constructor::construct(
                                (&raw mut __tmp_39),
                                ((&mut (RandomAccessIterator::Vec((text).as_mut_ptr())))
                                    .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_83(
                            &raw mut __v,
                            LvalueRef::bind(_self_),
                            ParameterObject::bind(&mut __tmp_39),
                            (*this)._M_spec.sign,
                        )
                    });
                }
            };
        }
        let mut prefix: usize = (((!((text).len() <= 1))
            && (((text[(0_usize)] as i32) == (('-' as libc::c_char) as i32))
                || ((text[(0_usize)] as i32) == (('+' as libc::c_char) as i32))
                || ((text[(0_usize)] as i32) == ((' ' as libc::c_char) as i32))))
            as usize);
        if ((*this)._M_spec.alternate) && ((value).is_finite()) {
            std___format___float_formatter_char_::_M_complete(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut text),
                prefix,
                precision,
            );
        }
        return __write_number_52(
            basic_string_convert_50(LvalueRef::bind(&text)),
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
        let this = (this.as_ptr() as *const std___format___float_formatter_char_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ );
        let mut precision: usize = if (*this)._M_spec.has_precision {
            std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * this ) . _M_spec ) , LvalueRef ::bind ( context ) , )
        } else {
            6_usize
        };
        object!(text, (Vec<libc::c_char>), |text| {
            std___format___float_formatter_char_::_M_convert_4_long_double(
                LvalueRef::bind(this),
                text,
                value,
                (precision as i32),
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
                        (*c) = (((((*c) as i32) - (('a' as libc::c_char) as i32))
                            + (('A' as libc::c_char) as i32))
                            as libc::c_char);
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && ((((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
                || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32)))
        {
            {
                temporary!(__tmp_40: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    let mut __v: RandomAccessIterator<libc::c_char> =
                        ZeroInitialization::zero_init();
                    ({
                        let _self_: *mut Vec<libc::c_char> = &mut text;
                        temporary!(
                            __tmp_40,
                            Constructor::construct(
                                (&raw mut __tmp_40),
                                ((&mut (RandomAccessIterator::Vec((text).as_mut_ptr())))
                                    .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_83(
                            &raw mut __v,
                            LvalueRef::bind(_self_),
                            ParameterObject::bind(&mut __tmp_40),
                            (*this)._M_spec.sign,
                        )
                    });
                }
            };
        }
        let mut prefix: usize = (((!((text).len() <= 1))
            && (((text[(0_usize)] as i32) == (('-' as libc::c_char) as i32))
                || ((text[(0_usize)] as i32) == (('+' as libc::c_char) as i32))
                || ((text[(0_usize)] as i32) == ((' ' as libc::c_char) as i32))))
            as usize);
        if ((*this)._M_spec.alternate) && ((value).is_finite()) {
            std___format___float_formatter_char_::_M_complete(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut text),
                prefix,
                precision,
            );
        }
        return __write_number_52(
            basic_string_convert_50(LvalueRef::bind(&text)),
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
        let this = (this.as_ptr() as *const std___format___float_formatter_char_);
        let mut type_: libc::c_char =
            std___format___float_formatter_char_::_M_type(LvalueRef::bind(this));
        let mut format: std_chars_format = if ((type_ as i32) == (('a' as libc::c_char) as i32)) {
            std_chars_format_hex
        } else {
            if ((type_ as i32) == (('e' as libc::c_char) as i32)) {
                std_chars_format_scientific
            } else {
                if ((type_ as i32) == (('f' as libc::c_char) as i32)) {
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
                    {
                        (text).pop();
                        (text).resize((size) as usize, 0);
                        (text).push(0)
                    };
                    let mut begin: *mut libc::c_char = (text).as_mut_ptr();
                    let mut end: *mut libc::c_char = begin.offset((size) as isize);
                    let mut result: std_to_chars_result = if ((*this)._M_spec.has_precision)
                        || (((type_ as i32) != (0))
                            && ((type_ as i32) != (('a' as libc::c_char) as i32)))
                    {
                        to_chars_29(begin, end, value, format, precision)
                    } else {
                        if ((type_ as i32) == (('a' as libc::c_char) as i32)) {
                            to_chars_28(begin, end, value, format)
                        } else {
                            to_chars_27(begin, end, value)
                        }
                    };
                    if ((result.ec) == (0_i32)) {
                        {
                            (text).pop();
                            (text).resize(
                                ((((result.ptr as usize)
                                    .wrapping_sub(begin as usize)
                                    .cast_signed()
                                    / ::std::mem::size_of::<libc::c_char>().cast_signed())
                                    as i64) as usize) as usize,
                                0,
                            );
                            (text).push(0)
                        };
                        __return.write(std::mem::replace((&mut text), vec![0]));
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
        let this = (this.as_ptr() as *const std___format___float_formatter_char_);
        let mut type_: libc::c_char =
            std___format___float_formatter_char_::_M_type(LvalueRef::bind(this));
        let mut format: std_chars_format = if ((type_ as i32) == (('a' as libc::c_char) as i32)) {
            std_chars_format_hex
        } else {
            if ((type_ as i32) == (('e' as libc::c_char) as i32)) {
                std_chars_format_scientific
            } else {
                if ((type_ as i32) == (('f' as libc::c_char) as i32)) {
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
                    {
                        (text).pop();
                        (text).resize((size) as usize, 0);
                        (text).push(0)
                    };
                    let mut begin: *mut libc::c_char = (text).as_mut_ptr();
                    let mut end: *mut libc::c_char = begin.offset((size) as isize);
                    let mut result: std_to_chars_result = if ((*this)._M_spec.has_precision)
                        || (((type_ as i32) != (0))
                            && ((type_ as i32) != (('a' as libc::c_char) as i32)))
                    {
                        to_chars_32(begin, end, value, format, precision)
                    } else {
                        if ((type_ as i32) == (('a' as libc::c_char) as i32)) {
                            to_chars_31(begin, end, value, format)
                        } else {
                            to_chars_30(begin, end, value)
                        }
                    };
                    if ((result.ec) == (0_i32)) {
                        {
                            (text).pop();
                            (text).resize(
                                ((((result.ptr as usize)
                                    .wrapping_sub(begin as usize)
                                    .cast_signed()
                                    / ::std::mem::size_of::<libc::c_char>().cast_signed())
                                    as i64) as usize) as usize,
                                0,
                            );
                            (text).push(0)
                        };
                        __return.write(std::mem::replace((&mut text), vec![0]));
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
        let this = (this.as_ptr() as *const std___format___float_formatter_char_);
        let mut type_: libc::c_char =
            std___format___float_formatter_char_::_M_type(LvalueRef::bind(this));
        let mut format: std_chars_format = if ((type_ as i32) == (('a' as libc::c_char) as i32)) {
            std_chars_format_hex
        } else {
            if ((type_ as i32) == (('e' as libc::c_char) as i32)) {
                std_chars_format_scientific
            } else {
                if ((type_ as i32) == (('f' as libc::c_char) as i32)) {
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
                    {
                        (text).pop();
                        (text).resize((size) as usize, 0);
                        (text).push(0)
                    };
                    let mut begin: *mut libc::c_char = (text).as_mut_ptr();
                    let mut end: *mut libc::c_char = begin.offset((size) as isize);
                    let mut result: std_to_chars_result = if ((*this)._M_spec.has_precision)
                        || (((type_ as i32) != (0))
                            && ((type_ as i32) != (('a' as libc::c_char) as i32)))
                    {
                        to_chars_35(begin, end, value, format, precision)
                    } else {
                        if ((type_ as i32) == (('a' as libc::c_char) as i32)) {
                            to_chars_34(begin, end, value, format)
                        } else {
                            to_chars_33(begin, end, value)
                        }
                    };
                    if ((result.ec) == (0_i32)) {
                        {
                            (text).pop();
                            (text).resize(
                                ((((result.ptr as usize)
                                    .wrapping_sub(begin as usize)
                                    .cast_signed()
                                    / ::std::mem::size_of::<libc::c_char>().cast_signed())
                                    as i64) as usize) as usize,
                                0,
                            );
                            (text).push(0)
                        };
                        __return.write(std::mem::replace((&mut text), vec![0]));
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___float_formatter_wchar_t_ {
    _M_spec: std___format___spec,
}
impl std___format___float_formatter_wchar_t_ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_wchar_t_>,
    ) -> *const i32 {
        let this = (this.as_ptr() as *mut std___format___float_formatter_wchar_t_);
        let context = (context.as_ptr() as *mut std_basic_format_parse_context_wchar_t_);
        object!(
            parser,
            std___format___spec_parser_wchar_t_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_wchar_t_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_wchar_t_::sign(LvalueRef::bind(&raw mut parser));
        parser.spec.alternate = std___format___spec_parser_wchar_t_::flag(
            LvalueRef::bind(&raw mut parser),
            ('#' as libc::c_char),
        );
        parser.spec.zero = std___format___spec_parser_wchar_t_::flag(
            LvalueRef::bind(&raw mut parser),
            ('0' as libc::c_char),
        );
        std___format___spec_parser_wchar_t_::width(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_wchar_t_::precision(LvalueRef::bind(&raw mut parser));
        parser.spec.localized = std___format___spec_parser_wchar_t_::flag(
            LvalueRef::bind(&raw mut parser),
            ('L' as libc::c_char),
        );
        std___format___spec_parser_wchar_t_::type_(
            LvalueRef::bind(&raw mut parser),
            c"aAeEfFgG".as_ptr(),
        );
        (*this)._M_spec = parser.spec;
        return parser.first;
    }
    unsafe fn _M_type(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = (this.as_ptr() as *const std___format___float_formatter_wchar_t_);
        return if (((*this)._M_spec.type_ as i32) >= (('A' as libc::c_char) as i32))
            && (((*this)._M_spec.type_ as i32) <= (('G' as libc::c_char) as i32))
        {
            (((((*this)._M_spec.type_ as i32) - (('A' as libc::c_char) as i32))
                + (('a' as libc::c_char) as i32)) as libc::c_char)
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
        let this = (this.as_ptr() as *const std___format___float_formatter_wchar_t_);
        let text = (text.as_ptr() as *mut Vec<libc::c_char>);
        let mut exponent: usize = {
            let mut __tmp_41 = {
                if ((std___format___float_formatter_wchar_t_::_M_type(LvalueRef::bind(this))
                    as i32)
                    == (('a' as libc::c_char) as i32))
                {
                    ('p' as libc::c_char)
                } else {
                    ('e' as libc::c_char)
                }
            };
            (*text).find_chars(&[(__tmp_41)], (0_usize))
        };
        if ((exponent) == (usize::MAX)) {
            exponent = {
                let mut __tmp_42 = {
                    if ((std___format___float_formatter_wchar_t_::_M_type(LvalueRef::bind(this))
                        as i32)
                        == (('a' as libc::c_char) as i32))
                    {
                        ('P' as libc::c_char)
                    } else {
                        ('E' as libc::c_char)
                    }
                };
                (*text).find_chars(&[(__tmp_42)], (0_usize))
            };
        }
        if ((exponent) == (usize::MAX)) {
            exponent = ((*text).len() - 1);
        }
        let mut digits: usize = 0_usize;
        let mut significant: bool = false;
        let mut point: bool = false;
        {
            let mut i: usize = prefix;
            'loop_: while ((i) < (exponent)) {
                'for_body: {
                    if (((&mut (*text))[(i)] as i32) == (('.' as libc::c_char) as i32)) {
                        point = true;
                    } else {
                        significant = (significant)
                            || (((&mut (*text))[(i)] as i32) != (('0' as libc::c_char) as i32));
                        digits = (digits).wrapping_add((significant as usize));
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
                (added).push(('.' as libc::c_char));
                (added).push(0)
            };
        }
        if ((std___format___float_formatter_wchar_t_::_M_type(LvalueRef::bind(this)) as i32)
            == (('g' as libc::c_char) as i32))
        {
            'loop_: while ((digits) < (precision)) {
                'for_body: {
                    {
                        (added).pop();
                        (added).push(('0' as libc::c_char));
                        (added).push(0)
                    };
                }
                digits.prefix_inc();
            }
        }
        throwing_basic_string_insert_82(LvalueRef::bind(text), exponent, LvalueRef::bind(&added));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }    pub unsafe fn _M_format_value_2_float_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : f32 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = (this.as_ptr() as *const std___format___float_formatter_wchar_t_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        let mut precision: usize = if (*this)._M_spec.has_precision {
            std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_wchar_t_____wchar_t_ ( LvalueRef::bind(&raw const ( * this ) . _M_spec ) , LvalueRef ::bind ( context ) , )
        } else {
            6_usize
        };
        object!(text, (Vec<libc::c_char>), |text| {
            std___format___float_formatter_wchar_t_::_M_convert_4_float(
                LvalueRef::bind(this),
                text,
                value,
                (precision as i32),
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
                        (*c) = (((((*c) as i32) - (('a' as libc::c_char) as i32))
                            + (('A' as libc::c_char) as i32))
                            as libc::c_char);
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && ((((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
                || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32)))
        {
            {
                temporary!(__tmp_43: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    let mut __v: RandomAccessIterator<libc::c_char> =
                        ZeroInitialization::zero_init();
                    ({
                        let _self_: *mut Vec<libc::c_char> = &mut text;
                        temporary!(
                            __tmp_43,
                            Constructor::construct(
                                (&raw mut __tmp_43),
                                ((&mut (RandomAccessIterator::Vec((text).as_mut_ptr())))
                                    .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_83(
                            &raw mut __v,
                            LvalueRef::bind(_self_),
                            ParameterObject::bind(&mut __tmp_43),
                            (*this)._M_spec.sign,
                        )
                    });
                }
            };
        }
        let mut prefix: usize = (((!((text).len() <= 1))
            && (((text[(0_usize)] as i32) == (('-' as libc::c_char) as i32))
                || ((text[(0_usize)] as i32) == (('+' as libc::c_char) as i32))
                || ((text[(0_usize)] as i32) == ((' ' as libc::c_char) as i32))))
            as usize);
        if ((*this)._M_spec.alternate) && ((value).is_finite()) {
            std___format___float_formatter_wchar_t_::_M_complete(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut text),
                prefix,
                precision,
            );
        }
        return __write_number_53(
            basic_string_convert_50(LvalueRef::bind(&text)),
            prefix,
            (value).is_finite(),
            LvalueRef::bind(context),
            LvalueRef::bind(&(*this)._M_spec),
        );
    }    pub unsafe fn _M_format_value_2_double_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : f64 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = (this.as_ptr() as *const std___format___float_formatter_wchar_t_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        let mut precision: usize = if (*this)._M_spec.has_precision {
            std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_wchar_t_____wchar_t_ ( LvalueRef::bind(&raw const ( * this ) . _M_spec ) , LvalueRef ::bind ( context ) , )
        } else {
            6_usize
        };
        object!(text, (Vec<libc::c_char>), |text| {
            std___format___float_formatter_wchar_t_::_M_convert_4_double(
                LvalueRef::bind(this),
                text,
                value,
                (precision as i32),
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
                        (*c) = (((((*c) as i32) - (('a' as libc::c_char) as i32))
                            + (('A' as libc::c_char) as i32))
                            as libc::c_char);
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && ((((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
                || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32)))
        {
            {
                temporary!(__tmp_44: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    let mut __v: RandomAccessIterator<libc::c_char> =
                        ZeroInitialization::zero_init();
                    ({
                        let _self_: *mut Vec<libc::c_char> = &mut text;
                        temporary!(
                            __tmp_44,
                            Constructor::construct(
                                (&raw mut __tmp_44),
                                ((&mut (RandomAccessIterator::Vec((text).as_mut_ptr())))
                                    .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_83(
                            &raw mut __v,
                            LvalueRef::bind(_self_),
                            ParameterObject::bind(&mut __tmp_44),
                            (*this)._M_spec.sign,
                        )
                    });
                }
            };
        }
        let mut prefix: usize = (((!((text).len() <= 1))
            && (((text[(0_usize)] as i32) == (('-' as libc::c_char) as i32))
                || ((text[(0_usize)] as i32) == (('+' as libc::c_char) as i32))
                || ((text[(0_usize)] as i32) == ((' ' as libc::c_char) as i32))))
            as usize);
        if ((*this)._M_spec.alternate) && ((value).is_finite()) {
            std___format___float_formatter_wchar_t_::_M_complete(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut text),
                prefix,
                precision,
            );
        }
        return __write_number_53(
            basic_string_convert_50(LvalueRef::bind(&text)),
            prefix,
            (value).is_finite(),
            LvalueRef::bind(context),
            LvalueRef::bind(&(*this)._M_spec),
        );
    }    pub unsafe fn _M_format_value_2_long_double_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : f64 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = (this.as_ptr() as *const std___format___float_formatter_wchar_t_);
        let context = (context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ );
        let mut precision: usize = if (*this)._M_spec.has_precision {
            std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_wchar_t_____wchar_t_ ( LvalueRef::bind(&raw const ( * this ) . _M_spec ) , LvalueRef ::bind ( context ) , )
        } else {
            6_usize
        };
        object!(text, (Vec<libc::c_char>), |text| {
            std___format___float_formatter_wchar_t_::_M_convert_4_long_double(
                LvalueRef::bind(this),
                text,
                value,
                (precision as i32),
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
                        (*c) = (((((*c) as i32) - (('a' as libc::c_char) as i32))
                            + (('A' as libc::c_char) as i32))
                            as libc::c_char);
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && ((((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
                || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32)))
        {
            {
                temporary!(__tmp_45: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    let mut __v: RandomAccessIterator<libc::c_char> =
                        ZeroInitialization::zero_init();
                    ({
                        let _self_: *mut Vec<libc::c_char> = &mut text;
                        temporary!(
                            __tmp_45,
                            Constructor::construct(
                                (&raw mut __tmp_45),
                                ((&mut (RandomAccessIterator::Vec((text).as_mut_ptr())))
                                    .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_83(
                            &raw mut __v,
                            LvalueRef::bind(_self_),
                            ParameterObject::bind(&mut __tmp_45),
                            (*this)._M_spec.sign,
                        )
                    });
                }
            };
        }
        let mut prefix: usize = (((!((text).len() <= 1))
            && (((text[(0_usize)] as i32) == (('-' as libc::c_char) as i32))
                || ((text[(0_usize)] as i32) == (('+' as libc::c_char) as i32))
                || ((text[(0_usize)] as i32) == ((' ' as libc::c_char) as i32))))
            as usize);
        if ((*this)._M_spec.alternate) && ((value).is_finite()) {
            std___format___float_formatter_wchar_t_::_M_complete(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut text),
                prefix,
                precision,
            );
        }
        return __write_number_53(
            basic_string_convert_50(LvalueRef::bind(&text)),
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
        let this = (this.as_ptr() as *const std___format___float_formatter_wchar_t_);
        let mut type_: libc::c_char =
            std___format___float_formatter_wchar_t_::_M_type(LvalueRef::bind(this));
        let mut format: std_chars_format = if ((type_ as i32) == (('a' as libc::c_char) as i32)) {
            std_chars_format_hex
        } else {
            if ((type_ as i32) == (('e' as libc::c_char) as i32)) {
                std_chars_format_scientific
            } else {
                if ((type_ as i32) == (('f' as libc::c_char) as i32)) {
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
                    {
                        (text).pop();
                        (text).resize((size) as usize, 0);
                        (text).push(0)
                    };
                    let mut begin: *mut libc::c_char = (text).as_mut_ptr();
                    let mut end: *mut libc::c_char = begin.offset((size) as isize);
                    let mut result: std_to_chars_result = if ((*this)._M_spec.has_precision)
                        || (((type_ as i32) != (0))
                            && ((type_ as i32) != (('a' as libc::c_char) as i32)))
                    {
                        to_chars_29(begin, end, value, format, precision)
                    } else {
                        if ((type_ as i32) == (('a' as libc::c_char) as i32)) {
                            to_chars_28(begin, end, value, format)
                        } else {
                            to_chars_27(begin, end, value)
                        }
                    };
                    if ((result.ec) == (0_i32)) {
                        {
                            (text).pop();
                            (text).resize(
                                ((((result.ptr as usize)
                                    .wrapping_sub(begin as usize)
                                    .cast_signed()
                                    / ::std::mem::size_of::<libc::c_char>().cast_signed())
                                    as i64) as usize) as usize,
                                0,
                            );
                            (text).push(0)
                        };
                        __return.write(std::mem::replace((&mut text), vec![0]));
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
        let this = (this.as_ptr() as *const std___format___float_formatter_wchar_t_);
        let mut type_: libc::c_char =
            std___format___float_formatter_wchar_t_::_M_type(LvalueRef::bind(this));
        let mut format: std_chars_format = if ((type_ as i32) == (('a' as libc::c_char) as i32)) {
            std_chars_format_hex
        } else {
            if ((type_ as i32) == (('e' as libc::c_char) as i32)) {
                std_chars_format_scientific
            } else {
                if ((type_ as i32) == (('f' as libc::c_char) as i32)) {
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
                    {
                        (text).pop();
                        (text).resize((size) as usize, 0);
                        (text).push(0)
                    };
                    let mut begin: *mut libc::c_char = (text).as_mut_ptr();
                    let mut end: *mut libc::c_char = begin.offset((size) as isize);
                    let mut result: std_to_chars_result = if ((*this)._M_spec.has_precision)
                        || (((type_ as i32) != (0))
                            && ((type_ as i32) != (('a' as libc::c_char) as i32)))
                    {
                        to_chars_32(begin, end, value, format, precision)
                    } else {
                        if ((type_ as i32) == (('a' as libc::c_char) as i32)) {
                            to_chars_31(begin, end, value, format)
                        } else {
                            to_chars_30(begin, end, value)
                        }
                    };
                    if ((result.ec) == (0_i32)) {
                        {
                            (text).pop();
                            (text).resize(
                                ((((result.ptr as usize)
                                    .wrapping_sub(begin as usize)
                                    .cast_signed()
                                    / ::std::mem::size_of::<libc::c_char>().cast_signed())
                                    as i64) as usize) as usize,
                                0,
                            );
                            (text).push(0)
                        };
                        __return.write(std::mem::replace((&mut text), vec![0]));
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
        let this = (this.as_ptr() as *const std___format___float_formatter_wchar_t_);
        let mut type_: libc::c_char =
            std___format___float_formatter_wchar_t_::_M_type(LvalueRef::bind(this));
        let mut format: std_chars_format = if ((type_ as i32) == (('a' as libc::c_char) as i32)) {
            std_chars_format_hex
        } else {
            if ((type_ as i32) == (('e' as libc::c_char) as i32)) {
                std_chars_format_scientific
            } else {
                if ((type_ as i32) == (('f' as libc::c_char) as i32)) {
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
                    {
                        (text).pop();
                        (text).resize((size) as usize, 0);
                        (text).push(0)
                    };
                    let mut begin: *mut libc::c_char = (text).as_mut_ptr();
                    let mut end: *mut libc::c_char = begin.offset((size) as isize);
                    let mut result: std_to_chars_result = if ((*this)._M_spec.has_precision)
                        || (((type_ as i32) != (0))
                            && ((type_ as i32) != (('a' as libc::c_char) as i32)))
                    {
                        to_chars_35(begin, end, value, format, precision)
                    } else {
                        if ((type_ as i32) == (('a' as libc::c_char) as i32)) {
                            to_chars_34(begin, end, value, format)
                        } else {
                            to_chars_33(begin, end, value)
                        }
                    };
                    if ((result.ec) == (0_i32)) {
                        {
                            (text).pop();
                            (text).resize(
                                ((((result.ptr as usize)
                                    .wrapping_sub(begin as usize)
                                    .cast_signed()
                                    / ::std::mem::size_of::<libc::c_char>().cast_signed())
                                    as i64) as usize) as usize,
                                0,
                            );
                            (text).push(0)
                        };
                        __return.write(std::mem::replace((&mut text), vec![0]));
                        return;
                    }
                }
                size = (size).wrapping_mul(4_usize);
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl Default for std___format___float_formatter_wchar_t_ {
    fn default() -> Self {
        unsafe {
            std___format___float_formatter_wchar_t_ {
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
pub unsafe fn visit_format_arg_84(
    visitor: RvalueRef<FnPtr<Generic>>,
    mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
) {
    let visitor = (visitor.as_ptr() as *mut FnPtr<Generic>);
    std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_M_visit_4_class__lambda_at_format_library_cpp_138_7_ ( LvalueRef::bind(&raw const arg ) , RvalueRef ::bind ( visitor ) , ) ;
    return;
}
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
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { pub _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ; 2] , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { fn default() -> Self { unsafe { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : [<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default(); 2] , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ { pub _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ; 1] , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ { fn default() -> Self { unsafe { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ { _M_args : [<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default(); 1] , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ { pub _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ; 4] , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ { fn default() -> Self { unsafe { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ { _M_args : [<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default(); 4] , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___9_ { pub _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ; 9] , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___9_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___9_ { fn default() -> Self { unsafe { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___9_ { _M_args : [<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default(); 9] , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___11_ { pub _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ; 11] , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___11_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___11_ { fn default() -> Self { unsafe { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___11_ { _M_args : [<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default(); 11] , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_ { pub _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ; 5] , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_ { fn default() -> Self { unsafe { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_ { _M_args : [<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default(); 5] , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___6_ { pub _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ; 6] , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___6_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___6_ { fn default() -> Self { unsafe { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___6_ { _M_args : [<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default(); 6] , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___7_ { pub _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ; 7] , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___7_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___7_ { fn default() -> Self { unsafe { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___7_ { _M_args : [<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default(); 7] , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___3_ { pub _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ; 3] , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___3_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___3_ { fn default() -> Self { unsafe { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___3_ { _M_args : [<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default(); 3] , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t___3_ { pub _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ ; 3] , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t___3_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t___3_ { fn default() -> Self { unsafe { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t___3_ { _M_args : [<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ >::default(); 3] , } } } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { }pub unsafe fn make_format_args_85 ( args: LvalueRef<Vec<libc::c_char> >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_class_std_basic_string_char_ ( LvalueRef ::bind ( args ) , ) , ] , } ;
}pub unsafe fn make_format_args_86 ( args_0: LvalueRef<Const<i32 >>, args_1: LvalueRef<Const<i32 >>, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = (args_0.as_ptr() as *const i32);
    let args_1 = (args_1.as_ptr() as *const i32);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_int ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_int ( LvalueRef ::bind ( args_1 ) , ) , ] , } ;
}pub unsafe fn make_format_args_87 ( ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_{
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ { _M_args : [ <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() , ] , } ;
}pub unsafe fn make_format_args_88 ( args_0: LvalueRef<i32 >, args_1: LvalueRef<i32 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = (args_0.as_ptr() as *mut i32);
    let args_1 = (args_1.as_ptr() as *mut i32);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_1 ) , ) , ] , } ;
}pub unsafe fn make_format_args_89 ( args_0 : *const [ libc::c_char ; 2] , args_1: LvalueRef<libc::c_char >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_1 = (args_1.as_ptr() as *mut libc::c_char);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr2arr ( args_0 , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_char ( LvalueRef ::bind ( args_1 ) , ) , ] , } ;
}pub unsafe fn make_format_args_90 ( args_0: LvalueRef<bool >, args_1: LvalueRef<libc::c_char >, args_2 : *const [ libc::c_char ; 4] , args_3: LvalueRef<Vec<libc::c_char> >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_{
    let args_0 = (args_0.as_ptr() as *mut bool);
    let args_1 = (args_1.as_ptr() as *mut libc::c_char);
    let args_3 = (args_3.as_ptr() as *mut Vec<libc::c_char>);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3__Bool ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_char ( LvalueRef ::bind ( args_1 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr4arr ( args_2 , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_class_std_basic_string_char_ ( LvalueRef ::bind ( args_3 ) , ) , ] , } ;
}pub unsafe fn make_format_args_91 ( args_0: LvalueRef<i32 >, args_1: LvalueRef<i32 >, args_2: LvalueRef<i32 >, args_3: LvalueRef<i32 >, args_4: LvalueRef<i32 >, args_5: LvalueRef<i32 >, args_6: LvalueRef<i32 >, args_7: LvalueRef<i32 >, args_8: LvalueRef<i32 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___9_{
    let args_0 = (args_0.as_ptr() as *mut i32);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    let args_3 = (args_3.as_ptr() as *mut i32);
    let args_4 = (args_4.as_ptr() as *mut i32);
    let args_5 = (args_5.as_ptr() as *mut i32);
    let args_6 = (args_6.as_ptr() as *mut i32);
    let args_7 = (args_7.as_ptr() as *mut i32);
    let args_8 = (args_8.as_ptr() as *mut i32);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___9_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_1 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_2 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_3 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_4 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_5 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_6 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_7 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_8 ) , ) , ] , } ;
}pub unsafe fn make_format_args_92 ( args_0: LvalueRef<i32 >, args_1: LvalueRef<i32 >, args_2: LvalueRef<i32 >, args_3: LvalueRef<i32 >, args_4: LvalueRef<i32 >, args_5: LvalueRef<i32 >, args_6: LvalueRef<i32 >, args_7: LvalueRef<i32 >, args_8: LvalueRef<i32 >, args_9: LvalueRef<i32 >, args_10: LvalueRef<i32 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___11_{
    let args_0 = (args_0.as_ptr() as *mut i32);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    let args_3 = (args_3.as_ptr() as *mut i32);
    let args_4 = (args_4.as_ptr() as *mut i32);
    let args_5 = (args_5.as_ptr() as *mut i32);
    let args_6 = (args_6.as_ptr() as *mut i32);
    let args_7 = (args_7.as_ptr() as *mut i32);
    let args_8 = (args_8.as_ptr() as *mut i32);
    let args_9 = (args_9.as_ptr() as *mut i32);
    let args_10 = (args_10.as_ptr() as *mut i32);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___11_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_1 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_2 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_3 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_4 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_5 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_6 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_7 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_8 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_9 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_10 ) , ) , ] , } ;
}pub unsafe fn make_format_args_93 ( args_0: LvalueRef<libc::c_char >, args_1: LvalueRef<libc::c_char >, args_2: LvalueRef<libc::c_char >, args_3: LvalueRef<libc::c_char >, args_4: LvalueRef<libc::c_char >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_{
    let args_0 = (args_0.as_ptr() as *mut libc::c_char);
    let args_1 = (args_1.as_ptr() as *mut libc::c_char);
    let args_2 = (args_2.as_ptr() as *mut libc::c_char);
    let args_3 = (args_3.as_ptr() as *mut libc::c_char);
    let args_4 = (args_4.as_ptr() as *mut libc::c_char);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_char ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_char ( LvalueRef ::bind ( args_1 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_char ( LvalueRef ::bind ( args_2 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_char ( LvalueRef ::bind ( args_3 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_char ( LvalueRef ::bind ( args_4 ) , ) , ] , } ;
}pub unsafe fn make_format_args_94 ( args_0: LvalueRef<bool >, args_1: LvalueRef<bool >, args_2: LvalueRef<bool >, args_3: LvalueRef<bool >, args_4: LvalueRef<bool >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_{
    let args_0 = (args_0.as_ptr() as *mut bool);
    let args_1 = (args_1.as_ptr() as *mut bool);
    let args_2 = (args_2.as_ptr() as *mut bool);
    let args_3 = (args_3.as_ptr() as *mut bool);
    let args_4 = (args_4.as_ptr() as *mut bool);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3__Bool ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3__Bool ( LvalueRef ::bind ( args_1 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3__Bool ( LvalueRef ::bind ( args_2 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3__Bool ( LvalueRef ::bind ( args_3 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3__Bool ( LvalueRef ::bind ( args_4 ) , ) , ] , } ;
}pub unsafe fn make_format_args_95 ( args_0: LvalueRef<i64 >, args_1: LvalueRef<u64 >, args_2: LvalueRef<i32 >, args_3: LvalueRef<i16 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_{
    let args_0 = (args_0.as_ptr() as *mut i64);
    let args_1 = (args_1.as_ptr() as *mut u64);
    let args_2 = (args_2.as_ptr() as *mut i32);
    let args_3 = (args_3.as_ptr() as *mut i16);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_long_long ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_unsigned_long_long ( LvalueRef ::bind ( args_1 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_2 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_short ( LvalueRef ::bind ( args_3 ) , ) , ] , } ;
}pub unsafe fn make_format_args_96 ( args_0: LvalueRef<u8 >, args_1: LvalueRef<i8 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = (args_0.as_ptr() as *mut u8);
    let args_1 = (args_1.as_ptr() as *mut i8);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_unsigned_char ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_signed_char ( LvalueRef ::bind ( args_1 ) , ) , ] , } ;
}pub unsafe fn make_format_args_97 ( args_0: LvalueRef<f64 >, args_1: LvalueRef<f32 >, args_2: LvalueRef<f64 >, args_3: LvalueRef<f64 >, args_4: LvalueRef<f64 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_{
    let args_0 = (args_0.as_ptr() as *mut f64);
    let args_1 = (args_1.as_ptr() as *mut f32);
    let args_2 = (args_2.as_ptr() as *mut f64);
    let args_3 = (args_3.as_ptr() as *mut f64);
    let args_4 = (args_4.as_ptr() as *mut f64);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_float ( LvalueRef ::bind ( args_1 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_2 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_3 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_4 ) , ) , ] , } ;
}pub unsafe fn make_format_args_98 ( args_0: LvalueRef<f64 >, args_1: LvalueRef<f64 >, args_2: LvalueRef<f64 >, args_3: LvalueRef<f64 >, args_4: LvalueRef<f64 >, args_5: LvalueRef<f64 >, args_6: LvalueRef<f64 >, args_7: LvalueRef<f64 >, args_8: LvalueRef<f64 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___9_{
    let args_0 = (args_0.as_ptr() as *mut f64);
    let args_1 = (args_1.as_ptr() as *mut f64);
    let args_2 = (args_2.as_ptr() as *mut f64);
    let args_3 = (args_3.as_ptr() as *mut f64);
    let args_4 = (args_4.as_ptr() as *mut f64);
    let args_5 = (args_5.as_ptr() as *mut f64);
    let args_6 = (args_6.as_ptr() as *mut f64);
    let args_7 = (args_7.as_ptr() as *mut f64);
    let args_8 = (args_8.as_ptr() as *mut f64);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___9_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_1 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_2 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_3 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_4 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_5 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_6 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_7 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_8 ) , ) , ] , } ;
}pub unsafe fn make_format_args_99 ( args_0: LvalueRef<f64 >, args_1: LvalueRef<f64 >, args_2: LvalueRef<i32 >, args_3: LvalueRef<f64 >, args_4: LvalueRef<f64 >, args_5: LvalueRef<f64 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___6_{
    let args_0 = (args_0.as_ptr() as *mut f64);
    let args_1 = (args_1.as_ptr() as *mut f64);
    let args_2 = (args_2.as_ptr() as *mut i32);
    let args_3 = (args_3.as_ptr() as *mut f64);
    let args_4 = (args_4.as_ptr() as *mut f64);
    let args_5 = (args_5.as_ptr() as *mut f64);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___6_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_1 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_2 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_3 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_4 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_5 ) , ) , ] , } ;
}pub unsafe fn make_format_args_100 ( args_0: LvalueRef<f64 >, args_1: LvalueRef<f64 >, args_2: LvalueRef<f64 >, args_3: LvalueRef<f64 >, args_4: LvalueRef<f64 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_{
    let args_0 = (args_0.as_ptr() as *mut f64);
    let args_1 = (args_1.as_ptr() as *mut f64);
    let args_2 = (args_2.as_ptr() as *mut f64);
    let args_3 = (args_3.as_ptr() as *mut f64);
    let args_4 = (args_4.as_ptr() as *mut f64);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_1 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_2 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_3 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_4 ) , ) , ] , } ;
}pub unsafe fn make_format_args_101 ( args_0: LvalueRef<i32 >, args_1: LvalueRef<i32 >, args_2: LvalueRef<f64 >, args_3: LvalueRef<i32 >, args_4: LvalueRef<f64 >, args_5: LvalueRef<i32 >, args_6: LvalueRef<i32 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___7_{
    let args_0 = (args_0.as_ptr() as *mut i32);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut f64);
    let args_3 = (args_3.as_ptr() as *mut i32);
    let args_4 = (args_4.as_ptr() as *mut f64);
    let args_5 = (args_5.as_ptr() as *mut i32);
    let args_6 = (args_6.as_ptr() as *mut i32);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___7_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_1 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_2 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_3 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_4 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_5 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_6 ) , ) , ] , } ;
}pub unsafe fn make_format_args_102 ( args_0: LvalueRef<i32 >, args_1: LvalueRef<i32 >, args_2: LvalueRef<f64 >, args_3: LvalueRef<i32 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_{
    let args_0 = (args_0.as_ptr() as *mut i32);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut f64);
    let args_3 = (args_3.as_ptr() as *mut i32);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_1 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_2 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_3 ) , ) , ] , } ;
}pub unsafe fn make_format_args_103 ( args_0 : *const [ libc::c_char ; 4] , args_1 : *const [ libc::c_char ; 4] , args_2 : *const [ libc::c_char ; 4] , args_3 : *const [ libc::c_char ; 4] , args_4 : *const [ libc::c_char ; 7] , args_5 : *const [ libc::c_char ; 7] , args_6 : *const [ libc::c_char ; 2] , ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___7_{
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___7_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr4arr ( args_0 , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr4arr ( args_1 , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr4arr ( args_2 , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr4arr ( args_3 , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr7arr ( args_4 , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr7arr ( args_5 , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr2arr ( args_6 , ) , ] , } ;
}pub unsafe fn make_format_args_104 ( args_0: LvalueRef<*mut ::libc::c_void >, args_1: LvalueRef<*mut ::libc::c_void >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = (args_0.as_ptr() as *mut *mut ::libc::c_void);
    let args_1 = (args_1.as_ptr() as *mut *mut ::libc::c_void);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_nullptr_t ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_void_ptr ( LvalueRef ::bind ( args_1 ) , ) , ] , } ;
}pub unsafe fn make_format_args_105 ( args_0: LvalueRef<Point >, args_1: LvalueRef<Point >, args_2: LvalueRef<Color >, args_3: LvalueRef<Color >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_{
    let args_0 = (args_0.as_ptr() as *mut Point);
    let args_1 = (args_1.as_ptr() as *mut Point);
    let args_2 = (args_2.as_ptr() as *mut Color);
    let args_3 = (args_3.as_ptr() as *mut Color);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_struct_Point ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_struct_Point ( LvalueRef ::bind ( args_1 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_enum_Color ( LvalueRef ::bind ( args_2 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_enum_Color ( LvalueRef ::bind ( args_3 ) , ) , ] , } ;
}pub unsafe fn make_format_args_106 ( args_0: LvalueRef<Hex >, args_1: LvalueRef<Hex >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = (args_0.as_ptr() as *mut Hex);
    let args_1 = (args_1.as_ptr() as *mut Hex);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_struct_Hex ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_struct_Hex ( LvalueRef ::bind ( args_1 ) , ) , ] , } ;
}pub unsafe fn make_format_args_107 ( args_0 : *const [ libc::c_char ; 3] , args_1: LvalueRef<i32 >, args_2 : *const [ libc::c_char ; 7] , args_3 : *const [ libc::c_char ; 10] , ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_{
    let args_1 = (args_1.as_ptr() as *mut i32);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr3arr ( args_0 , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_1 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr7arr ( args_2 , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr10arr ( args_3 , ) , ] , } ;
}pub unsafe fn make_format_args_108 ( args_0: LvalueRef<i128 >, args_1: LvalueRef<u128 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = (args_0.as_ptr() as *mut i128);
    let args_1 = (args_1.as_ptr() as *mut u128);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3___int128 ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_unsigned___int128 ( LvalueRef ::bind ( args_1 ) , ) , ] , } ;
}pub unsafe fn make_format_args_109 ( args_0: LvalueRef<i32 >, args_1: LvalueRef<bool >, args_2: LvalueRef<f64 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___3_{
    let args_0 = (args_0.as_ptr() as *mut i32);
    let args_1 = (args_1.as_ptr() as *mut bool);
    let args_2 = (args_2.as_ptr() as *mut f64);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___3_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3__Bool ( LvalueRef ::bind ( args_1 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_2 ) , ) , ] , } ;
}pub unsafe fn make_format_args_110 ( args: LvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = (args.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_class_std_basic_string_view_char_ ( LvalueRef ::bind ( args ) , ) , ] , } ;
}pub unsafe fn make_format_args_111 ( args: LvalueRef<i32 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = (args.as_ptr() as *mut i32);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args ) , ) , ] , } ;
}pub unsafe fn make_format_args_112 ( args: LvalueRef<f64 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = (args.as_ptr() as *mut f64);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args ) , ) , ] , } ;
}pub unsafe fn make_format_args_113 ( args: LvalueRef<*const libc::c_char >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = (args.as_ptr() as *mut *const libc::c_char);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_char_ptr ( LvalueRef ::bind ( args ) , ) , ] , } ;
}pub unsafe fn make_format_args_114 ( args_0: LvalueRef<i32 >, args_1: LvalueRef<*const libc::c_char >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = (args_0.as_ptr() as *mut i32);
    let args_1 = (args_1.as_ptr() as *mut *const libc::c_char);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_char_ptr ( LvalueRef ::bind ( args_1 ) , ) , ] , } ;
}pub unsafe fn make_format_args_115 ( args: LvalueRef<bool >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = (args.as_ptr() as *mut bool);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3__Bool ( LvalueRef ::bind ( args ) , ) , ] , } ;
}pub unsafe fn make_format_args_116 ( args: LvalueRef<libc::c_char >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = (args.as_ptr() as *mut libc::c_char);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_char ( LvalueRef ::bind ( args ) , ) , ] , } ;
}pub unsafe fn make_format_args_117 ( args_0: LvalueRef<f64 >, args_1: LvalueRef<f64 >, args_2: LvalueRef<f64 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___3_{
    let args_0 = (args_0.as_ptr() as *mut f64);
    let args_1 = (args_1.as_ptr() as *mut f64);
    let args_2 = (args_2.as_ptr() as *mut f64);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___3_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_1 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_2 ) , ) , ] , } ;
}pub unsafe fn make_format_args_118 ( args_0: LvalueRef<f64 >, args_1: LvalueRef<f64 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = (args_0.as_ptr() as *mut f64);
    let args_1 = (args_1.as_ptr() as *mut f64);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args_1 ) , ) , ] , } ;
}pub unsafe fn make_wformat_args_119 ( args_0: LvalueRef<i32 >, args_1 : *const [ i32 ; 3] , args_2: LvalueRef<f64 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t___3_{
    let args_0 = (args_0.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut f64);
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t___3_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_S_make_3_int ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_S_make_3_const_wchar_tarr3arr ( args_1 , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_S_make_3_double ( LvalueRef ::bind ( args_2 ) , ) , ] , } ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___runtime_string_char_ {
    pub _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std___format___runtime_string_char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___format___runtime_string_char_ {
    fn default() -> Self {
        unsafe {
            std___format___runtime_string_char_ {
                _M_text: <std_basic_string_view_char__std_char_traits_char__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___runtime_string_wchar_t_ {
    pub _M_text: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
}
impl std___format___runtime_string_wchar_t_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___format___runtime_string_wchar_t_ {
    fn default() -> Self {
        unsafe {
            std___format___runtime_string_wchar_t_ {
                _M_text: <std_basic_string_view_wchar_t__std_char_traits_wchar_t__>::default(),
            }
        }
    }
}
pub unsafe fn __format_to_120(
    out: LvalueRef<Vec<libc::c_char>>,
    mut format: std_basic_string_view_char__std_char_traits_char__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
) {
    let out = (out.as_ptr() as *mut Vec<libc::c_char>);
    object!(
        parse,
        std_basic_format_parse_context_char_::constructor_1(format, 0_usize)
    );
    object!(context, std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::constructor_1(args , back_inserter_0 ( LvalueRef ::bind ( out ) , ) ));
    'loop_: while ((std_basic_format_parse_context_char_::begin(LvalueRef::bind(&raw const parse)))
        != (std_basic_format_parse_context_char_::end(LvalueRef::bind(&raw const parse))))
    {
        let mut it: *const libc::c_char =
            std_basic_format_parse_context_char_::begin(LvalueRef::bind(&raw const parse));
        let mut c: libc::c_char = (*it);
        if ((c as i32) != (('{' as libc::c_char) as i32))
            && ((c as i32) != (('}' as libc::c_char) as i32))
        {
            {
                let mut __tmp_46 = { c };
                (*out).pop();
                (*out).push((__tmp_46));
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
                let mut __tmp_47 = { c };
                (*out).pop();
                (*out).push((__tmp_47));
                (*out).push(0)
            };
            std_basic_format_parse_context_char_::advance_to(
                LvalueRef::bind(&raw mut parse),
                it.offset((1) as isize),
            );
            continue 'loop_;
        }
        if ((c as i32) == (('}' as libc::c_char) as i32)) {
            __throw_format_error_47(c"format error: unmatched \'}\' in format string".as_ptr());
        }
        if {
            temporary!(__tmp_48: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
            ((std_basic_string_view_char__std_char_traits_char__::find_45(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_48,
                        std_basic_string_view_char__std_char_traits_char__::constructor_5_1(
                            &raw mut __tmp_48,
                            it,
                            std_basic_format_parse_context_char_::end(LvalueRef::bind(
                                &raw const parse
                            ),)
                        )
                    ))),
                ),
                ('}' as libc::c_char),
                0_usize,
            )) == (18446744073709551615 as usize))
        } {
            __unmatched_left_brace_62();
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
                __invalid_arg_id_54();
            }
        }
        if (((*it) as i32) == ((':' as libc::c_char) as i32)) {
            it.prefix_inc();
        }
        std_basic_format_parse_context_char_::advance_to(LvalueRef::bind(&raw mut parse), it);
        {
            temporary!(__tmp_49: std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = ZeroInitialization::zero_init());
            ({
                let __object = & ( * (temporary!(__tmp_49 = std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::arg ( LvalueRef::bind(&raw const context ) , id , ) ) ) ) ;
                let _context: *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  = & mut context ;
                std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_M_format ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut parse ) , LvalueRef ::bind ( _context ) , )
            })
        };
        if ((std_basic_format_parse_context_char_::begin(LvalueRef::bind(&raw const parse)))
            == (std_basic_format_parse_context_char_::end(LvalueRef::bind(&raw const parse))))
            || (((*std_basic_format_parse_context_char_::begin(LvalueRef::bind(&raw const parse)))
                as i32)
                != (('}' as libc::c_char) as i32))
        {
            __unmatched_left_brace_62();
        }
        ({
            let _it: *const libc::c_char =
                std_basic_format_parse_context_char_::begin(LvalueRef::bind(&raw const parse))
                    .offset((1) as isize);
            std_basic_format_parse_context_char_::advance_to(LvalueRef::bind(&raw mut parse), _it)
        });
    }
}
pub unsafe fn __format_to_121(
    out: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    mut format: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__,
) {
    let out = (out.as_ptr()
        as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
    object!(
        parse,
        std_basic_format_parse_context_wchar_t_::constructor_1(format, 0_usize)
    );
    object!(context, std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::constructor_1(args , back_inserter_2 ( LvalueRef ::bind ( out ) , ) ));
    'loop_: while ((std_basic_format_parse_context_wchar_t_::begin(LvalueRef::bind(
        &raw const parse,
    ))) != (std_basic_format_parse_context_wchar_t_::end(LvalueRef::bind(
        &raw const parse,
    )))) {
        let mut it: *const i32 =
            std_basic_format_parse_context_wchar_t_::begin(LvalueRef::bind(&raw const parse));
        let mut c: i32 = (*it);
        if ((c) != (('{' as libc::c_char) as i32)) && ((c) != (('}' as libc::c_char) as i32)) {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
                LvalueRef::bind(&raw mut (*out)),
                c,
            );
            std_basic_format_parse_context_wchar_t_::advance_to(
                LvalueRef::bind(&raw mut parse),
                it.offset((1) as isize),
            );
            continue 'loop_;
        }
        it.prefix_inc();
        if ((it)
            != (std_basic_format_parse_context_wchar_t_::end(LvalueRef::bind(&raw const parse))))
            && ((*it) == (c))
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
                LvalueRef::bind(&raw mut (*out)),
                c,
            );
            std_basic_format_parse_context_wchar_t_::advance_to(
                LvalueRef::bind(&raw mut parse),
                it.offset((1) as isize),
            );
            continue 'loop_;
        }
        if ((c) == (('}' as libc::c_char) as i32)) {
            __throw_format_error_47(c"format error: unmatched \'}\' in format string".as_ptr());
        }
        if {
            temporary!(__tmp_50: std_basic_string_view_wchar_t__std_char_traits_wchar_t__ = ZeroInitialization::zero_init());
            ((std_basic_string_view_wchar_t__std_char_traits_wchar_t__::find_45(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_50,
                        std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_5_1(
                            &raw mut __tmp_50,
                            it,
                            std_basic_format_parse_context_wchar_t_::end(LvalueRef::bind(
                                &raw const parse
                            ),)
                        )
                    ))),
                ),
                (('}' as libc::c_char) as i32),
                0_usize,
            )) == (18446744073709551615 as usize))
        } {
            __unmatched_left_brace_62();
        }
        let mut id: usize = 0_usize;
        if ((*it) == (('}' as libc::c_char) as i32)) || ((*it) == ((':' as libc::c_char) as i32)) {
            id = std_basic_format_parse_context_wchar_t_::next_arg_id(LvalueRef::bind(
                &raw mut parse,
            ));
        } else {
            std_basic_format_parse_context_wchar_t_::advance_to(
                LvalueRef::bind(&raw mut parse),
                it,
            );
            object!(
                parser,
                std___format___spec_parser_wchar_t_::constructor_1(LvalueRef::bind(&mut parse))
            );
            id = std___format___spec_parser_wchar_t_::arg_id(LvalueRef::bind(&raw mut parser));
            it = parser.first;
            if ((it)
                == (std_basic_format_parse_context_wchar_t_::end(LvalueRef::bind(
                    &raw const parse,
                ))))
                || (((*it) != (('}' as libc::c_char) as i32))
                    && ((*it) != ((':' as libc::c_char) as i32)))
            {
                __invalid_arg_id_54();
            }
        }
        if ((*it) == ((':' as libc::c_char) as i32)) {
            it.prefix_inc();
        }
        std_basic_format_parse_context_wchar_t_::advance_to(LvalueRef::bind(&raw mut parse), it);
        {
            temporary!(__tmp_51: std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ = ZeroInitialization::zero_init());
            ({
                let __object = & ( * (temporary!(__tmp_51 = std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::arg ( LvalueRef::bind(&raw const context ) , id , ) ) ) ) ;
                let _context: *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_  = & mut context ;
                std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_M_format ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut parse ) , LvalueRef ::bind ( _context ) , )
            })
        };
        if ((std_basic_format_parse_context_wchar_t_::begin(LvalueRef::bind(&raw const parse)))
            == (std_basic_format_parse_context_wchar_t_::end(LvalueRef::bind(&raw const parse))))
            || ((*std_basic_format_parse_context_wchar_t_::begin(LvalueRef::bind(
                &raw const parse,
            ))) != (('}' as libc::c_char) as i32))
        {
            __unmatched_left_brace_62();
        }
        ({
            let _it: *const i32 =
                std_basic_format_parse_context_wchar_t_::begin(LvalueRef::bind(&raw const parse))
                    .offset((1) as isize);
            std_basic_format_parse_context_wchar_t_::advance_to(
                LvalueRef::bind(&raw mut parse),
                _it,
            )
        });
    }
}
pub unsafe fn __copy_122(
    text: LvalueRef<Const<Vec<libc::c_char>>>,
    mut out : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let text = (text.as_ptr() as *const Vec<libc::c_char>);
    {
        let mut __begin0: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((*text).as_ptr().cast_mut());
        let mut __end0: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((*text).as_ptr().add((*text).len() - 1).cast_mut());
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let mut c: libc::c_char =
                (*((Indirection::indirection((&mut __begin0).bind_lvalue_const())).as_ptr()
                    as *const libc::c_char));
            std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) ) , LvalueRef ::bind ( & c ) , ) ;
            std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_inc_5 ( LvalueRef::bind(&raw mut out ) , ) ;
        }
    }
    return out;
}
pub unsafe fn __copy_123(
    text: LvalueRef<Const<Vec<libc::c_char>>>,
    mut out: std_back_insert_iterator_std_vector_char__std_allocator_char___,
) -> std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    let text = (text.as_ptr() as *const Vec<libc::c_char>);
    {
        let mut __begin0: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((*text).as_ptr().cast_mut());
        let mut __end0: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((*text).as_ptr().add((*text).len() - 1).cast_mut());
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let mut c: libc::c_char =
                (*((Indirection::indirection((&mut __begin0).bind_lvalue_const())).as_ptr()
                    as *const libc::c_char));
            std_back_insert_iterator_std_vector_char__std_allocator_char___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_char__std_allocator_char___ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_char__std_allocator_char___ ) ) ) , LvalueRef ::bind ( & c ) , ) ;
            std_back_insert_iterator_std_vector_char__std_allocator_char___::operator_inc_5(
                LvalueRef::bind(&raw mut out),
            );
        }
    }
    return out;
}
pub unsafe fn __copy_124(
    text: LvalueRef<Const<Vec<libc::c_char>>>,
    mut out: *mut libc::c_char,
) -> *mut libc::c_char {
    let text = (text.as_ptr() as *const Vec<libc::c_char>);
    {
        let mut __begin0: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((*text).as_ptr().cast_mut());
        let mut __end0: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((*text).as_ptr().add((*text).len() - 1).cast_mut());
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let mut c: libc::c_char =
                (*((Indirection::indirection((&mut __begin0).bind_lvalue_const())).as_ptr()
                    as *const libc::c_char));
            (*out) = c;
            out.prefix_inc();
        }
    }
    return out;
}
impl std_basic_format_string_char__const_int_ref__const_int_ref_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 9]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
impl std_basic_format_string_char__const_int_ref__const_int_ref_ {
    pub unsafe fn constructor_1_2(this: *mut Self, text: *const [libc::c_char; 10]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__const_int_ref__const_int_ref_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__const_int_ref__const_int_ref_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this =
            (this.as_ptr() as *const std_basic_format_string_char__const_int_ref__const_int_ref_);
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 6]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = (this.as_ptr() as *const std_basic_format_string_char_);
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__int__int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 15]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
impl std_basic_format_string_char__int__int_ {
    pub unsafe fn constructor_1_2(this: *mut Self, text: *const [libc::c_char; 6]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__int__int_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__int__int_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = (this.as_ptr() as *const std_basic_format_string_char__int__int_);
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__const_char__ref_arr2arr__char_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 12]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__const_char__ref_arr2arr__char_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__const_char__ref_arr2arr__char_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this =
            (this.as_ptr() as *const std_basic_format_string_char__const_char__ref_arr2arr__char_);
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__bool__char__const_char__ref_arr4arr__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_1_1(this: *mut Self, text: *const [ libc::c_char ; 12] , ) { std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut (*this)._M_text, ( * text ) .as_ptr() ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__bool__char__const_char__ref_arr4arr__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__bool__char__const_char__ref_arr4arr__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn get ( this: LvalueRef<Const<Self>> , ) -> std_basic_string_view_char__std_char_traits_char__ { let this = (this.as_ptr() as *const std_basic_format_string_char__bool__char__const_char__ref_arr4arr__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); return ( * this ) . _M_text ;
} }
impl std_basic_format_string_char__int__int__int__int__int__int__int__int__int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 51]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__int__int__int__int__int__int__int__int__int_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__int__int__int__int__int__int__int__int__int_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = (this.as_ptr()
            as *const std_basic_format_string_char__int__int__int__int__int__int__int__int__int_);
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__int__int__int__int__int__int__int__int__int__int__int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 64]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__int__int__int__int__int__int__int__int__int__int__int_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__int__int__int__int__int__int__int__int__int__int__int_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = (this.as_ptr() as *const std_basic_format_string_char__int__int__int__int__int__int__int__int__int__int__int_ );
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__char__char__char__char__char_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 26]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__char__char__char__char__char_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__char__char__char__char__char_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this =
            (this.as_ptr() as *const std_basic_format_string_char__char__char__char__char__char_);
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__bool__bool__bool__bool__bool_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 27]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__bool__bool__bool__bool__bool_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__bool__bool__bool__bool__bool_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this =
            (this.as_ptr() as *const std_basic_format_string_char__bool__bool__bool__bool__bool_);
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__long_long__unsigned_long_long__int__short_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 12]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__long_long__unsigned_long_long__int__short_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__long_long__unsigned_long_long__int__short_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = (this.as_ptr()
            as *const std_basic_format_string_char__long_long__unsigned_long_long__int__short_);
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__unsigned_char__signed_char_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 6]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__unsigned_char__signed_char_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__unsigned_char__signed_char_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this =
            (this.as_ptr() as *const std_basic_format_string_char__unsigned_char__signed_char_);
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__double__float__double__double__double_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 15]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__double__float__double__double__double_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__double__float__double__double__double_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = (this.as_ptr()
            as *const std_basic_format_string_char__double__float__double__double__double_);
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__double__double__double__double__double__double__double__double__double_ { pub unsafe fn constructor_1_1(this: *mut Self, text: *const [ libc::c_char ; 62] , ) { std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut (*this)._M_text, ( * text ) .as_ptr() ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__double__double__double__double__double__double__double__double__double_
{
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__double__double__double__double__double__double__double__double__double_ { pub unsafe fn get ( this: LvalueRef<Const<Self>> , ) -> std_basic_string_view_char__std_char_traits_char__ { let this = (this.as_ptr() as *const std_basic_format_string_char__double__double__double__double__double__double__double__double__double_ ); return ( * this ) . _M_text ;
} }
impl std_basic_format_string_char__double__double__int__double__double__double_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 39]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__double__double__int__double__double__double_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__double__double__int__double__double__double_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = (this.as_ptr()
            as *const std_basic_format_string_char__double__double__int__double__double__double_);
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__double__double__double__double__double_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 22]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
impl std_basic_format_string_char__double__double__double__double__double_ {
    pub unsafe fn constructor_1_2(this: *mut Self, text: *const [libc::c_char; 32]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__double__double__double__double__double_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__double__double__double__double__double_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = (this.as_ptr()
            as *const std_basic_format_string_char__double__double__double__double__double_);
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__int__int__double__int__double__int__int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 26]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__int__int__double__int__double__int__int_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__int__int__double__int__double__int__int_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = (this.as_ptr()
            as *const std_basic_format_string_char__int__int__double__int__double__int__int_);
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__int__int__double__int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 19]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__int__int__double__int_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__int__int__double__int_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = (this.as_ptr() as *const std_basic_format_string_char__int__int__double__int_);
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr7arr__const_char__ref_arr7arr__const_char__ref_arr2arr_ { pub unsafe fn constructor_1_1(this: *mut Self, text: *const [ libc::c_char ; 48] , ) { std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut (*this)._M_text, ( * text ) .as_ptr() ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr7arr__const_char__ref_arr7arr__const_char__ref_arr2arr_
{
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr7arr__const_char__ref_arr7arr__const_char__ref_arr2arr_ { pub unsafe fn get ( this: LvalueRef<Const<Self>> , ) -> std_basic_string_view_char__std_char_traits_char__ { let this = (this.as_ptr() as *const std_basic_format_string_char__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr7arr__const_char__ref_arr7arr__const_char__ref_arr2arr_ ); return ( * this ) . _M_text ;
} }
impl std_basic_format_string_char__std_nullptr_t__void_ptr_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 6]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__std_nullptr_t__void_ptr_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__std_nullptr_t__void_ptr_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = (this.as_ptr() as *const std_basic_format_string_char__std_nullptr_t__void_ptr_);
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__Point__Point__Color__Color_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 21]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__Point__Point__Color__Color_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__Point__Point__Color__Color_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this =
            (this.as_ptr() as *const std_basic_format_string_char__Point__Point__Color__Color_);
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__Hex__Hex_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 12]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__Hex__Hex_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__Hex__Hex_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = (this.as_ptr() as *const std_basic_format_string_char__Hex__Hex_);
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__const_char__ref_arr3arr__int__const_char__ref_arr7arr__const_char__ref_arr10arr_ { pub unsafe fn constructor_1_1(this: *mut Self, text: *const [ libc::c_char ; 27] , ) { std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut (*this)._M_text, ( * text ) .as_ptr() ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__const_char__ref_arr3arr__int__const_char__ref_arr7arr__const_char__ref_arr10arr_
{
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__const_char__ref_arr3arr__int__const_char__ref_arr7arr__const_char__ref_arr10arr_ { pub unsafe fn get ( this: LvalueRef<Const<Self>> , ) -> std_basic_string_view_char__std_char_traits_char__ { let this = (this.as_ptr() as *const std_basic_format_string_char__const_char__ref_arr3arr__int__const_char__ref_arr7arr__const_char__ref_arr10arr_ ); return ( * this ) . _M_text ;
} }
impl std_basic_format_string_char____int128__unsigned___int128_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 8]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char____int128__unsigned___int128_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char____int128__unsigned___int128_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this =
            (this.as_ptr() as *const std_basic_format_string_char____int128__unsigned___int128_);
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__int__bool__double_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 18]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__int__bool__double_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__int__bool__double_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = (this.as_ptr() as *const std_basic_format_string_char__int__bool__double_);
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__std_basic_string_view_char__std_char_traits_char___ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 3]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__std_basic_string_view_char__std_char_traits_char___ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__std_basic_string_view_char__std_char_traits_char___ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = (this.as_ptr() as *const std_basic_format_string_char__std_basic_string_view_char__std_char_traits_char___ );
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 3]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
impl std_basic_format_string_char__int_ {
    pub unsafe fn constructor_1_2(this: *mut Self, text: *const [libc::c_char; 6]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__int_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__int_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = (this.as_ptr() as *const std_basic_format_string_char__int_);
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__double_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 3]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
impl std_basic_format_string_char__double_ {
    pub unsafe fn constructor_1_2(this: *mut Self, text: *const [libc::c_char; 8]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__double_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__double_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = (this.as_ptr() as *const std_basic_format_string_char__double_);
        return (*this)._M_text;
    }
}
impl std_basic_format_string_wchar_t__int__const_wchar_t__ref_arr3arr__double_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [i32; 12]) {
        std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_wchar_t__int__const_wchar_t__ref_arr3arr__double_ {
    _M_text: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
}
impl std_basic_format_string_wchar_t__int__const_wchar_t__ref_arr3arr__double_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
        let this = (this.as_ptr()
            as *const std_basic_format_string_wchar_t__int__const_wchar_t__ref_arr3arr__double_);
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__double_ref_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 5]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__double_ref_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__double_ref_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = (this.as_ptr() as *const std_basic_format_string_char__double_ref_);
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__double__double__double_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 21]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__double__double__double_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__double__double__double_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = (this.as_ptr() as *const std_basic_format_string_char__double__double__double_);
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__double__double_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 10]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__double__double_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__double__double_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = (this.as_ptr() as *const std_basic_format_string_char__double__double_);
        return (*this)._M_text;
    }
}
pub unsafe fn vformat_125(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_string_view_char__std_char_traits_char__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
) {
    let mut out: Vec<libc::c_char> = vec![0];
    let _dtor_out = DestroyGuard::new(&raw mut out);
    __format_to_120(LvalueRef::bind(&mut out), format, args);
    __return.write(std::mem::replace((&mut out), vec![0]));
    return;
}
pub unsafe fn vformat_126(
    __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    mut format: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__,
) {
    object!(
        out,
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
        )
    );
    __format_to_121(LvalueRef::bind(&mut out), format, args);
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(
        __return,
        RvalueRef::bind(&mut out),
    );
    return;
}
pub unsafe fn format_127(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__double_ref_,
    args: LvalueRef<f64>,
) {
    let args = (args.as_ptr() as *mut f64);
    {
        temporary!(__tmp_52: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
        vformat_125(
            __return,
            std_basic_format_string_char__double_ref_::get(LvalueRef::bind(&raw const format)),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_10(&raw mut __v, LvalueRef::bind(temporary!(__tmp_52 = make_format_args_112 ( LvalueRef ::bind ( args ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_128(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char_,
) {
    {
        temporary!(__tmp_53: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ = ZeroInitialization::zero_init());
        vformat_125(
            __return,
            std_basic_format_string_char_::get(LvalueRef::bind(&raw const format)),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_53 = make_format_args_87 ( ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_129(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__int__int_,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
) {
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        temporary!(__tmp_54: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ = ZeroInitialization::zero_init());
        vformat_125(
            __return,
            std_basic_format_string_char__int__int_::get(LvalueRef::bind(&raw const format)),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_54 = make_format_args_88 ( LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_130(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__const_char__ref_arr2arr__char_,
    args_1: *const [libc::c_char; 2],
    args_2: RvalueRef<libc::c_char>,
) {
    let args_2 = (args_2.as_ptr() as *mut libc::c_char);
    {
        temporary!(__tmp_55: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ = ZeroInitialization::zero_init());
        vformat_125(
            __return,
            std_basic_format_string_char__const_char__ref_arr2arr__char_::get(LvalueRef::bind(
                &raw const format,
            )),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_55 = make_format_args_89 ( args_1 , LvalueRef ::bind ( args_2 ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_131(
    __return: *mut Vec<libc::c_char>,
    mut format : std_basic_format_string_char__bool__char__const_char__ref_arr4arr__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    args_1: RvalueRef<bool>,
    args_2: RvalueRef<libc::c_char>,
    args_3: *const [libc::c_char; 4],
    args_4: RvalueRef<Vec<libc::c_char>>,
) {
    let args_1 = (args_1.as_ptr() as *mut bool);
    let args_2 = (args_2.as_ptr() as *mut libc::c_char);
    let args_4 = (args_4.as_ptr() as *mut Vec<libc::c_char>);
    {
        temporary!(__tmp_56: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ = ZeroInitialization::zero_init());
        vformat_125 ( __return , std_basic_format_string_char__bool__char__const_char__ref_arr4arr__std_basic_string_char__std_char_traits_char___std_allocator_char___::get ( LvalueRef::bind(&raw const format ) , ) , { let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init(); std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_3(&raw mut __v, LvalueRef::bind(temporary!(__tmp_56 = make_format_args_90 ( LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , args_3 , LvalueRef ::bind ( args_4 ) , ) ) )) ;
__v } , )
    };
    return;
}
pub unsafe fn format_132(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__int__int__int__int__int__int__int__int__int_,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i32>,
    args_4: RvalueRef<i32>,
    args_5: RvalueRef<i32>,
    args_6: RvalueRef<i32>,
    args_7: RvalueRef<i32>,
    args_8: RvalueRef<i32>,
    args_9: RvalueRef<i32>,
) {
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    let args_3 = (args_3.as_ptr() as *mut i32);
    let args_4 = (args_4.as_ptr() as *mut i32);
    let args_5 = (args_5.as_ptr() as *mut i32);
    let args_6 = (args_6.as_ptr() as *mut i32);
    let args_7 = (args_7.as_ptr() as *mut i32);
    let args_8 = (args_8.as_ptr() as *mut i32);
    let args_9 = (args_9.as_ptr() as *mut i32);
    {
        temporary!(__tmp_57: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___9_ = ZeroInitialization::zero_init());
        vformat_125(
            __return,
            std_basic_format_string_char__int__int__int__int__int__int__int__int__int_::get(
                LvalueRef::bind(&raw const format),
            ),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_4(&raw mut __v, LvalueRef::bind(temporary!(__tmp_57 = make_format_args_91 ( LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , LvalueRef ::bind ( args_3 ) , LvalueRef ::bind ( args_4 ) , LvalueRef ::bind ( args_5 ) , LvalueRef ::bind ( args_6 ) , LvalueRef ::bind ( args_7 ) , LvalueRef ::bind ( args_8 ) , LvalueRef ::bind ( args_9 ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_133(
    __return: *mut Vec<libc::c_char>,
    mut format : std_basic_format_string_char__int__int__int__int__int__int__int__int__int__int__int_,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i32>,
    args_4: RvalueRef<i32>,
    args_5: RvalueRef<i32>,
    args_6: RvalueRef<i32>,
    args_7: RvalueRef<i32>,
    args_8: RvalueRef<i32>,
    args_9: RvalueRef<i32>,
    args_10: RvalueRef<i32>,
    args_11: RvalueRef<i32>,
) {
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    let args_3 = (args_3.as_ptr() as *mut i32);
    let args_4 = (args_4.as_ptr() as *mut i32);
    let args_5 = (args_5.as_ptr() as *mut i32);
    let args_6 = (args_6.as_ptr() as *mut i32);
    let args_7 = (args_7.as_ptr() as *mut i32);
    let args_8 = (args_8.as_ptr() as *mut i32);
    let args_9 = (args_9.as_ptr() as *mut i32);
    let args_10 = (args_10.as_ptr() as *mut i32);
    let args_11 = (args_11.as_ptr() as *mut i32);
    {
        temporary!(__tmp_58: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___11_ = ZeroInitialization::zero_init());
        vformat_125 ( __return , std_basic_format_string_char__int__int__int__int__int__int__int__int__int__int__int_::get ( LvalueRef::bind(&raw const format ) , ) , { let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init(); std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_5(&raw mut __v, LvalueRef::bind(temporary!(__tmp_58 = make_format_args_92 ( LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , LvalueRef ::bind ( args_3 ) , LvalueRef ::bind ( args_4 ) , LvalueRef ::bind ( args_5 ) , LvalueRef ::bind ( args_6 ) , LvalueRef ::bind ( args_7 ) , LvalueRef ::bind ( args_8 ) , LvalueRef ::bind ( args_9 ) , LvalueRef ::bind ( args_10 ) , LvalueRef ::bind ( args_11 ) , ) ) )) ;
__v } , )
    };
    return;
}
pub unsafe fn format_134(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__char__char__char__char__char_,
    args_1: RvalueRef<libc::c_char>,
    args_2: RvalueRef<libc::c_char>,
    args_3: RvalueRef<libc::c_char>,
    args_4: RvalueRef<libc::c_char>,
    args_5: RvalueRef<libc::c_char>,
) {
    let args_1 = (args_1.as_ptr() as *mut libc::c_char);
    let args_2 = (args_2.as_ptr() as *mut libc::c_char);
    let args_3 = (args_3.as_ptr() as *mut libc::c_char);
    let args_4 = (args_4.as_ptr() as *mut libc::c_char);
    let args_5 = (args_5.as_ptr() as *mut libc::c_char);
    {
        temporary!(__tmp_59: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_ = ZeroInitialization::zero_init());
        vformat_125(
            __return,
            std_basic_format_string_char__char__char__char__char__char_::get(LvalueRef::bind(
                &raw const format,
            )),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_6(&raw mut __v, LvalueRef::bind(temporary!(__tmp_59 = make_format_args_93 ( LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , LvalueRef ::bind ( args_3 ) , LvalueRef ::bind ( args_4 ) , LvalueRef ::bind ( args_5 ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_135(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__bool__bool__bool__bool__bool_,
    args_1: RvalueRef<bool>,
    args_2: RvalueRef<bool>,
    args_3: RvalueRef<bool>,
    args_4: RvalueRef<bool>,
    args_5: RvalueRef<bool>,
) {
    let args_1 = (args_1.as_ptr() as *mut bool);
    let args_2 = (args_2.as_ptr() as *mut bool);
    let args_3 = (args_3.as_ptr() as *mut bool);
    let args_4 = (args_4.as_ptr() as *mut bool);
    let args_5 = (args_5.as_ptr() as *mut bool);
    {
        temporary!(__tmp_60: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_ = ZeroInitialization::zero_init());
        vformat_125(
            __return,
            std_basic_format_string_char__bool__bool__bool__bool__bool_::get(LvalueRef::bind(
                &raw const format,
            )),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_6(&raw mut __v, LvalueRef::bind(temporary!(__tmp_60 = make_format_args_94 ( LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , LvalueRef ::bind ( args_3 ) , LvalueRef ::bind ( args_4 ) , LvalueRef ::bind ( args_5 ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_136(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__long_long__unsigned_long_long__int__short_,
    args_1: RvalueRef<i64>,
    args_2: RvalueRef<u64>,
    args_3: RvalueRef<i32>,
    args_4: RvalueRef<i16>,
) {
    let args_1 = (args_1.as_ptr() as *mut i64);
    let args_2 = (args_2.as_ptr() as *mut u64);
    let args_3 = (args_3.as_ptr() as *mut i32);
    let args_4 = (args_4.as_ptr() as *mut i16);
    {
        temporary!(__tmp_61: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ = ZeroInitialization::zero_init());
        vformat_125(
            __return,
            std_basic_format_string_char__long_long__unsigned_long_long__int__short_::get(
                LvalueRef::bind(&raw const format),
            ),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_3(&raw mut __v, LvalueRef::bind(temporary!(__tmp_61 = make_format_args_95 ( LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , LvalueRef ::bind ( args_3 ) , LvalueRef ::bind ( args_4 ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_137(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__unsigned_char__signed_char_,
    args_1: RvalueRef<u8>,
    args_2: RvalueRef<i8>,
) {
    let args_1 = (args_1.as_ptr() as *mut u8);
    let args_2 = (args_2.as_ptr() as *mut i8);
    {
        temporary!(__tmp_62: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ = ZeroInitialization::zero_init());
        vformat_125(
            __return,
            std_basic_format_string_char__unsigned_char__signed_char_::get(LvalueRef::bind(
                &raw const format,
            )),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_62 = make_format_args_96 ( LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_138(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__double__float__double__double__double_,
    args_1: RvalueRef<f64>,
    args_2: RvalueRef<f32>,
    args_3: RvalueRef<f64>,
    args_4: RvalueRef<f64>,
    args_5: RvalueRef<f64>,
) {
    let args_1 = (args_1.as_ptr() as *mut f64);
    let args_2 = (args_2.as_ptr() as *mut f32);
    let args_3 = (args_3.as_ptr() as *mut f64);
    let args_4 = (args_4.as_ptr() as *mut f64);
    let args_5 = (args_5.as_ptr() as *mut f64);
    {
        temporary!(__tmp_63: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_ = ZeroInitialization::zero_init());
        vformat_125(
            __return,
            std_basic_format_string_char__double__float__double__double__double_::get(
                LvalueRef::bind(&raw const format),
            ),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_6(&raw mut __v, LvalueRef::bind(temporary!(__tmp_63 = make_format_args_97 ( LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , LvalueRef ::bind ( args_3 ) , LvalueRef ::bind ( args_4 ) , LvalueRef ::bind ( args_5 ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_139(
    __return: *mut Vec<libc::c_char>,
    mut format : std_basic_format_string_char__double__double__double__double__double__double__double__double__double_,
    args_1: RvalueRef<f64>,
    args_2: RvalueRef<f64>,
    args_3: RvalueRef<f64>,
    args_4: RvalueRef<f64>,
    args_5: RvalueRef<f64>,
    args_6: RvalueRef<f64>,
    args_7: RvalueRef<f64>,
    args_8: RvalueRef<f64>,
    args_9: RvalueRef<f64>,
) {
    let args_1 = (args_1.as_ptr() as *mut f64);
    let args_2 = (args_2.as_ptr() as *mut f64);
    let args_3 = (args_3.as_ptr() as *mut f64);
    let args_4 = (args_4.as_ptr() as *mut f64);
    let args_5 = (args_5.as_ptr() as *mut f64);
    let args_6 = (args_6.as_ptr() as *mut f64);
    let args_7 = (args_7.as_ptr() as *mut f64);
    let args_8 = (args_8.as_ptr() as *mut f64);
    let args_9 = (args_9.as_ptr() as *mut f64);
    {
        temporary!(__tmp_64: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___9_ = ZeroInitialization::zero_init());
        vformat_125 ( __return , std_basic_format_string_char__double__double__double__double__double__double__double__double__double_::get ( LvalueRef::bind(&raw const format ) , ) , { let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init(); std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_4(&raw mut __v, LvalueRef::bind(temporary!(__tmp_64 = make_format_args_98 ( LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , LvalueRef ::bind ( args_3 ) , LvalueRef ::bind ( args_4 ) , LvalueRef ::bind ( args_5 ) , LvalueRef ::bind ( args_6 ) , LvalueRef ::bind ( args_7 ) , LvalueRef ::bind ( args_8 ) , LvalueRef ::bind ( args_9 ) , ) ) )) ;
__v } , )
    };
    return;
}
pub unsafe fn format_140(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__double__double__int__double__double__double_,
    args_1: RvalueRef<f64>,
    args_2: RvalueRef<f64>,
    args_3: RvalueRef<i32>,
    args_4: RvalueRef<f64>,
    args_5: RvalueRef<f64>,
    args_6: RvalueRef<f64>,
) {
    let args_1 = (args_1.as_ptr() as *mut f64);
    let args_2 = (args_2.as_ptr() as *mut f64);
    let args_3 = (args_3.as_ptr() as *mut i32);
    let args_4 = (args_4.as_ptr() as *mut f64);
    let args_5 = (args_5.as_ptr() as *mut f64);
    let args_6 = (args_6.as_ptr() as *mut f64);
    {
        temporary!(__tmp_65: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___6_ = ZeroInitialization::zero_init());
        vformat_125(
            __return,
            std_basic_format_string_char__double__double__int__double__double__double_::get(
                LvalueRef::bind(&raw const format),
            ),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_7(&raw mut __v, LvalueRef::bind(temporary!(__tmp_65 = make_format_args_99 ( LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , LvalueRef ::bind ( args_3 ) , LvalueRef ::bind ( args_4 ) , LvalueRef ::bind ( args_5 ) , LvalueRef ::bind ( args_6 ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_141(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__double__double__double__double__double_,
    args_1: RvalueRef<f64>,
    args_2: RvalueRef<f64>,
    args_3: RvalueRef<f64>,
    args_4: RvalueRef<f64>,
    args_5: RvalueRef<f64>,
) {
    let args_1 = (args_1.as_ptr() as *mut f64);
    let args_2 = (args_2.as_ptr() as *mut f64);
    let args_3 = (args_3.as_ptr() as *mut f64);
    let args_4 = (args_4.as_ptr() as *mut f64);
    let args_5 = (args_5.as_ptr() as *mut f64);
    {
        temporary!(__tmp_66: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_ = ZeroInitialization::zero_init());
        vformat_125(
            __return,
            std_basic_format_string_char__double__double__double__double__double_::get(
                LvalueRef::bind(&raw const format),
            ),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_6(&raw mut __v, LvalueRef::bind(temporary!(__tmp_66 = make_format_args_100 ( LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , LvalueRef ::bind ( args_3 ) , LvalueRef ::bind ( args_4 ) , LvalueRef ::bind ( args_5 ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_142(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__int__int__double__int__double__int__int_,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<f64>,
    args_4: RvalueRef<i32>,
    args_5: RvalueRef<f64>,
    args_6: RvalueRef<i32>,
    args_7: RvalueRef<i32>,
) {
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    let args_3 = (args_3.as_ptr() as *mut f64);
    let args_4 = (args_4.as_ptr() as *mut i32);
    let args_5 = (args_5.as_ptr() as *mut f64);
    let args_6 = (args_6.as_ptr() as *mut i32);
    let args_7 = (args_7.as_ptr() as *mut i32);
    {
        temporary!(__tmp_67: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___7_ = ZeroInitialization::zero_init());
        vformat_125(
            __return,
            std_basic_format_string_char__int__int__double__int__double__int__int_::get(
                LvalueRef::bind(&raw const format),
            ),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_8(&raw mut __v, LvalueRef::bind(temporary!(__tmp_67 = make_format_args_101 ( LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , LvalueRef ::bind ( args_3 ) , LvalueRef ::bind ( args_4 ) , LvalueRef ::bind ( args_5 ) , LvalueRef ::bind ( args_6 ) , LvalueRef ::bind ( args_7 ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_143(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__int__int__double__int_,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<f64>,
    args_4: RvalueRef<i32>,
) {
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    let args_3 = (args_3.as_ptr() as *mut f64);
    let args_4 = (args_4.as_ptr() as *mut i32);
    {
        temporary!(__tmp_68: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ = ZeroInitialization::zero_init());
        vformat_125(
            __return,
            std_basic_format_string_char__int__int__double__int_::get(LvalueRef::bind(
                &raw const format,
            )),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_3(&raw mut __v, LvalueRef::bind(temporary!(__tmp_68 = make_format_args_102 ( LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , LvalueRef ::bind ( args_3 ) , LvalueRef ::bind ( args_4 ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_144(
    __return: *mut Vec<libc::c_char>,
    mut format : std_basic_format_string_char__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr7arr__const_char__ref_arr7arr__const_char__ref_arr2arr_,
    args_1: *const [libc::c_char; 4],
    args_2: *const [libc::c_char; 4],
    args_3: *const [libc::c_char; 4],
    args_4: *const [libc::c_char; 4],
    args_5: *const [libc::c_char; 7],
    args_6: *const [libc::c_char; 7],
    args_7: *const [libc::c_char; 2],
) {
    {
        temporary!(__tmp_69: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___7_ = ZeroInitialization::zero_init());
        vformat_125 ( __return , std_basic_format_string_char__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr7arr__const_char__ref_arr7arr__const_char__ref_arr2arr_::get ( LvalueRef::bind(&raw const format ) , ) , { let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init(); std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_8(&raw mut __v, LvalueRef::bind(temporary!(__tmp_69 = make_format_args_103 ( args_1 , args_2 , args_3 , args_4 , args_5 , args_6 , args_7 , ) ) )) ;
__v } , )
    };
    return;
}
pub unsafe fn format_145(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__std_nullptr_t__void_ptr_,
    args_1: RvalueRef<*mut ::libc::c_void>,
    args_2: RvalueRef<*mut ::libc::c_void>,
) {
    let args_1 = (args_1.as_ptr() as *mut *mut ::libc::c_void);
    let args_2 = (args_2.as_ptr() as *mut *mut ::libc::c_void);
    {
        temporary!(__tmp_70: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ = ZeroInitialization::zero_init());
        vformat_125(
            __return,
            std_basic_format_string_char__std_nullptr_t__void_ptr_::get(LvalueRef::bind(
                &raw const format,
            )),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_70 = make_format_args_104 ( LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_146(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__Point__Point__Color__Color_,
    args_1: RvalueRef<Point>,
    args_2: RvalueRef<Point>,
    args_3: RvalueRef<Color>,
    args_4: RvalueRef<Color>,
) {
    let args_1 = (args_1.as_ptr() as *mut Point);
    let args_2 = (args_2.as_ptr() as *mut Point);
    let args_3 = (args_3.as_ptr() as *mut Color);
    let args_4 = (args_4.as_ptr() as *mut Color);
    {
        temporary!(__tmp_71: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ = ZeroInitialization::zero_init());
        vformat_125(
            __return,
            std_basic_format_string_char__Point__Point__Color__Color_::get(LvalueRef::bind(
                &raw const format,
            )),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_3(&raw mut __v, LvalueRef::bind(temporary!(__tmp_71 = make_format_args_105 ( LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , LvalueRef ::bind ( args_3 ) , LvalueRef ::bind ( args_4 ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_147(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__Hex__Hex_,
    args_1: RvalueRef<Hex>,
    args_2: RvalueRef<Hex>,
) {
    let args_1 = (args_1.as_ptr() as *mut Hex);
    let args_2 = (args_2.as_ptr() as *mut Hex);
    {
        temporary!(__tmp_72: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ = ZeroInitialization::zero_init());
        vformat_125(
            __return,
            std_basic_format_string_char__Hex__Hex_::get(LvalueRef::bind(&raw const format)),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_72 = make_format_args_106 ( LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_148(
    __return: *mut Vec<libc::c_char>,
    mut format : std_basic_format_string_char__const_char__ref_arr3arr__int__const_char__ref_arr7arr__const_char__ref_arr10arr_,
    args_1: *const [libc::c_char; 3],
    args_2: RvalueRef<i32>,
    args_3: *const [libc::c_char; 7],
    args_4: *const [libc::c_char; 10],
) {
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        temporary!(__tmp_73: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ = ZeroInitialization::zero_init());
        vformat_125 ( __return , std_basic_format_string_char__const_char__ref_arr3arr__int__const_char__ref_arr7arr__const_char__ref_arr10arr_::get ( LvalueRef::bind(&raw const format ) , ) , { let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init(); std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_3(&raw mut __v, LvalueRef::bind(temporary!(__tmp_73 = make_format_args_107 ( args_1 , LvalueRef ::bind ( args_2 ) , args_3 , args_4 , ) ) )) ;
__v } , )
    };
    return;
}
pub unsafe fn format_149(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char____int128__unsigned___int128_,
    args_1: RvalueRef<i128>,
    args_2: RvalueRef<u128>,
) {
    let args_1 = (args_1.as_ptr() as *mut i128);
    let args_2 = (args_2.as_ptr() as *mut u128);
    {
        temporary!(__tmp_74: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ = ZeroInitialization::zero_init());
        vformat_125(
            __return,
            std_basic_format_string_char____int128__unsigned___int128_::get(LvalueRef::bind(
                &raw const format,
            )),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_74 = make_format_args_108 ( LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_150(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__int__bool__double_,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<bool>,
    args_3: RvalueRef<f64>,
) {
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut bool);
    let args_3 = (args_3.as_ptr() as *mut f64);
    {
        temporary!(__tmp_75: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___3_ = ZeroInitialization::zero_init());
        vformat_125(
            __return,
            std_basic_format_string_char__int__bool__double_::get(LvalueRef::bind(
                &raw const format,
            )),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_9(&raw mut __v, LvalueRef::bind(temporary!(__tmp_75 = make_format_args_109 ( LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , LvalueRef ::bind ( args_3 ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_151(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__std_basic_string_view_char__std_char_traits_char___,
    args: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
) {
    let args = (args.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__);
    {
        temporary!(__tmp_76: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
        vformat_125(
            __return,
            std_basic_format_string_char__std_basic_string_view_char__std_char_traits_char___::get(
                LvalueRef::bind(&raw const format),
            ),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_10(&raw mut __v, LvalueRef::bind(temporary!(__tmp_76 = make_format_args_110 ( LvalueRef ::bind ( args ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_152(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__double_,
    args: RvalueRef<f64>,
) {
    let args = (args.as_ptr() as *mut f64);
    {
        temporary!(__tmp_77: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
        vformat_125(
            __return,
            std_basic_format_string_char__double_::get(LvalueRef::bind(&raw const format)),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_10(&raw mut __v, LvalueRef::bind(temporary!(__tmp_77 = make_format_args_112 ( LvalueRef ::bind ( args ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_153(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__double__double__double_,
    args_1: RvalueRef<f64>,
    args_2: RvalueRef<f64>,
    args_3: RvalueRef<f64>,
) {
    let args_1 = (args_1.as_ptr() as *mut f64);
    let args_2 = (args_2.as_ptr() as *mut f64);
    let args_3 = (args_3.as_ptr() as *mut f64);
    {
        temporary!(__tmp_78: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___3_ = ZeroInitialization::zero_init());
        vformat_125(
            __return,
            std_basic_format_string_char__double__double__double_::get(LvalueRef::bind(
                &raw const format,
            )),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_9(&raw mut __v, LvalueRef::bind(temporary!(__tmp_78 = make_format_args_117 ( LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , LvalueRef ::bind ( args_3 ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_154(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__double__double_,
    args_1: RvalueRef<f64>,
    args_2: RvalueRef<f64>,
) {
    let args_1 = (args_1.as_ptr() as *mut f64);
    let args_2 = (args_2.as_ptr() as *mut f64);
    {
        temporary!(__tmp_79: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ = ZeroInitialization::zero_init());
        vformat_125(
            __return,
            std_basic_format_string_char__double__double_::get(LvalueRef::bind(&raw const format)),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_79 = make_format_args_118 ( LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_155(
    __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    mut format: std_basic_format_string_wchar_t__int__const_wchar_t__ref_arr3arr__double_,
    args_1: RvalueRef<i32>,
    args_2: *const [i32; 3],
    args_3: RvalueRef<f64>,
) {
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_3 = (args_3.as_ptr() as *mut f64);
    {
        temporary!(__tmp_80: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t___3_ = ZeroInitialization::zero_init());
        vformat_126(
            __return,
            std_basic_format_string_wchar_t__int__const_wchar_t__ref_arr3arr__double_::get(
                LvalueRef::bind(&raw const format),
            ),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_80 = make_wformat_args_119 ( LvalueRef ::bind ( args_1 ) , args_2 , LvalueRef ::bind ( args_3 ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn vformat_to_156(
    mut out : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    mut format: std_basic_string_view_char__std_char_traits_char__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    return {
        temporary!(__tmp_81: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_81, vformat_125(&raw mut __tmp_81, format, args,));
            __copy_122(LvalueRef::bind(&mut __tmp_81), out)
        })
    };
}
pub unsafe fn vformat_to_157(
    mut out: std_back_insert_iterator_std_vector_char__std_allocator_char___,
    mut format: std_basic_string_view_char__std_char_traits_char__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
) -> std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    return {
        temporary!(__tmp_82: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_82, vformat_125(&raw mut __tmp_82, format, args,));
            __copy_123(LvalueRef::bind(&mut __tmp_82), out)
        })
    };
}
pub unsafe fn vformat_to_158(
    mut out: *mut libc::c_char,
    mut format: std_basic_string_view_char__std_char_traits_char__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
) -> *mut libc::c_char {
    return {
        temporary!(__tmp_83: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_83, vformat_125(&raw mut __tmp_83, format, args,));
            __copy_124(LvalueRef::bind(&mut __tmp_83), out)
        })
    };
}
pub unsafe fn format_to_48(
    mut out : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    mut format: std_basic_format_string_char__const_int_ref__const_int_ref_,
    args_2: LvalueRef<Const<i32>>,
    args_3: LvalueRef<Const<i32>>,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let args_2 = (args_2.as_ptr() as *const i32);
    let args_3 = (args_3.as_ptr() as *const i32);
    return {
        temporary!(__tmp_84: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ = ZeroInitialization::zero_init());
        vformat_to_156(
            out,
            std_basic_format_string_char__const_int_ref__const_int_ref_::get(LvalueRef::bind(
                &raw const format,
            )),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_84 = make_format_args_86 ( LvalueRef ::bind ( args_2 ) , LvalueRef ::bind ( args_3 ) , ) ) )) ;
                __v
            },
        )
    };
}
pub unsafe fn format_to_159(
    mut out : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    mut format: std_basic_format_string_char__int__int_,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let args_2 = (args_2.as_ptr() as *mut i32);
    let args_3 = (args_3.as_ptr() as *mut i32);
    return {
        temporary!(__tmp_85: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ = ZeroInitialization::zero_init());
        vformat_to_156(
            out,
            std_basic_format_string_char__int__int_::get(LvalueRef::bind(&raw const format)),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_85 = make_format_args_88 ( LvalueRef ::bind ( args_2 ) , LvalueRef ::bind ( args_3 ) , ) ) )) ;
                __v
            },
        )
    };
}
pub unsafe fn format_to_160(
    mut out: std_back_insert_iterator_std_vector_char__std_allocator_char___,
    mut format: std_basic_format_string_char__double_,
    args: RvalueRef<f64>,
) -> std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    let args = (args.as_ptr() as *mut f64);
    return {
        temporary!(__tmp_86: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
        vformat_to_157(
            out,
            std_basic_format_string_char__double_::get(LvalueRef::bind(&raw const format)),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_10(&raw mut __v, LvalueRef::bind(temporary!(__tmp_86 = make_format_args_112 ( LvalueRef ::bind ( args ) , ) ) )) ;
                __v
            },
        )
    };
}
pub unsafe fn format_to_161(
    mut out: *mut libc::c_char,
    mut format: std_basic_format_string_char__int_,
    args: RvalueRef<i32>,
) -> *mut libc::c_char {
    let args = (args.as_ptr() as *mut i32);
    return {
        temporary!(__tmp_87: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
        vformat_to_158(
            out,
            std_basic_format_string_char__int_::get(LvalueRef::bind(&raw const format)),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_10(&raw mut __v, LvalueRef::bind(temporary!(__tmp_87 = make_format_args_111 ( LvalueRef ::bind ( args ) , ) ) )) ;
                __v
            },
        )
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_format_to_n_result_char_ptr_ {
    pub out: *mut libc::c_char,
    pub size: isize,
}
pub unsafe fn __copy_n_162(
    text: LvalueRef<Const<Vec<libc::c_char>>>,
    mut out: *mut libc::c_char,
    mut n: isize,
) -> std_format_to_n_result_char_ptr_ {
    let text = (text.as_ptr() as *const Vec<libc::c_char>);
    let mut size: isize = (((*text).len() - 1) as isize);
    {
        let mut i: isize = 0_isize;
        'loop_: while ((i) < (n)) && ((i) < (size)) {
            'for_body: {
                (*out) = (&(*text))[(i as usize)];
                out.prefix_inc();
            }
            i.prefix_inc();
        }
    }
    return std_format_to_n_result_char_ptr_ {
        out: out,
        size: size,
    };
}
pub unsafe fn format_to_n_163(
    mut out: *mut libc::c_char,
    mut n: isize,
    mut format: std_basic_format_string_char__int_,
    args: RvalueRef<i32>,
) -> std_format_to_n_result_char_ptr_ {
    let args = (args.as_ptr() as *mut i32);
    return {
        temporary!(__tmp_89: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
        temporary!(__tmp_88: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_88,
                vformat_125(
                    &raw mut __tmp_88,
                    std_basic_format_string_char__int_::get(LvalueRef::bind(&raw const format),),
                    {
                        let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                        std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_10(&raw mut __v, LvalueRef::bind(temporary!(__tmp_89 = make_format_args_111 ( LvalueRef ::bind ( args ) , ) ) )) ;
                        __v
                    },
                )
            );
            __copy_n_162(LvalueRef::bind(&mut __tmp_88), out, n)
        })
    };
}
pub unsafe fn formatted_size_164(
    mut format: std_basic_format_string_char__int_,
    args: RvalueRef<i32>,
) -> usize {
    let args = (args.as_ptr() as *mut i32);
    return {
        temporary!(__tmp_91: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
        temporary!(__tmp_90: Vec<libc::c_char> = ZeroInitialization::zero_init());
        (((*temporary!(__tmp_90, vformat_125 ( &raw mut __tmp_90 , std_basic_format_string_char__int_::get ( LvalueRef::bind(&raw const format ) , ) , { let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init(); std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_10(&raw mut __v, LvalueRef::bind(temporary!(__tmp_91 = make_format_args_111 ( LvalueRef ::bind ( args ) , ) ) )) ;
__v } , ) ) ) ).len() - 1)
    };
}
pub unsafe fn p_165(mut f: std_basic_format_string_char_) {
    object!(s, (Vec<libc::c_char>), |s| format_128(s, f,));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_ptr()));
}
pub unsafe fn p_166(
    mut f: std_basic_format_string_char__int__int_,
    a_1: RvalueRef<i32>,
    a_2: RvalueRef<i32>,
) {
    let a_1 = (a_1.as_ptr() as *mut i32);
    let a_2 = (a_2.as_ptr() as *mut i32);
    object!(s, (Vec<libc::c_char>), |s| ({
        let _args_1: *mut i32 = a_1;
        let _args_2: *mut i32 = a_2;
        format_129(s, f, RvalueRef::bind(_args_1), RvalueRef::bind(_args_2))
    }));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_ptr()));
}
pub unsafe fn p_167(
    mut f: std_basic_format_string_char__const_char__ref_arr2arr__char_,
    a_1: *const [libc::c_char; 2],
    a_2: RvalueRef<libc::c_char>,
) {
    let a_2 = (a_2.as_ptr() as *mut libc::c_char);
    object!(s, (Vec<libc::c_char>), |s| format_130(
        s,
        f,
        a_1,
        RvalueRef::bind(a_2),
    ));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_ptr()));
}
pub unsafe fn p_168(
    mut f : std_basic_format_string_char__bool__char__const_char__ref_arr4arr__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    a_1: RvalueRef<bool>,
    a_2: RvalueRef<libc::c_char>,
    a_3: *const [libc::c_char; 4],
    a_4: RvalueRef<Vec<libc::c_char>>,
) {
    let a_1 = (a_1.as_ptr() as *mut bool);
    let a_2 = (a_2.as_ptr() as *mut libc::c_char);
    let a_4 = (a_4.as_ptr() as *mut Vec<libc::c_char>);
    object!(s, (Vec<libc::c_char>), |s| format_131(
        s,
        f,
        RvalueRef::bind(a_1),
        RvalueRef::bind(a_2),
        a_3,
        RvalueRef::bind(a_4),
    ));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_ptr()));
}
pub unsafe fn p_169(
    mut f: std_basic_format_string_char__int__int__int__int__int__int__int__int__int_,
    a_1: RvalueRef<i32>,
    a_2: RvalueRef<i32>,
    a_3: RvalueRef<i32>,
    a_4: RvalueRef<i32>,
    a_5: RvalueRef<i32>,
    a_6: RvalueRef<i32>,
    a_7: RvalueRef<i32>,
    a_8: RvalueRef<i32>,
    a_9: RvalueRef<i32>,
) {
    let a_1 = (a_1.as_ptr() as *mut i32);
    let a_2 = (a_2.as_ptr() as *mut i32);
    let a_3 = (a_3.as_ptr() as *mut i32);
    let a_4 = (a_4.as_ptr() as *mut i32);
    let a_5 = (a_5.as_ptr() as *mut i32);
    let a_6 = (a_6.as_ptr() as *mut i32);
    let a_7 = (a_7.as_ptr() as *mut i32);
    let a_8 = (a_8.as_ptr() as *mut i32);
    let a_9 = (a_9.as_ptr() as *mut i32);
    object!(s, (Vec<libc::c_char>), |s| ({
        let _args_1: *mut i32 = a_1;
        let _args_2: *mut i32 = a_2;
        let _args_3: *mut i32 = a_3;
        let _args_4: *mut i32 = a_4;
        let _args_5: *mut i32 = a_5;
        let _args_6: *mut i32 = a_6;
        let _args_7: *mut i32 = a_7;
        let _args_8: *mut i32 = a_8;
        let _args_9: *mut i32 = a_9;
        format_132(
            s,
            f,
            RvalueRef::bind(_args_1),
            RvalueRef::bind(_args_2),
            RvalueRef::bind(_args_3),
            RvalueRef::bind(_args_4),
            RvalueRef::bind(_args_5),
            RvalueRef::bind(_args_6),
            RvalueRef::bind(_args_7),
            RvalueRef::bind(_args_8),
            RvalueRef::bind(_args_9),
        )
    }));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_ptr()));
}
pub unsafe fn p_170(
    mut f: std_basic_format_string_char__int__int__int__int__int__int__int__int__int__int__int_,
    a_1: RvalueRef<i32>,
    a_2: RvalueRef<i32>,
    a_3: RvalueRef<i32>,
    a_4: RvalueRef<i32>,
    a_5: RvalueRef<i32>,
    a_6: RvalueRef<i32>,
    a_7: RvalueRef<i32>,
    a_8: RvalueRef<i32>,
    a_9: RvalueRef<i32>,
    a_10: RvalueRef<i32>,
    a_11: RvalueRef<i32>,
) {
    let a_1 = (a_1.as_ptr() as *mut i32);
    let a_2 = (a_2.as_ptr() as *mut i32);
    let a_3 = (a_3.as_ptr() as *mut i32);
    let a_4 = (a_4.as_ptr() as *mut i32);
    let a_5 = (a_5.as_ptr() as *mut i32);
    let a_6 = (a_6.as_ptr() as *mut i32);
    let a_7 = (a_7.as_ptr() as *mut i32);
    let a_8 = (a_8.as_ptr() as *mut i32);
    let a_9 = (a_9.as_ptr() as *mut i32);
    let a_10 = (a_10.as_ptr() as *mut i32);
    let a_11 = (a_11.as_ptr() as *mut i32);
    object!(s, (Vec<libc::c_char>), |s| ({
        let _args_1: *mut i32 = a_1;
        let _args_2: *mut i32 = a_2;
        let _args_3: *mut i32 = a_3;
        let _args_4: *mut i32 = a_4;
        let _args_5: *mut i32 = a_5;
        let _args_6: *mut i32 = a_6;
        let _args_7: *mut i32 = a_7;
        let _args_8: *mut i32 = a_8;
        let _args_9: *mut i32 = a_9;
        let _args_10: *mut i32 = a_10;
        let _args_11: *mut i32 = a_11;
        format_133(
            s,
            f,
            RvalueRef::bind(_args_1),
            RvalueRef::bind(_args_2),
            RvalueRef::bind(_args_3),
            RvalueRef::bind(_args_4),
            RvalueRef::bind(_args_5),
            RvalueRef::bind(_args_6),
            RvalueRef::bind(_args_7),
            RvalueRef::bind(_args_8),
            RvalueRef::bind(_args_9),
            RvalueRef::bind(_args_10),
            RvalueRef::bind(_args_11),
        )
    }));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_ptr()));
}
pub unsafe fn p_171(
    mut f: std_basic_format_string_char__char__char__char__char__char_,
    a_1: RvalueRef<libc::c_char>,
    a_2: RvalueRef<libc::c_char>,
    a_3: RvalueRef<libc::c_char>,
    a_4: RvalueRef<libc::c_char>,
    a_5: RvalueRef<libc::c_char>,
) {
    let a_1 = (a_1.as_ptr() as *mut libc::c_char);
    let a_2 = (a_2.as_ptr() as *mut libc::c_char);
    let a_3 = (a_3.as_ptr() as *mut libc::c_char);
    let a_4 = (a_4.as_ptr() as *mut libc::c_char);
    let a_5 = (a_5.as_ptr() as *mut libc::c_char);
    object!(s, (Vec<libc::c_char>), |s| ({
        let _args_1: *mut libc::c_char = a_1;
        let _args_2: *mut libc::c_char = a_2;
        let _args_3: *mut libc::c_char = a_3;
        let _args_4: *mut libc::c_char = a_4;
        let _args_5: *mut libc::c_char = a_5;
        format_134(
            s,
            f,
            RvalueRef::bind(_args_1),
            RvalueRef::bind(_args_2),
            RvalueRef::bind(_args_3),
            RvalueRef::bind(_args_4),
            RvalueRef::bind(_args_5),
        )
    }));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_ptr()));
}
pub unsafe fn p_172(
    mut f: std_basic_format_string_char__bool__bool__bool__bool__bool_,
    a_1: RvalueRef<bool>,
    a_2: RvalueRef<bool>,
    a_3: RvalueRef<bool>,
    a_4: RvalueRef<bool>,
    a_5: RvalueRef<bool>,
) {
    let a_1 = (a_1.as_ptr() as *mut bool);
    let a_2 = (a_2.as_ptr() as *mut bool);
    let a_3 = (a_3.as_ptr() as *mut bool);
    let a_4 = (a_4.as_ptr() as *mut bool);
    let a_5 = (a_5.as_ptr() as *mut bool);
    object!(s, (Vec<libc::c_char>), |s| ({
        let _args_1: *mut bool = a_1;
        let _args_2: *mut bool = a_2;
        let _args_3: *mut bool = a_3;
        let _args_4: *mut bool = a_4;
        let _args_5: *mut bool = a_5;
        format_135(
            s,
            f,
            RvalueRef::bind(_args_1),
            RvalueRef::bind(_args_2),
            RvalueRef::bind(_args_3),
            RvalueRef::bind(_args_4),
            RvalueRef::bind(_args_5),
        )
    }));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_ptr()));
}
pub unsafe fn p_173(
    mut f: std_basic_format_string_char__long_long__unsigned_long_long__int__short_,
    a_1: RvalueRef<i64>,
    a_2: RvalueRef<u64>,
    a_3: RvalueRef<i32>,
    a_4: RvalueRef<i16>,
) {
    let a_1 = (a_1.as_ptr() as *mut i64);
    let a_2 = (a_2.as_ptr() as *mut u64);
    let a_3 = (a_3.as_ptr() as *mut i32);
    let a_4 = (a_4.as_ptr() as *mut i16);
    object!(s, (Vec<libc::c_char>), |s| format_136(
        s,
        f,
        RvalueRef::bind(a_1),
        RvalueRef::bind(a_2),
        RvalueRef::bind(a_3),
        RvalueRef::bind(a_4),
    ));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_ptr()));
}
pub unsafe fn p_174(
    mut f: std_basic_format_string_char__unsigned_char__signed_char_,
    a_1: RvalueRef<u8>,
    a_2: RvalueRef<i8>,
) {
    let a_1 = (a_1.as_ptr() as *mut u8);
    let a_2 = (a_2.as_ptr() as *mut i8);
    object!(s, (Vec<libc::c_char>), |s| format_137(
        s,
        f,
        RvalueRef::bind(a_1),
        RvalueRef::bind(a_2),
    ));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_ptr()));
}
pub unsafe fn p_175(
    mut f: std_basic_format_string_char__double__float__double__double__double_,
    a_1: RvalueRef<f64>,
    a_2: RvalueRef<f32>,
    a_3: RvalueRef<f64>,
    a_4: RvalueRef<f64>,
    a_5: RvalueRef<f64>,
) {
    let a_1 = (a_1.as_ptr() as *mut f64);
    let a_2 = (a_2.as_ptr() as *mut f32);
    let a_3 = (a_3.as_ptr() as *mut f64);
    let a_4 = (a_4.as_ptr() as *mut f64);
    let a_5 = (a_5.as_ptr() as *mut f64);
    object!(s, (Vec<libc::c_char>), |s| ({
        let _args_1: *mut f64 = a_1;
        let _args_3: *mut f64 = a_3;
        let _args_4: *mut f64 = a_4;
        let _args_5: *mut f64 = a_5;
        format_138(
            s,
            f,
            RvalueRef::bind(_args_1),
            RvalueRef::bind(a_2),
            RvalueRef::bind(_args_3),
            RvalueRef::bind(_args_4),
            RvalueRef::bind(_args_5),
        )
    }));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_ptr()));
}
pub unsafe fn p_176(
    mut f : std_basic_format_string_char__double__double__double__double__double__double__double__double__double_,
    a_1: RvalueRef<f64>,
    a_2: RvalueRef<f64>,
    a_3: RvalueRef<f64>,
    a_4: RvalueRef<f64>,
    a_5: RvalueRef<f64>,
    a_6: RvalueRef<f64>,
    a_7: RvalueRef<f64>,
    a_8: RvalueRef<f64>,
    a_9: RvalueRef<f64>,
) {
    let a_1 = (a_1.as_ptr() as *mut f64);
    let a_2 = (a_2.as_ptr() as *mut f64);
    let a_3 = (a_3.as_ptr() as *mut f64);
    let a_4 = (a_4.as_ptr() as *mut f64);
    let a_5 = (a_5.as_ptr() as *mut f64);
    let a_6 = (a_6.as_ptr() as *mut f64);
    let a_7 = (a_7.as_ptr() as *mut f64);
    let a_8 = (a_8.as_ptr() as *mut f64);
    let a_9 = (a_9.as_ptr() as *mut f64);
    object!(s, (Vec<libc::c_char>), |s| ({
        let _args_1: *mut f64 = a_1;
        let _args_2: *mut f64 = a_2;
        let _args_3: *mut f64 = a_3;
        let _args_4: *mut f64 = a_4;
        let _args_5: *mut f64 = a_5;
        let _args_6: *mut f64 = a_6;
        let _args_7: *mut f64 = a_7;
        let _args_8: *mut f64 = a_8;
        let _args_9: *mut f64 = a_9;
        format_139(
            s,
            f,
            RvalueRef::bind(_args_1),
            RvalueRef::bind(_args_2),
            RvalueRef::bind(_args_3),
            RvalueRef::bind(_args_4),
            RvalueRef::bind(_args_5),
            RvalueRef::bind(_args_6),
            RvalueRef::bind(_args_7),
            RvalueRef::bind(_args_8),
            RvalueRef::bind(_args_9),
        )
    }));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_ptr()));
}
pub unsafe fn p_177(
    mut f: std_basic_format_string_char__double__double__int__double__double__double_,
    a_1: RvalueRef<f64>,
    a_2: RvalueRef<f64>,
    a_3: RvalueRef<i32>,
    a_4: RvalueRef<f64>,
    a_5: RvalueRef<f64>,
    a_6: RvalueRef<f64>,
) {
    let a_1 = (a_1.as_ptr() as *mut f64);
    let a_2 = (a_2.as_ptr() as *mut f64);
    let a_3 = (a_3.as_ptr() as *mut i32);
    let a_4 = (a_4.as_ptr() as *mut f64);
    let a_5 = (a_5.as_ptr() as *mut f64);
    let a_6 = (a_6.as_ptr() as *mut f64);
    object!(s, (Vec<libc::c_char>), |s| ({
        let _args_1: *mut f64 = a_1;
        let _args_2: *mut f64 = a_2;
        let _args_4: *mut f64 = a_4;
        let _args_5: *mut f64 = a_5;
        let _args_6: *mut f64 = a_6;
        format_140(
            s,
            f,
            RvalueRef::bind(_args_1),
            RvalueRef::bind(_args_2),
            RvalueRef::bind(a_3),
            RvalueRef::bind(_args_4),
            RvalueRef::bind(_args_5),
            RvalueRef::bind(_args_6),
        )
    }));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_ptr()));
}
pub unsafe fn p_178(
    mut f: std_basic_format_string_char__double__double__double__double__double_,
    a_1: RvalueRef<f64>,
    a_2: RvalueRef<f64>,
    a_3: RvalueRef<f64>,
    a_4: RvalueRef<f64>,
    a_5: RvalueRef<f64>,
) {
    let a_1 = (a_1.as_ptr() as *mut f64);
    let a_2 = (a_2.as_ptr() as *mut f64);
    let a_3 = (a_3.as_ptr() as *mut f64);
    let a_4 = (a_4.as_ptr() as *mut f64);
    let a_5 = (a_5.as_ptr() as *mut f64);
    object!(s, (Vec<libc::c_char>), |s| ({
        let _args_1: *mut f64 = a_1;
        let _args_2: *mut f64 = a_2;
        let _args_3: *mut f64 = a_3;
        let _args_4: *mut f64 = a_4;
        let _args_5: *mut f64 = a_5;
        format_141(
            s,
            f,
            RvalueRef::bind(_args_1),
            RvalueRef::bind(_args_2),
            RvalueRef::bind(_args_3),
            RvalueRef::bind(_args_4),
            RvalueRef::bind(_args_5),
        )
    }));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_ptr()));
}
pub unsafe fn p_179(
    mut f: std_basic_format_string_char__int__int__double__int__double__int__int_,
    a_1: RvalueRef<i32>,
    a_2: RvalueRef<i32>,
    a_3: RvalueRef<f64>,
    a_4: RvalueRef<i32>,
    a_5: RvalueRef<f64>,
    a_6: RvalueRef<i32>,
    a_7: RvalueRef<i32>,
) {
    let a_1 = (a_1.as_ptr() as *mut i32);
    let a_2 = (a_2.as_ptr() as *mut i32);
    let a_3 = (a_3.as_ptr() as *mut f64);
    let a_4 = (a_4.as_ptr() as *mut i32);
    let a_5 = (a_5.as_ptr() as *mut f64);
    let a_6 = (a_6.as_ptr() as *mut i32);
    let a_7 = (a_7.as_ptr() as *mut i32);
    object!(s, (Vec<libc::c_char>), |s| ({
        let _args_1: *mut i32 = a_1;
        let _args_2: *mut i32 = a_2;
        let _args_3: *mut f64 = a_3;
        let _args_4: *mut i32 = a_4;
        let _args_5: *mut f64 = a_5;
        let _args_6: *mut i32 = a_6;
        let _args_7: *mut i32 = a_7;
        format_142(
            s,
            f,
            RvalueRef::bind(_args_1),
            RvalueRef::bind(_args_2),
            RvalueRef::bind(_args_3),
            RvalueRef::bind(_args_4),
            RvalueRef::bind(_args_5),
            RvalueRef::bind(_args_6),
            RvalueRef::bind(_args_7),
        )
    }));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_ptr()));
}
pub unsafe fn p_180(
    mut f: std_basic_format_string_char__int__int__double__int_,
    a_1: RvalueRef<i32>,
    a_2: RvalueRef<i32>,
    a_3: RvalueRef<f64>,
    a_4: RvalueRef<i32>,
) {
    let a_1 = (a_1.as_ptr() as *mut i32);
    let a_2 = (a_2.as_ptr() as *mut i32);
    let a_3 = (a_3.as_ptr() as *mut f64);
    let a_4 = (a_4.as_ptr() as *mut i32);
    object!(s, (Vec<libc::c_char>), |s| ({
        let _args_1: *mut i32 = a_1;
        let _args_2: *mut i32 = a_2;
        let _args_4: *mut i32 = a_4;
        format_143(
            s,
            f,
            RvalueRef::bind(_args_1),
            RvalueRef::bind(_args_2),
            RvalueRef::bind(a_3),
            RvalueRef::bind(_args_4),
        )
    }));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_ptr()));
}
pub unsafe fn p_181(
    mut f : std_basic_format_string_char__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr7arr__const_char__ref_arr7arr__const_char__ref_arr2arr_,
    a_1: *const [libc::c_char; 4],
    a_2: *const [libc::c_char; 4],
    a_3: *const [libc::c_char; 4],
    a_4: *const [libc::c_char; 4],
    a_5: *const [libc::c_char; 7],
    a_6: *const [libc::c_char; 7],
    a_7: *const [libc::c_char; 2],
) {
    object!(s, (Vec<libc::c_char>), |s| ({
        let _args_1: *const [libc::c_char; 4] = a_1;
        let _args_2: *const [libc::c_char; 4] = a_2;
        let _args_3: *const [libc::c_char; 4] = a_3;
        let _args_4: *const [libc::c_char; 4] = a_4;
        let _args_5: *const [libc::c_char; 7] = a_5;
        let _args_6: *const [libc::c_char; 7] = a_6;
        format_144(
            s, f, _args_1, _args_2, _args_3, _args_4, _args_5, _args_6, a_7,
        )
    }));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_ptr()));
}
pub unsafe fn p_182(
    mut f: std_basic_format_string_char__std_nullptr_t__void_ptr_,
    a_1: RvalueRef<*mut ::libc::c_void>,
    a_2: RvalueRef<*mut ::libc::c_void>,
) {
    let a_1 = (a_1.as_ptr() as *mut *mut ::libc::c_void);
    let a_2 = (a_2.as_ptr() as *mut *mut ::libc::c_void);
    object!(s, (Vec<libc::c_char>), |s| format_145(
        s,
        f,
        RvalueRef::bind(a_1),
        RvalueRef::bind(a_2),
    ));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_ptr()));
}
pub unsafe fn p_183(
    mut f: std_basic_format_string_char__Point__Point__Color__Color_,
    a_1: RvalueRef<Point>,
    a_2: RvalueRef<Point>,
    a_3: RvalueRef<Color>,
    a_4: RvalueRef<Color>,
) {
    let a_1 = (a_1.as_ptr() as *mut Point);
    let a_2 = (a_2.as_ptr() as *mut Point);
    let a_3 = (a_3.as_ptr() as *mut Color);
    let a_4 = (a_4.as_ptr() as *mut Color);
    object!(s, (Vec<libc::c_char>), |s| ({
        let _args_1: *mut Point = a_1;
        let _args_2: *mut Point = a_2;
        let _args_3: *mut Color = a_3;
        let _args_4: *mut Color = a_4;
        format_146(
            s,
            f,
            RvalueRef::bind(_args_1),
            RvalueRef::bind(_args_2),
            RvalueRef::bind(_args_3),
            RvalueRef::bind(_args_4),
        )
    }));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_ptr()));
}
pub unsafe fn p_184(
    mut f: std_basic_format_string_char__Hex__Hex_,
    a_1: RvalueRef<Hex>,
    a_2: RvalueRef<Hex>,
) {
    let a_1 = (a_1.as_ptr() as *mut Hex);
    let a_2 = (a_2.as_ptr() as *mut Hex);
    object!(s, (Vec<libc::c_char>), |s| ({
        let _args_1: *mut Hex = a_1;
        let _args_2: *mut Hex = a_2;
        format_147(s, f, RvalueRef::bind(_args_1), RvalueRef::bind(_args_2))
    }));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_ptr()));
}
pub unsafe fn p_185(
    mut f : std_basic_format_string_char__const_char__ref_arr3arr__int__const_char__ref_arr7arr__const_char__ref_arr10arr_,
    a_1: *const [libc::c_char; 3],
    a_2: RvalueRef<i32>,
    a_3: *const [libc::c_char; 7],
    a_4: *const [libc::c_char; 10],
) {
    let a_2 = (a_2.as_ptr() as *mut i32);
    object!(s, (Vec<libc::c_char>), |s| format_148(
        s,
        f,
        a_1,
        RvalueRef::bind(a_2),
        a_3,
        a_4,
    ));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_ptr()));
}
pub unsafe fn p_186(
    mut f: std_basic_format_string_char____int128__unsigned___int128_,
    a_1: RvalueRef<i128>,
    a_2: RvalueRef<u128>,
) {
    let a_1 = (a_1.as_ptr() as *mut i128);
    let a_2 = (a_2.as_ptr() as *mut u128);
    object!(s, (Vec<libc::c_char>), |s| format_149(
        s,
        f,
        RvalueRef::bind(a_1),
        RvalueRef::bind(a_2),
    ));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_ptr()));
}
pub unsafe fn p_187(
    mut f: std_basic_format_string_char__int__bool__double_,
    a_1: RvalueRef<i32>,
    a_2: RvalueRef<bool>,
    a_3: RvalueRef<f64>,
) {
    let a_1 = (a_1.as_ptr() as *mut i32);
    let a_2 = (a_2.as_ptr() as *mut bool);
    let a_3 = (a_3.as_ptr() as *mut f64);
    object!(s, (Vec<libc::c_char>), |s| format_150(
        s,
        f,
        RvalueRef::bind(a_1),
        RvalueRef::bind(a_2),
        RvalueRef::bind(a_3),
    ));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_ptr()));
}
pub unsafe fn p_188(
    mut f: std_basic_format_string_char__std_basic_string_view_char__std_char_traits_char___,
    a: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
) {
    let a = (a.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__);
    object!(s, (Vec<libc::c_char>), |s| format_151(
        s,
        f,
        RvalueRef::bind(a),
    ));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_ptr()));
}
pub unsafe fn p_189(mut f: std_basic_format_string_char__double_, a: RvalueRef<f64>) {
    let a = (a.as_ptr() as *mut f64);
    object!(s, (Vec<libc::c_char>), |s| format_152(
        s,
        f,
        RvalueRef::bind(a),
    ));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_ptr()));
}
pub unsafe fn p_190(
    mut f: std_basic_format_string_char__double__double__double_,
    a_1: RvalueRef<f64>,
    a_2: RvalueRef<f64>,
    a_3: RvalueRef<f64>,
) {
    let a_1 = (a_1.as_ptr() as *mut f64);
    let a_2 = (a_2.as_ptr() as *mut f64);
    let a_3 = (a_3.as_ptr() as *mut f64);
    object!(s, (Vec<libc::c_char>), |s| ({
        let _args_1: *mut f64 = a_1;
        let _args_2: *mut f64 = a_2;
        let _args_3: *mut f64 = a_3;
        format_153(
            s,
            f,
            RvalueRef::bind(_args_1),
            RvalueRef::bind(_args_2),
            RvalueRef::bind(_args_3),
        )
    }));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_ptr()));
}
pub unsafe fn p_191(
    mut f: std_basic_format_string_char__double__double_,
    a_1: RvalueRef<f64>,
    a_2: RvalueRef<f64>,
) {
    let a_1 = (a_1.as_ptr() as *mut f64);
    let a_2 = (a_2.as_ptr() as *mut f64);
    object!(s, (Vec<libc::c_char>), |s| ({
        let _args_1: *mut f64 = a_1;
        let _args_2: *mut f64 = a_2;
        format_154(s, f, RvalueRef::bind(_args_1), RvalueRef::bind(_args_2))
    }));
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((s).as_ptr()));
}
pub unsafe fn bad_192(mut f: std_basic_string_view_char__std_char_traits_char__) {
    match ::libcc2rs::catch::<()>(&["St12format_error"], || unsafe {
        object!(s, (Vec<libc::c_char>), |s| {
            temporary!(__tmp_92: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ = ZeroInitialization::zero_init());
            vformat_125(s, f, {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_92 = make_format_args_87 ( ) ) )) ;
                __v
            })
        });
        libc::printf(
            c"no error %s\n".as_ptr() as *const libc::c_char,
            ((s).as_ptr()),
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_format_error>("St12format_error") {
                let e: *const std_format_error = __thrown;
                libc::printf(
                    c"[%s]\n".as_ptr() as *const libc::c_char,
                    (std_runtime_error::what_virtual(LvalueRef::bind(&raw const (*e).__base))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn bad_193(
    mut f: std_basic_string_view_char__std_char_traits_char__,
    mut a_1: i32,
    mut a_2: i32,
) {
    match ::libcc2rs::catch::<()>(&["St12format_error"], || unsafe {
        object!(s, (Vec<libc::c_char>), |s| {
            temporary!(__tmp_93: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ = ZeroInitialization::zero_init());
            vformat_125(s, f, {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_93 = make_format_args_88 ( LvalueRef ::bind ( & mut a_1 ) , LvalueRef ::bind ( & mut a_2 ) , ) ) )) ;
                __v
            })
        });
        libc::printf(
            c"no error %s\n".as_ptr() as *const libc::c_char,
            ((s).as_ptr()),
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_format_error>("St12format_error") {
                let e: *const std_format_error = __thrown;
                libc::printf(
                    c"[%s]\n".as_ptr() as *const libc::c_char,
                    (std_runtime_error::what_virtual(LvalueRef::bind(&raw const (*e).__base))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn bad_194(mut f: std_basic_string_view_char__std_char_traits_char__, mut a: i32) {
    match ::libcc2rs::catch::<()>(&["St12format_error"], || unsafe {
        object!(s, (Vec<libc::c_char>), |s| {
            temporary!(__tmp_94: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
            vformat_125(s, f, {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_10(&raw mut __v, LvalueRef::bind(temporary!(__tmp_94 = make_format_args_111 ( LvalueRef ::bind ( & mut a ) , ) ) )) ;
                __v
            })
        });
        libc::printf(
            c"no error %s\n".as_ptr() as *const libc::c_char,
            ((s).as_ptr()),
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_format_error>("St12format_error") {
                let e: *const std_format_error = __thrown;
                libc::printf(
                    c"[%s]\n".as_ptr() as *const libc::c_char,
                    (std_runtime_error::what_virtual(LvalueRef::bind(&raw const (*e).__base))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn bad_195(mut f: std_basic_string_view_char__std_char_traits_char__, mut a: f64) {
    match ::libcc2rs::catch::<()>(&["St12format_error"], || unsafe {
        object!(s, (Vec<libc::c_char>), |s| {
            temporary!(__tmp_95: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
            vformat_125(s, f, {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_10(&raw mut __v, LvalueRef::bind(temporary!(__tmp_95 = make_format_args_112 ( LvalueRef ::bind ( & mut a ) , ) ) )) ;
                __v
            })
        });
        libc::printf(
            c"no error %s\n".as_ptr() as *const libc::c_char,
            ((s).as_ptr()),
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_format_error>("St12format_error") {
                let e: *const std_format_error = __thrown;
                libc::printf(
                    c"[%s]\n".as_ptr() as *const libc::c_char,
                    (std_runtime_error::what_virtual(LvalueRef::bind(&raw const (*e).__base))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn bad_196(
    mut f: std_basic_string_view_char__std_char_traits_char__,
    mut a: *const libc::c_char,
) {
    match ::libcc2rs::catch::<()>(&["St12format_error"], || unsafe {
        object!(s, (Vec<libc::c_char>), |s| {
            temporary!(__tmp_96: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
            vformat_125(s, f, {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_10(&raw mut __v, LvalueRef::bind(temporary!(__tmp_96 = make_format_args_113 ( LvalueRef ::bind ( & mut a ) , ) ) )) ;
                __v
            })
        });
        libc::printf(
            c"no error %s\n".as_ptr() as *const libc::c_char,
            ((s).as_ptr()),
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_format_error>("St12format_error") {
                let e: *const std_format_error = __thrown;
                libc::printf(
                    c"[%s]\n".as_ptr() as *const libc::c_char,
                    (std_runtime_error::what_virtual(LvalueRef::bind(&raw const (*e).__base))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn bad_197(
    mut f: std_basic_string_view_char__std_char_traits_char__,
    mut a_1: i32,
    mut a_2: *const libc::c_char,
) {
    match ::libcc2rs::catch::<()>(&["St12format_error"], || unsafe {
        object!(s, (Vec<libc::c_char>), |s| {
            temporary!(__tmp_97: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ = ZeroInitialization::zero_init());
            vformat_125(s, f, {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_97 = make_format_args_114 ( LvalueRef ::bind ( & mut a_1 ) , LvalueRef ::bind ( & mut a_2 ) , ) ) )) ;
                __v
            })
        });
        libc::printf(
            c"no error %s\n".as_ptr() as *const libc::c_char,
            ((s).as_ptr()),
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_format_error>("St12format_error") {
                let e: *const std_format_error = __thrown;
                libc::printf(
                    c"[%s]\n".as_ptr() as *const libc::c_char,
                    (std_runtime_error::what_virtual(LvalueRef::bind(&raw const (*e).__base))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn bad_198(mut f: std_basic_string_view_char__std_char_traits_char__, mut a: bool) {
    match ::libcc2rs::catch::<()>(&["St12format_error"], || unsafe {
        object!(s, (Vec<libc::c_char>), |s| {
            temporary!(__tmp_98: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
            vformat_125(s, f, {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_10(&raw mut __v, LvalueRef::bind(temporary!(__tmp_98 = make_format_args_115 ( LvalueRef ::bind ( & mut a ) , ) ) )) ;
                __v
            })
        });
        libc::printf(
            c"no error %s\n".as_ptr() as *const libc::c_char,
            ((s).as_ptr()),
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_format_error>("St12format_error") {
                let e: *const std_format_error = __thrown;
                libc::printf(
                    c"[%s]\n".as_ptr() as *const libc::c_char,
                    (std_runtime_error::what_virtual(LvalueRef::bind(&raw const (*e).__base))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn bad_199(
    mut f: std_basic_string_view_char__std_char_traits_char__,
    mut a: libc::c_char,
) {
    match ::libcc2rs::catch::<()>(&["St12format_error"], || unsafe {
        object!(s, (Vec<libc::c_char>), |s| {
            temporary!(__tmp_99: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
            vformat_125(s, f, {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_10(&raw mut __v, LvalueRef::bind(temporary!(__tmp_99 = make_format_args_116 ( LvalueRef ::bind ( & mut a ) , ) ) )) ;
                __v
            })
        });
        libc::printf(
            c"no error %s\n".as_ptr() as *const libc::c_char,
            ((s).as_ptr()),
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_format_error>("St12format_error") {
                let e: *const std_format_error = __thrown;
                libc::printf(
                    c"[%s]\n".as_ptr() as *const libc::c_char,
                    (std_runtime_error::what_virtual(LvalueRef::bind(&raw const (*e).__base))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
pub type Color = i32;
pub const Color_Red: Color = 0;
pub const Color_Green: Color = 1;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Hex {
    pub v: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    p_165({
        let mut __v: std_basic_format_string_char_ = ZeroInitialization::zero_init();
        std_basic_format_string_char_::constructor_1_1(
            &raw mut __v,
            &std::mem::transmute(*b"hello\0"),
        );
        __v
    });
    {
        temporary!(__tmp_100: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_101: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_100 = 1);
            temporary!(__tmp_101 = 2);
            p_166(
                {
                    let mut __v: std_basic_format_string_char__int__int_ =
                        ZeroInitialization::zero_init();
                    std_basic_format_string_char__int__int_::constructor_1_1(
                        &raw mut __v,
                        &std::mem::transmute(*b"{{}} {} {{{}}}\0"),
                    );
                    __v
                },
                RvalueRef::bind(&mut __tmp_100),
                RvalueRef::bind(&mut __tmp_101),
            )
        })
    };
    {
        temporary!(__tmp_102: libc::c_char = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_102 = ('b' as libc::c_char));
            p_167(
                {
                    let mut __v: std_basic_format_string_char__const_char__ref_arr2arr__char_ =
                        ZeroInitialization::zero_init();
                    std_basic_format_string_char__const_char__ref_arr2arr__char_::constructor_1_1(
                        &raw mut __v,
                        &std::mem::transmute(*b"{1} {0} {1}\0"),
                    );
                    __v
                },
                &std::mem::transmute(*b"a\0"),
                RvalueRef::bind(&mut __tmp_102),
            )
        })
    };
    {
        temporary!(__tmp_103: bool = ZeroInitialization::zero_init());
        temporary!(__tmp_104: libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_105: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_103 = true);
            temporary!(__tmp_104 = ('x' as libc::c_char));
            temporary!(
                __tmp_105 = std::slice::from_raw_parts(
                    (c"str".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"str".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            p_168(
                {
                    let mut __v: std_basic_format_string_char__bool__char__const_char__ref_arr4arr__std_basic_string_char__std_char_traits_char___std_allocator_char___  = ZeroInitialization::zero_init();
                    std_basic_format_string_char__bool__char__const_char__ref_arr4arr__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(&raw mut __v, & std::mem::transmute(*b"{}|{}|{}|{}\0") ) ;
                    __v
                },
                RvalueRef::bind(&mut __tmp_103),
                RvalueRef::bind(&mut __tmp_104),
                &std::mem::transmute(*b"lit\0"),
                RvalueRef::bind(&mut __tmp_105),
            )
        })
    };
    {
        temporary!(__tmp_106: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_107: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_108: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_109: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_110: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_111: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_112: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_113: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_114: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_106 = 42);
            temporary!(__tmp_107 = 42);
            temporary!(__tmp_108 = 42);
            temporary!(__tmp_109 = 42);
            temporary!(__tmp_110 = 42);
            temporary!(__tmp_111 = 42);
            temporary!(__tmp_112 = 42);
            temporary!(__tmp_113 = 42);
            temporary!(__tmp_114 = -42_i32);
            p_169(
                {
                    let mut __v: std_basic_format_string_char__int__int__int__int__int__int__int__int__int_  = ZeroInitialization::zero_init();
                    std_basic_format_string_char__int__int__int__int__int__int__int__int__int_::constructor_1_1(&raw mut __v, & std::mem::transmute(*b"{:5}|{:<5}|{:>5}|{:^5}|{:*^6}|{:05}|{:+}|{: }|{:-}\0") ) ;
                    __v
                },
                RvalueRef::bind(&mut __tmp_106),
                RvalueRef::bind(&mut __tmp_107),
                RvalueRef::bind(&mut __tmp_108),
                RvalueRef::bind(&mut __tmp_109),
                RvalueRef::bind(&mut __tmp_110),
                RvalueRef::bind(&mut __tmp_111),
                RvalueRef::bind(&mut __tmp_112),
                RvalueRef::bind(&mut __tmp_113),
                RvalueRef::bind(&mut __tmp_114),
            )
        })
    };
    {
        temporary!(__tmp_115: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_116: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_117: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_118: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_119: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_120: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_121: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_122: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_123: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_124: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_125: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_115 = 10);
            temporary!(__tmp_116 = 10);
            temporary!(__tmp_117 = 10);
            temporary!(__tmp_118 = 10);
            temporary!(__tmp_119 = 10);
            temporary!(__tmp_120 = 255);
            temporary!(__tmp_121 = 255);
            temporary!(__tmp_122 = 255);
            temporary!(__tmp_123 = 255);
            temporary!(__tmp_124 = 255);
            temporary!(__tmp_125 = 65);
            p_170(
                {
                    let mut __v: std_basic_format_string_char__int__int__int__int__int__int__int__int__int__int__int_  = ZeroInitialization::zero_init();
                    std_basic_format_string_char__int__int__int__int__int__int__int__int__int__int__int_::constructor_1_1(&raw mut __v, & std::mem::transmute(*b"{:b} {:#b} {:#B} {:o} {:#o} {:x} {:#x} {:X} {:#X} {:#010x} {:c}\0") ) ;
                    __v
                },
                RvalueRef::bind(&mut __tmp_115),
                RvalueRef::bind(&mut __tmp_116),
                RvalueRef::bind(&mut __tmp_117),
                RvalueRef::bind(&mut __tmp_118),
                RvalueRef::bind(&mut __tmp_119),
                RvalueRef::bind(&mut __tmp_120),
                RvalueRef::bind(&mut __tmp_121),
                RvalueRef::bind(&mut __tmp_122),
                RvalueRef::bind(&mut __tmp_123),
                RvalueRef::bind(&mut __tmp_124),
                RvalueRef::bind(&mut __tmp_125),
            )
        })
    };
    {
        temporary!(__tmp_126: libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_127: libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_128: libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_129: libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_130: libc::c_char = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_126 = ('a' as libc::c_char));
            temporary!(__tmp_127 = ('a' as libc::c_char));
            temporary!(__tmp_128 = ('a' as libc::c_char));
            temporary!(__tmp_129 = ('a' as libc::c_char));
            temporary!(__tmp_130 = ('a' as libc::c_char));
            p_171(
                {
                    let mut __v: std_basic_format_string_char__char__char__char__char__char_ =
                        ZeroInitialization::zero_init();
                    std_basic_format_string_char__char__char__char__char__char_::constructor_1_1(
                        &raw mut __v,
                        &std::mem::transmute(*b"{:d} {:x} {:5} {:>5} {:c}\0"),
                    );
                    __v
                },
                RvalueRef::bind(&mut __tmp_126),
                RvalueRef::bind(&mut __tmp_127),
                RvalueRef::bind(&mut __tmp_128),
                RvalueRef::bind(&mut __tmp_129),
                RvalueRef::bind(&mut __tmp_130),
            )
        })
    };
    {
        temporary!(__tmp_131: bool = ZeroInitialization::zero_init());
        temporary!(__tmp_132: bool = ZeroInitialization::zero_init());
        temporary!(__tmp_133: bool = ZeroInitialization::zero_init());
        temporary!(__tmp_134: bool = ZeroInitialization::zero_init());
        temporary!(__tmp_135: bool = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_131 = true);
            temporary!(__tmp_132 = false);
            temporary!(__tmp_133 = true);
            temporary!(__tmp_134 = true);
            temporary!(__tmp_135 = true);
            p_172(
                {
                    let mut __v: std_basic_format_string_char__bool__bool__bool__bool__bool_ =
                        ZeroInitialization::zero_init();
                    std_basic_format_string_char__bool__bool__bool__bool__bool_::constructor_1_1(
                        &raw mut __v,
                        &std::mem::transmute(*b"{:d} {:s} {:7} {:>7} {:#x}\0"),
                    );
                    __v
                },
                RvalueRef::bind(&mut __tmp_131),
                RvalueRef::bind(&mut __tmp_132),
                RvalueRef::bind(&mut __tmp_133),
                RvalueRef::bind(&mut __tmp_134),
                RvalueRef::bind(&mut __tmp_135),
            )
        })
    };
    {
        temporary!(__tmp_136: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_137: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_138: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_139: i16 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_136 = ((-9223372036854775807_i64) - (1_i64)));
            temporary!(
                __tmp_137 = (((9223372036854775807_u64).wrapping_mul((2_u64 as u64)) as u64)
                    .wrapping_add((1_u64 as u64)))
            );
            temporary!(__tmp_138 = ((-2147483647_i32) - (1)));
            temporary!(__tmp_139 = (-3_i32 as i16));
            p_173(
                {
                    let mut __v: std_basic_format_string_char__long_long__unsigned_long_long__int__short_  = ZeroInitialization::zero_init();
                    std_basic_format_string_char__long_long__unsigned_long_long__int__short_::constructor_1_1(&raw mut __v, & std::mem::transmute(*b"{} {} {} {}\0") ) ;
                    __v
                },
                RvalueRef::bind(&mut __tmp_136),
                RvalueRef::bind(&mut __tmp_137),
                RvalueRef::bind(&mut __tmp_138),
                RvalueRef::bind(&mut __tmp_139),
            )
        })
    };
    {
        temporary!(__tmp_140: u8 = ZeroInitialization::zero_init());
        temporary!(__tmp_141: i8 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_140 = 200_u8);
            temporary!(__tmp_141 = (-5_i32 as i8));
            p_174(
                {
                    let mut __v: std_basic_format_string_char__unsigned_char__signed_char_ =
                        ZeroInitialization::zero_init();
                    std_basic_format_string_char__unsigned_char__signed_char_::constructor_1_1(
                        &raw mut __v,
                        &std::mem::transmute(*b"{} {}\0"),
                    );
                    __v
                },
                RvalueRef::bind(&mut __tmp_140),
                RvalueRef::bind(&mut __tmp_141),
            )
        })
    };
    {
        temporary!(__tmp_142: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_143: f32 = ZeroInitialization::zero_init());
        temporary!(__tmp_144: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_145: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_146: f64 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_142 = 1.5_f64);
            temporary!(__tmp_143 = 0.1_f32);
            temporary!(__tmp_144 = 1e+100_f64);
            temporary!(__tmp_145 = 1_f64);
            temporary!(__tmp_146 = 1e+08_f64);
            p_175(
                {
                    let mut __v: std_basic_format_string_char__double__float__double__double__double_  = ZeroInitialization::zero_init();
                    std_basic_format_string_char__double__float__double__double__double_::constructor_1_1(&raw mut __v, & std::mem::transmute(*b"{} {} {} {} {}\0") ) ;
                    __v
                },
                RvalueRef::bind(&mut __tmp_142),
                RvalueRef::bind(&mut __tmp_143),
                RvalueRef::bind(&mut __tmp_144),
                RvalueRef::bind(&mut __tmp_145),
                RvalueRef::bind(&mut __tmp_146),
            )
        })
    };
    {
        temporary!(__tmp_147: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_148: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_149: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_150: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_151: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_152: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_153: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_154: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_155: f64 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_147 = 3.14159_f64);
            temporary!(__tmp_148 = 2.5_f64);
            temporary!(__tmp_149 = 2.5_f64);
            temporary!(__tmp_150 = -3.14159_f64);
            temporary!(__tmp_151 = 12345.678_f64);
            temporary!(__tmp_152 = 1e-04_f64);
            temporary!(__tmp_153 = 1e-10_f64);
            temporary!(__tmp_154 = 1_f64);
            temporary!(__tmp_155 = 255.5_f64);
            p_176(
                {
                    let mut __v: std_basic_format_string_char__double__double__double__double__double__double__double__double__double_  = ZeroInitialization::zero_init();
                    std_basic_format_string_char__double__double__double__double__double__double__double__double__double_::constructor_1_1(&raw mut __v, & std::mem::transmute(*b"{:.2f} {:8.3f} {:<8.3f}| {:08.2f} {:+.1e} {:g} {:G} {:a} {:A}\0") ) ;
                    __v
                },
                RvalueRef::bind(&mut __tmp_147),
                RvalueRef::bind(&mut __tmp_148),
                RvalueRef::bind(&mut __tmp_149),
                RvalueRef::bind(&mut __tmp_150),
                RvalueRef::bind(&mut __tmp_151),
                RvalueRef::bind(&mut __tmp_152),
                RvalueRef::bind(&mut __tmp_153),
                RvalueRef::bind(&mut __tmp_154),
                RvalueRef::bind(&mut __tmp_155),
            )
        })
    };
    {
        temporary!(__tmp_156: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_157: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_158: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_159: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_160: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_161: f64 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_156 = 3_f64);
            temporary!(__tmp_157 = 1.5_f64);
            temporary!(__tmp_158 = 0);
            temporary!(__tmp_159 = 100_f64);
            temporary!(__tmp_160 = 3.14159_f64);
            temporary!(__tmp_161 = 2_f64);
            p_177(
                {
                    let mut __v: std_basic_format_string_char__double__double__int__double__double__double_  = ZeroInitialization::zero_init();
                    std_basic_format_string_char__double__double__int__double__double__double_::constructor_1_1(&raw mut __v, & std::mem::transmute(*b"{:#.0f} {:#g} {:#x} {:#.3g} {:.3} {:#}\0") ) ;
                    __v
                },
                RvalueRef::bind(&mut __tmp_156),
                RvalueRef::bind(&mut __tmp_157),
                RvalueRef::bind(&mut __tmp_158),
                RvalueRef::bind(&mut __tmp_159),
                RvalueRef::bind(&mut __tmp_160),
                RvalueRef::bind(&mut __tmp_161),
            )
        })
    };
    {
        temporary!(__tmp_162: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_163: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_164: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_165: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_166: f64 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_162 = ((1_f64) / (0_f64)));
            temporary!(__tmp_163 = ((-1_f64) / (0_f64)));
            temporary!(__tmp_164 = ((1_f64) / (0_f64)));
            temporary!(
                __tmp_165 = if ((((0_f64) / (0_f64)) * (-1_i32 as f64)) == (0_f64)) {
                    1_f64
                } else {
                    2_f64
                }
            );
            temporary!(__tmp_166 = ((1_f64) / (0_f64)));
            p_178(
                {
                    let mut __v: std_basic_format_string_char__double__double__double__double__double_  = ZeroInitialization::zero_init();
                    std_basic_format_string_char__double__double__double__double__double_::constructor_1_1(&raw mut __v, & std::mem::transmute(*b"{} {} {:05} {:+} {:F}\0") ) ;
                    __v
                },
                RvalueRef::bind(&mut __tmp_162),
                RvalueRef::bind(&mut __tmp_163),
                RvalueRef::bind(&mut __tmp_164),
                RvalueRef::bind(&mut __tmp_165),
                RvalueRef::bind(&mut __tmp_166),
            )
        })
    };
    {
        temporary!(__tmp_167: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_168: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_169: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_170: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_171: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_172: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_173: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_167 = 7);
            temporary!(__tmp_168 = 5);
            temporary!(__tmp_169 = 3.14159_f64);
            temporary!(__tmp_170 = 2);
            temporary!(__tmp_171 = 2.71828_f64);
            temporary!(__tmp_172 = 9);
            temporary!(__tmp_173 = 3);
            p_179(
                {
                    let mut __v: std_basic_format_string_char__int__int__double__int__double__int__int_  = ZeroInitialization::zero_init();
                    std_basic_format_string_char__int__int__double__int__double__int__int_::constructor_1_1(&raw mut __v, & std::mem::transmute(*b"{:>{}} {:.{}f} {:{}.{}f}|\0") ) ;
                    __v
                },
                RvalueRef::bind(&mut __tmp_167),
                RvalueRef::bind(&mut __tmp_168),
                RvalueRef::bind(&mut __tmp_169),
                RvalueRef::bind(&mut __tmp_170),
                RvalueRef::bind(&mut __tmp_171),
                RvalueRef::bind(&mut __tmp_172),
                RvalueRef::bind(&mut __tmp_173),
            )
        })
    };
    {
        temporary!(__tmp_174: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_175: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_176: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_177: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_174 = 7);
            temporary!(__tmp_175 = 5);
            temporary!(__tmp_176 = 3.14159_f64);
            temporary!(__tmp_177 = 2);
            p_180(
                {
                    let mut __v: std_basic_format_string_char__int__int__double__int_ =
                        ZeroInitialization::zero_init();
                    std_basic_format_string_char__int__int__double__int_::constructor_1_1(
                        &raw mut __v,
                        &std::mem::transmute(*b"{0:>{1}} {2:.{3}f}\0"),
                    );
                    __v
                },
                RvalueRef::bind(&mut __tmp_174),
                RvalueRef::bind(&mut __tmp_175),
                RvalueRef::bind(&mut __tmp_176),
                RvalueRef::bind(&mut __tmp_177),
            )
        })
    };
    p_181(
        {
            let mut __v: std_basic_format_string_char__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr7arr__const_char__ref_arr7arr__const_char__ref_arr2arr_  = ZeroInitialization::zero_init();
            std_basic_format_string_char__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr7arr__const_char__ref_arr7arr__const_char__ref_arr2arr_::constructor_1_1(&raw mut __v, & std::mem::transmute(*b"{:10}|{:<10}|{:>10}|{:^10}|{:.2}|{:-^10.3}|{:s}\0") ) ;
            __v
        },
        &std::mem::transmute(*b"abc\0"),
        &std::mem::transmute(*b"abc\0"),
        &std::mem::transmute(*b"abc\0"),
        &std::mem::transmute(*b"abc\0"),
        &std::mem::transmute(*b"abcdef\0"),
        &std::mem::transmute(*b"abcdef\0"),
        &std::mem::transmute(*b"s\0"),
    );
    {
        temporary!(__tmp_178: *mut ::libc::c_void = ZeroInitialization::zero_init());
        temporary!(__tmp_179: *mut ::libc::c_void = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_178 = std::ptr::null_mut());
            temporary!(__tmp_179 = std::ptr::null_mut());
            p_182(
                {
                    let mut __v: std_basic_format_string_char__std_nullptr_t__void_ptr_ =
                        ZeroInitialization::zero_init();
                    std_basic_format_string_char__std_nullptr_t__void_ptr_::constructor_1_1(
                        &raw mut __v,
                        &std::mem::transmute(*b"{} {}\0"),
                    );
                    __v
                },
                RvalueRef::bind(&mut __tmp_178),
                RvalueRef::bind(&mut __tmp_179),
            )
        })
    };
    {
        temporary!(__tmp_180: Point = ZeroInitialization::zero_init());
        temporary!(__tmp_181: Point = ZeroInitialization::zero_init());
        temporary!(__tmp_182: Color = ZeroInitialization::zero_init());
        temporary!(__tmp_183: Color = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_180 = Point { x: 1, y: 2 });
            temporary!(__tmp_181 = Point { x: 3, y: 4 });
            temporary!(__tmp_182 = Color_Green);
            temporary!(__tmp_183 = Color_Red);
            p_183(
                {
                    let mut __v: std_basic_format_string_char__Point__Point__Color__Color_ =
                        ZeroInitialization::zero_init();
                    std_basic_format_string_char__Point__Point__Color__Color_::constructor_1_1(
                        &raw mut __v,
                        &std::mem::transmute(*b"{} {:q} {:>8} {:^7}|\0"),
                    );
                    __v
                },
                RvalueRef::bind(&mut __tmp_180),
                RvalueRef::bind(&mut __tmp_181),
                RvalueRef::bind(&mut __tmp_182),
                RvalueRef::bind(&mut __tmp_183),
            )
        })
    };
    {
        temporary!(__tmp_184: Hex = ZeroInitialization::zero_init());
        temporary!(__tmp_185: Hex = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_184 = Hex { v: 42 });
            temporary!(__tmp_185 = Hex { v: 255 });
            p_184(
                {
                    let mut __v: std_basic_format_string_char__Hex__Hex_ =
                        ZeroInitialization::zero_init();
                    std_basic_format_string_char__Hex__Hex_::constructor_1_1(
                        &raw mut __v,
                        &std::mem::transmute(*b"{:05} {:#x}\0"),
                    );
                    __v
                },
                RvalueRef::bind(&mut __tmp_184),
                RvalueRef::bind(&mut __tmp_185),
            )
        })
    };
    {
        temporary!(__tmp_186: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_186 = 7);
            p_185(
                {
                    let mut __v: std_basic_format_string_char__const_char__ref_arr3arr__int__const_char__ref_arr7arr__const_char__ref_arr10arr_  = ZeroInitialization::zero_init();
                    std_basic_format_string_char__const_char__ref_arr3arr__int__const_char__ref_arr7arr__const_char__ref_arr10arr_::constructor_1_1(&raw mut __v, & std::mem::transmute(*b"{:*^10}|{:\xc3\xa9>5}|{:5}|{:.3}\0") ) ;
                    __v
                },
                &std::mem::transmute(*b"\xc3\xa9\0"),
                RvalueRef::bind(&mut __tmp_186),
                &std::mem::transmute(*b"\xe6\x97\xa5\xe6\x9c\xac\0"),
                &std::mem::transmute(*b"\xe6\x97\xa5\xe6\x9c\xac\xe8\xaa\x9e\0"),
            )
        })
    };
    {
        temporary!(__tmp_187: i128 = ZeroInitialization::zero_init());
        temporary!(__tmp_188: u128 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_187 = ((1_i128) << (100)));
            temporary!(__tmp_188 = ((1_u128) << (127)));
            p_186(
                {
                    let mut __v: std_basic_format_string_char____int128__unsigned___int128_ =
                        ZeroInitialization::zero_init();
                    std_basic_format_string_char____int128__unsigned___int128_::constructor_1_1(
                        &raw mut __v,
                        &std::mem::transmute(*b"{} {:x}\0"),
                    );
                    __v
                },
                RvalueRef::bind(&mut __tmp_187),
                RvalueRef::bind(&mut __tmp_188),
            )
        })
    };
    {
        temporary!(__tmp_189: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_190: bool = ZeroInitialization::zero_init());
        temporary!(__tmp_191: f64 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_189 = 1234567);
            temporary!(__tmp_190 = true);
            temporary!(__tmp_191 = 1.5_f64);
            p_187(
                {
                    let mut __v: std_basic_format_string_char__int__bool__double_ =
                        ZeroInitialization::zero_init();
                    std_basic_format_string_char__int__bool__double_::constructor_1_1(
                        &raw mut __v,
                        &std::mem::transmute(*b"{:L} {:L} {:.3Lf}\0"),
                    );
                    __v
                },
                RvalueRef::bind(&mut __tmp_189),
                RvalueRef::bind(&mut __tmp_190),
                RvalueRef::bind(&mut __tmp_191),
            )
        })
    };
    {
        temporary!(__tmp_192: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_192,
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    &raw mut __tmp_192,
                    c"view".as_ptr()
                )
            );
            p_188(
                {
                    let mut __v: std_basic_format_string_char__std_basic_string_view_char__std_char_traits_char___  = ZeroInitialization::zero_init();
                    std_basic_format_string_char__std_basic_string_view_char__std_char_traits_char___::constructor_1_1(&raw mut __v, & std::mem::transmute(*b"{}\0") ) ;
                    __v
                },
                RvalueRef::bind(&mut __tmp_192),
            )
        })
    };
    let mut s: Vec<libc::c_char> = vec![0];
    let _dtor_s = DestroyGuard::new(&raw mut s);
    {
        temporary!(__tmp_193: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_194: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_193 = 1);
            temporary!(__tmp_194 = 2);
            format_to_159(
                back_inserter_0(LvalueRef::bind(&mut s)),
                {
                    let mut __v: std_basic_format_string_char__int__int_ =
                        ZeroInitialization::zero_init();
                    std_basic_format_string_char__int__int_::constructor_1_2(
                        &raw mut __v,
                        &std::mem::transmute(*b"{}-{}\0"),
                    );
                    __v
                },
                RvalueRef::bind(&mut __tmp_193),
                RvalueRef::bind(&mut __tmp_194),
            )
        })
    };
    let mut buf: [libc::c_char; 10] = [(0 as libc::c_char); 10];
    let mut r: std_format_to_n_result_char_ptr_ = {
        temporary!(__tmp_195: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_195 = 1234567);
            format_to_n_163(
                buf.as_mut_ptr(),
                4_isize,
                {
                    let mut __v: std_basic_format_string_char__int_ =
                        ZeroInitialization::zero_init();
                    std_basic_format_string_char__int_::constructor_1_1(
                        &raw mut __v,
                        &std::mem::transmute(*b"{}\0"),
                    );
                    __v
                },
                RvalueRef::bind(&mut __tmp_195),
            )
        })
    };
    (*r.out) = (0 as libc::c_char);
    {
        temporary!(__tmp_196: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%s %s %ld %zu\n".as_ptr() as *const libc::c_char,
            ((s).as_ptr()),
            (buf.as_mut_ptr()),
            (r.size as i64),
            ({
                temporary!(__tmp_196 = 1);
                formatted_size_164(
                    {
                        let mut __v: std_basic_format_string_char__int_ =
                            ZeroInitialization::zero_init();
                        std_basic_format_string_char__int_::constructor_1_2(
                            &raw mut __v,
                            &std::mem::transmute(*b"{:10}\0"),
                        );
                        __v
                    },
                    RvalueRef::bind(&mut __tmp_196),
                )
            }),
        )
    };
    object!(v, (CxxVector<libc::c_char>), |v| Constructor::construct(
        (v),
        ()
    ));
    {
        temporary!(__tmp_197: f64 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_197 = 3.5_f64);
            format_to_160(
                back_inserter_1(LvalueRef::bind(&mut v)),
                {
                    let mut __v: std_basic_format_string_char__double_ =
                        ZeroInitialization::zero_init();
                    std_basic_format_string_char__double_::constructor_1_1(
                        &raw mut __v,
                        &std::mem::transmute(*b"{}\0"),
                    );
                    __v
                },
                RvalueRef::bind(&mut __tmp_197),
            )
        })
    };
    libc::printf(c"%zu\n".as_ptr() as *const libc::c_char, ((v).size()));
    let mut e: *mut libc::c_char = {
        temporary!(__tmp_198: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_198 = 7);
            format_to_161(
                buf.as_mut_ptr(),
                {
                    let mut __v: std_basic_format_string_char__int_ =
                        ZeroInitialization::zero_init();
                    std_basic_format_string_char__int_::constructor_1_2(
                        &raw mut __v,
                        &std::mem::transmute(*b"{:03}\0"),
                    );
                    __v
                },
                RvalueRef::bind(&mut __tmp_198),
            )
        })
    };
    (*e) = (0 as libc::c_char);
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, (buf.as_mut_ptr()));
    bad_192({
        let mut __v: std_basic_string_view_char__std_char_traits_char__ =
            ZeroInitialization::zero_init();
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut __v,
            c"{".as_ptr(),
        );
        __v
    });
    bad_192({
        let mut __v: std_basic_string_view_char__std_char_traits_char__ =
            ZeroInitialization::zero_init();
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut __v,
            c"}".as_ptr(),
        );
        __v
    });
    bad_192({
        let mut __v: std_basic_string_view_char__std_char_traits_char__ =
            ZeroInitialization::zero_init();
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut __v,
            c"{}".as_ptr(),
        );
        __v
    });
    bad_193(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{0} {}".as_ptr(),
            );
            __v
        },
        1,
        2,
    );
    bad_193(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{} {1}".as_ptr(),
            );
            __v
        },
        1,
        2,
    );
    bad_194(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{:z}".as_ptr(),
            );
            __v
        },
        1,
    );
    bad_195(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{:.}".as_ptr(),
            );
            __v
        },
        1_f64,
    );
    bad_194(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{:s}".as_ptr(),
            );
            __v
        },
        1,
    );
    bad_196(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{:d}".as_ptr(),
            );
            __v
        },
        c"a".as_ptr(),
    );
    bad_193(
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
    bad_197(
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
    bad_194(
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
    bad_198(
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
    bad_199(
        {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                c"{:#}".as_ptr(),
            );
            __v
        },
        ('a' as libc::c_char),
    );
    bad_195(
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
    bad_194(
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
    bad_194(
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
    bad_194(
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
    bad_194(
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
    bad_194(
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
    bad_194(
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
    object!(
        w,
        (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__),
        |w| {
            temporary!(__tmp_199: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_200: f64 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_199 = 1);
                temporary!(__tmp_200 = 2.5_f64);
                format_155(
                    w,
                    {
                        let mut __v: std_basic_format_string_wchar_t__int__const_wchar_t__ref_arr3arr__double_  = ZeroInitialization::zero_init();
                        std_basic_format_string_wchar_t__int__const_wchar_t__ref_arr3arr__double_::constructor_1_1(&raw mut __v, & [123 as i32 , 125 as i32 , 32 as i32 , 123 as i32 , 58 as i32 , 62 as i32 , 53 as i32 , 125 as i32 , 32 as i32 , 123 as i32 , 125 as i32 , 0 as i32 , ] ) ;
                        __v
                    },
                    RvalueRef::bind(&mut __tmp_199),
                    &[97 as i32, 98 as i32, 0 as i32],
                    RvalueRef::bind(&mut __tmp_200),
                )
            })
        }
    );
    libc::printf(
        c"%ls\n".as_ptr() as *const libc::c_char,
        (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::c_str(
            LvalueRef::bind(&raw const w),
        )),
    );
    let mut big: f64 = 1e+300_f64;
    {
        temporary!(__tmp_201: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%zu\n".as_ptr() as *const libc::c_char,
            ((*temporary!(
                __tmp_201,
                format_127(
                    &raw mut __tmp_201,
                    {
                        let mut __v: std_basic_format_string_char__double_ref_ =
                            ZeroInitialization::zero_init();
                        std_basic_format_string_char__double_ref_::constructor_1_1(
                            &raw mut __v,
                            &std::mem::transmute(*b"{:f}\0"),
                        );
                        __v
                    },
                    LvalueRef::bind(&mut big),
                )
            ))
            .len()
                - 1),
        )
    };
    {
        temporary!(__tmp_202: f64 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_202 = 0.1_f64);
            p_189(
                {
                    let mut __v: std_basic_format_string_char__double_ =
                        ZeroInitialization::zero_init();
                    std_basic_format_string_char__double_::constructor_1_2(
                        &raw mut __v,
                        &std::mem::transmute(*b"{:.50f}\0"),
                    );
                    __v
                },
                RvalueRef::bind(&mut __tmp_202),
            )
        })
    };
    {
        temporary!(__tmp_203: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_204: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_205: f64 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_203 = 2.5_f64);
            temporary!(__tmp_204 = 2.5_f64);
            temporary!(__tmp_205 = 2.5_f64);
            p_190(
                {
                    let mut __v: std_basic_format_string_char__double__double__double_ =
                        ZeroInitialization::zero_init();
                    std_basic_format_string_char__double__double__double_::constructor_1_1(
                        &raw mut __v,
                        &std::mem::transmute(*b"{:.0f} {:.0e} {:.0g}\0"),
                    );
                    __v
                },
                RvalueRef::bind(&mut __tmp_203),
                RvalueRef::bind(&mut __tmp_204),
                RvalueRef::bind(&mut __tmp_205),
            )
        })
    };
    {
        temporary!(__tmp_206: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_207: f64 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_206 = 0_f64);
            temporary!(__tmp_207 = 1.5_f64);
            p_191(
                {
                    let mut __v: std_basic_format_string_char__double__double_ =
                        ZeroInitialization::zero_init();
                    std_basic_format_string_char__double__double_::constructor_1_1(
                        &raw mut __v,
                        &std::mem::transmute(*b"{:e} {:E}\0"),
                    );
                    __v
                },
                RvalueRef::bind(&mut __tmp_206),
                RvalueRef::bind(&mut __tmp_207),
            )
        })
    };
    {
        temporary!(__tmp_208: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_209: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_210: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_211: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_212: f64 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_208 = 1e-04_f64);
            temporary!(__tmp_209 = 0_f64);
            temporary!(__tmp_210 = 1e+10_f64);
            temporary!(__tmp_211 = 1_f64);
            temporary!(__tmp_212 = 1_f64);
            p_178(
                {
                    let mut __v: std_basic_format_string_char__double__double__double__double__double_  = ZeroInitialization::zero_init();
                    std_basic_format_string_char__double__double__double__double__double_::constructor_1_2(&raw mut __v, & std::mem::transmute(*b"{:#.4g} {:#g} {:#g} {:#e} {:#a}\0") ) ;
                    __v
                },
                RvalueRef::bind(&mut __tmp_208),
                RvalueRef::bind(&mut __tmp_209),
                RvalueRef::bind(&mut __tmp_210),
                RvalueRef::bind(&mut __tmp_211),
                RvalueRef::bind(&mut __tmp_212),
            )
        })
    };
    let mut args : std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = make_format_args_85 ( LvalueRef ::bind ( & mut s ) , ) ;
    {
        temporary!(__tmp_213: FnPtr<Generic> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_213 = lambda! ( Generic , { } , | mut a : bool , | { { libc:: printf ( c"other\n" .as_ptr() as *const libc::c_char , ) ;
} } , | mut a : libc::c_char , | { { libc:: printf ( c"other\n" .as_ptr() as *const libc::c_char , ) ;
} } , | mut a : i32 , | { { libc:: printf ( c"int %d\n" .as_ptr() as *const libc::c_char , ( a ) , ) ;
} } , | mut a : u32 , | { { libc:: printf ( c"other\n" .as_ptr() as *const libc::c_char , ) ;
} } , | mut a : i64 , | { { libc:: printf ( c"other\n" .as_ptr() as *const libc::c_char , ) ;
} } , | mut a : u64 , | { { libc:: printf ( c"other\n" .as_ptr() as *const libc::c_char , ) ;
} } , | mut a : i128 , | { { libc:: printf ( c"other\n" .as_ptr() as *const libc::c_char , ) ;
} } , | mut a : u128 , | { { libc:: printf ( c"other\n" .as_ptr() as *const libc::c_char , ) ;
} } , | mut a : f32 , | { { libc:: printf ( c"other\n" .as_ptr() as *const libc::c_char , ) ;
} } , | mut a : f64 , | { { libc:: printf ( c"other\n" .as_ptr() as *const libc::c_char , ) ;
} } , | mut a : f64 , | { { libc:: printf ( c"other\n" .as_ptr() as *const libc::c_char , ) ;
} } , | mut a : *const libc::c_char , | { { libc:: printf ( c"other\n" .as_ptr() as *const libc::c_char , ) ;
} } , | mut a : std_basic_string_view_char__std_char_traits_char__ , | { { libc:: printf ( c"other\n" .as_ptr() as *const libc::c_char , ) ;
} } , | mut a : *const ::libc::c_void , | { { libc:: printf ( c"other\n" .as_ptr() as *const libc::c_char , ) ;
} } , | mut a : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle , | { { libc:: printf ( c"other\n" .as_ptr() as *const libc::c_char , ) ;
} } , | mut a : std_monostate , | { { libc:: printf ( c"other\n" .as_ptr() as *const libc::c_char , ) ;
} } ) );
            visit_format_arg_84 ( RvalueRef ::bind ( & mut __tmp_213 ) , <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() , )
        })
    };
    0
}
pub unsafe fn throwing___throw_length_error_46(mut what: *const libc::c_char) {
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
                Box::new((base_ptr!(__p, __base) as *mut std_logic_error))
            }),
            ("St9exception", |__p| {
                Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
            }),
        ],
    );
}
pub unsafe fn throwing___throw_out_of_range_37(mut what: *const libc::c_char) {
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
pub unsafe fn basic_string_construct_49(
    __return: *mut Vec<libc::c_char>,
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    _a2: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let _a2 = (_a2.as_ptr() as *const CxxAllocator<libc::c_char>);
    let mut string: Vec<libc::c_char> = vec![0];
    let _dtor_string = DestroyGuard::new(&raw mut string);
    'loop_: while ((first) != (last)) {
        'for_body: {
            {
                let mut __tmp_214 = { (*first) };
                (string).pop();
                (string).push((__tmp_214));
                (string).push(0)
            };
        }
        first.prefix_inc();
    }
    __return.write(std::mem::replace((&mut string), vec![0]));
    return;
}
pub unsafe fn basic_string_insert_200(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut pos: usize,
    mut n: usize,
    mut c: libc::c_char,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = (self_.as_ptr() as *mut Vec<libc::c_char>);
    return LvalueRef::bind({
        temporary!(__tmp_215: Vec<libc::c_char> = ZeroInitialization::zero_init());
        (({
            temporary!(
                __tmp_215 = vec![(c); (n) as usize]
                    .iter()
                    .cloned()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>()
            );
            throwing_basic_string_insert_82(
                LvalueRef::bind(self_),
                pos,
                LvalueRef::bind(&mut __tmp_215),
            )
        })
        .as_ptr() as *mut Vec<libc::c_char>)
    });
}
pub unsafe fn basic_string_insert_83(
    __return: *mut RandomAccessIterator<libc::c_char>,
    self_: LvalueRef<Vec<libc::c_char>>,
    position: ParameterObject<RandomAccessIterator<libc::c_char>>,
    mut c: libc::c_char,
) {
    let position = (position.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    let self_ = (self_.as_ptr() as *mut Vec<libc::c_char>);
    let mut pos: usize = {
        temporary!(__tmp_217: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        ((match (
            (temporary!(__tmp_217 = RandomAccessIterator::Vec((*self_).as_ptr().cast_mut()))
                as *const RandomAccessIterator<libc::c_char>),
        ) {
            (__tmp_216,) => {
                let mut __r: isize = 0;
                Subtraction::subtraction(
                    &raw mut __r,
                    (position).bind_lvalue_const(),
                    (__tmp_216).bind_lvalue_const(),
                );
                __r
            }
        }) as usize)
    };
    {
        temporary!(__tmp_218: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_218 = vec![(c); (1_usize) as usize]
                    .iter()
                    .cloned()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>()
            );
            throwing_basic_string_insert_82(
                LvalueRef::bind(self_),
                pos,
                LvalueRef::bind(&mut __tmp_218),
            )
        })
    };
    Addition::addition(
        (__return),
        (&mut (RandomAccessIterator::Vec((*self_).as_mut_ptr()))).bind_lvalue_const(),
        (&(pos as isize)).bind_lvalue_const(),
    );
    return;
}
pub unsafe fn basic_string_convert_50(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
) -> std_basic_string_view_char__std_char_traits_char__ {
    let self_ = (self_.as_ptr() as *const Vec<libc::c_char>);
    return {
        let mut __v: std_basic_string_view_char__std_char_traits_char__ =
            ZeroInitialization::zero_init();
        std_basic_string_view_char__std_char_traits_char__::constructor_3(
            &raw mut __v,
            (*self_).as_ptr(),
            ((*self_).len() - 1),
        );
        __v
    };
}
pub unsafe fn basic_string_append_79(
    self_: LvalueRef<Vec<libc::c_char>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = (self_.as_ptr() as *mut Vec<libc::c_char>);
    let view = (view.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
    return LvalueRef::bind({
        let mut __tmp_219 = {
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        let mut __tmp_220 = {
            std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        {
            (*self_).splice((*self_).len().saturating_sub(1)..(*self_).len(), {
                let mut v = ::std::slice::from_raw_parts((__tmp_219), (__tmp_220)).to_vec();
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
    let a = (a.as_ptr() as *const libc::c_char);
    let b = (b.as_ptr() as *const libc::c_char);
    return (((*a) as i32) == ((*b) as i32));
}
pub unsafe fn char_traits_eq_41(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = (a.as_ptr() as *const i32);
    let b = (b.as_ptr() as *const i32);
    return ((*a) == (*b));
}
pub unsafe fn char_traits_lt_40(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = (a.as_ptr() as *const i32);
    let b = (b.as_ptr() as *const i32);
    {
        return ((*a) < (*b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn check_position_201(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut pos: usize,
    mut name: *const libc::c_char,
) {
    let self_ = (self_.as_ptr() as *const Vec<libc::c_char>);
    if ((pos) > ((*self_).len() - 1)) {
        {
            temporary!(__tmp_222: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_223: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_221: Vec<libc::c_char> = ZeroInitialization::zero_init());
            throwing___throw_out_of_range_37(
                (*temporary!(
                    __tmp_221 = ({
                        let mut __tmp2 = ({
                            let mut __s = ({
                                let mut __tmp2 = ({
                                    let mut __s = ({
                                        let mut __tmp2 = ({
                                            let mut __tmp2 = (std::slice::from_raw_parts(
                                                (c"basic_string::".as_ptr()),
                                                (0..)
                                                    .take_while(|&i| {
                                                        *(c"basic_string::".as_ptr()).add(i) != 0
                                                    })
                                                    .count()
                                                    + 1,
                                            )
                                            .to_vec());
                                            __tmp2.pop();
                                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                                (name),
                                                (0..).position(|i| *(name).add(i) == 0).unwrap(),
                                            ));
                                            __tmp2.push(0);
                                            __tmp2
                                        });
                                        __tmp2.pop();
                                        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                            (c": __pos (which is ".as_ptr()),
                                            (0..)
                                                .position(|i| {
                                                    *(c": __pos (which is ".as_ptr()).add(i) == 0
                                                })
                                                .unwrap(),
                                        ));
                                        __tmp2.push(0);
                                        __tmp2
                                    });
                                    __s.append_chars(
                                        (*temporary!(
                                            __tmp_222 = (pos as u64)
                                                .format_into(&mut std::fmt::NumBuffer::new())
                                                .bytes()
                                                .map(|__b| __b as libc::c_char)
                                                .chain([0])
                                                .collect::<Vec<_>>()
                                        ))
                                        .chars(),
                                    );
                                    __s
                                });
                                __tmp2.pop();
                                __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                    (c") > this->size() (which is ".as_ptr()),
                                    (0..)
                                        .position(|i| {
                                            *(c") > this->size() (which is ".as_ptr()).add(i) == 0
                                        })
                                        .unwrap(),
                                ));
                                __tmp2.push(0);
                                __tmp2
                            });
                            __s.append_chars(
                                (*temporary!(
                                    __tmp_223 = (((*self_).len() - 1) as u64)
                                        .format_into(&mut std::fmt::NumBuffer::new())
                                        .bytes()
                                        .map(|__b| __b as libc::c_char)
                                        .chain([0])
                                        .collect::<Vec<_>>()
                                ))
                                .chars(),
                            );
                            __s
                        });
                        __tmp2.pop();
                        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                            (c")".as_ptr()),
                            (0..).position(|i| *(c")".as_ptr()).add(i) == 0).unwrap(),
                        ));
                        __tmp2.push(0);
                        __tmp2
                    })
                ))
                .as_ptr(),
            )
        };
    }
}
pub unsafe fn throwing_basic_string_insert_82(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut pos: usize,
    other: LvalueRef<Const<Vec<libc::c_char>>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = (self_.as_ptr() as *mut Vec<libc::c_char>);
    let other = (other.as_ptr() as *const Vec<libc::c_char>);
    check_position_201(LvalueRef::bind(self_), pos, c"insert".as_ptr());
    return LvalueRef::bind({
        (*self_).insert_chars((pos), (*other).chars());
        &raw mut (*self_)
    });
}
pub unsafe fn throwing_basic_string_insert_81(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut pos: usize,
    mut n: usize,
    mut c: libc::c_char,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = (self_.as_ptr() as *mut Vec<libc::c_char>);
    check_position_201(LvalueRef::bind(self_), pos, c"insert".as_ptr());
    return LvalueRef::bind(
        ((basic_string_insert_200(LvalueRef::bind(self_), pos, n, c)).as_ptr()
            as *mut Vec<libc::c_char>),
    );
}
impl CopyAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut npos_36);
    libcc2rs::LazyStatic::get(&raw mut npos_39);
    libcc2rs::LazyStatic::get(&raw mut npos_43);
    libcc2rs::LazyStatic::get(&raw mut _S_is_string_55);
    libcc2rs::LazyStatic::get(&raw mut _S_is_string_56);
    libcc2rs::LazyStatic::get(&raw mut _S_is_string_57);
    libcc2rs::LazyStatic::get(&raw mut _S_is_string_58);
    libcc2rs::LazyStatic::get(&raw mut _S_is_string_59);
    libcc2rs::LazyStatic::get(&raw mut _S_is_string_60);
    libcc2rs::LazyStatic::get(&raw mut _S_is_string_61);
}
