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
pub type std_chars_format = i32;
pub const std_chars_format_scientific: std_chars_format = 1;
pub const std_chars_format_fixed: std_chars_format = 2;
pub const std_chars_format_hex: std_chars_format = 4;
pub const std_chars_format_general: std_chars_format = 3;
pub fn to_chars_0(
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
pub fn __charconv_parse_1(mut s: Ptr<i8>, mut end: Ptr<Ptr<i8>>, mut _a2: f64) -> f64 {
    return libcc2rs::c_strtod((s).clone(), (end).clone());
}
pub fn __charconv_print_2(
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
pub fn __charconv_next_3(mut text: Ptr<i8>) -> bool {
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
pub fn __charconv_shortest_4(mut value: f64) -> std___charconv_decimal {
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
                    __charconv_print_2(
                        text.decay(),
                        ::std::mem::size_of::<[i8; 64]>(),
                        'e' as i8,
                        precision,
                        value as f64,
                    )
                };
                if (precision >= 36)
                    || (({ __charconv_parse_1(text.decay(), Ptr::<Ptr<i8>>::null(), 0_f64) })
                        == value)
                {
                    break 'loop_;
                }
                if (power)
                    && ({ __charconv_next_3(text.decay()) })
                    && (({ __charconv_parse_1(text.decay(), Ptr::<Ptr<i8>>::null(), 0_f64) })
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
pub fn __charconv_put_special_5(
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
pub fn __charconv_put_exponent_6(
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
            to_chars_0(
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
pub fn __charconv_put_hex_7(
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
            __charconv_print_2(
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
        __charconv_put_exponent_6(LvalueRef::bind((out).clone()), 'p' as i8, exponent, 1)
    };
}
pub fn __charconv_to_chars_8(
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
        __charconv_put_special_5(
            LvalueRef::bind(out.as_pointer()),
            LvalueRef::bind(value.as_pointer()),
        )
    } {
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    if format == std_chars_format_hex {
        {
            __charconv_put_hex_7(
                LvalueRef::bind(out.as_pointer()),
                { *value.borrow() },
                -1_i32,
            )
        };
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    let mut decimal: std___charconv_decimal = { __charconv_shortest_4({ *value.borrow() }) };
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
        ({ __charconv_put_exponent_6(LvalueRef::bind(out.as_pointer()), 'e' as i8, exponent, 2) });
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
            __charconv_print_2(Ptr::<i8>::null(), 0_usize, 'f' as i8, 0, {
                (*value.borrow()) as f64
            })
        };
        let mut text: Ptr<i8> = Ptr::alloc_array(
            (0..((size + 1) as usize))
                .map(|_| 0_i8)
                .collect::<Box<[i8]>>(),
        );
        {
            __charconv_print_2((text).clone(), (size + 1) as usize, 'f' as i8, 0, {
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
pub fn __charconv_to_chars_9(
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
        __charconv_put_special_5(
            LvalueRef::bind(out.as_pointer()),
            LvalueRef::bind(value.as_pointer()),
        )
    } {
        return { std___charconv_output::result(LvalueRef::bind(out.as_pointer())) };
    }
    if format == std_chars_format_hex {
        {
            __charconv_put_hex_7(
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
        __charconv_print_2(Ptr::<i8>::null(), 0_usize, letter, precision, {
            (*value.borrow()) as f64
        })
    };
    let mut text: Ptr<i8> = Ptr::alloc_array(
        (0..((size + 1) as usize))
            .map(|_| 0_i8)
            .collect::<Box<[i8]>>(),
    );
    {
        __charconv_print_2((text).clone(), (size + 1) as usize, letter, precision, {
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
pub fn to_chars_10(mut first: Ptr<i8>, mut last: Ptr<i8>, mut value: f64) -> std_to_chars_result {
    return { __charconv_to_chars_8(first, last, value, <std_chars_format>::default(), true) };
}
pub fn to_chars_11(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return { __charconv_to_chars_9(first, last, value, format, precision) };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    {
        temporary!(__tmp_2: Value<Box<[ std_chars_format ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_1: Value<CxxInitializerList<std_chars_format> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<std_chars_format>> = temporary!(
            __tmp_1 = Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_2 = Rc::new(RefCell::new(Box::<[_]>::from([
                        std_chars_format_fixed,
                        std_chars_format_scientific,
                        std_chars_format_general,
                    ])))
                )
                .decay(),
                3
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
            let mut f: std_chars_format = (*__begin1.borrow()).read();
            let mut r: std_to_chars_result = {
                to_chars_11(
                    b.decay(),
                    b.decay().offset((64) as isize),
                    1.337_f64,
                    f,
                    2147483647,
                )
            };
            printf!(
                b"%d %d\n",
                (r.ec == std_errc_value_too_large) as i32,
                ({ (r.ptr).clone() } == { b.decay().offset((64) as isize) }) as i32
            );
        }
    };
    let mut r: std_to_chars_result = {
        to_chars_11(
            big_12.with(|v| v.decay()),
            big_12.with(|v| v.decay()).offset((3000) as isize),
            2.5e-07_f64,
            std_chars_format_scientific,
            1200,
        )
    };
    printf!(
        b"%d %.9s %s\n",
        (((r.ptr).clone() - big_12.with(|v| v.decay())) as i64) as i32,
        big_12.with(|v| v.decay()),
        r.ptr.offset(-((4) as isize))
    );
    r = { to_chars_10(b.decay(), b.decay().offset((5) as isize), 123456_f64) };
    printf!(b"%d\n", (r.ec == std_errc_value_too_large) as i32);
    0
}
thread_local!(
    static big_12: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..3000).map(|_| 0_i8).collect::<Box<[i8]>>()));
);
pub fn __cpp2rust_init_globals() {}
