#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
pub unsafe fn operator_eq_0(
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
pub unsafe fn operator_eq_1(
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
pub unsafe fn to_chars_3(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: i64,
    mut base: i32,
) -> std_to_chars_result {
    let mut digits: [libc::c_char; 65] = [0 as libc::c_char; 65];
    let mut size: i32 = 0;
    let mut negative: bool = (value) < (0_i64);
    let mut __do_while = true;
    'loop_: while __do_while || ((value) != (0_i64)) {
        __do_while = false;
        let mut digit: i32 = ((value) % (base as i64)) as i32;
        if (digit) < (0) {
            digit = -digit;
        }
        digits[(size.postfix_inc()) as usize] = if (digit) < (10) {
            (('0' as libc::c_char) as i32) + (digit)
        } else {
            ((('a' as libc::c_char) as i32) + (digit)) - (10)
        } as libc::c_char;
        value = ((value) / (base as i64)) as i64;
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
pub unsafe fn to_chars_4(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: u64,
    mut base: i32,
) -> std_to_chars_result {
    let mut digits: [libc::c_char; 65] = [0 as libc::c_char; 65];
    let mut size: i32 = 0;
    let mut negative: bool = (value) < (0_u64);
    let mut __do_while = true;
    'loop_: while __do_while || ((value) != (0_u64)) {
        __do_while = false;
        let mut digit: i32 = ((value).wrapping_rem(base as u64)) as i32;
        if (digit) < (0) {
            digit = -digit;
        }
        digits[(size.postfix_inc()) as usize] = if (digit) < (10) {
            (('0' as libc::c_char) as i32) + (digit)
        } else {
            ((('a' as libc::c_char) as i32) + (digit)) - (10)
        } as libc::c_char;
        value = (value).wrapping_div(base as u64) as u64;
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
pub unsafe fn to_chars_5(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: i16,
    mut base: i32,
) -> std_to_chars_result {
    let mut digits: [libc::c_char; 17] = [0 as libc::c_char; 17];
    let mut size: i32 = 0;
    let mut negative: bool = (value as i32) < (0);
    let mut __do_while = true;
    'loop_: while __do_while || ((value as i32) != (0)) {
        __do_while = false;
        let mut digit: i32 = (value as i32) % (base);
        if (digit) < (0) {
            digit = -digit;
        }
        digits[(size.postfix_inc()) as usize] = if (digit) < (10) {
            (('0' as libc::c_char) as i32) + (digit)
        } else {
            ((('a' as libc::c_char) as i32) + (digit)) - (10)
        } as libc::c_char;
        value = ((value as i32) / (base)) as i16;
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
pub unsafe fn to_chars_6(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: libc::c_char,
    mut base: i32,
) -> std_to_chars_result {
    let mut digits: [libc::c_char; 9] = [0 as libc::c_char; 9];
    let mut size: i32 = 0;
    let mut negative: bool = (value as i32) < (0);
    let mut __do_while = true;
    'loop_: while __do_while || ((value as i32) != (0)) {
        __do_while = false;
        let mut digit: i32 = (value as i32) % (base);
        if (digit) < (0) {
            digit = -digit;
        }
        digits[(size.postfix_inc()) as usize] = if (digit) < (10) {
            (('0' as libc::c_char) as i32) + (digit)
        } else {
            ((('a' as libc::c_char) as i32) + (digit)) - (10)
        } as libc::c_char;
        value = ((value as i32) / (base)) as libc::c_char;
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
pub unsafe fn __charconv_digit_7(mut c: libc::c_char, mut base: i32) -> i32 {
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
pub unsafe fn from_chars_8(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    value: LvalueRef<i32>,
    mut base: i32,
) -> std_from_chars_result {
    let value = value.as_ptr() as *mut i32;
    let mut p: *const libc::c_char = first;
    let mut negative: bool = false;
    {
        if ((p) != (last)) && (((*p) as i32) == (('-' as libc::c_char) as i32)) {
            negative = true;
            p.prefix_inc();
        }
    }
    let mut digits: *const libc::c_char = p;
    let mut result: i32 = 0;
    let mut overflow: bool = false;
    'loop_: while (p) != (last) {
        'for_body: {
            let mut digit: i32 = __charconv_digit_7(*p, base);
            if (digit) < (0) {
                break 'loop_;
            }
            if !(overflow) {
                overflow =
                    ::libcc2rs::mul_overflow_unsafe(result, base as i32, &mut result as *mut i32);
            }
            if !(overflow) {
                overflow = if negative {
                    ::libcc2rs::sub_overflow_unsafe(result, digit as i32, &mut result as *mut i32)
                } else {
                    ::libcc2rs::add_overflow_unsafe(result, digit as i32, &mut result as *mut i32)
                };
            }
        }
        p.prefix_inc();
    }
    if (p) == (digits) {
        return std_from_chars_result {
            ptr: first,
            ec: std_errc_invalid_argument,
        };
    }
    if overflow {
        return std_from_chars_result {
            ptr: p,
            ec: std_errc_result_out_of_range,
        };
    }
    (*value) = result;
    return std_from_chars_result { ptr: p, ec: 0_i32 };
}
pub unsafe fn from_chars_9(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    value: LvalueRef<u32>,
    mut base: i32,
) -> std_from_chars_result {
    let value = value.as_ptr() as *mut u32;
    let mut p: *const libc::c_char = first;
    let mut negative: bool = false;
    {}
    let mut digits: *const libc::c_char = p;
    let mut result: u32 = 0_u32;
    let mut overflow: bool = false;
    'loop_: while (p) != (last) {
        'for_body: {
            let mut digit: i32 = __charconv_digit_7(*p, base);
            if (digit) < (0) {
                break 'loop_;
            }
            if !(overflow) {
                overflow =
                    ::libcc2rs::mul_overflow_unsafe(result, base as u32, &mut result as *mut u32);
            }
            if !(overflow) {
                overflow = if negative {
                    ::libcc2rs::sub_overflow_unsafe(result, digit as u32, &mut result as *mut u32)
                } else {
                    ::libcc2rs::add_overflow_unsafe(result, digit as u32, &mut result as *mut u32)
                };
            }
        }
        p.prefix_inc();
    }
    if (p) == (digits) {
        return std_from_chars_result {
            ptr: first,
            ec: std_errc_invalid_argument,
        };
    }
    if overflow {
        return std_from_chars_result {
            ptr: p,
            ec: std_errc_result_out_of_range,
        };
    }
    (*value) = result;
    return std_from_chars_result { ptr: p, ec: 0_i32 };
}
pub unsafe fn from_chars_10(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    value: LvalueRef<i8>,
    mut base: i32,
) -> std_from_chars_result {
    let value = value.as_ptr() as *mut i8;
    let mut p: *const libc::c_char = first;
    let mut negative: bool = false;
    {
        if ((p) != (last)) && (((*p) as i32) == (('-' as libc::c_char) as i32)) {
            negative = true;
            p.prefix_inc();
        }
    }
    let mut digits: *const libc::c_char = p;
    let mut result: i8 = 0_i8;
    let mut overflow: bool = false;
    'loop_: while (p) != (last) {
        'for_body: {
            let mut digit: i32 = __charconv_digit_7(*p, base);
            if (digit) < (0) {
                break 'loop_;
            }
            if !(overflow) {
                overflow =
                    ::libcc2rs::mul_overflow_unsafe(result, base as i8, &mut result as *mut i8);
            }
            if !(overflow) {
                overflow = if negative {
                    ::libcc2rs::sub_overflow_unsafe(result, digit as i8, &mut result as *mut i8)
                } else {
                    ::libcc2rs::add_overflow_unsafe(result, digit as i8, &mut result as *mut i8)
                };
            }
        }
        p.prefix_inc();
    }
    if (p) == (digits) {
        return std_from_chars_result {
            ptr: first,
            ec: std_errc_invalid_argument,
        };
    }
    if overflow {
        return std_from_chars_result {
            ptr: p,
            ec: std_errc_result_out_of_range,
        };
    }
    (*value) = result;
    return std_from_chars_result { ptr: p, ec: 0_i32 };
}
pub unsafe fn from_chars_11(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    value: LvalueRef<u8>,
    mut base: i32,
) -> std_from_chars_result {
    let value = value.as_ptr() as *mut u8;
    let mut p: *const libc::c_char = first;
    let mut negative: bool = false;
    {}
    let mut digits: *const libc::c_char = p;
    let mut result: u8 = 0_u8;
    let mut overflow: bool = false;
    'loop_: while (p) != (last) {
        'for_body: {
            let mut digit: i32 = __charconv_digit_7(*p, base);
            if (digit) < (0) {
                break 'loop_;
            }
            if !(overflow) {
                overflow =
                    ::libcc2rs::mul_overflow_unsafe(result, base as u8, &mut result as *mut u8);
            }
            if !(overflow) {
                overflow = if negative {
                    ::libcc2rs::sub_overflow_unsafe(result, digit as u8, &mut result as *mut u8)
                } else {
                    ::libcc2rs::add_overflow_unsafe(result, digit as u8, &mut result as *mut u8)
                };
            }
        }
        p.prefix_inc();
    }
    if (p) == (digits) {
        return std_from_chars_result {
            ptr: first,
            ec: std_errc_invalid_argument,
        };
    }
    if overflow {
        return std_from_chars_result {
            ptr: p,
            ec: std_errc_result_out_of_range,
        };
    }
    (*value) = result;
    return std_from_chars_result { ptr: p, ec: 0_i32 };
}
pub unsafe fn from_chars_12(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    value: LvalueRef<i64>,
    mut base: i32,
) -> std_from_chars_result {
    let value = value.as_ptr() as *mut i64;
    let mut p: *const libc::c_char = first;
    let mut negative: bool = false;
    {
        if ((p) != (last)) && (((*p) as i32) == (('-' as libc::c_char) as i32)) {
            negative = true;
            p.prefix_inc();
        }
    }
    let mut digits: *const libc::c_char = p;
    let mut result: i64 = 0_i64;
    let mut overflow: bool = false;
    'loop_: while (p) != (last) {
        'for_body: {
            let mut digit: i32 = __charconv_digit_7(*p, base);
            if (digit) < (0) {
                break 'loop_;
            }
            if !(overflow) {
                overflow =
                    ::libcc2rs::mul_overflow_unsafe(result, base as i64, &mut result as *mut i64);
            }
            if !(overflow) {
                overflow = if negative {
                    ::libcc2rs::sub_overflow_unsafe(result, digit as i64, &mut result as *mut i64)
                } else {
                    ::libcc2rs::add_overflow_unsafe(result, digit as i64, &mut result as *mut i64)
                };
            }
        }
        p.prefix_inc();
    }
    if (p) == (digits) {
        return std_from_chars_result {
            ptr: first,
            ec: std_errc_invalid_argument,
        };
    }
    if overflow {
        return std_from_chars_result {
            ptr: p,
            ec: std_errc_result_out_of_range,
        };
    }
    (*value) = result;
    return std_from_chars_result { ptr: p, ec: 0_i32 };
}
pub unsafe fn __charconv_parse_13(
    mut s: *const libc::c_char,
    mut end: *mut *mut libc::c_char,
    mut _a2: f32,
) -> f32 {
    return libc::strtof(s, end);
}
pub unsafe fn __charconv_parse_14(
    mut s: *const libc::c_char,
    mut end: *mut *mut libc::c_char,
    mut _a2: f64,
) -> f64 {
    return libc::strtod(s, end);
}
pub unsafe fn __charconv_print_15(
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
pub unsafe fn __charconv_next_16(mut text: *mut libc::c_char) -> bool {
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
pub unsafe fn __charconv_shortest_17(mut value: f32) -> std___charconv_decimal {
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
                    __charconv_print_15(_s, _n, 'e' as libc::c_char, precision, value as f64)
                };
                if ((precision) >= (36))
                    || ((__charconv_parse_13(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f32,
                    )) == (value))
                {
                    break 'loop_;
                }
                if (power)
                    && (__charconv_next_16(text.as_mut_ptr()))
                    && ((__charconv_parse_13(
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
pub unsafe fn __charconv_shortest_18(mut value: f64) -> std___charconv_decimal {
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
                    __charconv_print_15(_s, _n, 'e' as libc::c_char, precision, value as f64)
                };
                if ((precision) >= (36))
                    || ((__charconv_parse_14(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f64,
                    )) == (value))
                {
                    break 'loop_;
                }
                if (power)
                    && (__charconv_next_16(text.as_mut_ptr()))
                    && ((__charconv_parse_14(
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
pub unsafe fn __charconv_put_special_19(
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
pub unsafe fn __charconv_put_special_20(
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
pub unsafe fn __charconv_put_exponent_21(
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
pub unsafe fn __charconv_put_hex_22(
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
            __charconv_print_15(_s, _n, 'a' as libc::c_char, precision, value as f64)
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
        __charconv_put_exponent_21(LvalueRef::bind(out), 'p' as libc::c_char, -126_i32, 1);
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
    __charconv_put_exponent_21(LvalueRef::bind(out), 'p' as libc::c_char, exponent, 1);
}
pub unsafe fn __charconv_put_hex_23(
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
            __charconv_print_15(_s, _n, 'a' as libc::c_char, precision, value as f64)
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
    __charconv_put_exponent_21(LvalueRef::bind(out), 'p' as libc::c_char, exponent, 1);
}
pub unsafe fn __charconv_to_chars_24(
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
    if __charconv_put_special_19(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_22(LvalueRef::bind(&mut out), value, -1_i32);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    let mut decimal: std___charconv_decimal = __charconv_shortest_17(value);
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
        __charconv_put_exponent_21(LvalueRef::bind(&mut out), 'e' as libc::c_char, exponent, 2);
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
        let mut size: i32 = __charconv_print_15(
            std::ptr::null_mut(),
            0_usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        let mut text: *mut libc::c_char = Box::leak(
            (0..(((size) + (1)) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        )
        .as_mut_ptr();
        __charconv_print_15(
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
pub unsafe fn __charconv_to_chars_25(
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
    if __charconv_put_special_20(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_23(LvalueRef::bind(&mut out), value, -1_i32);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    let mut decimal: std___charconv_decimal = __charconv_shortest_18(value);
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
        __charconv_put_exponent_21(LvalueRef::bind(&mut out), 'e' as libc::c_char, exponent, 2);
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
        let mut size: i32 = __charconv_print_15(
            std::ptr::null_mut(),
            0_usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        let mut text: *mut libc::c_char = Box::leak(
            (0..(((size) + (1)) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        )
        .as_mut_ptr();
        __charconv_print_15(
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
pub unsafe fn __charconv_to_chars_26(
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
    if __charconv_put_special_19(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_22(LvalueRef::bind(&mut out), value, precision);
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
    let mut size: i32 = __charconv_print_15(
        std::ptr::null_mut(),
        0_usize,
        letter,
        precision,
        value as f64,
    );
    let mut text: *mut libc::c_char = Box::leak(
        (0..(((size) + (1)) as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    )
    .as_mut_ptr();
    __charconv_print_15(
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
pub unsafe fn __charconv_to_chars_27(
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
    if __charconv_put_special_20(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_23(LvalueRef::bind(&mut out), value, precision);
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
    let mut size: i32 = __charconv_print_15(
        std::ptr::null_mut(),
        0_usize,
        letter,
        precision,
        value as f64,
    );
    let mut text: *mut libc::c_char = Box::leak(
        (0..(((size) + (1)) as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    )
    .as_mut_ptr();
    __charconv_print_15(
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
pub unsafe fn to_chars_28(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
) -> std_to_chars_result {
    return __charconv_to_chars_24(first, last, value, 0_i32, true);
}
pub unsafe fn to_chars_29(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return __charconv_to_chars_24(first, last, value, format, false);
}
pub unsafe fn to_chars_30(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return __charconv_to_chars_26(first, last, value, format, precision);
}
pub unsafe fn to_chars_31(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
) -> std_to_chars_result {
    return __charconv_to_chars_25(first, last, value, 0_i32, true);
}
pub unsafe fn to_chars_32(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return __charconv_to_chars_25(first, last, value, format, false);
}
pub unsafe fn to_chars_33(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return __charconv_to_chars_27(first, last, value, format, precision);
}
pub unsafe fn __charconv_skip_34(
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
pub unsafe fn __charconv_find_end_35(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    mut format: std_chars_format,
) -> *const libc::c_char {
    let mut p: *const libc::c_char = first;
    if ((p) != (last)) && (((*p) as i32) == (('-' as libc::c_char) as i32)) {
        p.prefix_inc();
    }
    {
        let mut infinity: *const libc::c_char = __charconv_skip_34(p, last, c"inf".as_ptr());
        if !(infinity).is_null() {
            let mut rest: *const libc::c_char =
                __charconv_skip_34(infinity, last, c"inity".as_ptr());
            return if !(rest).is_null() { rest } else { infinity };
        }
    }
    {
        let mut nan: *const libc::c_char = __charconv_skip_34(p, last, c"nan".as_ptr());
        if !(nan).is_null() {
            if ((nan) != (last)) && (((*nan) as i32) == (('(' as libc::c_char) as i32)) {
                p = nan.offset((1) as isize);
                'loop_: while (p) != (last) {
                    'for_body: {
                        if ((*p) as i32) == ((')' as libc::c_char) as i32) {
                            return p.offset((1) as isize);
                        }
                        if (((*p) as i32) != (('_' as libc::c_char) as i32))
                            && ((__charconv_digit_7(*p, 36)) < (0))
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
                } else if (__charconv_digit_7(*p, base)) >= (0) {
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
pub unsafe fn __charconv_from_chars_36(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    value: LvalueRef<f64>,
    mut format: std_chars_format,
) -> std_from_chars_result {
    let value = value.as_ptr() as *mut f64;
    let mut end: *const libc::c_char = __charconv_find_end_35(first, last, format);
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
            || ((__charconv_digit_7(*p, 16)) >= (0)))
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
    let mut result: f64 = __charconv_parse_14((text).cast_const(), std::ptr::null_mut(), 0_f64);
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
pub unsafe fn from_chars_37(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    value: LvalueRef<f64>,
    mut format: std_chars_format,
) -> std_from_chars_result {
    let value = value.as_ptr() as *mut f64;
    return __charconv_from_chars_36(first, last, LvalueRef::bind(value), format);
}
pub unsafe fn i_38(mut v: i32, mut b: i32) {
    let mut s: [libc::c_char; 80] = [0 as libc::c_char; 80];
    let mut r: std_to_chars_result = {
        let _first: *mut libc::c_char = s.as_mut_ptr();
        let _last: *mut libc::c_char = s.as_mut_ptr().offset((80) as isize);
        to_chars_2(_first, _last, v, b)
    };
    libc::printf(
        c"%.*s ".as_ptr() as *const libc::c_char,
        (((r.ptr as usize)
            .wrapping_sub(s.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as i32,
        s.as_mut_ptr(),
    );
}
pub unsafe fn i_39(mut v: i64, mut b: i32) {
    let mut s: [libc::c_char; 80] = [0 as libc::c_char; 80];
    let mut r: std_to_chars_result = {
        let _first: *mut libc::c_char = s.as_mut_ptr();
        let _last: *mut libc::c_char = s.as_mut_ptr().offset((80) as isize);
        to_chars_3(_first, _last, v, b)
    };
    libc::printf(
        c"%.*s ".as_ptr() as *const libc::c_char,
        (((r.ptr as usize)
            .wrapping_sub(s.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as i32,
        s.as_mut_ptr(),
    );
}
pub unsafe fn i_40(mut v: u64, mut b: i32) {
    let mut s: [libc::c_char; 80] = [0 as libc::c_char; 80];
    let mut r: std_to_chars_result = {
        let _first: *mut libc::c_char = s.as_mut_ptr();
        let _last: *mut libc::c_char = s.as_mut_ptr().offset((80) as isize);
        to_chars_4(_first, _last, v, b)
    };
    libc::printf(
        c"%.*s ".as_ptr() as *const libc::c_char,
        (((r.ptr as usize)
            .wrapping_sub(s.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as i32,
        s.as_mut_ptr(),
    );
}
pub unsafe fn i_41(mut v: i16, mut b: i32) {
    let mut s: [libc::c_char; 80] = [0 as libc::c_char; 80];
    let mut r: std_to_chars_result = {
        let _first: *mut libc::c_char = s.as_mut_ptr();
        let _last: *mut libc::c_char = s.as_mut_ptr().offset((80) as isize);
        to_chars_5(_first, _last, v, b)
    };
    libc::printf(
        c"%.*s ".as_ptr() as *const libc::c_char,
        (((r.ptr as usize)
            .wrapping_sub(s.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as i32,
        s.as_mut_ptr(),
    );
}
pub unsafe fn i_42(mut v: libc::c_char, mut b: i32) {
    let mut s: [libc::c_char; 80] = [0 as libc::c_char; 80];
    let mut r: std_to_chars_result = {
        let _first: *mut libc::c_char = s.as_mut_ptr();
        let _last: *mut libc::c_char = s.as_mut_ptr().offset((80) as isize);
        to_chars_6(_first, _last, v, b)
    };
    libc::printf(
        c"%.*s ".as_ptr() as *const libc::c_char,
        (((r.ptr as usize)
            .wrapping_sub(s.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as i32,
        s.as_mut_ptr(),
    );
}
pub unsafe fn f_43(mut v: f64) {
    let mut s: [libc::c_char; 500] = [0 as libc::c_char; 500];
    let mut r: std_to_chars_result = {
        let _first: *mut libc::c_char = s.as_mut_ptr();
        let _last: *mut libc::c_char = s.as_mut_ptr().offset((500) as isize);
        to_chars_31(_first, _last, v)
    };
    (*r.ptr) = 0 as libc::c_char;
    libc::printf(c"%s ".as_ptr() as *const libc::c_char, s.as_mut_ptr());
    {
        temporary!(__tmp_1: [ std_chars_format ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_0: CxxInitializerList<std_chars_format> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<std_chars_format> = temporary!(
            __tmp_0 = CxxInitializerList::new(
                temporary!(
                    __tmp_1 = [
                        std_chars_format_scientific,
                        std_chars_format_fixed,
                        std_chars_format_general,
                        std_chars_format_hex,
                    ]
                ) as *const std_chars_format,
                4
            )
        );
        let mut __begin1: *const std_chars_format = (*__range1).begin();
        let mut __end1: *const std_chars_format = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut m: std_chars_format = *__begin1;
            r = {
                let _first: *mut libc::c_char = s.as_mut_ptr();
                let _last: *mut libc::c_char = s.as_mut_ptr().offset((500) as isize);
                to_chars_32(_first, _last, v, m)
            };
            (*r.ptr) = 0 as libc::c_char;
            libc::printf(c"%s ".as_ptr() as *const libc::c_char, s.as_mut_ptr());
            r = {
                let _first: *mut libc::c_char = s.as_mut_ptr();
                let _last: *mut libc::c_char = s.as_mut_ptr().offset((500) as isize);
                to_chars_33(_first, _last, v, m, 3)
            };
            (*r.ptr) = 0 as libc::c_char;
            libc::printf(c"%s ".as_ptr() as *const libc::c_char, s.as_mut_ptr());
        }
    }
    libc::puts(c"".as_ptr());
}
pub unsafe fn f_44(mut v: f32) {
    let mut s: [libc::c_char; 500] = [0 as libc::c_char; 500];
    let mut r: std_to_chars_result = {
        let _first: *mut libc::c_char = s.as_mut_ptr();
        let _last: *mut libc::c_char = s.as_mut_ptr().offset((500) as isize);
        to_chars_28(_first, _last, v)
    };
    (*r.ptr) = 0 as libc::c_char;
    libc::printf(c"%s ".as_ptr() as *const libc::c_char, s.as_mut_ptr());
    {
        temporary!(__tmp_3: [ std_chars_format ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_2: CxxInitializerList<std_chars_format> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<std_chars_format> = temporary!(
            __tmp_2 = CxxInitializerList::new(
                temporary!(
                    __tmp_3 = [
                        std_chars_format_scientific,
                        std_chars_format_fixed,
                        std_chars_format_general,
                        std_chars_format_hex,
                    ]
                ) as *const std_chars_format,
                4
            )
        );
        let mut __begin1: *const std_chars_format = (*__range1).begin();
        let mut __end1: *const std_chars_format = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut m: std_chars_format = *__begin1;
            r = {
                let _first: *mut libc::c_char = s.as_mut_ptr();
                let _last: *mut libc::c_char = s.as_mut_ptr().offset((500) as isize);
                to_chars_29(_first, _last, v, m)
            };
            (*r.ptr) = 0 as libc::c_char;
            libc::printf(c"%s ".as_ptr() as *const libc::c_char, s.as_mut_ptr());
            r = {
                let _first: *mut libc::c_char = s.as_mut_ptr();
                let _last: *mut libc::c_char = s.as_mut_ptr().offset((500) as isize);
                to_chars_30(_first, _last, v, m, 3)
            };
            (*r.ptr) = 0 as libc::c_char;
            libc::printf(c"%s ".as_ptr() as *const libc::c_char, s.as_mut_ptr());
        }
    }
    libc::puts(c"".as_ptr());
}
pub unsafe fn pi_45(mut t: *const libc::c_char, mut b: i32) {
    let mut v: i32 = 42;
    let mut r: std_from_chars_result = {
        let _first: *const libc::c_char = t;
        let _last: *const libc::c_char = t.offset((libc::strlen(t)) as isize);
        from_chars_8(_first, _last, LvalueRef::bind(&mut v), b)
    };
    libc::printf(
        c"%lld,%d,%d ".as_ptr() as *const libc::c_char,
        v as i64,
        (((r.ptr as usize).wrapping_sub(t as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as i32,
        r.ec as i32,
    );
}
pub unsafe fn pi_46(mut t: *const libc::c_char, mut b: i32) {
    let mut v: u32 = 42_u32;
    let mut r: std_from_chars_result = {
        let _first: *const libc::c_char = t;
        let _last: *const libc::c_char = t.offset((libc::strlen(t)) as isize);
        from_chars_9(_first, _last, LvalueRef::bind(&mut v), b)
    };
    libc::printf(
        c"%lld,%d,%d ".as_ptr() as *const libc::c_char,
        v as i64,
        (((r.ptr as usize).wrapping_sub(t as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as i32,
        r.ec as i32,
    );
}
pub unsafe fn pi_47(mut t: *const libc::c_char, mut b: i32) {
    let mut v: i8 = 42_i8;
    let mut r: std_from_chars_result = {
        let _first: *const libc::c_char = t;
        let _last: *const libc::c_char = t.offset((libc::strlen(t)) as isize);
        from_chars_10(_first, _last, LvalueRef::bind(&mut v), b)
    };
    libc::printf(
        c"%lld,%d,%d ".as_ptr() as *const libc::c_char,
        v as i64,
        (((r.ptr as usize).wrapping_sub(t as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as i32,
        r.ec as i32,
    );
}
pub unsafe fn pi_48(mut t: *const libc::c_char, mut b: i32) {
    let mut v: u8 = 42_u8;
    let mut r: std_from_chars_result = {
        let _first: *const libc::c_char = t;
        let _last: *const libc::c_char = t.offset((libc::strlen(t)) as isize);
        from_chars_11(_first, _last, LvalueRef::bind(&mut v), b)
    };
    libc::printf(
        c"%lld,%d,%d ".as_ptr() as *const libc::c_char,
        v as i64,
        (((r.ptr as usize).wrapping_sub(t as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as i32,
        r.ec as i32,
    );
}
pub unsafe fn pi_49(mut t: *const libc::c_char, mut b: i32) {
    let mut v: i64 = 42_i64;
    let mut r: std_from_chars_result = {
        let _first: *const libc::c_char = t;
        let _last: *const libc::c_char = t.offset((libc::strlen(t)) as isize);
        from_chars_12(_first, _last, LvalueRef::bind(&mut v), b)
    };
    libc::printf(
        c"%lld,%d,%d ".as_ptr() as *const libc::c_char,
        v as i64,
        (((r.ptr as usize).wrapping_sub(t as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as i32,
        r.ec as i32,
    );
}
pub unsafe fn pf_50(mut t: *const libc::c_char, mut m: std_chars_format) {
    let mut v: f64 = 42_f64;
    let mut r: std_from_chars_result = {
        let _first: *const libc::c_char = t;
        let _last: *const libc::c_char = t.offset((libc::strlen(t)) as isize);
        from_chars_37(_first, _last, LvalueRef::bind(&mut v), m)
    };
    libc::printf(
        c"%g,%d,%d ".as_ptr() as *const libc::c_char,
        v,
        (((r.ptr as usize).wrapping_sub(t as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as i32,
        r.ec as i32,
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    i_38(0, 10);
    i_38(-123_i32, 10);
    i_38(255, 16);
    i_38((-2147483647_i32) - (1), 10);
    i_38((-2147483647_i32) - (1), 2);
    i_39((-9223372036854775807_i64) - (1_i64), 10);
    i_40(
        ((9223372036854775807_u64).wrapping_mul(2_u64 as u64) as u64).wrapping_add(1_u64 as u64),
        10,
    );
    i_40(
        ((9223372036854775807_u64).wrapping_mul(2_u64 as u64) as u64).wrapping_add(1_u64 as u64),
        36,
    );
    i_41(-5_i32 as i16, 10);
    i_42('a' as libc::c_char, 10);
    libc::puts(c"".as_ptr());
    let mut s: [libc::c_char; 3] = [0 as libc::c_char; 3];
    let mut r: std_to_chars_result = {
        let _first: *mut libc::c_char = s.as_mut_ptr();
        let _last: *mut libc::c_char = s.as_mut_ptr().offset((3) as isize);
        to_chars_2(_first, _last, 1234, 10)
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((r.ec) == (std_errc_value_too_large)) as i32,
        ((r.ptr) == (s.as_mut_ptr().offset((3) as isize))) as i32,
    );
    {
        temporary!(__tmp_5: [ f64 ; 26] = ZeroInitialization::zero_init());
        temporary!(__tmp_4: CxxInitializerList<f64> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<f64> = temporary!(
            __tmp_4 = CxxInitializerList::new(
                temporary!(
                    __tmp_5 = [
                        0_f64,
                        -0_f64,
                        1_f64,
                        0.1_f64,
                        (1_f64) / (3_f64),
                        3.14159_f64,
                        1e+22_f64,
                        1e+21_f64,
                        123456789012345683968_f64,
                        1e+100_f64,
                        1e-05_f64,
                        1e-04_f64,
                        1.234e-05_f64,
                        1234567_f64,
                        1e+05_f64,
                        1e+05_f64,
                        5e-324_f64,
                        2.2250738585072014e-308_f64,
                        1.7976931348623157e+308_f64,
                        5.684341886080802e-14_f64,
                        (f32::INFINITY) as f64,
                        -((f32::INFINITY) as f64),
                        (f32::NAN) as f64,
                        9007199254740992_f64,
                        0.5_f64,
                        1.5e+300_f64,
                    ]
                ) as *const f64,
                26
            )
        );
        let mut __begin1: *const f64 = (*__range1).begin();
        let mut __end1: *const f64 = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut d: f64 = *__begin1;
            f_43(d);
        }
    }
    {
        temporary!(__tmp_7: [ f32 ; 7] = ZeroInitialization::zero_init());
        temporary!(__tmp_6: CxxInitializerList<f32> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<f32> = temporary!(
            __tmp_6 = CxxInitializerList::new(
                temporary!(
                    __tmp_7 = [
                        0.1_f32,
                        16777216_f32,
                        3.4028235e+38_f32,
                        1e-45_f32,
                        0.3_f32,
                        1e+10_f32,
                        7_f32,
                    ]
                ) as *const f32,
                7
            )
        );
        let mut __begin1: *const f32 = (*__range1).begin();
        let mut __end1: *const f32 = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: f32 = *__begin1;
            f_44(x);
        }
    }
    pi_45(c"123abc".as_ptr(), 10);
    pi_45(c"-77".as_ptr(), 10);
    pi_45(c"+5".as_ptr(), 10);
    pi_45(c"".as_ptr(), 10);
    pi_45(c"99999999999".as_ptr(), 10);
    pi_46(c"-1".as_ptr(), 10);
    pi_45(c"ff".as_ptr(), 16);
    pi_45(c"-7F".as_ptr(), 16);
    pi_47(c"-128".as_ptr(), 10);
    pi_47(c"128".as_ptr(), 10);
    pi_48(c"255".as_ptr(), 10);
    pi_49(c"-9223372036854775808".as_ptr(), 10);
    pi_45(c"102".as_ptr(), 2);
    libc::puts(c"".as_ptr());
    pf_50(c"1.5".as_ptr(), std_chars_format_general);
    pf_50(c"1.5e3x".as_ptr(), std_chars_format_general);
    pf_50(c"-2.5e".as_ptr(), std_chars_format_general);
    pf_50(c"abc".as_ptr(), std_chars_format_general);
    pf_50(c".5".as_ptr(), std_chars_format_general);
    pf_50(c"5.".as_ptr(), std_chars_format_general);
    pf_50(c"1e999".as_ptr(), std_chars_format_general);
    pf_50(c"1e-999".as_ptr(), std_chars_format_general);
    pf_50(c"inf".as_ptr(), std_chars_format_general);
    pf_50(c"-infinity".as_ptr(), std_chars_format_general);
    pf_50(c"nan".as_ptr(), std_chars_format_general);
    pf_50(c"1.8p3".as_ptr(), std_chars_format_hex);
    pf_50(c"1.5e3".as_ptr(), std_chars_format_fixed);
    pf_50(c"1.5".as_ptr(), std_chars_format_scientific);
    pf_50(c"0x10".as_ptr(), std_chars_format_general);
    pf_50(c" 1".as_ptr(), std_chars_format_general);
    libc::puts(c"".as_ptr());
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
