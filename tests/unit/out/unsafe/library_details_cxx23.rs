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
pub struct std_in_place_index_t_0_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_index_t_1_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_index_t_2_ {
    __empty: EmptyObject,
}
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub static mut in_place_index_1: std::cell::LazyCell<std_in_place_index_t_1_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_1_>::default() });
pub static mut in_place_index_2: std::cell::LazyCell<std_in_place_index_t_2_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_2_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_integer_sequence_unsigned_long__0__1_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_sentinel_t {
    __empty: EmptyObject,
}
pub static mut default_sentinel_3: std::cell::LazyCell<std_default_sentinel_t> =
    std::cell::LazyCell::new(|| unsafe { <std_default_sentinel_t>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__
{
    type DifferenceType = i64;
    type ValueType = (i32, i32);
    type Pointer = *mut (i32, i32);
    type Reference = LvalueRef<(i32, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__
{
    type DifferenceType = i64;
    type ValueType = (i32, i32);
    type Pointer = *const (i32, i32);
    type Reference = LvalueRef<Const<(i32, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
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
pub unsafe fn operator_eq_4(
    _a0: LvalueRef<Const<std_from_chars_result>>,
    _a1: LvalueRef<Const<std_from_chars_result>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const std_from_chars_result;
    let _a1 = _a1.as_ptr() as *const std_from_chars_result;
    return (((*_a0).ptr) == ((*_a1).ptr)) && (((*_a0).ec) == ((*_a1).ec));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_from_chars_result {
    pub ptr: *const libc::c_char,
    pub ec: std_errc,
}
pub type std_chars_format = i32;
pub const std_chars_format_scientific: std_chars_format = 1;
pub const std_chars_format_fixed: std_chars_format = 2;
pub const std_chars_format_hex: std_chars_format = 4;
pub const std_chars_format_general: std_chars_format = 3;
pub unsafe fn __charconv_digit_5(mut c: libc::c_char, mut base: i32) -> i32 {
    let mut digit: i32 = if ((c as i32) >= (('0' as libc::c_char) as i32))
        && ((c as i32) <= (('9' as libc::c_char) as i32))
    {
        (c as i32) - (('0' as libc::c_char) as i32)
    } else {
        if ((c as i32) >= (('a' as libc::c_char) as i32))
            && ((c as i32) <= (('z' as libc::c_char) as i32))
        {
            ((c as i32) - (('a' as libc::c_char) as i32)) + (10)
        } else {
            if ((c as i32) >= (('A' as libc::c_char) as i32))
                && ((c as i32) <= (('Z' as libc::c_char) as i32))
            {
                ((c as i32) - (('A' as libc::c_char) as i32)) + (10)
            } else {
                base
            }
        }
    };
    return if (digit) < (base) { digit } else { -1_i32 };
}
pub unsafe fn __charconv_parse_6(
    mut s: *const libc::c_char,
    mut end: *mut *mut libc::c_char,
    mut _a2: f64,
) -> f64 {
    return libc::strtod(s, end);
}
pub unsafe fn __charconv_skip_7(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    mut word: *const libc::c_char,
) -> *const libc::c_char {
    'loop_: while ((*word) as i32) != (('\0' as libc::c_char) as i32) {
        'for_body: {
            if ((first) == (last)) || ((((*first) as i32) | (32)) != ((*word) as i32)) {
                return std::ptr::null();
            }
        }
        {
            word.prefix_inc();
            first.prefix_inc()
        };
    }
    return first;
}
pub unsafe fn __charconv_find_end_8(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    mut format: std_chars_format,
) -> *const libc::c_char {
    let mut p: *const libc::c_char = first;
    if ((p) != (last)) && (((*p) as i32) == (('-' as libc::c_char) as i32)) {
        p.prefix_inc();
    }
    {
        let mut infinity: *const libc::c_char = __charconv_skip_7(p, last, c"inf".as_ptr());
        if !(infinity).is_null() {
            let mut rest: *const libc::c_char =
                __charconv_skip_7(infinity, last, c"inity".as_ptr());
            return if !(rest).is_null() { rest } else { infinity };
        }
    }
    {
        let mut nan: *const libc::c_char = __charconv_skip_7(p, last, c"nan".as_ptr());
        if !(nan).is_null() {
            if ((nan) != (last)) && (((*nan) as i32) == (('(' as libc::c_char) as i32)) {
                p = nan.offset((1) as isize);
                'loop_: while (p) != (last) {
                    'for_body: {
                        if ((*p) as i32) == ((')' as libc::c_char) as i32) {
                            return p.offset((1) as isize);
                        }
                        if (((*p) as i32) != (('_' as libc::c_char) as i32))
                            && ((__charconv_digit_5(*p, 36)) < (0))
                        {
                            break 'loop_;
                        }
                    }
                    p.prefix_inc();
                }
            }
            return nan;
        }
    }
    let mut base: i32 = if (format) == (std_chars_format_hex) {
        16
    } else {
        10
    };
    let mut digits: i32 = 0;
    {
        let mut point: bool = false;
        'loop_: while (p) != (last) {
            'for_body: {
                if (((*p) as i32) == (('.' as libc::c_char) as i32)) && (!(point)) {
                    point = true;
                } else if (__charconv_digit_5(*p, base)) >= (0) {
                    digits.prefix_inc();
                } else {
                    break 'loop_;
                }
            }
            p.prefix_inc();
        }
    }
    if (digits) == (0) {
        return first;
    }
    if (format) == (std_chars_format_fixed) {
        return p;
    }
    let mut end: *const libc::c_char = if (format) == (std_chars_format_scientific) {
        first
    } else {
        p
    };
    if ((p) != (last))
        && ((((*p) as i32) | (32))
            == ((if (base) == (16) {
                'p' as libc::c_char
            } else {
                'e' as libc::c_char
            }) as i32))
    {
        p.prefix_inc();
        if ((p) != (last))
            && ((((*p) as i32) == (('+' as libc::c_char) as i32))
                || (((*p) as i32) == (('-' as libc::c_char) as i32)))
        {
            p.prefix_inc();
        }
        'loop_: while ((p) != (last))
            && (((*p) as i32) >= (('0' as libc::c_char) as i32))
            && (((*p) as i32) <= (('9' as libc::c_char) as i32))
        {
            'for_body: {
                end = p.offset((1) as isize);
            }
            p.prefix_inc();
        }
    }
    return end;
}
pub unsafe fn __charconv_from_chars_9(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    value: LvalueRef<f64>,
    mut format: std_chars_format,
) -> std_from_chars_result {
    let value = value.as_ptr() as *mut f64;
    let mut end: *const libc::c_char = __charconv_find_end_8(first, last, format);
    if (end) == (first) {
        return std_from_chars_result {
            ptr: first,
            ec: std_errc_invalid_argument,
        };
    }
    let mut text: *mut libc::c_char = Box::leak(
        (0..(((((end as usize).wrapping_sub(first as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
            + (3_i64)) as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    )
    .as_mut_ptr();
    let mut size: i32 = 0;
    let mut p: *const libc::c_char = first;
    if ((*p) as i32) == (('-' as libc::c_char) as i32) {
        (*text.offset((size.postfix_inc()) as isize)) = *p.postfix_inc();
    }
    if ((format) == (std_chars_format_hex))
        && ((((*p) as i32) == (('.' as libc::c_char) as i32))
            || ((__charconv_digit_5(*p, 16)) >= (0)))
    {
        (*text.offset((size.postfix_inc()) as isize)) = '0' as libc::c_char;
        (*text.offset((size.postfix_inc()) as isize)) = 'x' as libc::c_char;
    }
    'loop_: while (p) != (end) {
        (*text.offset((size.postfix_inc()) as isize)) = *p.postfix_inc();
    }
    (*text.offset((size) as isize)) = '\0' as libc::c_char;
    let mut saved: i32 = *libcc2rs::cpp2rust_errno_unsafe();
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
    let mut rounding: i32 = libcc2rs::fegetround();
    if (rounding) != (0) {
        libcc2rs::fesetround(0);
    }
    let mut result: f64 = __charconv_parse_6((text).cast_const(), std::ptr::null_mut(), 0_f64);
    if (rounding) != (0) {
        libcc2rs::fesetround(rounding);
    }
    let mut out_of_range: bool = ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ERANGE))
        && (((result).is_infinite()) || ((result) == (0_f64)));
    (*libcc2rs::cpp2rust_errno_unsafe()) = saved;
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
    if out_of_range {
        return std_from_chars_result {
            ptr: end,
            ec: std_errc_result_out_of_range,
        };
    }
    (*value) = result;
    return std_from_chars_result {
        ptr: end,
        ec: 0_i32,
    };
}
pub unsafe fn from_chars_10(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    value: LvalueRef<f64>,
    mut format: std_chars_format,
) -> std_from_chars_result {
    let value = value.as_ptr() as *mut f64;
    return __charconv_from_chars_9(first, last, LvalueRef::bind(value), format);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_invoke_memfun_ref_11(
    f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
    object: LvalueRef<*mut X>,
    args: LvalueRef<i16>,
) -> i32 {
    let f = f.as_ptr()
        as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
    let object = object.as_ptr() as *mut *mut X;
    let args = args.as_ptr() as *mut i16;
    return (*f).call(LvalueRef::bind(*object), (*args) as i32);
}
pub unsafe fn __cpp2rust_invoke_memfun_ref_12(
    f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
    object: LvalueRef<*mut X>,
    args: LvalueRef<i32>,
) -> i32 {
    let f = f.as_ptr()
        as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
    let object = object.as_ptr() as *mut *mut X;
    let args = args.as_ptr() as *mut i32;
    return (*f).call(LvalueRef::bind(*object), *args);
}
pub unsafe fn __cpp2rust_invoke_memfun_ref_13(
    f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
    object: LvalueRef<X>,
    args: LvalueRef<i16>,
) -> i32 {
    let f = f.as_ptr()
        as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
    let object = object.as_ptr() as *mut X;
    let args = args.as_ptr() as *mut i16;
    return (*f).call(LvalueRef::bind(object), (*args) as i32);
}
pub unsafe fn __cpp2rust_invoke_memfun_ref_14(
    f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
    object: LvalueRef<X>,
    args: LvalueRef<i32>,
) -> i32 {
    let f = f.as_ptr()
        as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
    let object = object.as_ptr() as *mut X;
    let args = args.as_ptr() as *mut i32;
    return (*f).call(LvalueRef::bind(object), *args);
}
pub unsafe fn __cpp2rust_invoke_memfun_deref_15(
    f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
    object: LvalueRef<*mut X>,
    args: LvalueRef<i16>,
) -> i32 {
    let f = f.as_ptr()
        as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
    let object = object.as_ptr() as *mut *mut X;
    let args = args.as_ptr() as *mut i16;
    return (*f).call(LvalueRef::bind(&(*(*object))), (*args) as i32);
}
pub unsafe fn __cpp2rust_invoke_memfun_deref_16(
    f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
    object: LvalueRef<*mut X>,
    args: LvalueRef<i32>,
) -> i32 {
    let f = f.as_ptr()
        as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
    let object = object.as_ptr() as *mut *mut X;
    let args = args.as_ptr() as *mut i32;
    return (*f).call(LvalueRef::bind(&(*(*object))), *args);
}
pub unsafe fn __cpp2rust_invoke_memobj_ref_17(
    f: RvalueRef<DataMemberPointer>,
    object: LvalueRef<*mut X>,
) -> LvalueRef<i32> {
    let f = f.as_ptr() as *mut DataMemberPointer;
    let object = object.as_ptr() as *mut *mut X;
    return LvalueRef::bind(&mut (*(*object).wrapping_byte_offset((*f).offset()).cast::<i32>()));
}
pub unsafe fn __cpp2rust_invoke_memobj_ref_18(
    f: RvalueRef<DataMemberPointer>,
    object: LvalueRef<X>,
) -> LvalueRef<i32> {
    let f = f.as_ptr() as *mut DataMemberPointer;
    let object = object.as_ptr() as *mut X;
    return LvalueRef::bind(&mut (*(object).wrapping_byte_offset((*f).offset()).cast::<i32>()));
}
pub unsafe fn __cpp2rust_invoke_memobj_deref_19(
    f: RvalueRef<DataMemberPointer>,
    object: LvalueRef<*mut X>,
) -> LvalueRef<i32> {
    let f = f.as_ptr() as *mut DataMemberPointer;
    let object = object.as_ptr() as *mut *mut X;
    return LvalueRef::bind(
        &mut (*(&mut (*(*object)) as *mut X)
            .wrapping_byte_offset((*f).offset())
            .cast::<i32>()),
    );
}
pub unsafe fn __invoke_20(f: RvalueRef<DataMemberPointer>, args: LvalueRef<X>) -> LvalueRef<i32> {
    let f = f.as_ptr() as *mut DataMemberPointer;
    let args = args.as_ptr() as *mut X;
    {
        {
            {
                {
                    return LvalueRef::bind(
                        (__cpp2rust_invoke_memobj_ref_18(RvalueRef::bind(f), LvalueRef::bind(args)))
                            .as_ptr() as *mut i32,
                    );
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_21(
    f: RvalueRef<DataMemberPointer>,
    args: LvalueRef<*mut X>,
) -> LvalueRef<i32> {
    let f = f.as_ptr() as *mut DataMemberPointer;
    let args = args.as_ptr() as *mut *mut X;
    {
        {
            {
                {
                    return LvalueRef::bind(
                        (__cpp2rust_invoke_memobj_ref_17(RvalueRef::bind(f), LvalueRef::bind(args)))
                            .as_ptr() as *mut i32,
                    );
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_22(
    f: RvalueRef<DataMemberPointer>,
    args: LvalueRef<*mut X>,
) -> LvalueRef<i32> {
    let f = f.as_ptr() as *mut DataMemberPointer;
    let args = args.as_ptr() as *mut *mut X;
    {
        {
            {
                {
                    return LvalueRef::bind(
                        (__cpp2rust_invoke_memobj_deref_19(
                            RvalueRef::bind(f),
                            LvalueRef::bind(args),
                        ))
                        .as_ptr() as *mut i32,
                    );
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_23(
    f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
    args_1: LvalueRef<X>,
    args_2: LvalueRef<i32>,
) -> i32 {
    let f = f.as_ptr()
        as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
    let args_1 = args_1.as_ptr() as *mut X;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        {
            return __cpp2rust_invoke_memfun_ref_14(
                RvalueRef::bind(f),
                LvalueRef::bind(args_1),
                LvalueRef::bind(args_2),
            );
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_24(
    f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
    args_1: LvalueRef<*mut X>,
    args_2: LvalueRef<i16>,
) -> i32 {
    let f = f.as_ptr()
        as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
    let args_1 = args_1.as_ptr() as *mut *mut X;
    let args_2 = args_2.as_ptr() as *mut i16;
    {
        {
            return __cpp2rust_invoke_memfun_ref_11(
                RvalueRef::bind(f),
                LvalueRef::bind(args_1),
                LvalueRef::bind(args_2),
            );
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_25(
    f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
    args_1: LvalueRef<*mut X>,
    args_2: LvalueRef<i32>,
) -> i32 {
    let f = f.as_ptr()
        as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
    let args_1 = args_1.as_ptr() as *mut *mut X;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        {
            return __cpp2rust_invoke_memfun_ref_12(
                RvalueRef::bind(f),
                LvalueRef::bind(args_1),
                LvalueRef::bind(args_2),
            );
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_26(
    f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
    args_1: LvalueRef<*mut X>,
    args_2: LvalueRef<i16>,
) -> i32 {
    let f = f.as_ptr()
        as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
    let args_1 = args_1.as_ptr() as *mut *mut X;
    let args_2 = args_2.as_ptr() as *mut i16;
    {
        {
            {
                return __cpp2rust_invoke_memfun_deref_15(
                    RvalueRef::bind(f),
                    LvalueRef::bind(args_1),
                    LvalueRef::bind(args_2),
                );
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_27(
    f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
    args_1: LvalueRef<*mut X>,
    args_2: LvalueRef<i32>,
) -> i32 {
    let f = f.as_ptr()
        as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
    let args_1 = args_1.as_ptr() as *mut *mut X;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        {
            {
                return __cpp2rust_invoke_memfun_deref_16(
                    RvalueRef::bind(f),
                    LvalueRef::bind(args_1),
                    LvalueRef::bind(args_2),
                );
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_28(
    f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
    args_1: LvalueRef<X>,
    args_2: LvalueRef<i16>,
) -> i32 {
    let f = f.as_ptr()
        as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
    let args_1 = args_1.as_ptr() as *mut X;
    let args_2 = args_2.as_ptr() as *mut i16;
    {
        {
            return __cpp2rust_invoke_memfun_ref_13(
                RvalueRef::bind(f),
                LvalueRef::bind(args_1),
                LvalueRef::bind(args_2),
            );
        }
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_tuple_elements_0__int__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        let rest = rest.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(*first);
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
impl std___cpp2rust_tuple_elements_0__int__int_ {}
impl std___cpp2rust_tuple_elements_1__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        _ = <std___cpp2rust_tuple_elements_2_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__int_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_2_>,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_1__int_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_2_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_2_ {
                __empty: EmptyObject::new(),
            }
        }
    }
}
impl std___cpp2rust_tuple_elements_0__int__long_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<i64>,
    ) {
        let first = first.as_ptr() as *mut i32;
        let rest = rest.as_ptr() as *mut i64;
        std___cpp2rust_tuple_elements_1__long_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int__long_ {
    pub __base: std___cpp2rust_tuple_elements_1__long_,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int__long_ {}
impl std___cpp2rust_tuple_elements_1__long_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i64>,
    ) {
        let first = first.as_ptr() as *mut i64;
        _ = <std___cpp2rust_tuple_elements_2_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__long_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_2_>,
    pub element: i64,
}
impl std___cpp2rust_tuple_elements_1__long_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_element_29(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.as_ptr() as *const std___cpp2rust_tuple_elements_1__int_;
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_30(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__int__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__int__int_;
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_31(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__long_>>,
) -> LvalueRef<Const<i64>> {
    let elements = elements.as_ptr() as *const std___cpp2rust_tuple_elements_1__long_;
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_32(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__int__long_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__int__long_;
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_get_33(t: LvalueRef<Const<[i32; 2]>>) -> LvalueRef<Const<i32>> {
    let t = t.as_ptr() as *const [i32; 2];
    return LvalueRef::bind(&raw const (&(*t))[1]);
}
pub unsafe fn __cpp2rust_get_34(t: LvalueRef<Const<[i32; 2]>>) -> LvalueRef<Const<i32>> {
    let t = t.as_ptr() as *const [i32; 2];
    return LvalueRef::bind(&raw const (&(*t))[0]);
}
pub unsafe fn __cpp2rust_get_35(t: LvalueRef<Const<(i32, i32)>>) -> LvalueRef<Const<i32>> {
    let t = t.as_ptr() as *const (i32, i32);
    return LvalueRef::bind(&*(*t).get::<1>());
}
pub unsafe fn __cpp2rust_get_36(t: LvalueRef<Const<(i32, i32)>>) -> LvalueRef<Const<i32>> {
    let t = t.as_ptr() as *const (i32, i32);
    return LvalueRef::bind(&*(*t).get::<0>());
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_convert_tag {
    __empty: EmptyObject,
}
impl std_tuple_int__int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: RvalueRef<i32>,
    ) {
        let values_0 = values_0.as_ptr() as *mut i32;
        let values_1 = values_1.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_0__int__int_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int__int__unusable {
    __empty: EmptyObject,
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
impl std_tuple_int__long_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: RvalueRef<i64>,
    ) {
        let values_0 = values_0.as_ptr() as *mut i32;
        let values_1 = values_1.as_ptr() as *mut i64;
        std___cpp2rust_tuple_elements_0__int__long_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int__long__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int__long_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int__long_,
}
pub unsafe fn get_37(t: LvalueRef<Const<std_tuple_int__int_>>) -> LvalueRef<Const<i32>> {
    let t = t.as_ptr() as *const std_tuple_int__int_;
    return LvalueRef::bind(
        (__cpp2rust_element_29(LvalueRef::bind(&(*t).__elements.__base))).as_ptr() as *const i32,
    );
}
pub unsafe fn get_38(t: LvalueRef<Const<std_tuple_int__int_>>) -> LvalueRef<Const<i32>> {
    let t = t.as_ptr() as *const std_tuple_int__int_;
    return LvalueRef::bind(
        (__cpp2rust_element_30(LvalueRef::bind(&(*t).__elements))).as_ptr() as *const i32,
    );
}
pub unsafe fn get_39(t: LvalueRef<Const<std_tuple_int__long_>>) -> LvalueRef<Const<i64>> {
    let t = t.as_ptr() as *const std_tuple_int__long_;
    return LvalueRef::bind(
        (__cpp2rust_element_31(LvalueRef::bind(&(*t).__elements.__base))).as_ptr() as *const i64,
    );
}
pub unsafe fn get_40(t: LvalueRef<Const<std_tuple_int__long_>>) -> LvalueRef<Const<i32>> {
    let t = t.as_ptr() as *const std_tuple_int__long_;
    return LvalueRef::bind(
        (__cpp2rust_element_32(LvalueRef::bind(&(*t).__elements))).as_ptr() as *const i32,
    );
}
pub unsafe fn __cpp2rust_element_order_41(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(*a), &(*b)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_elements_equal_42(
    mut _a0: std_integer_sequence_unsigned_long__0__1_,
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<[i32; 2]>>,
) -> bool {
    let a = a.as_ptr() as *const std_tuple_int__int_;
    let b = b.as_ptr() as *const [i32; 2];
    return ((*((get_38(LvalueRef::bind(a))).as_ptr() as *const i32))
        == (*((__cpp2rust_get_34(LvalueRef::bind(b))).as_ptr() as *const i32)))
        && ((*((get_37(LvalueRef::bind(a))).as_ptr() as *const i32))
            == (*((__cpp2rust_get_33(LvalueRef::bind(b))).as_ptr() as *const i32)));
}
pub unsafe fn __cpp2rust_elements_equal_43(
    mut _a0: std_integer_sequence_unsigned_long__0__1_,
    a: LvalueRef<Const<std_tuple_int__long_>>,
    b: LvalueRef<Const<(i32, i32)>>,
) -> bool {
    let a = a.as_ptr() as *const std_tuple_int__long_;
    let b = b.as_ptr() as *const (i32, i32);
    return ((*((get_40(LvalueRef::bind(a))).as_ptr() as *const i32))
        == (*((__cpp2rust_get_36(LvalueRef::bind(b))).as_ptr() as *const i32)))
        && ((*((get_39(LvalueRef::bind(a))).as_ptr() as *const i64))
            == ((*((__cpp2rust_get_35(LvalueRef::bind(b))).as_ptr() as *const i32)) as i64));
}
pub unsafe fn operator_eq_44(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<[i32; 2]>>,
) -> bool {
    let a = a.as_ptr() as *const std_tuple_int__int_;
    let b = b.as_ptr() as *const [i32; 2];
    return __cpp2rust_elements_equal_42(
        <std_integer_sequence_unsigned_long__0__1_>::default(),
        LvalueRef::bind(a),
        LvalueRef::bind(b),
    );
}
pub unsafe fn operator_eq_45(
    a: LvalueRef<Const<std_tuple_int__long_>>,
    b: LvalueRef<Const<(i32, i32)>>,
) -> bool {
    let a = a.as_ptr() as *const std_tuple_int__long_;
    let b = b.as_ptr() as *const (i32, i32);
    return __cpp2rust_elements_equal_43(
        <std_integer_sequence_unsigned_long__0__1_>::default(),
        LvalueRef::bind(a),
        LvalueRef::bind(b),
    );
}
pub unsafe fn operator_cmp_46(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<[i32; 2]>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_tuple_int__int_;
    let b = b.as_ptr() as *const [i32; 2];
    let mut order: libcc2rs::StrongOrdering = libcc2rs::STRONG_ORDERING_EQUAL;
    lambda!(
        Generic,
        {
            let order: *mut libcc2rs::StrongOrdering = &mut order;
            let a: *const std_tuple_int__int_ = a;
            let b: *const [i32; 2] = b;
        },
        |mut _a0: std_integer_sequence_unsigned_long__0__1_| {
            &(({
                (*order) = __cpp2rust_element_order_41(
                    LvalueRef::bind((get_38(LvalueRef::bind(a))).as_ptr() as *const i32),
                    LvalueRef::bind((__cpp2rust_get_34(LvalueRef::bind(b))).as_ptr() as *const i32),
                );
                libcc2rs::is_eq(*order)
            }) && ({
                (*order) = __cpp2rust_element_order_41(
                    LvalueRef::bind((get_37(LvalueRef::bind(a))).as_ptr() as *const i32),
                    LvalueRef::bind((__cpp2rust_get_33(LvalueRef::bind(b))).as_ptr() as *const i32),
                );
                libcc2rs::is_eq(*order)
            }));
        }
    )
    .spec::<fn(std_integer_sequence_unsigned_long__0__1_)>(0)
    .call(<std_integer_sequence_unsigned_long__0__1_>::default());
    return order;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_new_node_47(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args: LvalueRef<Const<(i32, i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let args = args.as_ptr() as *const (i32, i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_48(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args: RvalueRef<(i32, i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let args = args.as_ptr() as *mut (i32, i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_2(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_49(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_50(
    __return: *mut CxxAllocator<(i32, i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_51(
    a: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_52(
    a: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_53(
    allocator: LvalueRef<CxxAllocator<(i32, i32)>>,
    other: LvalueRef<CxxAllocator<(i32, i32)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    let other = other.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_54(
    allocator: LvalueRef<CxxAllocator<(i32, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    let other = other.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_int_ {
    __empty: EmptyObject,
}
impl std_less_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_int_;
        let a = a.as_ptr() as *const i32;
        let b = b.as_ptr() as *const i32;
        return (*a) < (*b);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__int_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_int__int_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, i32)>>) -> LvalueRef<Const<i32>> {
        let value = value.as_ptr() as *const (i32, i32);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
    pub __allocator_: *mut CxxAllocator<(i32, i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , allocator: LvalueRef<Const<CxxAllocator<(i32, i32)> >>, ) { let allocator =  allocator.as_ptr() as *const CxxAllocator<(i32, i32)>  ; (&raw mut (*this).__node_).write(node ); (&raw mut (*this).__allocator_).write( Box::leak(Box::new(Default::default() )) as *mut CxxAllocator<(i32, i32)>   ); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn get_allocator ( this: LvalueRef<Const<Self>> , __return: *mut CxxAllocator<(i32, i32)> , ) { let this =  this.as_ptr() as *const std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; __return .write ( Default::default() ) ;
return ;
;
} pub unsafe fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; return ( ( * this ) . __node_ ).is_null() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(i32, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( * this ) . __node_ ; __cpp2rust_delete_49 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() , } } } }
pub unsafe fn __cpp2rust_construct_55(object: LvalueRef<*mut X>, args: RvalueRef<*mut X>) {
    let object = object.as_ptr() as *mut *mut X;
    let args = args.as_ptr() as *mut *mut X;
    construct_at_56(object, RvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_57(object: LvalueRef<*mut X>, args: RvalueRef<*mut X>) {
    let object = object.as_ptr() as *mut *mut X;
    let args = args.as_ptr() as *mut *mut X;
    construct_at_58(object, RvalueRef::bind(args));
}
pub static mut variant_npos_59: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
impl std_variant_X__X_ptr__std_reference_wrapper_X__ {
    pub unsafe fn constructor_4_1(this: *mut Self, value: RvalueRef<X>) {
        let value = value.as_ptr() as *mut X;
        std___cpp2rust_variant_storage_true__X__X_ptr__std_reference_wrapper_X__::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_0),
            RvalueRef::bind(value),
        );
    }
}
static mut __trivial_60: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __copies_64: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __moves_68: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __copy_assigns_72: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && ((true) && (true))) });
static mut __move_assigns_76: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && ((true) && (true))) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_variant_X__X_ptr__std_reference_wrapper_X__ {
    pub __base: std___cpp2rust_variant_storage_true__X__X_ptr__std_reference_wrapper_X__,
}
impl std_variant_X__X_ptr__std_reference_wrapper_X__ {
    pub unsafe fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_variant_X__X_ptr__std_reference_wrapper_X__;
        return ((*this).__base.__index as i32) == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_variant_X__X_ptr__std_reference_wrapper_X__;
        return if std_variant_X__X_ptr__std_reference_wrapper_X__::valueless_by_exception(
            LvalueRef::bind(this),
        ) {
            18446744073709551615 as usize
        } else {
            (*this).__base.__index as usize
        };
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        _a0: RvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_variant_X__X_ptr__std_reference_wrapper_X__;
        std___cpp2rust_variant_storage_true__X__X_ptr__std_reference_wrapper_X__::constructor_5(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
    }
    pub unsafe fn operator_assign_11_struct_X_ptr_0_1_0(
        this: LvalueRef<Self>,
        value: RvalueRef<*mut X>,
    ) -> LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__> {
        let this = this.as_ptr() as *mut std_variant_X__X_ptr__std_reference_wrapper_X__;
        let value = value.as_ptr() as *mut *mut X;
        if ((*this).__base.__index as u64) == (1_u64) {
            (*((__cpp2rust_alternative_80(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut *mut X)) = *value;
        } else {
            std_variant_X__X_ptr__std_reference_wrapper_X__::emplace_12_1_struct_X_ptr_0(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_11_class_std_reference_wrapper_struct_X__0_2_0(
        this: LvalueRef<Self>,
        value: RvalueRef<*mut X>,
    ) -> LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__> {
        let this = this.as_ptr() as *mut std_variant_X__X_ptr__std_reference_wrapper_X__;
        let value = value.as_ptr() as *mut *mut X;
        if ((*this).__base.__index as u64) == (2_u64) {
            (*((__cpp2rust_alternative_81(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut *mut X)) = *value;
        } else {
            std_variant_X__X_ptr__std_reference_wrapper_X__::emplace_12_2_class_std_reference_wrapper_struct_X__0 ( LvalueRef::bind(this ) , RvalueRef ::bind ( value ) , ) ;
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn emplace_12_1_struct_X_ptr_0(
        this: LvalueRef<Self>,
        args: RvalueRef<*mut X>,
    ) -> LvalueRef<*mut X> {
        let this = this.as_ptr() as *mut std_variant_X__X_ptr__std_reference_wrapper_X__;
        let args = args.as_ptr() as *mut *mut X;
        {
            std___cpp2rust_variant_storage_true__X__X_ptr__std_reference_wrapper_X__::__reset(
                LvalueRef::bind(&raw mut (*this).__base),
            );
            std_variant_X__X_ptr__std_reference_wrapper_X__::__construct_19_1_struct_X_ptr(
                LvalueRef::bind(this),
                RvalueRef::bind(args),
            );
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_80(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut *mut X,
        );
    }
    pub unsafe fn emplace_12_2_class_std_reference_wrapper_struct_X__0(
        this: LvalueRef<Self>,
        args: RvalueRef<*mut X>,
    ) -> LvalueRef<*mut X> {
        let this = this.as_ptr() as *mut std_variant_X__X_ptr__std_reference_wrapper_X__;
        let args = args.as_ptr() as *mut *mut X;
        {
            std___cpp2rust_variant_storage_true__X__X_ptr__std_reference_wrapper_X__::__reset(
                LvalueRef::bind(&raw mut (*this).__base),
            );
            std_variant_X__X_ptr__std_reference_wrapper_X__::__construct_19_2_class_std_reference_wrapper_struct_X_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( args ) , ) ;
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_81(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut *mut X,
        );
    }
    unsafe fn __construct_19_1_struct_X_ptr(this: LvalueRef<Self>, args: RvalueRef<*mut X>) {
        let this = this.as_ptr() as *mut std_variant_X__X_ptr__std_reference_wrapper_X__;
        let args = args.as_ptr() as *mut *mut X;
        {}
        __cpp2rust_construct_55(
            LvalueRef::bind(
                (__cpp2rust_alternative_80(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut *mut X,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 1_u64 as u8;
    }
    unsafe fn __construct_19_2_class_std_reference_wrapper_struct_X_(
        this: LvalueRef<Self>,
        args: RvalueRef<*mut X>,
    ) {
        let this = this.as_ptr() as *mut std_variant_X__X_ptr__std_reference_wrapper_X__;
        let args = args.as_ptr() as *mut *mut X;
        {}
        __cpp2rust_construct_57(
            LvalueRef::bind(
                (__cpp2rust_alternative_81(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut *mut X,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 2_u64 as u8;
    }
}
impl std_variant_int__short_ {
    pub unsafe fn constructor_4_1(this: *mut Self, value: RvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        std___cpp2rust_variant_storage_true__int__short_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_0),
            RvalueRef::bind(value),
        );
    }
}
static mut __trivial_82: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copies_85: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __moves_88: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_91: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_94: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_variant_int__short_ {
    pub __base: std___cpp2rust_variant_storage_true__int__short_,
}
impl std_variant_int__short_ {
    pub unsafe fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_variant_int__short_;
        return ((*this).__base.__index as i32) == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_variant_int__short_;
        return if std_variant_int__short_::valueless_by_exception(LvalueRef::bind(this)) {
            18446744073709551615 as usize
        } else {
            (*this).__base.__index as usize
        };
    }
}
pub static mut variant_size_v_97: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { (3 as u64) as usize });
pub static mut variant_size_v_99: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { (2 as u64) as usize });
pub static mut __cpp2rust_moves_into_variant_101: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __cpp2rust_moves_into_variant_103: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __cpp2rust_is_made_first_104: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (true)
            || ((((true) && ((::std::mem::size_of::<*mut X>()) <= (256_usize))) || (false))
                && (true)
                && (((true) && (true)) && (((true) && (true)) && ((true) && (true)))))
    });
pub static mut __cpp2rust_is_made_first_108: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (false)
            || ((((true) && ((::std::mem::size_of::<*mut X>()) <= (256_usize))) || (false))
                && (true)
                && (((true) && (true)) && (((true) && (true)) && ((true) && (true)))))
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_unusable {
    __empty: EmptyObject,
}
impl std___cpp2rust_unusable {}
pub static mut __cpp2rust_is_trivial_alternative_63: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_62: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_61: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_84: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_83: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
impl std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<X>,
    ) {
        let args = args.as_ptr() as *mut X;
        this.write(
            std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__ { first: (*args) },
        );
    }
}
impl std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__ {
    pub unsafe fn construct_2(
        this: *mut Self,
        mut _a0: std_in_place_index_t_1_,
        args: RvalueRef<*mut X>,
    ) {
        let args = args.as_ptr() as *mut *mut X;
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__::construct_1(
            &raw mut (*this).rest,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_0),
            RvalueRef::bind(args),
        );
    }
}
impl std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__ {
    pub unsafe fn construct_3(
        this: *mut Self,
        mut _a0: std_in_place_index_t_2_,
        args: RvalueRef<*mut X>,
    ) {
        let args = args.as_ptr() as *mut *mut X;
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__::construct_2(
            &raw mut (*this).rest,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1),
            RvalueRef::bind(args),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub union std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__ {
    pub none: libc::c_char,
    pub first: X,
    pub rest: std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__,
}
impl std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__>,
    ) {
        let _a0 =
            _a0.as_ptr() as *mut std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__;
        this.write(unsafe { std::mem::zeroed() });
    }
}
impl std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<*mut X>,
    ) {
        let args = args.as_ptr() as *mut *mut X;
        this.write(std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__ { first: (*args) });
    }
}
impl std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__ {
    pub unsafe fn construct_2(
        this: *mut Self,
        mut _a0: std_in_place_index_t_1_,
        args: RvalueRef<*mut X>,
    ) {
        let args = args.as_ptr() as *mut *mut X;
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_true__std_reference_wrapper_X__::construct_1(
            &raw mut (*this).rest,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_0),
            RvalueRef::bind(args),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub union std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__ {
    pub none: libc::c_char,
    pub first: *mut X,
    pub rest: std___cpp2rust_union_true__std_reference_wrapper_X__,
}
impl std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__;
        this.write(unsafe { std::mem::zeroed() });
    }
}
impl std___cpp2rust_union_true__std_reference_wrapper_X__ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<*mut X>,
    ) {
        let args = args.as_ptr() as *mut *mut X;
        this.write(std___cpp2rust_union_true__std_reference_wrapper_X__ { first: (*args) });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub union std___cpp2rust_union_true__std_reference_wrapper_X__ {
    pub none: libc::c_char,
    pub first: *mut X,
    pub rest: std___cpp2rust_union_true_,
}
impl std___cpp2rust_union_true__std_reference_wrapper_X__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_union_true__std_reference_wrapper_X__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_union_true__std_reference_wrapper_X__;
        this.write(unsafe { std::mem::zeroed() });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union std___cpp2rust_union_true_ {
    __empty: u8,
}
impl std___cpp2rust_union_true__int__short_ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_ptr() as *mut i32;
        this.write(std___cpp2rust_union_true__int__short_ { first: (*args) });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub union std___cpp2rust_union_true__int__short_ {
    pub none: libc::c_char,
    pub first: i32,
    pub rest: std___cpp2rust_union_true__short_,
}
impl std___cpp2rust_union_true__int__short_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub union std___cpp2rust_union_true__short_ {
    pub none: libc::c_char,
    pub first: i16,
    pub rest: std___cpp2rust_union_true_,
}
impl std___cpp2rust_union_true__short_ {}
pub unsafe fn __cpp2rust_alternative_81(
    all: LvalueRef<std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__>,
) -> LvalueRef<*mut X> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_137(LvalueRef::bind(&mut (*all).rest))).as_ptr() as *mut *mut X,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_137(
    all: LvalueRef<std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__>,
) -> LvalueRef<*mut X> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_138(LvalueRef::bind(&mut (*all).rest))).as_ptr() as *mut *mut X,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_138(
    all: LvalueRef<std___cpp2rust_union_true__std_reference_wrapper_X__>,
) -> LvalueRef<*mut X> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_true__std_reference_wrapper_X__;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_80(
    all: LvalueRef<std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__>,
) -> LvalueRef<*mut X> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_139(LvalueRef::bind(&mut (*all).rest))).as_ptr() as *mut *mut X,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_139(
    all: LvalueRef<std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__>,
) -> LvalueRef<*mut X> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_140(
    all: LvalueRef<std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__>,
) -> LvalueRef<X> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_141(
    all: LvalueRef<std___cpp2rust_union_true__int__short_>,
) -> LvalueRef<i16> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_true__int__short_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_142(LvalueRef::bind(&mut (*all).rest))).as_ptr() as *mut i16,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_142(
    all: LvalueRef<std___cpp2rust_union_true__short_>,
) -> LvalueRef<i16> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_true__short_;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_143(
    all: LvalueRef<std___cpp2rust_union_true__int__short_>,
) -> LvalueRef<i32> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_true__int__short_;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_variant_storage_true__X__X_ptr__std_reference_wrapper_X__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut index: std_in_place_index_t_0_,
        args: RvalueRef<X>,
    ) {
        let args = args.as_ptr() as *mut X;
        std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__::construct_1(
            &raw mut (*this).__all,
            index,
            RvalueRef::bind(args),
        );
        (&raw mut (*this).__index).write(0_u64 as u8);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_variant_storage_true__X__X_ptr__std_reference_wrapper_X__ {
    pub __all: std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__,
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_true__X__X_ptr__std_reference_wrapper_X__ {
    pub unsafe fn __reset(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_true__X__X_ptr__std_reference_wrapper_X__;
        (*this).__index = (18446744073709551615 as usize) as u8;
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_variant_storage_true__X__X_ptr__std_reference_wrapper_X__>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_variant_storage_true__X__X_ptr__std_reference_wrapper_X__;
        std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__::constructor_6(
            &raw mut (*this).__all,
            RvalueRef::bind(&mut (*_a0).__all),
        );
        (&raw mut (*this).__index).write((*_a0).__index);
    }
}
impl std___cpp2rust_variant_storage_true__int__short_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut index: std_in_place_index_t_0_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_ptr() as *mut i32;
        std___cpp2rust_union_true__int__short_::construct_1(
            &raw mut (*this).__all,
            index,
            RvalueRef::bind(args),
        );
        (&raw mut (*this).__index).write(0_u64 as u8);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_variant_storage_true__int__short_ {
    pub __all: std___cpp2rust_union_true__int__short_,
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_true__int__short_ {}
impl std_variant_X__X_ptr__std_reference_wrapper_X__ {}
impl std_variant_int__short_ {}
pub unsafe fn get_144(
    v: LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>,
) -> LvalueRef<X> {
    let v = v.as_ptr() as *mut std_variant_X__X_ptr__std_reference_wrapper_X__;
    if (std_variant_X__X_ptr__std_reference_wrapper_X__::index(LvalueRef::bind(&raw const (*v))))
        != (0_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_140(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr() as *mut X,
    );
}
pub unsafe fn get_145(
    v: LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>,
) -> LvalueRef<*mut X> {
    let v = v.as_ptr() as *mut std_variant_X__X_ptr__std_reference_wrapper_X__;
    if (std_variant_X__X_ptr__std_reference_wrapper_X__::index(LvalueRef::bind(&raw const (*v))))
        != (2_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_81(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr()
            as *mut *mut X,
    );
}
pub unsafe fn get_146(
    v: LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>,
) -> LvalueRef<*mut X> {
    let v = v.as_ptr() as *mut std_variant_X__X_ptr__std_reference_wrapper_X__;
    if (std_variant_X__X_ptr__std_reference_wrapper_X__::index(LvalueRef::bind(&raw const (*v))))
        != (1_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_80(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr()
            as *mut *mut X,
    );
}
pub unsafe fn get_147(v: LvalueRef<std_variant_int__short_>) -> LvalueRef<i32> {
    let v = v.as_ptr() as *mut std_variant_int__short_;
    if (std_variant_int__short_::index(LvalueRef::bind(&raw const (*v)))) != (0_u64 as usize) {
        std::process::abort();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_143(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr() as *mut i32,
    );
}
pub unsafe fn get_148(v: LvalueRef<std_variant_int__short_>) -> LvalueRef<i16> {
    let v = v.as_ptr() as *mut std_variant_int__short_;
    if (std_variant_int__short_::index(LvalueRef::bind(&raw const (*v)))) != (1_u64 as usize) {
        std::process::abort();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_141(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr() as *mut i16,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_visitor_int_ref__1_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_visitor_int_ref__1_ {
    pub unsafe fn visit_1_int_X_ptr_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref(
        f: RvalueRef<DataMemberPointer>,
        v: LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>,
    ) -> LvalueRef<i32> {
        let f = f.as_ptr() as *mut DataMemberPointer;
        let v = v.as_ptr() as *mut std_variant_X__X_ptr__std_reference_wrapper_X__;
        return LvalueRef ::bind (  (std___cpp2rust_visitor_int_ref__1_::visit_from_2_0_int_X_ptr_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut i32   ) ;
    }
    pub unsafe fn visit_from_2_0_int_X_ptr_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref(
        f: RvalueRef<DataMemberPointer>,
        v: LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>,
    ) -> LvalueRef<i32> {
        let f = f.as_ptr() as *mut DataMemberPointer;
        let v = v.as_ptr() as *mut std_variant_X__X_ptr__std_reference_wrapper_X__;
        {
            if (std_variant_X__X_ptr__std_reference_wrapper_X__::index(LvalueRef::bind(
                &raw const (*v),
            ))) != (0_u64 as usize)
            {
                return LvalueRef ::bind (  (std___cpp2rust_visitor_int_ref__1_::visit_from_2_1_int_X_ptr_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut i32   ) ;
            }
        }
        return LvalueRef::bind(
            (std___cpp2rust_visitor_int_ref__0_::visit_1_int_X_ptr_struct_X_ref(
                RvalueRef::bind(f),
                LvalueRef::bind((get_144(LvalueRef::bind(v))).as_ptr() as *mut X),
            ))
            .as_ptr() as *mut i32,
        );
    }
    pub unsafe fn visit_from_2_1_int_X_ptr_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref(
        f: RvalueRef<DataMemberPointer>,
        v: LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>,
    ) -> LvalueRef<i32> {
        let f = f.as_ptr() as *mut DataMemberPointer;
        let v = v.as_ptr() as *mut std_variant_X__X_ptr__std_reference_wrapper_X__;
        {
            if (std_variant_X__X_ptr__std_reference_wrapper_X__::index(LvalueRef::bind(
                &raw const (*v),
            ))) != (1_u64 as usize)
            {
                return LvalueRef ::bind (  (std___cpp2rust_visitor_int_ref__1_::visit_from_2_2_int_X_ptr_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut i32   ) ;
            }
        }
        return LvalueRef::bind(
            (std___cpp2rust_visitor_int_ref__0_::visit_1_int_X_ptr_struct_X_ptrref(
                RvalueRef::bind(f),
                LvalueRef::bind((get_146(LvalueRef::bind(v))).as_ptr() as *mut *mut X),
            ))
            .as_ptr() as *mut i32,
        );
    }
    pub unsafe fn visit_from_2_2_int_X_ptr_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref(
        f: RvalueRef<DataMemberPointer>,
        v: LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>,
    ) -> LvalueRef<i32> {
        let f = f.as_ptr() as *mut DataMemberPointer;
        let v = v.as_ptr() as *mut std_variant_X__X_ptr__std_reference_wrapper_X__;
        {}
        return LvalueRef ::bind (  (std___cpp2rust_visitor_int_ref__0_::visit_1_int_X_ptr_class_std_reference_wrapper_struct_X__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind (  (get_145 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut *mut X   ) , ) ).as_ptr() as *mut i32   ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_visitor_int_ref__0_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_visitor_int_ref__0_ {
    pub unsafe fn visit_1_int_X_ptr_class_std_reference_wrapper_struct_X__ref(
        f: RvalueRef<DataMemberPointer>,
        args: LvalueRef<*mut X>,
    ) -> LvalueRef<i32> {
        let f = f.as_ptr() as *mut DataMemberPointer;
        let args = args.as_ptr() as *mut *mut X;
        {
            return LvalueRef::bind(
                (__invoke_21(RvalueRef::bind(f), LvalueRef::bind(args))).as_ptr() as *mut i32,
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn visit_1_int_X_ptr_struct_X_ptrref(
        f: RvalueRef<DataMemberPointer>,
        args: LvalueRef<*mut X>,
    ) -> LvalueRef<i32> {
        let f = f.as_ptr() as *mut DataMemberPointer;
        let args = args.as_ptr() as *mut *mut X;
        {
            return LvalueRef::bind(
                (__invoke_22(RvalueRef::bind(f), LvalueRef::bind(args))).as_ptr() as *mut i32,
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn visit_1_int_X_ptr_struct_X_ref(
        f: RvalueRef<DataMemberPointer>,
        args: LvalueRef<X>,
    ) -> LvalueRef<i32> {
        let f = f.as_ptr() as *mut DataMemberPointer;
        let args = args.as_ptr() as *mut X;
        {
            return LvalueRef::bind(
                (__invoke_20(RvalueRef::bind(f), LvalueRef::bind(args))).as_ptr() as *mut i32,
            );
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_visitor_int__2_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_visitor_int__2_ {
    pub unsafe fn visit_1_int__X_ptr__int__const_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref_class_std_variant_int__short__ref(
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        v: LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>,
        rest: LvalueRef<std_variant_int__short_>,
    ) -> i32 {
        let f = f.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
        let v = v.as_ptr() as *mut std_variant_X__X_ptr__std_reference_wrapper_X__;
        let rest = rest.as_ptr() as *mut std_variant_int__short_;
        return std___cpp2rust_visitor_int__2_::visit_from_2_0_int__X_ptr__int__const_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref_class_std_variant_int__short__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , LvalueRef ::bind ( rest ) , ) ;
    }
    pub unsafe fn visit_from_2_0_int__X_ptr__int__const_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref_class_std_variant_int__short__ref(
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        v: LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>,
        rest: LvalueRef<std_variant_int__short_>,
    ) -> i32 {
        let f = f.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
        let v = v.as_ptr() as *mut std_variant_X__X_ptr__std_reference_wrapper_X__;
        let rest = rest.as_ptr() as *mut std_variant_int__short_;
        {
            if (std_variant_X__X_ptr__std_reference_wrapper_X__::index(LvalueRef::bind(
                &raw const (*v),
            ))) != (0_u64 as usize)
            {
                return std___cpp2rust_visitor_int__2_::visit_from_2_1_int__X_ptr__int__const_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref_class_std_variant_int__short__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , LvalueRef ::bind ( rest ) , ) ;
            }
        }
        return std___cpp2rust_visitor_int__1_::visit_1_int__X_ptr__int__const_class_std_variant_int__short__ref_struct_X_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( rest ) , LvalueRef ::bind (  (get_144 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut X   ) , ) ;
    }
    pub unsafe fn visit_from_2_1_int__X_ptr__int__const_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref_class_std_variant_int__short__ref(
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        v: LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>,
        rest: LvalueRef<std_variant_int__short_>,
    ) -> i32 {
        let f = f.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
        let v = v.as_ptr() as *mut std_variant_X__X_ptr__std_reference_wrapper_X__;
        let rest = rest.as_ptr() as *mut std_variant_int__short_;
        {
            if (std_variant_X__X_ptr__std_reference_wrapper_X__::index(LvalueRef::bind(
                &raw const (*v),
            ))) != (1_u64 as usize)
            {
                return std___cpp2rust_visitor_int__2_::visit_from_2_2_int__X_ptr__int__const_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref_class_std_variant_int__short__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , LvalueRef ::bind ( rest ) , ) ;
            }
        }
        return std___cpp2rust_visitor_int__1_::visit_1_int__X_ptr__int__const_class_std_variant_int__short__ref_struct_X_ptrref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( rest ) , LvalueRef ::bind (  (get_146 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut *mut X   ) , ) ;
    }
    pub unsafe fn visit_from_2_2_int__X_ptr__int__const_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref_class_std_variant_int__short__ref(
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        v: LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>,
        rest: LvalueRef<std_variant_int__short_>,
    ) -> i32 {
        let f = f.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
        let v = v.as_ptr() as *mut std_variant_X__X_ptr__std_reference_wrapper_X__;
        let rest = rest.as_ptr() as *mut std_variant_int__short_;
        {}
        return std___cpp2rust_visitor_int__1_::visit_1_int__X_ptr__int__const_class_std_variant_int__short__ref_class_std_reference_wrapper_struct_X__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( rest ) , LvalueRef ::bind (  (get_145 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut *mut X   ) , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_visitor_int__1_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_visitor_int__1_ {
    pub unsafe fn visit_1_int__X_ptr__int__const_class_std_variant_int__short__ref_class_std_reference_wrapper_struct_X__ref(
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        v: LvalueRef<std_variant_int__short_>,
        rest: LvalueRef<*mut X>,
    ) -> i32 {
        let f = f.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
        let v = v.as_ptr() as *mut std_variant_int__short_;
        let rest = rest.as_ptr() as *mut *mut X;
        return std___cpp2rust_visitor_int__1_::visit_from_2_0_int__X_ptr__int__const_class_std_variant_int__short__ref_class_std_reference_wrapper_struct_X__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , LvalueRef ::bind ( rest ) , ) ;
    }
    pub unsafe fn visit_1_int__X_ptr__int__const_class_std_variant_int__short__ref_struct_X_ptrref(
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        v: LvalueRef<std_variant_int__short_>,
        rest: LvalueRef<*mut X>,
    ) -> i32 {
        let f = f.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
        let v = v.as_ptr() as *mut std_variant_int__short_;
        let rest = rest.as_ptr() as *mut *mut X;
        return std___cpp2rust_visitor_int__1_::visit_from_2_0_int__X_ptr__int__const_class_std_variant_int__short__ref_struct_X_ptrref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , LvalueRef ::bind ( rest ) , ) ;
    }
    pub unsafe fn visit_1_int__X_ptr__int__const_class_std_variant_int__short__ref_struct_X_ref(
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        v: LvalueRef<std_variant_int__short_>,
        rest: LvalueRef<X>,
    ) -> i32 {
        let f = f.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
        let v = v.as_ptr() as *mut std_variant_int__short_;
        let rest = rest.as_ptr() as *mut X;
        return std___cpp2rust_visitor_int__1_::visit_from_2_0_int__X_ptr__int__const_class_std_variant_int__short__ref_struct_X_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , LvalueRef ::bind ( rest ) , ) ;
    }
    pub unsafe fn visit_from_2_0_int__X_ptr__int__const_class_std_variant_int__short__ref_class_std_reference_wrapper_struct_X__ref(
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        v: LvalueRef<std_variant_int__short_>,
        rest: LvalueRef<*mut X>,
    ) -> i32 {
        let f = f.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
        let v = v.as_ptr() as *mut std_variant_int__short_;
        let rest = rest.as_ptr() as *mut *mut X;
        {
            if (std_variant_int__short_::index(LvalueRef::bind(&raw const (*v))))
                != (0_u64 as usize)
            {
                return std___cpp2rust_visitor_int__1_::visit_from_2_1_int__X_ptr__int__const_class_std_variant_int__short__ref_class_std_reference_wrapper_struct_X__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , LvalueRef ::bind ( rest ) , ) ;
            }
        }
        return std___cpp2rust_visitor_int__0_::visit_1_int__X_ptr__int__const_class_std_reference_wrapper_struct_X__ref_int_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( rest ) , LvalueRef ::bind (  (get_147 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut i32   ) , ) ;
    }
    pub unsafe fn visit_from_2_1_int__X_ptr__int__const_class_std_variant_int__short__ref_class_std_reference_wrapper_struct_X__ref(
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        v: LvalueRef<std_variant_int__short_>,
        rest: LvalueRef<*mut X>,
    ) -> i32 {
        let f = f.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
        let v = v.as_ptr() as *mut std_variant_int__short_;
        let rest = rest.as_ptr() as *mut *mut X;
        {}
        return std___cpp2rust_visitor_int__0_::visit_1_int__X_ptr__int__const_class_std_reference_wrapper_struct_X__ref_short_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( rest ) , LvalueRef ::bind (  (get_148 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut i16   ) , ) ;
    }
    pub unsafe fn visit_from_2_0_int__X_ptr__int__const_class_std_variant_int__short__ref_struct_X_ptrref(
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        v: LvalueRef<std_variant_int__short_>,
        rest: LvalueRef<*mut X>,
    ) -> i32 {
        let f = f.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
        let v = v.as_ptr() as *mut std_variant_int__short_;
        let rest = rest.as_ptr() as *mut *mut X;
        {
            if (std_variant_int__short_::index(LvalueRef::bind(&raw const (*v))))
                != (0_u64 as usize)
            {
                return std___cpp2rust_visitor_int__1_::visit_from_2_1_int__X_ptr__int__const_class_std_variant_int__short__ref_struct_X_ptrref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , LvalueRef ::bind ( rest ) , ) ;
            }
        }
        return std___cpp2rust_visitor_int__0_::visit_1_int__X_ptr__int__const_struct_X_ptrref_int_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( rest ) , LvalueRef ::bind (  (get_147 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut i32   ) , ) ;
    }
    pub unsafe fn visit_from_2_1_int__X_ptr__int__const_class_std_variant_int__short__ref_struct_X_ptrref(
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        v: LvalueRef<std_variant_int__short_>,
        rest: LvalueRef<*mut X>,
    ) -> i32 {
        let f = f.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
        let v = v.as_ptr() as *mut std_variant_int__short_;
        let rest = rest.as_ptr() as *mut *mut X;
        {}
        return std___cpp2rust_visitor_int__0_::visit_1_int__X_ptr__int__const_struct_X_ptrref_short_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( rest ) , LvalueRef ::bind (  (get_148 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut i16   ) , ) ;
    }
    pub unsafe fn visit_from_2_0_int__X_ptr__int__const_class_std_variant_int__short__ref_struct_X_ref(
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        v: LvalueRef<std_variant_int__short_>,
        rest: LvalueRef<X>,
    ) -> i32 {
        let f = f.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
        let v = v.as_ptr() as *mut std_variant_int__short_;
        let rest = rest.as_ptr() as *mut X;
        {
            if (std_variant_int__short_::index(LvalueRef::bind(&raw const (*v))))
                != (0_u64 as usize)
            {
                return std___cpp2rust_visitor_int__1_::visit_from_2_1_int__X_ptr__int__const_class_std_variant_int__short__ref_struct_X_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( v ) , LvalueRef ::bind ( rest ) , ) ;
            }
        }
        return std___cpp2rust_visitor_int__0_::visit_1_int__X_ptr__int__const_struct_X_ref_int_ref(
            RvalueRef::bind(f),
            LvalueRef::bind(rest),
            LvalueRef::bind((get_147(LvalueRef::bind(v))).as_ptr() as *mut i32),
        );
    }
    pub unsafe fn visit_from_2_1_int__X_ptr__int__const_class_std_variant_int__short__ref_struct_X_ref(
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        v: LvalueRef<std_variant_int__short_>,
        rest: LvalueRef<X>,
    ) -> i32 {
        let f = f.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
        let v = v.as_ptr() as *mut std_variant_int__short_;
        let rest = rest.as_ptr() as *mut X;
        {}
        return std___cpp2rust_visitor_int__0_::visit_1_int__X_ptr__int__const_struct_X_ref_short_ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( rest ) , LvalueRef ::bind (  (get_148 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *mut i16   ) , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_visitor_int__0_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_visitor_int__0_ {
    pub unsafe fn visit_1_int__X_ptr__int__const_class_std_reference_wrapper_struct_X__ref_short_ref(
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        args_1: LvalueRef<*mut X>,
        args_2: LvalueRef<i16>,
    ) -> i32 {
        let f = f.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
        let args_1 = args_1.as_ptr() as *mut *mut X;
        let args_2 = args_2.as_ptr() as *mut i16;
        {
            return __invoke_24(
                RvalueRef::bind(f),
                LvalueRef::bind(args_1),
                LvalueRef::bind(args_2),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn visit_1_int__X_ptr__int__const_class_std_reference_wrapper_struct_X__ref_int_ref(
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        args_1: LvalueRef<*mut X>,
        args_2: LvalueRef<i32>,
    ) -> i32 {
        let f = f.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
        let args_1 = args_1.as_ptr() as *mut *mut X;
        let args_2 = args_2.as_ptr() as *mut i32;
        {
            return __invoke_25(
                RvalueRef::bind(f),
                LvalueRef::bind(args_1),
                LvalueRef::bind(args_2),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn visit_1_int__X_ptr__int__const_struct_X_ptrref_short_ref(
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        args_1: LvalueRef<*mut X>,
        args_2: LvalueRef<i16>,
    ) -> i32 {
        let f = f.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
        let args_1 = args_1.as_ptr() as *mut *mut X;
        let args_2 = args_2.as_ptr() as *mut i16;
        {
            return __invoke_26(
                RvalueRef::bind(f),
                LvalueRef::bind(args_1),
                LvalueRef::bind(args_2),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn visit_1_int__X_ptr__int__const_struct_X_ptrref_int_ref(
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        args_1: LvalueRef<*mut X>,
        args_2: LvalueRef<i32>,
    ) -> i32 {
        let f = f.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
        let args_1 = args_1.as_ptr() as *mut *mut X;
        let args_2 = args_2.as_ptr() as *mut i32;
        {
            return __invoke_27(
                RvalueRef::bind(f),
                LvalueRef::bind(args_1),
                LvalueRef::bind(args_2),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn visit_1_int__X_ptr__int__const_struct_X_ref_short_ref(
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        args_1: LvalueRef<X>,
        args_2: LvalueRef<i16>,
    ) -> i32 {
        let f = f.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
        let args_1 = args_1.as_ptr() as *mut X;
        let args_2 = args_2.as_ptr() as *mut i16;
        {
            return __invoke_28(
                RvalueRef::bind(f),
                LvalueRef::bind(args_1),
                LvalueRef::bind(args_2),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn visit_1_int__X_ptr__int__const_struct_X_ref_int_ref(
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        args_1: LvalueRef<X>,
        args_2: LvalueRef<i32>,
    ) -> i32 {
        let f = f.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
        let args_1 = args_1.as_ptr() as *mut X;
        let args_2 = args_2.as_ptr() as *mut i32;
        {
            return __invoke_23(
                RvalueRef::bind(f),
                LvalueRef::bind(args_1),
                LvalueRef::bind(args_2),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub unsafe fn visit_149(
    f: RvalueRef<DataMemberPointer>,
    variants: LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>,
) -> LvalueRef<i32> {
    let f = f.as_ptr() as *mut DataMemberPointer;
    let variants = variants.as_ptr() as *mut std_variant_X__X_ptr__std_reference_wrapper_X__;
    if (std_variant_X__X_ptr__std_reference_wrapper_X__::valueless_by_exception(LvalueRef::bind(
        &raw const (*variants),
    ))) || (false)
    {
        std::process::abort();
    }
    return LvalueRef ::bind (  (std___cpp2rust_visitor_int_ref__1_::visit_1_int_X_ptr_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( variants ) , ) ).as_ptr() as *mut i32   ) ;
}
pub unsafe fn visit_150(
    f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>,
    variants_1: LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>,
    variants_2: LvalueRef<std_variant_int__short_>,
) -> i32 {
    let f = f.as_ptr()
        as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
    let variants_1 = variants_1.as_ptr() as *mut std_variant_X__X_ptr__std_reference_wrapper_X__;
    let variants_2 = variants_2.as_ptr() as *mut std_variant_int__short_;
    if (std_variant_X__X_ptr__std_reference_wrapper_X__::valueless_by_exception(LvalueRef::bind(
        &raw const (*variants_1),
    ))) || ((std_variant_int__short_::valueless_by_exception(LvalueRef::bind(
        &raw const (*variants_2),
    ))) || (false))
    {
        std::process::abort();
    }
    return std___cpp2rust_visitor_int__2_::visit_1_int__X_ptr__int__const_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref_class_std_variant_int__short__ref ( RvalueRef ::bind ( f ) , LvalueRef ::bind ( variants_1 ) , LvalueRef ::bind ( variants_2 ) , ) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_istream_iterator_int__char__std_char_traits_char___long_ {
    stream_: *mut Stream,
    value_: i32,
}
impl std_istream_iterator_int__char__std_char_traits_char___long_ {
    pub unsafe fn constructor_3(this: *mut Self, stream: LvalueRef<Stream>) {
        let stream = stream.as_ptr() as *mut Stream;
        (&raw mut (*this).stream_).write(stream);
        (&raw mut (*this).value_).write(0_i32);
        std_istream_iterator_int__char__std_char_traits_char___long_::__read(LvalueRef::bind(this));
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this =
            this.as_ptr() as *const std_istream_iterator_int__char__std_char_traits_char___long_;
        return LvalueRef::bind(&(*this).value_);
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_istream_iterator_int__char__std_char_traits_char___long_> {
        let this =
            this.as_ptr() as *mut std_istream_iterator_int__char__std_char_traits_char___long_;
        std_istream_iterator_int__char__std_char_traits_char___long_::__read(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn __at_end(this: LvalueRef<Const<Self>>) -> bool {
        let this =
            this.as_ptr() as *const std_istream_iterator_int__char__std_char_traits_char___long_;
        return ((*this).stream_).is_null();
    }
    unsafe fn __read(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std_istream_iterator_int__char__std_char_traits_char___long_;
        if (!(((*this).stream_).is_null()))
            && ((*{
                (*(*this).stream_).extract(&mut (*this).value_);
                &mut (*(*this).stream_)
            })
            .is_failed())
        {
            (*this).stream_ = ::std::ptr::null_mut();
        }
    }
}
impl IteratorTraits for std_istream_iterator_int__char__std_char_traits_char___long_ {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = InputIteratorTag;
}
pub unsafe fn operator_eq_151(
    it: LvalueRef<Const<std_istream_iterator_int__char__std_char_traits_char___long_>>,
    mut _a1: std_default_sentinel_t,
) -> bool {
    let it = it.as_ptr() as *const std_istream_iterator_int__char__std_char_traits_char___long_;
    return std_istream_iterator_int__char__std_char_traits_char___long_::__at_end(
        LvalueRef::bind(&raw const (*it)),
    );
}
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
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(i32, i32)>>) {
        let args = args.as_ptr() as *const (i32, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<(i32, i32)>) {
        let args = args.as_ptr() as *mut (i32, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, i32),
}
pub unsafe fn __cpp2rust_tree_next_152(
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
    'loop_: while (link) == ((*parent).right) {
        link = parent;
        parent = (*parent).parent;
    }
    return if ((*link).right) != (parent) {
        parent
    } else {
        link
    };
}
pub unsafe fn __cpp2rust_tree_previous_153(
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
    'loop_: while (link) == ((*parent).left) {
        link = parent;
        parent = (*parent).parent;
    }
    return parent;
}
pub unsafe fn __cpp2rust_tree_replace_154(
    mut header: *mut std___cpp2rust_tree_link,
    mut from: *mut std___cpp2rust_tree_link,
    mut to: *mut std___cpp2rust_tree_link,
) {
    let mut parent: *mut std___cpp2rust_tree_link = (*from).parent;
    if (parent) == (header) {
        (*header).parent = to;
    } else if (from) == ((*parent).left) {
        (*parent).left = to;
    } else {
        (*parent).right = to;
    }
    if !((to).is_null()) {
        (*to).parent = parent;
    }
}
pub unsafe fn __cpp2rust_tree_rotate_left_155(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_154(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_156(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_154(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_157(
    mut header: *mut std___cpp2rust_tree_link,
    mut parent: *mut std___cpp2rust_tree_link,
    mut left: bool,
    mut link: *mut std___cpp2rust_tree_link,
) {
    (*link).parent = parent;
    (*link).left = std::ptr::null_mut();
    (*link).right = std::ptr::null_mut();
    (*link).red = true;
    if (parent) == (header) {
        (*header).parent = link;
        (*header).left = link;
        (*header).right = link;
    } else if left {
        (*parent).left = link;
        if (parent) == ((*header).left) {
            (*header).left = link;
        }
    } else {
        (*parent).right = link;
        if (parent) == ((*header).right) {
            (*header).right = link;
        }
    }
    'loop_: while ((link) != ((*header).parent)) && ((*(*link).parent).red) {
        parent = (*link).parent;
        let mut grandparent: *mut std___cpp2rust_tree_link = (*parent).parent;
        let mut parent_left: bool = (parent) == ((*grandparent).left);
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
            if (link) == ((*parent).right) {
                __cpp2rust_tree_rotate_left_155(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_156(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
                __cpp2rust_tree_rotate_right_156(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_155(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
pub unsafe fn __cpp2rust_tree_is_black_158(mut link: *const std___cpp2rust_tree_link) -> bool {
    return ((link).is_null()) || (!((*link).red));
}
pub unsafe fn __cpp2rust_tree_erase_159(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    if (link) == ((*header).left) {
        (*header).left = if ((*header).left) == ((*header).right) {
            header
        } else {
            __cpp2rust_tree_next_152(link)
        };
        if ((*header).left) == (header) {
            (*header).right = header;
        }
    } else if (link) == ((*header).right) {
        (*header).right = __cpp2rust_tree_previous_153(link);
    }
    let mut child: *mut std___cpp2rust_tree_link = std::ptr::null_mut();
    let mut parent: *mut std___cpp2rust_tree_link = std::ptr::null_mut();
    let mut was_black: bool = false;
    if (((*link).left).is_null()) || (((*link).right).is_null()) {
        child = if !(((*link).left).is_null()) {
            (*link).left
        } else {
            (*link).right
        };
        parent = (*link).parent;
        was_black = !((*link).red);
        __cpp2rust_tree_replace_154(header, link, child);
    } else {
        let mut next: *mut std___cpp2rust_tree_link = (*link).right;
        'loop_: while !(((*next).left).is_null()) {
            next = (*next).left;
        }
        child = (*next).right;
        was_black = !((*next).red);
        if ((*next).parent) == (link) {
            parent = next;
        } else {
            parent = (*next).parent;
            __cpp2rust_tree_replace_154(header, next, child);
            (*next).right = (*link).right;
            (*(*next).right).parent = next;
        }
        __cpp2rust_tree_replace_154(header, link, next);
        (*next).left = (*link).left;
        (*(*next).left).parent = next;
        (*next).red = (*link).red;
    }
    if !(was_black) {
        return;
    }
    'loop_: while ((child) != ((*header).parent))
        && (__cpp2rust_tree_is_black_158((child).cast_const()))
    {
        if (child) == ((*parent).left) {
            let mut sibling: *mut std___cpp2rust_tree_link = (*parent).right;
            if (*sibling).red {
                (*sibling).red = false;
                (*parent).red = true;
                __cpp2rust_tree_rotate_left_155(header, parent);
                sibling = (*parent).right;
            }
            if (__cpp2rust_tree_is_black_158(((*sibling).left).cast_const()))
                && (__cpp2rust_tree_is_black_158(((*sibling).right).cast_const()))
            {
                (*sibling).red = true;
                child = parent;
                parent = (*parent).parent;
                continue 'loop_;
            }
            if __cpp2rust_tree_is_black_158(((*sibling).right).cast_const()) {
                (*(*sibling).left).red = false;
                (*sibling).red = true;
                __cpp2rust_tree_rotate_right_156(header, sibling);
                sibling = (*parent).right;
            }
            (*sibling).red = (*parent).red;
            (*parent).red = false;
            (*(*sibling).right).red = false;
            __cpp2rust_tree_rotate_left_155(header, parent);
        } else {
            let mut sibling: *mut std___cpp2rust_tree_link = (*parent).left;
            if (*sibling).red {
                (*sibling).red = false;
                (*parent).red = true;
                __cpp2rust_tree_rotate_right_156(header, parent);
                sibling = (*parent).left;
            }
            if (__cpp2rust_tree_is_black_158(((*sibling).left).cast_const()))
                && (__cpp2rust_tree_is_black_158(((*sibling).right).cast_const()))
            {
                (*sibling).red = true;
                child = parent;
                parent = (*parent).parent;
                continue 'loop_;
            }
            if __cpp2rust_tree_is_black_158(((*sibling).left).cast_const()) {
                (*(*sibling).right).red = false;
                (*sibling).red = true;
                __cpp2rust_tree_rotate_left_155(header, sibling);
                sibling = (*parent).left;
            }
            (*sibling).red = (*parent).red;
            (*parent).red = false;
            (*(*sibling).left).red = false;
            __cpp2rust_tree_rotate_right_156(header, parent);
        }
        break;
    }
    if !((child).is_null()) {
        (*child).red = false;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i32)> {
        let this =
            this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__int__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_;
        (*this).__link_ = __cpp2rust_tree_next_152((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
        let this =
            this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_;
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = *this;
        (*this).__link_ = __cpp2rust_tree_next_152((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *mut (i32, i32);
    type Reference = LvalueRef<(i32, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    ) {
        let other =
            other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *const (i32, i32);
    type Reference = LvalueRef<Const<(i32, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_160(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_;
    return ((*a).__link_) == ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<(i32, i32)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<(i32, i32)> >, ) { let values =  values.as_ptr() as *mut CxxInitializerList<(i32, i32)>  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
  { let _first: *const (i32, i32)  = (  * values   ).begin() ; let _last: *const (i32, i32)  = (  * values   ).end() ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::insert_43_const_struct_std_pair_const_int__int__ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) }   ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_50 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn get_allocator ( this: LvalueRef<Const<Self>> , __return: *mut CxxAllocator<(i32, i32)> , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; __return .write ( Default::default() ) ;
return ;
;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_37 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) , value: LvalueRef<Const<(i32, i32) >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let value =  value.as_ptr() as *const (i32, i32)  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_79_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , value: LvalueRef<Const<(i32, i32) >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let value =  value.as_ptr() as *const (i32, i32)  ; { return { temporary!(__tmp_0: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_0, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::insert_37 ( LvalueRef::bind(this ) , &raw mut __tmp_0 , LvalueRef ::bind ( value ) , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn extract_51 ( this: LvalueRef<Self> , __return: *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ , key: LvalueRef<Const<i32 >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let key =  key.as_ptr() as *const i32  ; let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::find_56 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
if { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = & position ; temporary!(__tmp_1 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this ) , ) ); operator_eq_160 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_1 ) , ) }   } { __return .write ( <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() ) ;
return ;
;
} std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_2(__return, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__detach ( LvalueRef::bind(this ) , position . __link_ , ) , LvalueRef::bind(& ( * this ) . allocator_ )) ;
return ;
;
} pub unsafe fn find_56 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let key =  key.as_ptr() as *const i32  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__find_85_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let key =  key.as_ptr() as *const i32  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_83_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn __detach ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; __cpp2rust_tree_erase_159 ( ( * this ) . header_ , link , ) ;
( * this ) . size_ .prefix_dec() ;
return  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__   ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; __cpp2rust_delete_49 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; if   { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_51 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_2: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());! (   { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = & position ; temporary!(__tmp_2 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_160 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_2 ) , ) }   ) } { 'for_body: { { temporary!(__tmp_3: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_3 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_79_struct_std_pair_const_int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, i32) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__int__ ) ) . value ) , ) ).as_ptr() as *const i32   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let key =  key.as_ptr() as *const i32  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_153 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) ;
;
;
__cpp2rust_tree_insert_157 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; { return { temporary!(__tmp_4: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_4, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_4 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_79_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_43_const_struct_std_pair_const_int__int__ptr_0 ( this: LvalueRef<Self> , mut first : *const (i32, i32) , mut last : *const (i32, i32) , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; 'loop_: while   ( first ) != ( last )   { { { temporary!(__tmp_5: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_5 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::insert_40 ( LvalueRef::bind(__object) , _hint , LvalueRef ::bind ( & ( * first ) ) , ) }   } ;
} first .prefix_inc() ;
} } unsafe fn __new_79_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let args =  args.as_ptr() as *const (i32, i32)  ; return __cpp2rust_new_node_47 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_79_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let args =  args.as_ptr() as *mut (i32, i32)  ; return __cpp2rust_new_node_48 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_83_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let key =  key.as_ptr() as *const i32  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_85_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let key =  key.as_ptr() as *const i32  ; let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_83_int ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if (   ( bound ) == ( ( * this ) . header_ )   ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) { ( * this ) . header_ } else { bound } ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_54 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_52 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_53 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__int__value_compare {
    compare_: std_less_int_,
}
impl std_map_int__int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ , }
impl std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___;
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___;
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        __a0: ParameterObject<CxxInitializerList<(i32, i32)>>,
    ) {
        let __a0 = __a0.as_ptr() as *mut CxxInitializerList<(i32, i32)>;
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(__a0) ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct X {
    pub n: i32,
}
impl X {
    pub unsafe fn sum(this: LvalueRef<Const<Self>>, mut i: i32) -> i32 {
        let this = this.as_ptr() as *const X;
        return (i) + ((*this).n);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(
        m,
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___,
        |m| {
            temporary!(__tmp_7: [ (i32, i32) ; 2] = ZeroInitialization::zero_init());
            temporary!(__tmp_6: CxxInitializerList<(i32, i32)> = ZeroInitialization::zero_init());
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_11(m, ParameterObject::bind(temporary!(__tmp_6 = CxxInitializerList::new(  temporary!(__tmp_7 = [ ( 1  ,  10  ) , ( 2  ,  20  ) , ] )  as *const (i32, i32)   , 2) )) )
        }
    );
    object!(node,  std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  , |node| { temporary!(__tmp_8: i32 = ZeroInitialization::zero_init());  { temporary!(__tmp_8 = 1 ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::extract_51 ( LvalueRef::bind(&raw mut m . __base ) , node , LvalueRef ::bind ( & mut __tmp_8 ) , ) }    });
    {
        temporary!(__tmp_11: CxxAllocator<(i32, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_12: CxxAllocator<(i32, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: CxxAllocator<(i32, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_14: CxxAllocator<(i32, i32)> = ZeroInitialization::zero_init());
        {
            match ({
                let mut __tmp_10 = {
                    {
                        temporary!(__tmp_11, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::get_allocator ( LvalueRef::bind(&raw const node ) , &raw mut __tmp_11 , ) );
                        temporary!(__tmp_12, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::get_allocator ( LvalueRef::bind(&raw const m . __base ) , &raw mut __tmp_12 , ) );
                        allocator_operator_EqualEqual_161(
                            LvalueRef::bind(&mut __tmp_11),
                            LvalueRef::bind(&mut __tmp_12),
                        )
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_10);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_9,) => {
                    (  * __tmp_9   ).put(     ! (   { temporary!(__tmp_13, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::get_allocator ( LvalueRef::bind(&raw const node ) , &raw mut __tmp_13 , ) ); temporary!(__tmp_14, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::get_allocator ( LvalueRef::bind(&raw const m . __base ) , &raw mut __tmp_14 , ) ); allocator_operator_EqualEqual_161 ( LvalueRef ::bind ( & mut __tmp_13 ) , LvalueRef ::bind ( & mut __tmp_14 ) , ) }   )      );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    {
        let _other: *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  = & mut node ;
        assign!(node = RvalueRef(*_other))
    };
    {
        {
            let mut __tmp_15 = {
                std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::empty ( LvalueRef::bind(&raw const node ) , )
            };
            (*libcc2rs::cout_unsafe()).put(__tmp_15);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        temporary!(__tmp_17: [ std_chars_format ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_16: CxxInitializerList<std_chars_format> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<std_chars_format> = temporary!(
            __tmp_16 = CxxInitializerList::new(
                temporary!(
                    __tmp_17 = [
                        std_chars_format_hex,
                        std_chars_format_general,
                        std_chars_format_fixed,
                    ]
                ) as *const std_chars_format,
                3
            )
        );
        let mut __begin1: *const std_chars_format = (*__range1).begin();
        let mut __end1: *const std_chars_format = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut f: std_chars_format = *__begin1;
            {
                temporary!(__tmp_19: [ *const libc::c_char ; 5] = ZeroInitialization::zero_init());
                temporary!(__tmp_18: CxxInitializerList<*const libc::c_char> = ZeroInitialization::zero_init());
                let __range2: *mut CxxInitializerList<*const libc::c_char> = temporary!(
                    __tmp_18 = CxxInitializerList::new(
                        temporary!(
                            __tmp_19 = [
                                c"inf".as_ptr(),
                                c"-INFINITY".as_ptr(),
                                c"nan".as_ptr(),
                                c"1.5".as_ptr(),
                                c"a.8".as_ptr(),
                            ]
                        ) as *const *const libc::c_char,
                        5
                    )
                );
                let mut __begin2: *const *const libc::c_char = (*__range2).begin();
                let mut __end2: *const *const libc::c_char = (*__range2).end();
                'loop_: for _ in Iterator::new(
                    (&mut __begin2).bind_lvalue(),
                    (&mut __end2).bind_lvalue_const(),
                ) {
                    let mut s: Vec<libc::c_char> = {
                        let mut __tmp_20 = { *__begin2 };
                        std::slice::from_raw_parts(
                            __tmp_20,
                            (0..).take_while(|&i| *(__tmp_20).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    };
                    let _dtor_s = DestroyGuard::new(&raw mut s);
                    let mut d: f64 = 3_f64;
                    let mut r: std_from_chars_result = {
                        let _first: *const libc::c_char = ((s).as_mut_ptr()).cast_const();
                        let _last: *const libc::c_char =
                            ((s).as_mut_ptr().offset(((s).len() - 1) as isize)).cast_const();
                        from_chars_10(_first, _last, LvalueRef::bind(&mut d), f)
                    };
                    {
                        {
                            {
                                match ({
                                    (*libcc2rs::cout_unsafe()).put((r.ec) == (0_i32));
                                    &raw mut (*libcc2rs::cout_unsafe())
                                } as *mut Stream,)
                                {
                                    (__tmp_21,) => {
                                        (*__tmp_21).put(
                                            ((r.ptr as usize)
                                                .wrapping_sub((s).as_mut_ptr() as usize)
                                                .cast_signed()
                                                / ::std::mem::size_of::<libc::c_char>()
                                                    .cast_signed())
                                                as i64,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                                }
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put(d);
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
                        }
                    };
                }
            }
        }
    }
    let mut p1: ExceptionPtr = make_exception_ptr_162(4);
    let _dtor_p1 = DestroyGuard::new(&raw mut p1);
    let mut p2: ExceptionPtr = ExceptionPtr::default();
    let _dtor_p2 = DestroyGuard::new(&raw mut p2);
    {
        p2 = ::std::mem::take(&mut p1);
    };
    {
        temporary!(__tmp_24: ExceptionPtr = ZeroInitialization::zero_init());
        temporary!(__tmp_25: ExceptionPtr = ZeroInitialization::zero_init());
        {
            match ({
                let mut __tmp_23 = { (p1) == (*temporary!(__tmp_24 = ExceptionPtr::default())) };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_23);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_22,) => {
                    (*__tmp_22).put((p2) == (*temporary!(__tmp_25 = ExceptionPtr::default())));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    p1 = (p2).clone();
    {
        {
            let mut __tmp_26 = { (p1) == (p2) };
            (*libcc2rs::cout_unsafe()).put(__tmp_26);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([1, 2, 3,]) as *const i32, 3)))
                .bind_parameter_object(),
        )
    ));
    let mut it: RandomAccessIterator<i32> = (v).begin();
    object!(ci, RandomAccessIterator<i32>, |ci| Constructor::construct(
        ci,
        ((&mut ((v).begin())).bind_lvalue_const(),)
    ));
    {
        match (match (match (match ({
            let mut __tmp_31 = {
                !(Cpp17EqualityComparable::is_equal(
                    (&mut it).bind_lvalue_const(),
                    (&mut ci).bind_lvalue_const(),
                ))
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_31);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_30,) => {
                (*__tmp_30).put(
                    !(Cpp17EqualityComparable::is_equal(
                        (&mut ci).bind_lvalue_const(),
                        (&mut it).bind_lvalue_const(),
                    )),
                );
                &raw mut (*__tmp_30)
            }
        } as *mut Stream,)
        {
            (__tmp_29,) => {
                (*__tmp_29).put(Cpp17EqualityComparable::is_equal(
                    (&mut ci).bind_lvalue_const(),
                    (&mut it).bind_lvalue_const(),
                ));
                &raw mut (*__tmp_29)
            }
        } as *mut Stream,)
        {
            (__tmp_28,) => {
                (*__tmp_28).put(libcc2rs::is_lt(__normal_iterator_operator_Spaceship_163(
                    LvalueRef::bind(&it),
                    LvalueRef::bind(&ci),
                )));
                &raw mut (*__tmp_28)
            }
        } as *mut Stream,)
        {
            (__tmp_27,) => {
                (*__tmp_27).put(__normal_iterator_operator_Minus_164(
                    LvalueRef::bind(&ci),
                    LvalueRef::bind(&it),
                ) as i64);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    let mut x: X = X { n: 4 };
    object!(
        vobj,
        std_variant_X__X_ptr__std_reference_wrapper_X__,
        |vobj| {
            temporary!(__tmp_32: X = ZeroInitialization::zero_init());
            std_variant_X__X_ptr__std_reference_wrapper_X__::constructor_4_1(
                vobj,
                RvalueRef::bind(temporary!(__tmp_32 = X { n: 1 })),
            )
        }
    );
    {
        temporary!(__tmp_34: DataMemberPointer = ZeroInitialization::zero_init());
        {
            let mut __tmp_33 = {
                *(({
                    temporary!(
                        __tmp_34 =
                            DataMemberPointer::from_offset(::std::mem::offset_of!(X, n) as isize)
                    );
                    visit_149(RvalueRef::bind(&mut __tmp_34), LvalueRef::bind(&mut vobj))
                })
                .as_ptr() as *mut i32)
            };
            (*libcc2rs::cout_unsafe()).put(__tmp_33);
        }
    };
    object!(varg, std_variant_int__short_, |varg| {
        temporary!(__tmp_35: i32 = ZeroInitialization::zero_init());
        std_variant_int__short_::constructor_4_1(varg, RvalueRef::bind(temporary!(__tmp_35 = 2)))
    });
    {
        temporary!(__tmp_37: MemberFunctionPointer< Option<unsafe fn(LvalueRef<Const<X >>,i32 ,) -> i32 > > = ZeroInitialization::zero_init());
        {
            let mut __tmp_36 = {
                {
                    temporary!(
                        __tmp_37 = MemberFunctionPointer::new(Some(
                            X::sum as unsafe fn(LvalueRef<Const<X>>, i32) -> i32
                        ))
                    );
                    visit_150(
                        RvalueRef::bind(&mut __tmp_37),
                        LvalueRef::bind(&mut vobj),
                        LvalueRef::bind(&mut varg),
                    )
                }
            };
            (*libcc2rs::cout_unsafe()).put(__tmp_36);
        }
    };
    {
        temporary!(__tmp_38: *mut X = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_38 = &mut x as *mut X);
            std_variant_X__X_ptr__std_reference_wrapper_X__::operator_assign_11_struct_X_ptr_0_1_0(
                LvalueRef::bind(&raw mut vobj),
                RvalueRef::bind(&mut __tmp_38),
            )
        }
    };
    {
        temporary!(__tmp_41: DataMemberPointer = ZeroInitialization::zero_init());
        temporary!(__tmp_42: MemberFunctionPointer< Option<unsafe fn(LvalueRef<Const<X >>,i32 ,) -> i32 > > = ZeroInitialization::zero_init());
        match ({
            let mut __tmp_40 = {
                *(({
                    temporary!(
                        __tmp_41 =
                            DataMemberPointer::from_offset(::std::mem::offset_of!(X, n) as isize)
                    );
                    visit_149(RvalueRef::bind(&mut __tmp_41), LvalueRef::bind(&mut vobj))
                })
                .as_ptr() as *mut i32)
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_40);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_39,) => {
                (*__tmp_39).put({
                    temporary!(
                        __tmp_42 = MemberFunctionPointer::new(Some(
                            X::sum as unsafe fn(LvalueRef<Const<X>>, i32) -> i32
                        ))
                    );
                    visit_150(
                        RvalueRef::bind(&mut __tmp_42),
                        LvalueRef::bind(&mut vobj),
                        LvalueRef::bind(&mut varg),
                    )
                });
            }
        }
    };
    {
        temporary!(__tmp_43: *mut X = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_43 = ref_165(LvalueRef::bind(&mut x),));
            std_variant_X__X_ptr__std_reference_wrapper_X__ :: operator_assign_11_class_std_reference_wrapper_struct_X__0_2_0 ( LvalueRef::bind(&raw mut vobj ) , RvalueRef ::bind ( & mut __tmp_43 ) , )
        }
    };
    x.n = 7;
    {
        temporary!(__tmp_46: DataMemberPointer = ZeroInitialization::zero_init());
        temporary!(__tmp_47: MemberFunctionPointer< Option<unsafe fn(LvalueRef<Const<X >>,i32 ,) -> i32 > > = ZeroInitialization::zero_init());
        {
            match ({
                let mut __tmp_45 = {
                    *(({
                        temporary!(
                            __tmp_46 = DataMemberPointer::from_offset(
                                ::std::mem::offset_of!(X, n) as isize
                            )
                        );
                        visit_149(RvalueRef::bind(&mut __tmp_46), LvalueRef::bind(&mut vobj))
                    })
                    .as_ptr() as *mut i32)
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_45);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_44,) => {
                    (*__tmp_44).put({
                        temporary!(
                            __tmp_47 = MemberFunctionPointer::new(Some(
                                X::sum as unsafe fn(LvalueRef<Const<X>>, i32) -> i32
                            ))
                        );
                        visit_150(
                            RvalueRef::bind(&mut __tmp_47),
                            LvalueRef::bind(&mut vobj),
                            LvalueRef::bind(&mut varg),
                        )
                    });
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    let mut in_: Stream = {
        temporary!(__tmp_48: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(&std::mem::replace(
                &mut (*(temporary!(
                    __tmp_48 = std::slice::from_raw_parts(
                        c"3 4 5".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"3 4 5".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                ))),
                vec![0],
            )),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_in_ = DestroyGuard::new(&raw mut in_);
    let mut total: i32 = 0;
    {
        object!(
            i,
            std_istream_iterator_int__char__std_char_traits_char___long_::constructor_3(
                LvalueRef::bind(&mut in_)
            )
        );
        'loop_: while !({
            let _it: *const std_istream_iterator_int__char__std_char_traits_char___long_ = &i;
            operator_eq_151(
                LvalueRef::bind(_it),
                *std::cell::LazyCell::force_mut(&mut *&raw mut default_sentinel_3),
            )
        }) {
            'for_body: {
                total +=
                    *((std_istream_iterator_int__char__std_char_traits_char___long_::operator_deref(
                        LvalueRef::bind(&raw const i),
                    ))
                    .as_ptr() as *const i32);
            }
            std_istream_iterator_int__char__std_char_traits_char___long_::operator_inc_6(
                LvalueRef::bind(&raw mut i),
            );
        }
    }
    {
        {
            (*libcc2rs::cout_unsafe()).put(total);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        temporary!(__tmp_53: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_54: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_52: std_tuple_int__int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_55: [i32; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_57: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_58: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_56: std_tuple_int__int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_59: [i32; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_61: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_62: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_60: std_tuple_int__long_ = ZeroInitialization::zero_init());
        temporary!(__tmp_63: (i32, i32) = ZeroInitialization::zero_init());
        {
            match (match ({
                let mut __tmp_51 = {
                    {
                        temporary!(
                            __tmp_52,
                            std_tuple_int__int_::constructor_3_1(
                                &raw mut __tmp_52,
                                RvalueRef::bind(temporary!(__tmp_53 = 1)),
                                RvalueRef::bind(temporary!(__tmp_54 = 2))
                            )
                        );
                        temporary!(__tmp_55 = [1, 2,]);
                        operator_eq_44(
                            LvalueRef::bind(&mut __tmp_52),
                            LvalueRef::bind(&mut __tmp_55),
                        )
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_51);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_50,) => {
                    (*__tmp_50).put(libcc2rs::is_lt({
                        temporary!(
                            __tmp_56,
                            std_tuple_int__int_::constructor_3_1(
                                &raw mut __tmp_56,
                                RvalueRef::bind(temporary!(__tmp_57 = 1)),
                                RvalueRef::bind(temporary!(__tmp_58 = 2))
                            )
                        );
                        temporary!(__tmp_59 = [1, 3,]);
                        operator_cmp_46(
                            LvalueRef::bind(&mut __tmp_56),
                            LvalueRef::bind(&mut __tmp_59),
                        )
                    }));
                    &raw mut (*__tmp_50)
                }
            } as *mut Stream,)
            {
                (__tmp_49,) => {
                    (*__tmp_49).put({
                        temporary!(
                            __tmp_60,
                            std_tuple_int__long_::constructor_3_1(
                                &raw mut __tmp_60,
                                RvalueRef::bind(temporary!(__tmp_61 = 1)),
                                RvalueRef::bind(temporary!(__tmp_62 = 2_i64))
                            )
                        );
                        temporary!(__tmp_63 = (1, 2));
                        operator_eq_45(
                            LvalueRef::bind(&mut __tmp_60),
                            LvalueRef::bind(&mut __tmp_63),
                        )
                    });
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    0
}
pub unsafe fn make_exception_ptr_162(mut object: i32) -> ExceptionPtr {
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(object)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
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
pub unsafe fn ref_165(object: LvalueRef<X>) -> *mut X {
    let object = object.as_ptr() as *mut X;
    return (object).bind_lvalue().as_ptr();
}
pub unsafe fn raw_address_166(object: LvalueRef<*mut X>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut *mut X;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_167(object: LvalueRef<*mut X>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut *mut X;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_168(
    object: LvalueRef<std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__>,
) -> *mut ::libc::c_void {
    let object =
        object.as_ptr() as *mut std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn allocator_operator_EqualEqual_161(
    _a0: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    _a1: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<(i32, i32)>;
    return true;
}
pub unsafe fn construct_at_56(mut location: *mut *mut X, args: RvalueRef<*mut X>) -> *mut *mut X {
    let args = args.as_ptr() as *mut *mut X;
    {
        return {
            let __p: *mut *mut X = (raw_address_166(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write(*args);
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_58(mut location: *mut *mut X, args: RvalueRef<*mut X>) -> *mut *mut X {
    let args = args.as_ptr() as *mut *mut X;
    {
        return {
            let __p: *mut *mut X = (raw_address_167(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write(*args);
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_169(
    mut location: *mut std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__,
    args_1: LvalueRef<Const<std_in_place_index_t_1_>>,
    args_2: RvalueRef<*mut X>,
) -> *mut std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__ {
    let args_1 = args_1.as_ptr() as *const std_in_place_index_t_1_;
    let args_2 = args_2.as_ptr() as *mut *mut X;
    {
        return {
            let __p: *mut std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__ =
                (raw_address_168(LvalueRef::bind(&mut (*location)))).cast();
            std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__::construct_2(
                __p,
                *args_1,
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_170(
    mut location: *mut std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__,
    args_1: LvalueRef<Const<std_in_place_index_t_2_>>,
    args_2: RvalueRef<*mut X>,
) -> *mut std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__ {
    let args_1 = args_1.as_ptr() as *const std_in_place_index_t_2_;
    let args_2 = args_2.as_ptr() as *mut *mut X;
    {
        return {
            let __p: *mut std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__ =
                (raw_address_168(LvalueRef::bind(&mut (*location)))).cast();
            std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__::construct_3(
                __p,
                *args_1,
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __normal_iterator_operator_Spaceship_163(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(__normal_iterator_operator_Minus_171(LvalueRef::bind(a), LvalueRef::bind(b)) as i64),
        &(0_i64),
    ));
}
pub unsafe fn __normal_iterator_operator_Minus_164(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> isize {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
    return {
        temporary!(__tmp_65: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_66: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_66,
                Constructor::construct(&raw mut __tmp_66, ((a).bind_lvalue_const(),))
            );
            match (temporary!(
                __tmp_65,
                Constructor::construct(&raw mut __tmp_65, ((b).bind_lvalue_const(),))
            ) as *const RandomAccessIterator<i32>,)
            {
                (__tmp_64,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (&mut __tmp_66).bind_lvalue_const(),
                        (__tmp_64).bind_lvalue_const(),
                    );
                    __r
                }
            }
        }
    };
}
pub unsafe fn __normal_iterator_operator_Minus_171(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> isize {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
    return {
        temporary!(__tmp_68: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_69: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_69,
                Constructor::construct(&raw mut __tmp_69, ((b).bind_lvalue_const(),))
            );
            match (temporary!(
                __tmp_68,
                Constructor::construct(&raw mut __tmp_68, ((a).bind_lvalue_const(),))
            ) as *const RandomAccessIterator<i32>,)
            {
                (__tmp_67,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (__tmp_67).bind_lvalue_const(),
                        (&mut __tmp_69).bind_lvalue_const(),
                    );
                    __r
                }
            }
        }
    };
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(i32, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i32)> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl CopyAssignable for std_tuple_int__int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int__long_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__long_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__long_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__long_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const in_place_index_1);
    std::cell::LazyCell::force(&*&raw const in_place_index_2);
    std::cell::LazyCell::force(&*&raw const default_sentinel_3);
    std::cell::LazyCell::force(&*&raw const variant_npos_59);
    std::cell::LazyCell::force(&*&raw const __trivial_60);
    std::cell::LazyCell::force(&*&raw const __copies_64);
    std::cell::LazyCell::force(&*&raw const __moves_68);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_72);
    std::cell::LazyCell::force(&*&raw const __move_assigns_76);
    std::cell::LazyCell::force(&*&raw const __trivial_82);
    std::cell::LazyCell::force(&*&raw const __copies_85);
    std::cell::LazyCell::force(&*&raw const __moves_88);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_91);
    std::cell::LazyCell::force(&*&raw const __move_assigns_94);
    std::cell::LazyCell::force(&*&raw const variant_size_v_97);
    std::cell::LazyCell::force(&*&raw const variant_size_v_99);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_101);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_103);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_104);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_108);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_63);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_62);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_61);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_84);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_83);
}
