extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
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
pub fn operator_eq_0(
    _a0: LvalueRef<Const<std_to_chars_result>>,
    _a1: LvalueRef<Const<std_to_chars_result>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return ({ field!(_a0, ptr).cloned() } == { field!(_a1, ptr).cloned() })
        && ({ field!(_a0, ec).read() } == { field!(_a1, ec).read() });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct std_to_chars_result {
    #[offset(0)]
    #[byte_size(8)]
    pub ptr: Ptr<i8>,
    #[offset(8)]
    #[byte_size(4)]
    pub ec: std_errc,
}
pub fn operator_eq_1(
    _a0: LvalueRef<Const<std_from_chars_result>>,
    _a1: LvalueRef<Const<std_from_chars_result>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return ({ field!(_a0, ptr).cloned() } == { field!(_a1, ptr).cloned() })
        && ({ field!(_a0, ec).read() } == { field!(_a1, ec).read() });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct std_from_chars_result {
    #[offset(0)]
    #[byte_size(8)]
    pub ptr: Ptr<i8>,
    #[offset(8)]
    #[byte_size(4)]
    pub ec: std_errc,
}
pub type std_chars_format = i32;
pub const std_chars_format_scientific: std_chars_format = 1;
pub const std_chars_format_fixed: std_chars_format = 2;
pub const std_chars_format_hex: std_chars_format = 4;
pub const std_chars_format_general: std_chars_format = 3;
pub fn to_chars_2(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: i32,
    mut base: i32,
) -> std_to_chars_result {
    let mut digits: [i8; 33] = [0_i8; 33];
    let mut size: i32 = 0;
    let mut negative: bool = value < 0;
    let mut __do_while = true;
    'loop_: while __do_while || (value != 0) {
        __do_while = false;
        let mut digit: i32 = value % base;
        if digit < 0 {
            digit = -digit;
        }
        digits[(size.postfix_inc()) as usize] = if digit < 10 {
            (('0' as i8) as i32) + digit
        } else {
            ((('a' as i8) as i32) + digit) - 10
        } as i8;
        value = (value / base) as i32;
    }
    if negative {
        digits[(size.postfix_inc()) as usize] = '-' as i8;
    }
    if { ((last).clone() - (first).clone()) as i64 } < { size as i64 } {
        return std_to_chars_result {
            ptr: (last).clone(),
            ec: std_errc_value_too_large,
        };
    }
    'loop_: while size > 0 {
        let __rhs = digits[(*size.prefix_dec()) as usize];
        first.postfix_inc().write(__rhs);
    }
    return std_to_chars_result {
        ptr: (first).clone(),
        ec: <std_errc>::default(),
    };
}
pub fn to_chars_3(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: i64,
    mut base: i32,
) -> std_to_chars_result {
    let mut digits: [i8; 65] = [0_i8; 65];
    let mut size: i32 = 0;
    let mut negative: bool = value < 0_i64;
    let mut __do_while = true;
    'loop_: while __do_while || (value != 0_i64) {
        __do_while = false;
        let mut digit: i32 = (value % (base as i64)) as i32;
        if digit < 0 {
            digit = -digit;
        }
        digits[(size.postfix_inc()) as usize] = if digit < 10 {
            (('0' as i8) as i32) + digit
        } else {
            ((('a' as i8) as i32) + digit) - 10
        } as i8;
        value = (value / (base as i64)) as i64;
    }
    if negative {
        digits[(size.postfix_inc()) as usize] = '-' as i8;
    }
    if { ((last).clone() - (first).clone()) as i64 } < { size as i64 } {
        return std_to_chars_result {
            ptr: (last).clone(),
            ec: std_errc_value_too_large,
        };
    }
    'loop_: while size > 0 {
        let __rhs = digits[(*size.prefix_dec()) as usize];
        first.postfix_inc().write(__rhs);
    }
    return std_to_chars_result {
        ptr: (first).clone(),
        ec: <std_errc>::default(),
    };
}
pub fn to_chars_4(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: u64,
    mut base: i32,
) -> std_to_chars_result {
    let mut digits: [i8; 65] = [0_i8; 65];
    let mut size: i32 = 0;
    let mut negative: bool = value < 0_u64;
    let mut __do_while = true;
    'loop_: while __do_while || (value != 0_u64) {
        __do_while = false;
        let mut digit: i32 = ((value).wrapping_rem(base as u64)) as i32;
        if digit < 0 {
            digit = -digit;
        }
        digits[(size.postfix_inc()) as usize] = if digit < 10 {
            (('0' as i8) as i32) + digit
        } else {
            ((('a' as i8) as i32) + digit) - 10
        } as i8;
        value = (value).wrapping_div(base as u64) as u64;
    }
    if negative {
        digits[(size.postfix_inc()) as usize] = '-' as i8;
    }
    if { ((last).clone() - (first).clone()) as i64 } < { size as i64 } {
        return std_to_chars_result {
            ptr: (last).clone(),
            ec: std_errc_value_too_large,
        };
    }
    'loop_: while size > 0 {
        let __rhs = digits[(*size.prefix_dec()) as usize];
        first.postfix_inc().write(__rhs);
    }
    return std_to_chars_result {
        ptr: (first).clone(),
        ec: <std_errc>::default(),
    };
}
pub fn to_chars_5(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: i16,
    mut base: i32,
) -> std_to_chars_result {
    let mut digits: [i8; 17] = [0_i8; 17];
    let mut size: i32 = 0;
    let mut negative: bool = (value as i32) < 0;
    let mut __do_while = true;
    'loop_: while __do_while || ((value as i32) != 0) {
        __do_while = false;
        let mut digit: i32 = (value as i32) % base;
        if digit < 0 {
            digit = -digit;
        }
        digits[(size.postfix_inc()) as usize] = if digit < 10 {
            (('0' as i8) as i32) + digit
        } else {
            ((('a' as i8) as i32) + digit) - 10
        } as i8;
        value = ((value as i32) / base) as i16;
    }
    if negative {
        digits[(size.postfix_inc()) as usize] = '-' as i8;
    }
    if { ((last).clone() - (first).clone()) as i64 } < { size as i64 } {
        return std_to_chars_result {
            ptr: (last).clone(),
            ec: std_errc_value_too_large,
        };
    }
    'loop_: while size > 0 {
        let __rhs = digits[(*size.prefix_dec()) as usize];
        first.postfix_inc().write(__rhs);
    }
    return std_to_chars_result {
        ptr: (first).clone(),
        ec: <std_errc>::default(),
    };
}
pub fn to_chars_6(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: i8,
    mut base: i32,
) -> std_to_chars_result {
    let mut digits: [i8; 9] = [0_i8; 9];
    let mut size: i32 = 0;
    let mut negative: bool = (value as i32) < 0;
    let mut __do_while = true;
    'loop_: while __do_while || ((value as i32) != 0) {
        __do_while = false;
        let mut digit: i32 = (value as i32) % base;
        if digit < 0 {
            digit = -digit;
        }
        digits[(size.postfix_inc()) as usize] = if digit < 10 {
            (('0' as i8) as i32) + digit
        } else {
            ((('a' as i8) as i32) + digit) - 10
        } as i8;
        value = ((value as i32) / base) as i8;
    }
    if negative {
        digits[(size.postfix_inc()) as usize] = '-' as i8;
    }
    if { ((last).clone() - (first).clone()) as i64 } < { size as i64 } {
        return std_to_chars_result {
            ptr: (last).clone(),
            ec: std_errc_value_too_large,
        };
    }
    'loop_: while size > 0 {
        let __rhs = digits[(*size.prefix_dec()) as usize];
        first.postfix_inc().write(__rhs);
    }
    return std_to_chars_result {
        ptr: (first).clone(),
        ec: <std_errc>::default(),
    };
}
pub fn __charconv_digit_7(mut c: i8, mut base: i32) -> i32 {
    let mut digit: i32 =
        if ((c as i32) >= (('0' as i8) as i32)) && ((c as i32) <= (('9' as i8) as i32)) {
            (c as i32) - (('0' as i8) as i32)
        } else {
            if ((c as i32) >= (('a' as i8) as i32)) && ((c as i32) <= (('z' as i8) as i32)) {
                ((c as i32) - (('a' as i8) as i32)) + 10
            } else {
                if ((c as i32) >= (('A' as i8) as i32)) && ((c as i32) <= (('Z' as i8) as i32)) {
                    ((c as i32) - (('A' as i8) as i32)) + 10
                } else {
                    base
                }
            }
        };
    return if digit < base { digit } else { -1_i32 };
}
pub fn from_chars_8(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    value: LvalueRef<i32>,
    mut base: i32,
) -> std_from_chars_result {
    let value = value.as_pointer();
    let mut p: Ptr<i8> = (first).clone();
    let mut negative: bool = false;
    {
        if ({ (p).clone() } != { (last).clone() }) && (((p.read()) as i32) == (('-' as i8) as i32))
        {
            negative = true;
            p.prefix_inc();
        }
    }
    let mut digits: Ptr<i8> = (p).clone();
    let result: Value<i32> = Rc::new(RefCell::new(0));
    let mut overflow: bool = false;
    'loop_: while { (p).clone() } != { (last).clone() } {
        'for_body: {
            let mut digit: i32 = { __charconv_digit_7(p.read(), base) };
            if digit < 0 {
                break 'loop_;
            }
            if !(overflow) {
                overflow = ::libcc2rs::mul_overflow(
                    { *result.borrow() },
                    base as i32,
                    result.as_pointer(),
                );
            }
            if !(overflow) {
                overflow = if negative {
                    ::libcc2rs::sub_overflow(
                        { *result.borrow() },
                        digit as i32,
                        result.as_pointer(),
                    )
                } else {
                    ::libcc2rs::add_overflow(
                        { *result.borrow() },
                        digit as i32,
                        result.as_pointer(),
                    )
                };
            }
        }
        p.prefix_inc();
    }
    if { (p).clone() } == { (digits).clone() } {
        return std_from_chars_result {
            ptr: (first).clone(),
            ec: std_errc_invalid_argument,
        };
    }
    if overflow {
        return std_from_chars_result {
            ptr: (p).clone(),
            ec: std_errc_result_out_of_range,
        };
    }
    value.write({ *result.borrow() });
    return std_from_chars_result {
        ptr: (p).clone(),
        ec: <std_errc>::default(),
    };
}
pub fn from_chars_9(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    value: LvalueRef<u32>,
    mut base: i32,
) -> std_from_chars_result {
    let value = value.as_pointer();
    let mut p: Ptr<i8> = (first).clone();
    let mut negative: bool = false;
    {}
    let mut digits: Ptr<i8> = (p).clone();
    let result: Value<u32> = Rc::new(RefCell::new(0_u32));
    let mut overflow: bool = false;
    'loop_: while { (p).clone() } != { (last).clone() } {
        'for_body: {
            let mut digit: i32 = { __charconv_digit_7(p.read(), base) };
            if digit < 0 {
                break 'loop_;
            }
            if !(overflow) {
                overflow = ::libcc2rs::mul_overflow(
                    { *result.borrow() },
                    base as u32,
                    result.as_pointer(),
                );
            }
            if !(overflow) {
                overflow = if negative {
                    ::libcc2rs::sub_overflow(
                        { *result.borrow() },
                        digit as u32,
                        result.as_pointer(),
                    )
                } else {
                    ::libcc2rs::add_overflow(
                        { *result.borrow() },
                        digit as u32,
                        result.as_pointer(),
                    )
                };
            }
        }
        p.prefix_inc();
    }
    if { (p).clone() } == { (digits).clone() } {
        return std_from_chars_result {
            ptr: (first).clone(),
            ec: std_errc_invalid_argument,
        };
    }
    if overflow {
        return std_from_chars_result {
            ptr: (p).clone(),
            ec: std_errc_result_out_of_range,
        };
    }
    value.write({ *result.borrow() });
    return std_from_chars_result {
        ptr: (p).clone(),
        ec: <std_errc>::default(),
    };
}
pub fn from_chars_10(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    value: LvalueRef<i8>,
    mut base: i32,
) -> std_from_chars_result {
    let value = value.as_pointer();
    let mut p: Ptr<i8> = (first).clone();
    let mut negative: bool = false;
    {
        if ({ (p).clone() } != { (last).clone() }) && (((p.read()) as i32) == (('-' as i8) as i32))
        {
            negative = true;
            p.prefix_inc();
        }
    }
    let mut digits: Ptr<i8> = (p).clone();
    let result: Value<i8> = Rc::new(RefCell::new(0_i8));
    let mut overflow: bool = false;
    'loop_: while { (p).clone() } != { (last).clone() } {
        'for_body: {
            let mut digit: i32 = { __charconv_digit_7(p.read(), base) };
            if digit < 0 {
                break 'loop_;
            }
            if !(overflow) {
                overflow =
                    ::libcc2rs::mul_overflow({ *result.borrow() }, base as i8, result.as_pointer());
            }
            if !(overflow) {
                overflow = if negative {
                    ::libcc2rs::sub_overflow({ *result.borrow() }, digit as i8, result.as_pointer())
                } else {
                    ::libcc2rs::add_overflow({ *result.borrow() }, digit as i8, result.as_pointer())
                };
            }
        }
        p.prefix_inc();
    }
    if { (p).clone() } == { (digits).clone() } {
        return std_from_chars_result {
            ptr: (first).clone(),
            ec: std_errc_invalid_argument,
        };
    }
    if overflow {
        return std_from_chars_result {
            ptr: (p).clone(),
            ec: std_errc_result_out_of_range,
        };
    }
    value.write({ *result.borrow() });
    return std_from_chars_result {
        ptr: (p).clone(),
        ec: <std_errc>::default(),
    };
}
pub fn from_chars_11(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    value: LvalueRef<u8>,
    mut base: i32,
) -> std_from_chars_result {
    let value = value.as_pointer();
    let mut p: Ptr<i8> = (first).clone();
    let mut negative: bool = false;
    {}
    let mut digits: Ptr<i8> = (p).clone();
    let result: Value<u8> = Rc::new(RefCell::new(0_u8));
    let mut overflow: bool = false;
    'loop_: while { (p).clone() } != { (last).clone() } {
        'for_body: {
            let mut digit: i32 = { __charconv_digit_7(p.read(), base) };
            if digit < 0 {
                break 'loop_;
            }
            if !(overflow) {
                overflow =
                    ::libcc2rs::mul_overflow({ *result.borrow() }, base as u8, result.as_pointer());
            }
            if !(overflow) {
                overflow = if negative {
                    ::libcc2rs::sub_overflow({ *result.borrow() }, digit as u8, result.as_pointer())
                } else {
                    ::libcc2rs::add_overflow({ *result.borrow() }, digit as u8, result.as_pointer())
                };
            }
        }
        p.prefix_inc();
    }
    if { (p).clone() } == { (digits).clone() } {
        return std_from_chars_result {
            ptr: (first).clone(),
            ec: std_errc_invalid_argument,
        };
    }
    if overflow {
        return std_from_chars_result {
            ptr: (p).clone(),
            ec: std_errc_result_out_of_range,
        };
    }
    value.write({ *result.borrow() });
    return std_from_chars_result {
        ptr: (p).clone(),
        ec: <std_errc>::default(),
    };
}
pub fn from_chars_12(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    value: LvalueRef<i64>,
    mut base: i32,
) -> std_from_chars_result {
    let value = value.as_pointer();
    let mut p: Ptr<i8> = (first).clone();
    let mut negative: bool = false;
    {
        if ({ (p).clone() } != { (last).clone() }) && (((p.read()) as i32) == (('-' as i8) as i32))
        {
            negative = true;
            p.prefix_inc();
        }
    }
    let mut digits: Ptr<i8> = (p).clone();
    let result: Value<i64> = Rc::new(RefCell::new(0_i64));
    let mut overflow: bool = false;
    'loop_: while { (p).clone() } != { (last).clone() } {
        'for_body: {
            let mut digit: i32 = { __charconv_digit_7(p.read(), base) };
            if digit < 0 {
                break 'loop_;
            }
            if !(overflow) {
                overflow = ::libcc2rs::mul_overflow(
                    { *result.borrow() },
                    base as i64,
                    result.as_pointer(),
                );
            }
            if !(overflow) {
                overflow = if negative {
                    ::libcc2rs::sub_overflow(
                        { *result.borrow() },
                        digit as i64,
                        result.as_pointer(),
                    )
                } else {
                    ::libcc2rs::add_overflow(
                        { *result.borrow() },
                        digit as i64,
                        result.as_pointer(),
                    )
                };
            }
        }
        p.prefix_inc();
    }
    if { (p).clone() } == { (digits).clone() } {
        return std_from_chars_result {
            ptr: (first).clone(),
            ec: std_errc_invalid_argument,
        };
    }
    if overflow {
        return std_from_chars_result {
            ptr: (p).clone(),
            ec: std_errc_result_out_of_range,
        };
    }
    value.write({ *result.borrow() });
    return std_from_chars_result {
        ptr: (p).clone(),
        ec: <std_errc>::default(),
    };
}
pub fn __charconv_parse_13(mut s: Ptr<i8>, mut end: Ptr<Ptr<i8>>, mut _a2: f32) -> f32 {
    return libcc2rs::c_strtof((s).clone(), (end).clone());
}
pub fn __charconv_parse_14(mut s: Ptr<i8>, mut end: Ptr<Ptr<i8>>, mut _a2: f64) -> f64 {
    return libcc2rs::c_strtod((s).clone(), (end).clone());
}
pub fn __charconv_print_15(
    mut s: Ptr<i8>,
    mut n: usize,
    mut format: i8,
    mut precision: i32,
    mut value: f64,
) -> i32 {
    let spec: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        '%' as i8, '.' as i8, '*' as i8, format, '\0' as i8,
    ])));
    return {
        let __b = (spec.decay()).with_c_bytes(|__fmt| {
            libcc2rs::format_c(
                __fmt,
                &Box::<[VaArg]>::from([(precision).into(), (value).into()]),
            )
        });
        if (n) > 0 {
            let __n = ::std::cmp::min(__b.len(), (n) - 1);
            (s).write_c_bytes(&__b[..__n]);
            elem!(s, __n).write(0);
        }
        __b.len() as i32
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(48)]
pub struct std___charconv_decimal {
    #[offset(0)]
    #[byte_size(40)]
    #[array_len(40)]
    pub digits: Box<[i8]>,
    #[offset(40)]
    pub size: i32,
    #[offset(44)]
    pub exponent: i32,
}
pub fn __charconv_next_16(mut text: Ptr<i8>) -> bool {
    let mut p: Ptr<i8> = (text).clone();
    'loop_: while ((p.read()) as i32) != (('e' as i8) as i32) {
        p.prefix_inc();
    }
    'loop_: while { (p).clone() } != { (text).clone() } {
        p.prefix_dec();
        if ((p.read()) as i32) == (('.' as i8) as i32) {
            continue 'loop_;
        }
        if ((p.read()) as i32) != (('9' as i8) as i32) {
            p.with_mut(|__v| {
                __v.prefix_inc();
            });
            return true;
        }
        p.write('0' as i8);
    }
    return false;
}
pub fn __charconv_shortest_17(mut value: f32) -> std___charconv_decimal {
    let mut result: std___charconv_decimal = <std___charconv_decimal>::default();
    let text: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let exponent: Value<i32> = Rc::new(RefCell::new(0));
    let mut power: bool = {
        let (__result, __out) = libcc2rs::math::frexpf(value);
        (exponent.as_pointer()).write(__out);
        __result
    } == (0.5_f64 as f32);
    {
        let mut precision: i32 = 0;
        'loop_: while true {
            'for_body: {
                {
                    __charconv_print_15(
                        text.decay(),
                        ::std::mem::size_of::<[i8; 64]>(),
                        'e' as i8,
                        precision,
                        value as f64,
                    )
                };
                if (precision >= 36)
                    || (({ __charconv_parse_13(text.decay(), Ptr::<Ptr<i8>>::null(), 0_f32) })
                        == value)
                {
                    break 'loop_;
                }
                if (power)
                    && ({ __charconv_next_16(text.decay()) })
                    && (({ __charconv_parse_13(text.decay(), Ptr::<Ptr<i8>>::null(), 0_f32) })
                        == value)
                {
                    break 'loop_;
                }
            }
            precision.prefix_inc();
        }
    }
    let mut p: Ptr<i8> = text.decay();
    'loop_: while ((p.read()) as i32) != (('e' as i8) as i32) {
        'for_body: {
            if (((p.read()) as i32) >= (('0' as i8) as i32))
                && (((p.read()) as i32) <= (('9' as i8) as i32))
            {
                result.digits[(result.size.postfix_inc()) as usize] = p.read();
            }
        }
        p.prefix_inc();
    }
    result.exponent = libcc2rs::c_strtol(p.offset((1) as isize), Ptr::null(), 10) as i32 + 1;
    'loop_: while (result.size > 1)
        && ((result.digits[(result.size - 1) as usize] as i32) == (('0' as i8) as i32))
    {
        result.size.prefix_dec();
    }
    return result;
}
pub fn __charconv_shortest_18(mut value: f64) -> std___charconv_decimal {
    let mut result: std___charconv_decimal = <std___charconv_decimal>::default();
    let text: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let exponent: Value<i32> = Rc::new(RefCell::new(0));
    let mut power: bool = {
        let (__result, __out) = libcc2rs::math::frexp(value);
        (exponent.as_pointer()).write(__out);
        __result
    } == 0.5_f64;
    {
        let mut precision: i32 = 0;
        'loop_: while true {
            'for_body: {
                {
                    __charconv_print_15(
                        text.decay(),
                        ::std::mem::size_of::<[i8; 64]>(),
                        'e' as i8,
                        precision,
                        value as f64,
                    )
                };
                if (precision >= 36)
                    || (({ __charconv_parse_14(text.decay(), Ptr::<Ptr<i8>>::null(), 0_f64) })
                        == value)
                {
                    break 'loop_;
                }
                if (power)
                    && ({ __charconv_next_16(text.decay()) })
                    && (({ __charconv_parse_14(text.decay(), Ptr::<Ptr<i8>>::null(), 0_f64) })
                        == value)
                {
                    break 'loop_;
                }
            }
            precision.prefix_inc();
        }
    }
    let mut p: Ptr<i8> = text.decay();
    'loop_: while ((p.read()) as i32) != (('e' as i8) as i32) {
        'for_body: {
            if (((p.read()) as i32) >= (('0' as i8) as i32))
                && (((p.read()) as i32) <= (('9' as i8) as i32))
            {
                result.digits[(result.size.postfix_inc()) as usize] = p.read();
            }
        }
        p.prefix_inc();
    }
    result.exponent = libcc2rs::c_strtol(p.offset((1) as isize), Ptr::null(), 10) as i32 + 1;
    'loop_: while (result.size > 1)
        && ((result.digits[(result.size - 1) as usize] as i32) == (('0' as i8) as i32))
    {
        result.size.prefix_dec();
    }
    return result;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct std___charconv_output {
    #[offset(0)]
    #[byte_size(8)]
    pub first: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub last: Ptr<i8>,
    #[offset(16)]
    pub failed: bool,
}
impl std___charconv_output {
    pub fn put_1(this: LvalueRef<Self>, mut c: i8) {
        let this = this.as_pointer();
        if { field!(this, first).cloned() } == { field!(this, last).cloned() } {
            field!(this, failed).write(true);
        } else {
            let __rhs = c;
            field!(this, first)
                .with_mut(|__v| __v.postfix_inc())
                .write(__rhs);
        }
    }
    pub fn put_2(this: LvalueRef<Self>, mut s: Ptr<i8>) {
        let this = this.as_pointer();
        'loop_: while ((s.read()) as i32) != (('\0' as i8) as i32) {
            'for_body: {
                {
                    std___charconv_output::put_1(LvalueRef::bind(this.clone()), s.read())
                };
            }
            s.prefix_inc();
        }
    }
    pub fn result(this: LvalueRef<Const<Self>>) -> std_to_chars_result {
        let this = this.const_cast();
        return std_to_chars_result {
            ptr: if field!(this, failed).read() {
                field!(this, last).cloned()
            } else {
                field!(this, first).cloned()
            },
            ec: if field!(this, failed).read() {
                std_errc_value_too_large
            } else {
                <std_errc>::default()
            },
        };
    }
}
pub fn __charconv_put_special_19(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f32>,
) -> bool {
    let out = out.as_pointer();
    let value = value.as_pointer();
    if (value.read()).is_sign_negative() {
        {
            std___charconv_output::put_1(LvalueRef::bind((out).clone()), '-' as i8)
        };
        value.write(-(value.read()));
    }
    if (value.read()).is_nan() {
        {
            std___charconv_output::put_2(
                LvalueRef::bind((out).clone()),
                Ptr::<i8>::from_string_literal(b"nan"),
            )
        };
        return true;
    }
    if (value.read()).is_infinite() {
        {
            std___charconv_output::put_2(
                LvalueRef::bind((out).clone()),
                Ptr::<i8>::from_string_literal(b"inf"),
            )
        };
        return true;
    }
    return false;
}
pub fn __charconv_put_special_20(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f64>,
) -> bool {
    let out = out.as_pointer();
    let value = value.as_pointer();
    if (value.read()).is_sign_negative() {
        {
            std___charconv_output::put_1(LvalueRef::bind((out).clone()), '-' as i8)
        };
        value.write(-(value.read()));
    }
    if (value.read()).is_nan() {
        {
            std___charconv_output::put_2(
                LvalueRef::bind((out).clone()),
                Ptr::<i8>::from_string_literal(b"nan"),
            )
        };
        return true;
    }
    if (value.read()).is_infinite() {
        {
            std___charconv_output::put_2(
                LvalueRef::bind((out).clone()),
                Ptr::<i8>::from_string_literal(b"inf"),
            )
        };
        return true;
    }
    return false;
}
pub fn __charconv_put_exponent_21(
    out: LvalueRef<std___charconv_output>,
    mut letter: i8,
    mut exponent: i32,
    mut min_digits: i32,
) {
    let out = out.as_pointer();
    {
        std___charconv_output::put_1(LvalueRef::bind((out).clone()), letter)
    };
    {
        std___charconv_output::put_1(
            LvalueRef::bind((out).clone()),
            if exponent < 0 { '-' as i8 } else { '+' as i8 },
        )
    };
    let digits: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..8).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut end: Ptr<i8> = {
        ({
            to_chars_2(
                digits.decay(),
                digits
                    .decay()
                    .offset((::std::mem::size_of::<[i8; 8]>()) as isize),
                if exponent < 0 { -exponent } else { exponent },
                10,
            )
        })
        .ptr
        .clone()
    };
    if { ((end).clone() - digits.decay()) as i64 } < { min_digits as i64 } {
        {
            std___charconv_output::put_1(LvalueRef::bind((out).clone()), '0' as i8)
        };
    }
    {
        let mut p: Ptr<i8> = digits.decay();
        'loop_: while { (p).clone() } != { (end).clone() } {
            'for_body: {
                {
                    std___charconv_output::put_1(LvalueRef::bind((out).clone()), p.read())
                };
            }
            p.prefix_inc();
        }
    }
}
pub fn __charconv_put_hex_22(
    out: LvalueRef<std___charconv_output>,
    mut value: f32,
    mut precision: i32,
) {
    let out = out.as_pointer();
    let mut scale: i32 = 0;
    if (precision < 0) && (value != 0_f32) && (value < f32::MIN_POSITIVE) {
        scale = 200;
        value = libcc2rs::math::scalbnf(value, scale);
    }
    let text: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut format: Ptr<i8> = if false {
        Ptr::<i8>::from_string_literal(b"%La")
    } else {
        Ptr::<i8>::from_string_literal(b"%a")
    };
    let mut p: Ptr<i8> = text.decay();
    let mut exponent: i32 = 0;
    if precision > 40 {
        precision = 40;
    }
    if precision < 0 {
        {
            let mut __tmp_0 = { text.decay() };
            let __b = (format).with_c_bytes(|__fmt| {
                libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(value as f64).into()]))
            });
            if (::std::mem::size_of::<[i8; 64]>()) > 0 {
                let __n = ::std::cmp::min(__b.len(), (::std::mem::size_of::<[i8; 64]>()) - 1);
                (__tmp_0).write_c_bytes(&__b[..__n]);
                elem!(__tmp_0, __n).write(0);
            }
            __b.len() as i32
        };
    } else {
        {
            __charconv_print_15(
                text.decay(),
                ::std::mem::size_of::<[i8; 64]>(),
                'a' as i8,
                precision,
                value as f64,
            )
        };
    }
    if (true) && (precision >= 0) && (value != 0_f32) && (value < f32::MIN_POSITIVE) {
        let mut bits: u32 = (libcc2rs::math::scalbnf(value, 126 + 24)) as u32;
        if precision < 6 {
            let mut unit: u32 = 1_u32 << (4 * (6 - precision));
            let mut rest: u32 = (bits).wrapping_rem(unit);
            bits = { (bits).wrapping_sub(rest) };
            if (rest > (unit).wrapping_div(2_u32))
                || ((rest == (unit).wrapping_div(2_u32))
                    && (((bits).wrapping_div(unit)).wrapping_rem(2_u32) == 1_u32))
            {
                bits = { (bits).wrapping_add(unit) };
            }
        }
        ({
            std___charconv_output::put_1(
                LvalueRef::bind((out).clone()),
                ((('0' as i8) as u32).wrapping_add(bits >> 24)) as i8,
            )
        });
        if precision > 0 {
            {
                std___charconv_output::put_1(LvalueRef::bind((out).clone()), '.' as i8)
            };
        }
        {
            let mut i: i32 = 0;
            'loop_: while i < precision {
                'for_body: {
                    bits = (bits & 16777215_u32) << 4;
                    {
                        std___charconv_output::put_1(
                            LvalueRef::bind((out).clone()),
                            b"0123456789abcdef"[(bits >> 24) as usize] as i8,
                        )
                    };
                }
                i.prefix_inc();
            }
        }
        ({ __charconv_put_exponent_21(LvalueRef::bind((out).clone()), 'p' as i8, -126_i32, 1) });
        return;
    }
    p += 2;
    'loop_: while ((p.read()) as i32) != (('p' as i8) as i32) {
        'for_body: {
            {
                std___charconv_output::put_1(LvalueRef::bind((out).clone()), p.read())
            };
        }
        p.prefix_inc();
    }
    exponent = { libcc2rs::c_strtol(p.offset((1) as isize), Ptr::null(), 10) as i32 } - { scale };
    {
        __charconv_put_exponent_21(LvalueRef::bind((out).clone()), 'p' as i8, exponent, 1)
    };
}
pub fn __charconv_put_hex_23(
    out: LvalueRef<std___charconv_output>,
    mut value: f64,
    mut precision: i32,
) {
    let out = out.as_pointer();
    let mut scale: i32 = 0;
    if (precision < 0) && (value != 0_f64) && (value < f64::MIN_POSITIVE) {
        scale = 200;
        value = libcc2rs::math::scalbn(value, scale);
    }
    let text: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut format: Ptr<i8> = if false {
        Ptr::<i8>::from_string_literal(b"%La")
    } else {
        Ptr::<i8>::from_string_literal(b"%a")
    };
    let mut p: Ptr<i8> = text.decay();
    let mut exponent: i32 = 0;
    if precision > 40 {
        precision = 40;
    }
    if precision < 0 {
        {
            let mut __tmp_1 = { text.decay() };
            let __b = (format).with_c_bytes(|__fmt| {
                libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(value as f64).into()]))
            });
            if (::std::mem::size_of::<[i8; 64]>()) > 0 {
                let __n = ::std::cmp::min(__b.len(), (::std::mem::size_of::<[i8; 64]>()) - 1);
                (__tmp_1).write_c_bytes(&__b[..__n]);
                elem!(__tmp_1, __n).write(0);
            }
            __b.len() as i32
        };
    } else {
        {
            __charconv_print_15(
                text.decay(),
                ::std::mem::size_of::<[i8; 64]>(),
                'a' as i8,
                precision,
                value as f64,
            )
        };
    }
    {}
    p += 2;
    'loop_: while ((p.read()) as i32) != (('p' as i8) as i32) {
        'for_body: {
            {
                std___charconv_output::put_1(LvalueRef::bind((out).clone()), p.read())
            };
        }
        p.prefix_inc();
    }
    exponent = { libcc2rs::c_strtol(p.offset((1) as isize), Ptr::null(), 10) as i32 } - { scale };
    {
        __charconv_put_exponent_21(LvalueRef::bind((out).clone()), 'p' as i8, exponent, 1)
    };
}
pub fn __charconv_to_chars_24(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    value: f32,
    mut format: std_chars_format,
    mut plain: bool,
) -> std_to_chars_result {
    let value: Value<f32> = Rc::new(RefCell::new(value));
    let out: Value<std___charconv_output> = Rc::new(RefCell::new(std___charconv_output {
        first: (first).clone(),
        last: (last).clone(),
        failed: false,
    }));
    if {
        __charconv_put_special_19(
            LvalueRef::bind(out.as_pointer()),
            LvalueRef::bind(value.as_pointer()),
        )
    } {
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    if format == std_chars_format_hex {
        {
            __charconv_put_hex_22(
                LvalueRef::bind(out.as_pointer()),
                { *value.borrow() },
                -1_i32,
            )
        };
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    let mut decimal: std___charconv_decimal = { __charconv_shortest_17({ *value.borrow() }) };
    let mut exponent: i32 = if (*value.borrow()) == 0_f32 {
        0
    } else {
        decimal.exponent - 1
    };
    let mut scientific: bool = format == std_chars_format_scientific;
    if (plain) || (format == <std_chars_format>::default()) {
        let mut point: i32 = (decimal.size > 1) as i32;
        let mut with_exponent: i32 = (decimal.size + point)
            + (if (exponent >= 100) || (exponent <= -100_i32) {
                5
            } else {
                4
            });
        let mut without: i32 = if exponent < 0 {
            (decimal.size + 1) - exponent
        } else {
            if (exponent + 1) >= decimal.size {
                exponent + 1
            } else {
                decimal.size + 1
            }
        };
        scientific = with_exponent < without;
    } else if format == std_chars_format_general {
        scientific = (exponent < -4_i32) || (exponent >= 6);
    }
    if scientific {
        {
            std___charconv_output::put_1(
                LvalueRef::bind(out.as_pointer()),
                decimal.digits[(0) as usize],
            )
        };
        if decimal.size > 1 {
            {
                std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), '.' as i8)
            };
            {
                let mut i: i32 = 1;
                'loop_: while i < decimal.size {
                    'for_body: {
                        {
                            std___charconv_output::put_1(
                                LvalueRef::bind(out.as_pointer()),
                                decimal.digits[(i) as usize],
                            )
                        };
                    }
                    i.prefix_inc();
                }
            }
        }
        ({ __charconv_put_exponent_21(LvalueRef::bind(out.as_pointer()), 'e' as i8, exponent, 2) });
    } else if exponent < 0 {
        {
            std___charconv_output::put_2(
                LvalueRef::bind(out.as_pointer()),
                Ptr::<i8>::from_string_literal(b"0."),
            )
        };
        {
            let mut i: i32 = -1_i32;
            'loop_: while i > exponent {
                'for_body: {
                    {
                        std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), '0' as i8)
                    };
                }
                i.prefix_dec();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while i < decimal.size {
                'for_body: {
                    {
                        std___charconv_output::put_1(
                            LvalueRef::bind(out.as_pointer()),
                            decimal.digits[(i) as usize],
                        )
                    };
                }
                i.prefix_inc();
            }
        }
    } else if (exponent + 1) > decimal.size {
        let mut size: i32 = {
            __charconv_print_15(Ptr::<i8>::null(), 0_usize, 'f' as i8, 0, {
                (*value.borrow()) as f64
            })
        };
        let mut text: Ptr<i8> = Ptr::alloc_array(
            (0..((size + 1) as usize))
                .map(|_| 0_i8)
                .collect::<Box<[i8]>>(),
        );
        {
            __charconv_print_15((text).clone(), (size + 1) as usize, 'f' as i8, 0, {
                (*value.borrow()) as f64
            })
        };
        {
            std___charconv_output::put_2(LvalueRef::bind(out.as_pointer()), (text).clone())
        };
        text.delete();
    } else {
        {
            let mut i: i32 = 0;
            'loop_: while i < decimal.size {
                'for_body: {
                    if i == (exponent + 1) {
                        {
                            std___charconv_output::put_1(
                                LvalueRef::bind(out.as_pointer()),
                                '.' as i8,
                            )
                        };
                    }
                    ({
                        std___charconv_output::put_1(
                            LvalueRef::bind(out.as_pointer()),
                            decimal.digits[(i) as usize],
                        )
                    });
                }
                i.prefix_inc();
            }
        }
    }
    return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
}
pub fn __charconv_to_chars_25(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    value: f64,
    mut format: std_chars_format,
    mut plain: bool,
) -> std_to_chars_result {
    let value: Value<f64> = Rc::new(RefCell::new(value));
    let out: Value<std___charconv_output> = Rc::new(RefCell::new(std___charconv_output {
        first: (first).clone(),
        last: (last).clone(),
        failed: false,
    }));
    if {
        __charconv_put_special_20(
            LvalueRef::bind(out.as_pointer()),
            LvalueRef::bind(value.as_pointer()),
        )
    } {
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    if format == std_chars_format_hex {
        {
            __charconv_put_hex_23(
                LvalueRef::bind(out.as_pointer()),
                { *value.borrow() },
                -1_i32,
            )
        };
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    let mut decimal: std___charconv_decimal = { __charconv_shortest_18({ *value.borrow() }) };
    let mut exponent: i32 = if (*value.borrow()) == 0_f64 {
        0
    } else {
        decimal.exponent - 1
    };
    let mut scientific: bool = format == std_chars_format_scientific;
    if (plain) || (format == <std_chars_format>::default()) {
        let mut point: i32 = (decimal.size > 1) as i32;
        let mut with_exponent: i32 = (decimal.size + point)
            + (if (exponent >= 100) || (exponent <= -100_i32) {
                5
            } else {
                4
            });
        let mut without: i32 = if exponent < 0 {
            (decimal.size + 1) - exponent
        } else {
            if (exponent + 1) >= decimal.size {
                exponent + 1
            } else {
                decimal.size + 1
            }
        };
        scientific = with_exponent < without;
    } else if format == std_chars_format_general {
        scientific = (exponent < -4_i32) || (exponent >= 6);
    }
    if scientific {
        {
            std___charconv_output::put_1(
                LvalueRef::bind(out.as_pointer()),
                decimal.digits[(0) as usize],
            )
        };
        if decimal.size > 1 {
            {
                std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), '.' as i8)
            };
            {
                let mut i: i32 = 1;
                'loop_: while i < decimal.size {
                    'for_body: {
                        {
                            std___charconv_output::put_1(
                                LvalueRef::bind(out.as_pointer()),
                                decimal.digits[(i) as usize],
                            )
                        };
                    }
                    i.prefix_inc();
                }
            }
        }
        ({ __charconv_put_exponent_21(LvalueRef::bind(out.as_pointer()), 'e' as i8, exponent, 2) });
    } else if exponent < 0 {
        {
            std___charconv_output::put_2(
                LvalueRef::bind(out.as_pointer()),
                Ptr::<i8>::from_string_literal(b"0."),
            )
        };
        {
            let mut i: i32 = -1_i32;
            'loop_: while i > exponent {
                'for_body: {
                    {
                        std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), '0' as i8)
                    };
                }
                i.prefix_dec();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while i < decimal.size {
                'for_body: {
                    {
                        std___charconv_output::put_1(
                            LvalueRef::bind(out.as_pointer()),
                            decimal.digits[(i) as usize],
                        )
                    };
                }
                i.prefix_inc();
            }
        }
    } else if (exponent + 1) > decimal.size {
        let mut size: i32 = {
            __charconv_print_15(Ptr::<i8>::null(), 0_usize, 'f' as i8, 0, {
                (*value.borrow()) as f64
            })
        };
        let mut text: Ptr<i8> = Ptr::alloc_array(
            (0..((size + 1) as usize))
                .map(|_| 0_i8)
                .collect::<Box<[i8]>>(),
        );
        {
            __charconv_print_15((text).clone(), (size + 1) as usize, 'f' as i8, 0, {
                (*value.borrow()) as f64
            })
        };
        {
            std___charconv_output::put_2(LvalueRef::bind(out.as_pointer()), (text).clone())
        };
        text.delete();
    } else {
        {
            let mut i: i32 = 0;
            'loop_: while i < decimal.size {
                'for_body: {
                    if i == (exponent + 1) {
                        {
                            std___charconv_output::put_1(
                                LvalueRef::bind(out.as_pointer()),
                                '.' as i8,
                            )
                        };
                    }
                    ({
                        std___charconv_output::put_1(
                            LvalueRef::bind(out.as_pointer()),
                            decimal.digits[(i) as usize],
                        )
                    });
                }
                i.prefix_inc();
            }
        }
    }
    return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
}
pub fn __charconv_to_chars_26(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    value: f32,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    let value: Value<f32> = Rc::new(RefCell::new(value));
    let out: Value<std___charconv_output> = Rc::new(RefCell::new(std___charconv_output {
        first: (first).clone(),
        last: (last).clone(),
        failed: false,
    }));
    if {
        __charconv_put_special_19(
            LvalueRef::bind(out.as_pointer()),
            LvalueRef::bind(value.as_pointer()),
        )
    } {
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    if format == std_chars_format_hex {
        {
            __charconv_put_hex_22(
                LvalueRef::bind(out.as_pointer()),
                { *value.borrow() },
                precision,
            )
        };
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    if precision < 0 {
        precision = 6;
    };
    let mut letter: i8 = if format == std_chars_format_scientific {
        'e' as i8
    } else {
        if format == std_chars_format_fixed {
            'f' as i8
        } else {
            'g' as i8
        }
    };
    let mut zeros: i32 = 0;
    if precision > 1100 {
        zeros = if (letter as i32) == (('g' as i8) as i32) {
            0
        } else {
            precision - 1100
        };
        precision = 1100;
    }
    let mut size: i32 = {
        __charconv_print_15(Ptr::<i8>::null(), 0_usize, letter, precision, {
            (*value.borrow()) as f64
        })
    };
    let mut text: Ptr<i8> = Ptr::alloc_array(
        (0..((size + 1) as usize))
            .map(|_| 0_i8)
            .collect::<Box<[i8]>>(),
    );
    {
        __charconv_print_15((text).clone(), (size + 1) as usize, letter, precision, {
            (*value.borrow()) as f64
        })
    };
    let mut p: Ptr<i8> = (text).clone();
    'loop_: while (((p.read()) as i32) != (('\0' as i8) as i32))
        && ((zeros == 0) || (((p.read()) as i32) != (('e' as i8) as i32)))
    {
        'for_body: {
            {
                std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), p.read())
            };
        }
        p.prefix_inc();
    }
    'loop_: while (zeros > 0) && (!({ (*out.borrow()).failed })) {
        'for_body: {
            {
                std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), '0' as i8)
            };
        }
        zeros.prefix_dec();
    }
    ({ std___charconv_output::put_2(LvalueRef::bind(out.as_pointer()), (p).clone()) });
    text.delete();
    return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
}
pub fn __charconv_to_chars_27(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    let value: Value<f64> = Rc::new(RefCell::new(value));
    let out: Value<std___charconv_output> = Rc::new(RefCell::new(std___charconv_output {
        first: (first).clone(),
        last: (last).clone(),
        failed: false,
    }));
    if {
        __charconv_put_special_20(
            LvalueRef::bind(out.as_pointer()),
            LvalueRef::bind(value.as_pointer()),
        )
    } {
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    if format == std_chars_format_hex {
        {
            __charconv_put_hex_23(
                LvalueRef::bind(out.as_pointer()),
                { *value.borrow() },
                precision,
            )
        };
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    if precision < 0 {
        precision = 6;
    };
    let mut letter: i8 = if format == std_chars_format_scientific {
        'e' as i8
    } else {
        if format == std_chars_format_fixed {
            'f' as i8
        } else {
            'g' as i8
        }
    };
    let mut zeros: i32 = 0;
    if precision > 1100 {
        zeros = if (letter as i32) == (('g' as i8) as i32) {
            0
        } else {
            precision - 1100
        };
        precision = 1100;
    }
    let mut size: i32 = {
        __charconv_print_15(Ptr::<i8>::null(), 0_usize, letter, precision, {
            (*value.borrow()) as f64
        })
    };
    let mut text: Ptr<i8> = Ptr::alloc_array(
        (0..((size + 1) as usize))
            .map(|_| 0_i8)
            .collect::<Box<[i8]>>(),
    );
    {
        __charconv_print_15((text).clone(), (size + 1) as usize, letter, precision, {
            (*value.borrow()) as f64
        })
    };
    let mut p: Ptr<i8> = (text).clone();
    'loop_: while (((p.read()) as i32) != (('\0' as i8) as i32))
        && ((zeros == 0) || (((p.read()) as i32) != (('e' as i8) as i32)))
    {
        'for_body: {
            {
                std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), p.read())
            };
        }
        p.prefix_inc();
    }
    'loop_: while (zeros > 0) && (!({ (*out.borrow()).failed })) {
        'for_body: {
            {
                std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), '0' as i8)
            };
        }
        zeros.prefix_dec();
    }
    ({ std___charconv_output::put_2(LvalueRef::bind(out.as_pointer()), (p).clone()) });
    text.delete();
    return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
}
pub fn to_chars_28(mut first: Ptr<i8>, mut last: Ptr<i8>, mut value: f32) -> std_to_chars_result {
    return { __charconv_to_chars_24(first, last, value, <std_chars_format>::default(), true) };
}
pub fn to_chars_29(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: f32,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return { __charconv_to_chars_24(first, last, value, format, false) };
}
pub fn to_chars_30(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: f32,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return { __charconv_to_chars_26(first, last, value, format, precision) };
}
pub fn to_chars_31(mut first: Ptr<i8>, mut last: Ptr<i8>, mut value: f64) -> std_to_chars_result {
    return { __charconv_to_chars_25(first, last, value, <std_chars_format>::default(), true) };
}
pub fn to_chars_32(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: f64,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return { __charconv_to_chars_25(first, last, value, format, false) };
}
pub fn to_chars_33(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return { __charconv_to_chars_27(first, last, value, format, precision) };
}
pub fn __charconv_skip_34(mut first: Ptr<i8>, mut last: Ptr<i8>, mut word: Ptr<i8>) -> Ptr<i8> {
    'loop_: while ((word.read()) as i32) != (('\0' as i8) as i32) {
        'for_body: {
            if ({ (first).clone() } == { (last).clone() })
                || ({ ((first.read()) as i32) | 32 } != { (word.read()) as i32 })
            {
                return Ptr::<i8>::null();
            }
        }
        {
            word.prefix_inc();
            first.prefix_inc()
        };
    }
    return first;
}
pub fn __charconv_find_end_35(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut format: std_chars_format,
) -> Ptr<i8> {
    let mut p: Ptr<i8> = (first).clone();
    if ({ (p).clone() } != { (last).clone() }) && (((p.read()) as i32) == (('-' as i8) as i32)) {
        p.prefix_inc();
    }
    {
        let mut infinity: Ptr<i8> = {
            __charconv_skip_34(
                (p).clone(),
                (last).clone(),
                Ptr::<i8>::from_string_literal(b"inf"),
            )
        };
        if !(infinity).is_null() {
            let mut rest: Ptr<i8> = {
                __charconv_skip_34(
                    (infinity).clone(),
                    (last).clone(),
                    Ptr::<i8>::from_string_literal(b"inity"),
                )
            };
            return if !(rest).is_null() {
                (rest).clone()
            } else {
                (infinity).clone()
            };
        }
    }
    {
        let mut nan: Ptr<i8> = {
            __charconv_skip_34(
                (p).clone(),
                (last).clone(),
                Ptr::<i8>::from_string_literal(b"nan"),
            )
        };
        if !(nan).is_null() {
            if ({ (nan).clone() } != { (last).clone() })
                && (((nan.read()) as i32) == (('(' as i8) as i32))
            {
                p = nan.offset((1) as isize);
                'loop_: while { (p).clone() } != { (last).clone() } {
                    'for_body: {
                        if ((p.read()) as i32) == ((')' as i8) as i32) {
                            return p.offset((1) as isize);
                        }
                        if (((p.read()) as i32) != (('_' as i8) as i32))
                            && (({ __charconv_digit_7(p.read(), 36) }) < 0)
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
    let mut base: i32 = if format == std_chars_format_hex {
        16
    } else {
        10
    };
    let mut digits: i32 = 0;
    {
        let mut point: bool = false;
        'loop_: while { (p).clone() } != { (last).clone() } {
            'for_body: {
                if (((p.read()) as i32) == (('.' as i8) as i32)) && (!(point)) {
                    point = true;
                } else if ({ __charconv_digit_7(p.read(), base) }) >= 0 {
                    digits.prefix_inc();
                } else {
                    break 'loop_;
                }
            }
            p.prefix_inc();
        }
    }
    if digits == 0 {
        return first;
    }
    if format == std_chars_format_fixed {
        return p;
    }
    let mut end: Ptr<i8> = if format == std_chars_format_scientific {
        (first).clone()
    } else {
        (p).clone()
    };
    if ({ (p).clone() } != { (last).clone() })
        && ({ ((p.read()) as i32) | 32 } == {
            (if base == 16 { 'p' as i8 } else { 'e' as i8 }) as i32
        })
    {
        p.prefix_inc();
        if ({ (p).clone() } != { (last).clone() })
            && ((((p.read()) as i32) == (('+' as i8) as i32))
                || (((p.read()) as i32) == (('-' as i8) as i32)))
        {
            p.prefix_inc();
        }
        'loop_: while ({ (p).clone() } != { (last).clone() })
            && (((p.read()) as i32) >= (('0' as i8) as i32))
            && (((p.read()) as i32) <= (('9' as i8) as i32))
        {
            'for_body: {
                end = p.offset((1) as isize);
            }
            p.prefix_inc();
        }
    }
    return end;
}
pub fn __charconv_from_chars_36(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    value: LvalueRef<f64>,
    mut format: std_chars_format,
) -> std_from_chars_result {
    let value = value.as_pointer();
    let mut end: Ptr<i8> = { __charconv_find_end_35((first).clone(), (last).clone(), format) };
    if { (end).clone() } == { (first).clone() } {
        return std_from_chars_result {
            ptr: (first).clone(),
            ec: std_errc_invalid_argument,
        };
    }
    let mut text: Ptr<i8> = Ptr::alloc_array(
        (0..((((end).clone() - (first).clone()) as i64 + 3_i64) as usize))
            .map(|_| 0_i8)
            .collect::<Box<[i8]>>(),
    );
    let mut size: i32 = 0;
    let mut p: Ptr<i8> = (first).clone();
    if ((p.read()) as i32) == (('-' as i8) as i32) {
        let __rhs = p.postfix_inc().read();
        elem!(text, size.postfix_inc()).write(__rhs);
    }
    if (format == std_chars_format_hex)
        && ((((p.read()) as i32) == (('.' as i8) as i32))
            || (({ __charconv_digit_7(p.read(), 16) }) >= 0))
    {
        elem!(text, size.postfix_inc()).write('0' as i8);
        elem!(text, size.postfix_inc()).write('x' as i8);
    }
    'loop_: while { (p).clone() } != { (end).clone() } {
        let __rhs = p.postfix_inc().read();
        elem!(text, size.postfix_inc()).write(__rhs);
    }
    elem!(text, size).write('\0' as i8);
    let mut saved: i32 = libcc2rs::cpp2rust_errno().read();
    libcc2rs::cpp2rust_errno().write(0);
    let mut rounding: i32 = libcc2rs::fegetround();
    if rounding != 0 {
        libcc2rs::fesetround(0);
    }
    let mut result: f64 = { __charconv_parse_14((text).clone(), Ptr::<Ptr<i8>>::null(), 0_f64) };
    if rounding != 0 {
        libcc2rs::fesetround(rounding);
    }
    let mut out_of_range: bool = ((libcc2rs::cpp2rust_errno().read()) == libc::ERANGE)
        && (((result).is_infinite()) || (result == 0_f64));
    let __rhs = saved;
    libcc2rs::cpp2rust_errno().write(__rhs);
    text.delete();
    if out_of_range {
        return std_from_chars_result {
            ptr: (end).clone(),
            ec: std_errc_result_out_of_range,
        };
    }
    value.write(result);
    return std_from_chars_result {
        ptr: (end).clone(),
        ec: <std_errc>::default(),
    };
}
pub fn from_chars_37(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    value: LvalueRef<f64>,
    mut format: std_chars_format,
) -> std_from_chars_result {
    let value = value.as_pointer();
    return { __charconv_from_chars_36(first, last, LvalueRef::bind((value).clone()), format) };
}
pub fn i_38(mut v: i32, mut b: i32) {
    let s: Value<Box<[i8]>> = Rc::new(RefCell::new((0..80).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut r: std_to_chars_result =
        { to_chars_2(s.decay(), s.decay().offset((80) as isize), v, b) };
    printf!(
        b"%.*s ",
        (((r.ptr).clone() - s.decay()) as i64) as i32,
        s.decay()
    );
}
pub fn i_39(mut v: i64, mut b: i32) {
    let s: Value<Box<[i8]>> = Rc::new(RefCell::new((0..80).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut r: std_to_chars_result =
        { to_chars_3(s.decay(), s.decay().offset((80) as isize), v, b) };
    printf!(
        b"%.*s ",
        (((r.ptr).clone() - s.decay()) as i64) as i32,
        s.decay()
    );
}
pub fn i_40(mut v: u64, mut b: i32) {
    let s: Value<Box<[i8]>> = Rc::new(RefCell::new((0..80).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut r: std_to_chars_result =
        { to_chars_4(s.decay(), s.decay().offset((80) as isize), v, b) };
    printf!(
        b"%.*s ",
        (((r.ptr).clone() - s.decay()) as i64) as i32,
        s.decay()
    );
}
pub fn i_41(mut v: i16, mut b: i32) {
    let s: Value<Box<[i8]>> = Rc::new(RefCell::new((0..80).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut r: std_to_chars_result =
        { to_chars_5(s.decay(), s.decay().offset((80) as isize), v, b) };
    printf!(
        b"%.*s ",
        (((r.ptr).clone() - s.decay()) as i64) as i32,
        s.decay()
    );
}
pub fn i_42(mut v: i8, mut b: i32) {
    let s: Value<Box<[i8]>> = Rc::new(RefCell::new((0..80).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut r: std_to_chars_result =
        { to_chars_6(s.decay(), s.decay().offset((80) as isize), v, b) };
    printf!(
        b"%.*s ",
        (((r.ptr).clone() - s.decay()) as i64) as i32,
        s.decay()
    );
}
pub fn f_43(mut v: f64) {
    let s: Value<Box<[i8]>> = Rc::new(RefCell::new((0..500).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut r: std_to_chars_result =
        { to_chars_31(s.decay(), s.decay().offset((500) as isize), v) };
    r.ptr.write(0_i8);
    printf!(b"%s ", s.decay());
    {
        temporary!(__tmp_3: Value<Box<[ std_chars_format ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_2: Value<CxxInitializerList<std_chars_format> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<std_chars_format>> = temporary!(
            __tmp_2 = Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_3 = Rc::new(RefCell::new(Box::<[_]>::from([
                        std_chars_format_scientific,
                        std_chars_format_fixed,
                        std_chars_format_general,
                        std_chars_format_hex,
                    ])))
                )
                .decay(),
                4
            )))
        );
        let __begin1: Value<Ptr<std_chars_format>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).begin() }));
        let __end1: Value<Ptr<std_chars_format>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).end() }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut m: std_chars_format = (*__begin1.borrow()).read();
            r = { to_chars_32(s.decay(), s.decay().offset((500) as isize), v, m) };
            r.ptr.write(0_i8);
            printf!(b"%s ", s.decay());
            r = { to_chars_33(s.decay(), s.decay().offset((500) as isize), v, m, 3) };
            r.ptr.write(0_i8);
            printf!(b"%s ", s.decay());
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
}
pub fn f_44(mut v: f32) {
    let s: Value<Box<[i8]>> = Rc::new(RefCell::new((0..500).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut r: std_to_chars_result =
        { to_chars_28(s.decay(), s.decay().offset((500) as isize), v) };
    r.ptr.write(0_i8);
    printf!(b"%s ", s.decay());
    {
        temporary!(__tmp_5: Value<Box<[ std_chars_format ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_4: Value<CxxInitializerList<std_chars_format> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<std_chars_format>> = temporary!(
            __tmp_4 = Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_5 = Rc::new(RefCell::new(Box::<[_]>::from([
                        std_chars_format_scientific,
                        std_chars_format_fixed,
                        std_chars_format_general,
                        std_chars_format_hex,
                    ])))
                )
                .decay(),
                4
            )))
        );
        let __begin1: Value<Ptr<std_chars_format>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).begin() }));
        let __end1: Value<Ptr<std_chars_format>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).end() }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut m: std_chars_format = (*__begin1.borrow()).read();
            r = { to_chars_29(s.decay(), s.decay().offset((500) as isize), v, m) };
            r.ptr.write(0_i8);
            printf!(b"%s ", s.decay());
            r = { to_chars_30(s.decay(), s.decay().offset((500) as isize), v, m, 3) };
            r.ptr.write(0_i8);
            printf!(b"%s ", s.decay());
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
}
pub fn pi_45(mut t: Ptr<i8>, mut b: i32) {
    let v: Value<i32> = Rc::new(RefCell::new(42));
    let mut r: std_from_chars_result = {
        from_chars_8(
            (t).clone(),
            t.offset(((t).to_c_string_iterator().count()) as isize),
            LvalueRef::bind(v.as_pointer()),
            b,
        )
    };
    printf!(
        b"%lld,%d,%d ",
        (*v.borrow()) as i64,
        (((r.ptr).clone() - (t).clone()) as i64) as i32,
        r.ec as i32
    );
}
pub fn pi_46(mut t: Ptr<i8>, mut b: i32) {
    let v: Value<u32> = Rc::new(RefCell::new(42_u32));
    let mut r: std_from_chars_result = {
        from_chars_9(
            (t).clone(),
            t.offset(((t).to_c_string_iterator().count()) as isize),
            LvalueRef::bind(v.as_pointer()),
            b,
        )
    };
    printf!(
        b"%lld,%d,%d ",
        (*v.borrow()) as i64,
        (((r.ptr).clone() - (t).clone()) as i64) as i32,
        r.ec as i32
    );
}
pub fn pi_47(mut t: Ptr<i8>, mut b: i32) {
    let v: Value<i8> = Rc::new(RefCell::new(42_i8));
    let mut r: std_from_chars_result = {
        from_chars_10(
            (t).clone(),
            t.offset(((t).to_c_string_iterator().count()) as isize),
            LvalueRef::bind(v.as_pointer()),
            b,
        )
    };
    printf!(
        b"%lld,%d,%d ",
        (*v.borrow()) as i64,
        (((r.ptr).clone() - (t).clone()) as i64) as i32,
        r.ec as i32
    );
}
pub fn pi_48(mut t: Ptr<i8>, mut b: i32) {
    let v: Value<u8> = Rc::new(RefCell::new(42_u8));
    let mut r: std_from_chars_result = {
        from_chars_11(
            (t).clone(),
            t.offset(((t).to_c_string_iterator().count()) as isize),
            LvalueRef::bind(v.as_pointer()),
            b,
        )
    };
    printf!(
        b"%lld,%d,%d ",
        (*v.borrow()) as i64,
        (((r.ptr).clone() - (t).clone()) as i64) as i32,
        r.ec as i32
    );
}
pub fn pi_49(mut t: Ptr<i8>, mut b: i32) {
    let v: Value<i64> = Rc::new(RefCell::new(42_i64));
    let mut r: std_from_chars_result = {
        from_chars_12(
            (t).clone(),
            t.offset(((t).to_c_string_iterator().count()) as isize),
            LvalueRef::bind(v.as_pointer()),
            b,
        )
    };
    printf!(
        b"%lld,%d,%d ",
        (*v.borrow()) as i64,
        (((r.ptr).clone() - (t).clone()) as i64) as i32,
        r.ec as i32
    );
}
pub fn pf_50(mut t: Ptr<i8>, mut m: std_chars_format) {
    let v: Value<f64> = Rc::new(RefCell::new(42_f64));
    let mut r: std_from_chars_result = {
        from_chars_37(
            (t).clone(),
            t.offset(((t).to_c_string_iterator().count()) as isize),
            LvalueRef::bind(v.as_pointer()),
            m,
        )
    };
    printf!(
        b"%g,%d,%d ",
        *v.borrow(),
        (((r.ptr).clone() - (t).clone()) as i64) as i32,
        r.ec as i32
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        i_38(0, 10)
    };
    {
        i_38(-123_i32, 10)
    };
    {
        i_38(255, 16)
    };
    {
        i_38(-2147483647_i32 - 1, 10)
    };
    {
        i_38(-2147483647_i32 - 1, 2)
    };
    {
        i_39(-9223372036854775807_i64 - 1_i64, 10)
    };
    {
        i_40(
            ((9223372036854775807_u64).wrapping_mul(2_u64 as u64) as u64)
                .wrapping_add(1_u64 as u64),
            10,
        )
    };
    {
        i_40(
            ((9223372036854775807_u64).wrapping_mul(2_u64 as u64) as u64)
                .wrapping_add(1_u64 as u64),
            36,
        )
    };
    {
        i_41(-5_i32 as i16, 10)
    };
    {
        i_42('a' as i8, 10)
    };
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    let s: Value<Box<[i8]>> = Rc::new(RefCell::new((0..3).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut r: std_to_chars_result =
        { to_chars_2(s.decay(), s.decay().offset((3) as isize), 1234, 10) };
    printf!(
        b"%d %d\n",
        (r.ec == std_errc_value_too_large) as i32,
        ({ (r.ptr).clone() } == { s.decay().offset((3) as isize) }) as i32
    );
    {
        temporary!(__tmp_7: Value<Box<[ f64 ]> > = Rc::new(RefCell::new((0..26).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_6: Value<CxxInitializerList<f64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<f64>> = temporary!(
            __tmp_6 = Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_7 = Rc::new(RefCell::new(Box::<[_]>::from([
                        0_f64,
                        -0_f64,
                        1_f64,
                        0.1_f64,
                        1_f64 / 3_f64,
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
                    ])))
                )
                .decay(),
                26
            )))
        );
        let __begin1: Value<Ptr<f64>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).begin() }));
        let __end1: Value<Ptr<f64>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).end() }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut d: f64 = (*__begin1.borrow()).read();
            {
                f_43(d)
            };
        }
    }
    {
        temporary!(__tmp_9: Value<Box<[ f32 ]> > = Rc::new(RefCell::new((0..7).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_8: Value<CxxInitializerList<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<f32>> = temporary!(
            __tmp_8 = Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_9 = Rc::new(RefCell::new(Box::<[_]>::from([
                        0.1_f32,
                        16777216_f32,
                        3.4028235e+38_f32,
                        1e-45_f32,
                        0.3_f32,
                        1e+10_f32,
                        7_f32,
                    ])))
                )
                .decay(),
                7
            )))
        );
        let __begin1: Value<Ptr<f32>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).begin() }));
        let __end1: Value<Ptr<f32>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).end() }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: f32 = (*__begin1.borrow()).read();
            {
                f_44(x)
            };
        }
    }
    ({ pi_45(Ptr::<i8>::from_string_literal(b"123abc"), 10) });
    {
        pi_45(Ptr::<i8>::from_string_literal(b"-77"), 10)
    };
    {
        pi_45(Ptr::<i8>::from_string_literal(b"+5"), 10)
    };
    {
        pi_45(Ptr::<i8>::from_string_literal(b""), 10)
    };
    {
        pi_45(Ptr::<i8>::from_string_literal(b"99999999999"), 10)
    };
    {
        pi_46(Ptr::<i8>::from_string_literal(b"-1"), 10)
    };
    {
        pi_45(Ptr::<i8>::from_string_literal(b"ff"), 16)
    };
    {
        pi_45(Ptr::<i8>::from_string_literal(b"-7F"), 16)
    };
    {
        pi_47(Ptr::<i8>::from_string_literal(b"-128"), 10)
    };
    {
        pi_47(Ptr::<i8>::from_string_literal(b"128"), 10)
    };
    {
        pi_48(Ptr::<i8>::from_string_literal(b"255"), 10)
    };
    {
        pi_49(Ptr::<i8>::from_string_literal(b"-9223372036854775808"), 10)
    };
    {
        pi_45(Ptr::<i8>::from_string_literal(b"102"), 2)
    };
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    {
        pf_50(
            Ptr::<i8>::from_string_literal(b"1.5"),
            std_chars_format_general,
        )
    };
    {
        pf_50(
            Ptr::<i8>::from_string_literal(b"1.5e3x"),
            std_chars_format_general,
        )
    };
    {
        pf_50(
            Ptr::<i8>::from_string_literal(b"-2.5e"),
            std_chars_format_general,
        )
    };
    {
        pf_50(
            Ptr::<i8>::from_string_literal(b"abc"),
            std_chars_format_general,
        )
    };
    {
        pf_50(
            Ptr::<i8>::from_string_literal(b".5"),
            std_chars_format_general,
        )
    };
    {
        pf_50(
            Ptr::<i8>::from_string_literal(b"5."),
            std_chars_format_general,
        )
    };
    {
        pf_50(
            Ptr::<i8>::from_string_literal(b"1e999"),
            std_chars_format_general,
        )
    };
    {
        pf_50(
            Ptr::<i8>::from_string_literal(b"1e-999"),
            std_chars_format_general,
        )
    };
    {
        pf_50(
            Ptr::<i8>::from_string_literal(b"inf"),
            std_chars_format_general,
        )
    };
    {
        pf_50(
            Ptr::<i8>::from_string_literal(b"-infinity"),
            std_chars_format_general,
        )
    };
    {
        pf_50(
            Ptr::<i8>::from_string_literal(b"nan"),
            std_chars_format_general,
        )
    };
    {
        pf_50(
            Ptr::<i8>::from_string_literal(b"1.8p3"),
            std_chars_format_hex,
        )
    };
    {
        pf_50(
            Ptr::<i8>::from_string_literal(b"1.5e3"),
            std_chars_format_fixed,
        )
    };
    {
        pf_50(
            Ptr::<i8>::from_string_literal(b"1.5"),
            std_chars_format_scientific,
        )
    };
    {
        pf_50(
            Ptr::<i8>::from_string_literal(b"0x10"),
            std_chars_format_general,
        )
    };
    {
        pf_50(
            Ptr::<i8>::from_string_literal(b" 1"),
            std_chars_format_general,
        )
    };
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    0
}
pub fn __cpp2rust_init_globals() {}
