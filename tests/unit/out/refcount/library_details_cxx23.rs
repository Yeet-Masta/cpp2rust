extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_index_t_1_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_index_t_2_ {}
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
thread_local!(
    pub static in_place_index_1: Value<std_in_place_index_t_1_> =
        Rc::new(RefCell::new(<std_in_place_index_t_1_>::default()));
);
thread_local!(
    pub static in_place_index_2: Value<std_in_place_index_t_2_> =
        Rc::new(RefCell::new(<std_in_place_index_t_2_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_integer_sequence_unsigned_long__0__1_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_sentinel_t {}
thread_local!(
    pub static default_sentinel_3: Value<std_default_sentinel_t> =
        Rc::new(RefCell::new(<std_default_sentinel_t>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__
{
    type DifferenceType = i64;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__
{
    type DifferenceType = i64;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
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
pub fn operator_eq_4(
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
pub fn __charconv_digit_5(mut c: i8, mut base: i32) -> i32 {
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
pub fn __charconv_parse_6(mut s: Ptr<i8>, mut end: Ptr<Ptr<i8>>, mut _a2: f64) -> f64 {
    return libcc2rs::c_strtod((s).clone(), (end).clone());
}
pub fn __charconv_skip_7(mut first: Ptr<i8>, mut last: Ptr<i8>, mut word: Ptr<i8>) -> Ptr<i8> {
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
    return (first).clone();
}
pub fn __charconv_find_end_8(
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
            __charconv_skip_7(
                (p).clone(),
                (last).clone(),
                Ptr::<i8>::from_string_literal(b"inf"),
            )
        };
        if !(infinity).is_null() {
            let mut rest: Ptr<i8> = {
                __charconv_skip_7(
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
            __charconv_skip_7(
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
                            && (({ __charconv_digit_5(p.read(), 36) }) < 0)
                        {
                            break 'loop_;
                        }
                    }
                    p.prefix_inc();
                }
            }
            return (nan).clone();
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
                } else if ({ __charconv_digit_5(p.read(), base) }) >= 0 {
                    digits.prefix_inc();
                } else {
                    break 'loop_;
                }
            }
            p.prefix_inc();
        }
    }
    if digits == 0 {
        return (first).clone();
    }
    if format == std_chars_format_fixed {
        return (p).clone();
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
    return (end).clone();
}
pub fn __charconv_from_chars_9(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    value: LvalueRef<f64>,
    mut format: std_chars_format,
) -> std_from_chars_result {
    let value = value.as_pointer();
    let mut end: Ptr<i8> = { __charconv_find_end_8((first).clone(), (last).clone(), format) };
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
            || (({ __charconv_digit_5(p.read(), 16) }) >= 0))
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
    let mut result: f64 = { __charconv_parse_6((text).clone(), Ptr::<Ptr<i8>>::null(), 0_f64) };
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
pub fn from_chars_10(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    value: LvalueRef<f64>,
    mut format: std_chars_format,
) -> std_from_chars_result {
    let value = value.as_pointer();
    return { __charconv_from_chars_9(first, last, LvalueRef::bind((value).clone()), format) };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
pub fn __cpp2rust_invoke_memfun_ref_11(
    f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
    object: LvalueRef<Ptr<X>>,
    args: LvalueRef<i16>,
) -> i32 {
    let f = f.as_pointer();
    let object = object.as_pointer();
    let args = args.as_pointer();
    return {
        (f.read()).call(
            LvalueRef::bind({ (*object.upgrade().deref()).clone() }),
            (args.read()) as i32,
        )
    };
}
pub fn __cpp2rust_invoke_memfun_ref_12(
    f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
    object: LvalueRef<Ptr<X>>,
    args: LvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let object = object.as_pointer();
    let args = args.as_pointer();
    return {
        (f.read()).call(
            LvalueRef::bind({ (*object.upgrade().deref()).clone() }),
            args.read(),
        )
    };
}
pub fn __cpp2rust_invoke_memfun_ref_13(
    f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
    object: LvalueRef<X>,
    args: LvalueRef<i16>,
) -> i32 {
    let f = f.as_pointer();
    let object = object.as_pointer();
    let args = args.as_pointer();
    return { (f.read()).call(LvalueRef::bind((object).clone()), (args.read()) as i32) };
}
pub fn __cpp2rust_invoke_memfun_ref_14(
    f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
    object: LvalueRef<X>,
    args: LvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let object = object.as_pointer();
    let args = args.as_pointer();
    return { (f.read()).call(LvalueRef::bind((object).clone()), args.read()) };
}
pub fn __cpp2rust_invoke_memfun_deref_15(
    f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
    object: LvalueRef<Ptr<X>>,
    args: LvalueRef<i16>,
) -> i32 {
    let f = f.as_pointer();
    let object = object.as_pointer();
    let args = args.as_pointer();
    return { (f.read()).call(LvalueRef::bind(object.read()), (args.read()) as i32) };
}
pub fn __cpp2rust_invoke_memfun_deref_16(
    f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
    object: LvalueRef<Ptr<X>>,
    args: LvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let object = object.as_pointer();
    let args = args.as_pointer();
    return { (f.read()).call(LvalueRef::bind(object.read()), args.read()) };
}
pub fn __cpp2rust_invoke_memobj_ref_17(
    f: RvalueRef<DataMemberPointer>,
    object: LvalueRef<Ptr<X>>,
) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let object = object.as_pointer();
    return LvalueRef::bind(({ (*object.upgrade().deref()).clone() }).member::<i32>(f.read()));
}
pub fn __cpp2rust_invoke_memobj_ref_18(
    f: RvalueRef<DataMemberPointer>,
    object: LvalueRef<X>,
) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let object = object.as_pointer();
    return LvalueRef::bind((object).member::<i32>(f.read()));
}
pub fn __cpp2rust_invoke_memobj_deref_19(
    f: RvalueRef<DataMemberPointer>,
    object: LvalueRef<Ptr<X>>,
) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let object = object.as_pointer();
    return LvalueRef::bind((object.read()).member::<i32>(f.read()));
}
pub fn __invoke_20(f: RvalueRef<DataMemberPointer>, args: LvalueRef<X>) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            {
                {
                    return LvalueRef::bind(
                        ({
                            __cpp2rust_invoke_memobj_ref_18(
                                RvalueRef::bind((f).clone()),
                                LvalueRef::bind((args).clone()),
                            )
                        })
                        .as_pointer(),
                    );
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_21(f: RvalueRef<DataMemberPointer>, args: LvalueRef<Ptr<X>>) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            {
                {
                    return LvalueRef::bind(
                        ({
                            __cpp2rust_invoke_memobj_ref_17(
                                RvalueRef::bind((f).clone()),
                                LvalueRef::bind((args).clone()),
                            )
                        })
                        .as_pointer(),
                    );
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_22(f: RvalueRef<DataMemberPointer>, args: LvalueRef<Ptr<X>>) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            {
                {
                    return LvalueRef::bind(
                        ({
                            __cpp2rust_invoke_memobj_deref_19(
                                RvalueRef::bind((f).clone()),
                                LvalueRef::bind((args).clone()),
                            )
                        })
                        .as_pointer(),
                    );
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_23(
    f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
    args_1: LvalueRef<X>,
    args_2: LvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        {
            return {
                __cpp2rust_invoke_memfun_ref_14(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
            };
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_24(
    f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
    args_1: LvalueRef<Ptr<X>>,
    args_2: LvalueRef<i16>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        {
            return {
                __cpp2rust_invoke_memfun_ref_11(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
            };
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_25(
    f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
    args_1: LvalueRef<Ptr<X>>,
    args_2: LvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        {
            return {
                __cpp2rust_invoke_memfun_ref_12(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
            };
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_26(
    f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
    args_1: LvalueRef<Ptr<X>>,
    args_2: LvalueRef<i16>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        {
            {
                return {
                    __cpp2rust_invoke_memfun_deref_15(
                        RvalueRef::bind((f).clone()),
                        LvalueRef::bind((args_1).clone()),
                        LvalueRef::bind((args_2).clone()),
                    )
                };
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_27(
    f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
    args_1: LvalueRef<Ptr<X>>,
    args_2: LvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        {
            {
                return {
                    __cpp2rust_invoke_memfun_deref_16(
                        RvalueRef::bind((f).clone()),
                        LvalueRef::bind((args_1).clone()),
                        LvalueRef::bind((args_2).clone()),
                    )
                };
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_28(
    f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
    args_1: LvalueRef<X>,
    args_2: LvalueRef<i16>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        {
            return {
                __cpp2rust_invoke_memfun_ref_13(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
            };
        }
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_tuple_elements_0__int__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        field!(this, element).write(first.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__int__int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    #[offset(4)]
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int__int_ {}
impl std___cpp2rust_tuple_elements_1__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write(first.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_tuple_elements_1__int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_1__int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_2_ {}
impl std___cpp2rust_tuple_elements_2_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_2_ {} }
    }
}
impl std___cpp2rust_tuple_elements_0__int__long_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<i64>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__long_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        field!(this, element).write(first.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_0__int__long_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_tuple_elements_1__long_,
    #[offset(8)]
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int__long_ {}
impl std___cpp2rust_tuple_elements_1__long_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i64>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write(first.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_1__long_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    pub element: i64,
}
impl std___cpp2rust_tuple_elements_1__long_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
pub fn __cpp2rust_element_29(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_30(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__int__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_31(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__long_>>,
) -> LvalueRef<Const<i64>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_32(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__int__long_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_get_33(t: LvalueRef<Const<Box<[i32]>>>) -> LvalueRef<Const<i32>> {
    let t = t.const_cast();
    return LvalueRef::bind(t.decay().offset((1) as isize));
}
pub fn __cpp2rust_get_34(t: LvalueRef<Const<Box<[i32]>>>) -> LvalueRef<Const<i32>> {
    let t = t.const_cast();
    return LvalueRef::bind(t.decay());
}
pub fn __cpp2rust_get_35(t: LvalueRef<Const<(Value<i32>, Value<i32>)>>) -> LvalueRef<Const<i32>> {
    let t = t.const_cast();
    return LvalueRef::bind({ (*t.upgrade().deref()).get_value::<1>().as_pointer() });
}
pub fn __cpp2rust_get_36(t: LvalueRef<Const<(Value<i32>, Value<i32>)>>) -> LvalueRef<Const<i32>> {
    let t = t.const_cast();
    return LvalueRef::bind({ (*t.upgrade().deref()).get_value::<0>().as_pointer() });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_convert_tag {}
impl std_tuple_int__int_ {
    pub fn constructor_3_1(this: Ptr<Self>, values_0: RvalueRef<i32>, values_1: RvalueRef<i32>) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__int__int_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_int__int__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __elements: std___cpp2rust_tuple_elements_0__int__int_,
}
impl std_tuple_int__long_ {
    pub fn constructor_3_1(this: Ptr<Self>, values_0: RvalueRef<i32>, values_1: RvalueRef<i64>) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__int__long_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_int__long__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std_tuple_int__long_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __elements: std___cpp2rust_tuple_elements_0__int__long_,
}
pub fn get_37(t: LvalueRef<Const<std_tuple_int__int_>>) -> LvalueRef<Const<i32>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_29(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .const_cast(),
    );
}
pub fn get_38(t: LvalueRef<Const<std_tuple_int__int_>>) -> LvalueRef<Const<i32>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({ __cpp2rust_element_30(LvalueRef::bind(field_ptr!(t, __elements))) }).const_cast(),
    );
}
pub fn get_39(t: LvalueRef<Const<std_tuple_int__long_>>) -> LvalueRef<Const<i64>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_31(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .const_cast(),
    );
}
pub fn get_40(t: LvalueRef<Const<std_tuple_int__long_>>) -> LvalueRef<Const<i32>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({ __cpp2rust_element_32(LvalueRef::bind(field_ptr!(t, __elements))) }).const_cast(),
    );
}
pub fn __cpp2rust_element_order_41(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(a.read()), &(b.read())));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_elements_equal_42(
    mut _a0: std_integer_sequence_unsigned_long__0__1_,
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<Box<[i32]>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        ({ get_38(LvalueRef::bind((a).clone())) })
            .const_cast()
            .read()
    } == {
        ({ __cpp2rust_get_34(LvalueRef::bind((b).clone())) })
            .const_cast()
            .read()
    }) && ({
        ({ get_37(LvalueRef::bind((a).clone())) })
            .const_cast()
            .read()
    } == {
        ({ __cpp2rust_get_33(LvalueRef::bind((b).clone())) })
            .const_cast()
            .read()
    });
}
pub fn __cpp2rust_elements_equal_43(
    mut _a0: std_integer_sequence_unsigned_long__0__1_,
    a: LvalueRef<Const<std_tuple_int__long_>>,
    b: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        ({ get_40(LvalueRef::bind((a).clone())) })
            .const_cast()
            .read()
    } == {
        ({ __cpp2rust_get_36(LvalueRef::bind((b).clone())) })
            .const_cast()
            .read()
    }) && ({
        ({ get_39(LvalueRef::bind((a).clone())) })
            .const_cast()
            .read()
    } == {
        (({ __cpp2rust_get_35(LvalueRef::bind((b).clone())) })
            .const_cast()
            .read()) as i64
    });
}
pub fn operator_eq_44(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<Box<[i32]>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        __cpp2rust_elements_equal_42(
            <std_integer_sequence_unsigned_long__0__1_>::default(),
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    };
}
pub fn operator_eq_45(
    a: LvalueRef<Const<std_tuple_int__long_>>,
    b: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        __cpp2rust_elements_equal_43(
            <std_integer_sequence_unsigned_long__0__1_>::default(),
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    };
}
pub fn operator_cmp_46(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<Box<[i32]>>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
        *libcc2rs::strong_ordering_equal().upgrade().deref(),
    ));
    {
        lambda!(
            Generic,
            {
                let order: Ptr<libcc2rs::StrongOrdering> = order.as_pointer();
                let a: Ptr<std_tuple_int__int_> = (a).clone();
                let b: Ptr<Box<[i32]>> = (b).clone();
            },
            |mut _a0: std_integer_sequence_unsigned_long__0__1_| {
                &(({
                    let __rhs = {
                        __cpp2rust_element_order_41(
                            LvalueRef::bind(
                                ({ get_38(LvalueRef::bind((a).clone())) }).const_cast(),
                            ),
                            LvalueRef::bind(
                                ({ __cpp2rust_get_34(LvalueRef::bind((b).clone())) }).const_cast(),
                            ),
                        )
                    };
                    order.write(__rhs);
                    libcc2rs::is_eq({ *order.upgrade().deref() })
                }) && ({
                    let __rhs = {
                        __cpp2rust_element_order_41(
                            LvalueRef::bind(
                                ({ get_37(LvalueRef::bind((a).clone())) }).const_cast(),
                            ),
                            LvalueRef::bind(
                                ({ __cpp2rust_get_33(LvalueRef::bind((b).clone())) }).const_cast(),
                            ),
                        )
                    };
                    order.write(__rhs);
                    libcc2rs::is_eq({ *order.upgrade().deref() })
                }));
            }
        )
        .spec::<fn(std_integer_sequence_unsigned_long__0__1_)>(0)
        .call(<std_integer_sequence_unsigned_long__0__1_>::default())
    };
    return *order.borrow();
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
pub fn __cpp2rust_new_node_47(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_48(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: RvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_49(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_50(
    __return: Ptr<CxxAllocator<(Value<i32>, Value<i32>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_51(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_52(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_53(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_54(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_int_ {}
impl std_less_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { a.read() } < { b.read() };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int__int_ {}
impl std___cpp2rust_key_of_map_int__int_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<i32>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut node: Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)> >>, ) { let allocator = allocator.const_cast(); field!(this, __node_).write((node ).clone() ); field!(this, __allocator_).write(Ptr::alloc( Default::default() ) ); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() ) ;
} pub fn get_allocator ( this: LvalueRef<Const<Self>> , __return: Ptr< CxxAllocator<(Value<i32>, Value<i32>)> > , ) { let this = this.const_cast(); __return .write ( Default::default() ) ;
return ;
;
} pub fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ( field!(this , __node_).cloned() ).is_null() ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<i32>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_49 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() , } } } }
pub fn __cpp2rust_construct_55(object: LvalueRef<Ptr<X>>, args: RvalueRef<Ptr<X>>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_56((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_57(object: LvalueRef<Ptr<X>>, args: RvalueRef<Ptr<X>>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_58((object).clone(), RvalueRef::bind((args).clone()))
    };
}
thread_local!(
    pub static variant_npos_59: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
impl std_variant_X__X_ptr__std_reference_wrapper_X__ {
    pub fn constructor_4_1(this: Ptr<Self>, value: RvalueRef<X>) {
        let value = value.as_pointer();
        std___cpp2rust_variant_storage_true__X__X_ptr__std_reference_wrapper_X__::constructor_2_1(
            field_ptr!(this, __base),
            in_place_index_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
    }
}
thread_local!(
    static __trivial_60: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
thread_local!(
    static __copies_64: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
thread_local!(
    static __moves_68: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
thread_local!(
    static __copy_assigns_72: Value<bool> =
        Rc::new(RefCell::new((true) && ((true) && ((true) && (true)))));
);
thread_local!(
    static __move_assigns_76: Value<bool> =
        Rc::new(RefCell::new((true) && ((true) && ((true) && (true)))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_variant_X__X_ptr__std_reference_wrapper_X__ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_variant_storage_true__X__X_ptr__std_reference_wrapper_X__,
}
impl std_variant_X__X_ptr__std_reference_wrapper_X__ {
    pub fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), __index).read() as i32)
            == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if {
            std_variant_X__X_ptr__std_reference_wrapper_X__::valueless_by_exception(
                LvalueRef::bind(this.clone()),
            )
        } {
            18446744073709551615 as usize
        } else {
            field!(field!(this, __base), __index).read() as usize
        };
    }
    pub fn constructor_11(
        this: Ptr<Self>,
        _a0: RvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_variant_storage_true__X__X_ptr__std_reference_wrapper_X__::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
    pub fn operator_assign_11_struct_X_ptr_0_1_0(
        this: LvalueRef<Self>,
        value: RvalueRef<Ptr<X>>,
    ) -> LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__> {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if (field!(field!(this, __base), __index).read() as u64) == 1_u64 {
            let __rhs = value.read();
            ({
                __cpp2rust_alternative_80(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer()
            .write(__rhs);
        } else {
            {
                std_variant_X__X_ptr__std_reference_wrapper_X__::emplace_12_1_struct_X_ptr_0(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((value).clone()),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_11_class_std_reference_wrapper_struct_X__0_2_0(
        this: LvalueRef<Self>,
        value: RvalueRef<Ptr<X>>,
    ) -> LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__> {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if (field!(field!(this, __base), __index).read() as u64) == 2_u64 {
            let __rhs = (*value.upgrade().deref()).clone();
            ({
                __cpp2rust_alternative_81(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer()
            .write(__rhs);
        } else {
            {
                std_variant_X__X_ptr__std_reference_wrapper_X__::emplace_12_2_class_std_reference_wrapper_struct_X__0 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn emplace_12_1_struct_X_ptr_0(
        this: LvalueRef<Self>,
        args: RvalueRef<Ptr<X>>,
    ) -> LvalueRef<Ptr<X>> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            {
                std___cpp2rust_variant_storage_true__X__X_ptr__std_reference_wrapper_X__::__reset(
                    LvalueRef::bind(field_ptr!(this, __base)),
                )
            };
            {
                std_variant_X__X_ptr__std_reference_wrapper_X__::__construct_19_1_struct_X_ptr(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((args).clone()),
                )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_80(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_12_2_class_std_reference_wrapper_struct_X__0(
        this: LvalueRef<Self>,
        args: RvalueRef<Ptr<X>>,
    ) -> LvalueRef<Ptr<X>> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            {
                std___cpp2rust_variant_storage_true__X__X_ptr__std_reference_wrapper_X__::__reset(
                    LvalueRef::bind(field_ptr!(this, __base)),
                )
            };
            {
                std_variant_X__X_ptr__std_reference_wrapper_X__::__construct_19_2_class_std_reference_wrapper_struct_X_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (args ).clone() ) , )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_81(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    fn __construct_19_1_struct_X_ptr(this: LvalueRef<Self>, args: RvalueRef<Ptr<X>>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {}
        ({
            __cpp2rust_construct_55(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_80(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        });
        field!(field!(this, __base), __index).write(1_u64 as u8);
    }
    fn __construct_19_2_class_std_reference_wrapper_struct_X_(
        this: LvalueRef<Self>,
        args: RvalueRef<Ptr<X>>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {}
        ({
            __cpp2rust_construct_57(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_81(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        });
        field!(field!(this, __base), __index).write(2_u64 as u8);
    }
}
impl std_variant_int__short_ {
    pub fn constructor_4_1(this: Ptr<Self>, value: RvalueRef<i32>) {
        let value = value.as_pointer();
        std___cpp2rust_variant_storage_true__int__short_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_index_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
    }
}
thread_local!(
    static __trivial_82: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copies_85: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __moves_88: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copy_assigns_91: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
thread_local!(
    static __move_assigns_94: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_variant_int__short_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_variant_storage_true__int__short_,
}
impl std_variant_int__short_ {
    pub fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), __index).read() as i32)
            == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if { std_variant_int__short_::valueless_by_exception(LvalueRef::bind(this.clone())) }
        {
            18446744073709551615 as usize
        } else {
            field!(field!(this, __base), __index).read() as usize
        };
    }
}
thread_local!(
    pub static variant_size_v_97: Value<usize> = Rc::new(RefCell::new((3 as u64) as usize));
);
thread_local!(
    pub static variant_size_v_99: Value<usize> = Rc::new(RefCell::new((2 as u64) as usize));
);
thread_local!(
    pub static __cpp2rust_moves_into_variant_101: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __cpp2rust_moves_into_variant_103: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __cpp2rust_is_made_first_104: Value<bool> = Rc::new(RefCell::new(
        (true)
            || ((((true) && (8usize <= 256_usize)) || (false))
                && (true)
                && (((true) && (true)) && (((true) && (true)) && ((true) && (true))))),
    ));
);
thread_local!(
    pub static __cpp2rust_is_made_first_108: Value<bool> = Rc::new(RefCell::new(
        (false)
            || ((((true) && (8usize <= 256_usize)) || (false))
                && (true)
                && (((true) && (true)) && (((true) && (true)) && ((true) && (true))))),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_unusable {}
impl std___cpp2rust_unusable {}
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_63: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_62: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_61: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_84: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_83: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
impl std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_, args: RvalueRef<X>) {
        let args = args.as_pointer();
        this.write({ let __u: Value<std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__> = Rc::new(RefCell::new(<std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__ as ZeroInitialization>::zero_init())); std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__::first(__u.as_pointer()).write(  *args.upgrade().deref()  ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } );
    }
}
impl std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__ {
    pub fn construct_2(this: Ptr<Self>, mut _a0: std_in_place_index_t_1_, args: RvalueRef<Ptr<X>>) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__ as ZeroInitialization>::zero_init());
        std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__::construct_1(
            std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__::rest(this.clone()),
            in_place_index_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__ {
    pub fn construct_3(this: Ptr<Self>, mut _a0: std_in_place_index_t_2_, args: RvalueRef<Ptr<X>>) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__ as ZeroInitialization>::zero_init());
        std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__::construct_2(
            std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__::rest(this.clone()),
            in_place_index_1.with(|rc| *rc.borrow()),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Clone, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(8)]
    pub rest: std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__,
}
impl std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<X> {
        this.reinterpret_cast()
    }
    pub fn rest(
        this: Ptr<Self>,
    ) -> Ptr<std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__> {
        field_ptr!(this, rest)
    }
}
impl std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__>,
    ) {
        let _a0 = _a0.as_pointer();
        this.write(<std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__ as ZeroInitialization>::zero_init());
    }
}
impl std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_, args: RvalueRef<Ptr<X>>) {
        let args = args.as_pointer();
        this.write({ let __u: Value<std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__> = Rc::new(RefCell::new(<std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__ as ZeroInitialization>::zero_init())); std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__::first(__u.as_pointer()).write(  args.read()  ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } );
    }
}
impl std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__ {
    pub fn construct_2(this: Ptr<Self>, mut _a0: std_in_place_index_t_1_, args: RvalueRef<Ptr<X>>) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__ as ZeroInitialization>::zero_init());
        std___cpp2rust_union_true__std_reference_wrapper_X__::construct_1(
            std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__::rest(this.clone()),
            in_place_index_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Clone, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(8)]
    pub rest: std___cpp2rust_union_true__std_reference_wrapper_X__,
}
impl std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<Ptr<X>> {
        this.reinterpret_cast()
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true__std_reference_wrapper_X__> {
        field_ptr!(this, rest)
    }
}
impl std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__>,
    ) {
        let _a0 = _a0.as_pointer();
        this.write(<std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__ as ZeroInitialization>::zero_init());
    }
}
impl std___cpp2rust_union_true__std_reference_wrapper_X__ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_, args: RvalueRef<Ptr<X>>) {
        let args = args.as_pointer();
        this.write({ let __u: Value<std___cpp2rust_union_true__std_reference_wrapper_X__> = Rc::new(RefCell::new(<std___cpp2rust_union_true__std_reference_wrapper_X__ as ZeroInitialization>::zero_init())); std___cpp2rust_union_true__std_reference_wrapper_X__::first(__u.as_pointer()).write( ( *args.upgrade().deref()  ).clone() ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Clone, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_union_true__std_reference_wrapper_X__ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(8)]
    pub first: Ptr<X>,
}
impl std___cpp2rust_union_true__std_reference_wrapper_X__ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<Ptr<X>> {
        field_ptr!(this, first)
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_true__std_reference_wrapper_X__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_union_true__std_reference_wrapper_X__>,
    ) {
        let _a0 = _a0.as_pointer();
        this.write(
            <std___cpp2rust_union_true__std_reference_wrapper_X__ as ZeroInitialization>::zero_init(
            ),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(1)]
pub struct std___cpp2rust_union_true_ {
    #[offset(0)]
    #[byte_size(1)]
    #[array_len(1)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_true_ {}
impl std___cpp2rust_union_true__int__short_ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        this.write({
            let __u: Value<std___cpp2rust_union_true__int__short_> = Rc::new(RefCell::new(
                <std___cpp2rust_union_true__int__short_ as ZeroInitialization>::zero_init(),
            ));
            std___cpp2rust_union_true__int__short_::first(__u.as_pointer()).write(args.read());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, TriviallyCopyable, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct std___cpp2rust_union_true__int__short_ {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_true__int__short_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true__short_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_true__int__short_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, TriviallyCopyable, Record, Clone, ZeroInitialization)]
#[byte_size(2)]
pub struct std___cpp2rust_union_true__short_ {
    #[offset(0)]
    #[byte_size(2)]
    #[array_len(2)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_true__short_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<i16> {
        this.reinterpret_cast()
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_true__short_ {}
pub fn __cpp2rust_alternative_81(
    all: LvalueRef<std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__>,
) -> LvalueRef<Ptr<X>> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_137(LvalueRef::bind(
                    (std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_137(
    all: LvalueRef<std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__>,
) -> LvalueRef<Ptr<X>> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_138(LvalueRef::bind(
                    (std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_138(
    all: LvalueRef<std___cpp2rust_union_true__std_reference_wrapper_X__>,
) -> LvalueRef<Ptr<X>> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_true__std_reference_wrapper_X__::first(all.clone())).clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_80(
    all: LvalueRef<std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__>,
) -> LvalueRef<Ptr<X>> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_139(LvalueRef::bind(
                    (std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_139(
    all: LvalueRef<std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__>,
) -> LvalueRef<Ptr<X>> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_true__X_ptr__std_reference_wrapper_X__::first(all.clone()))
                .clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_140(
    all: LvalueRef<std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__>,
) -> LvalueRef<X> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__::first(all.clone()))
                .clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_141(
    all: LvalueRef<std___cpp2rust_union_true__int__short_>,
) -> LvalueRef<i16> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_142(LvalueRef::bind(
                    (std___cpp2rust_union_true__int__short_::rest(all.clone())).clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_142(
    all: LvalueRef<std___cpp2rust_union_true__short_>,
) -> LvalueRef<i16> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind((std___cpp2rust_union_true__short_::first(all.clone())).clone());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_143(
    all: LvalueRef<std___cpp2rust_union_true__int__short_>,
) -> LvalueRef<i32> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_true__int__short_::first(all.clone())).clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_variant_storage_true__X__X_ptr__std_reference_wrapper_X__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut index: std_in_place_index_t_0_,
        args: RvalueRef<X>,
    ) {
        let args = args.as_pointer();
        std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__::construct_1(
            field_ptr!(this, __all),
            index,
            RvalueRef::bind((args).clone()),
        );
        field!(this, __index).write(0_u64 as u8);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_variant_storage_true__X__X_ptr__std_reference_wrapper_X__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __all: std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__,
    #[offset(8)]
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_true__X__X_ptr__std_reference_wrapper_X__ {
    pub fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __index).write((18446744073709551615 as usize) as u8);
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_variant_storage_true__X__X_ptr__std_reference_wrapper_X__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__::constructor_6(
            field_ptr!(this, __all),
            RvalueRef::bind(field_ptr!(_a0, __all)),
        );
        field!(this, __index).write({ (*_a0.upgrade().deref()).__index });
    }
}
impl std___cpp2rust_variant_storage_true__int__short_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut index: std_in_place_index_t_0_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_pointer();
        std___cpp2rust_union_true__int__short_::construct_1(
            field_ptr!(this, __all),
            index,
            RvalueRef::bind((args).clone()),
        );
        field!(this, __index).write(0_u64 as u8);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_variant_storage_true__int__short_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __all: std___cpp2rust_union_true__int__short_,
    #[offset(4)]
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_true__int__short_ {}
impl std_variant_X__X_ptr__std_reference_wrapper_X__ {}
impl std_variant_int__short_ {}
pub fn get_144(v: LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>) -> LvalueRef<X> {
    let v = v.as_pointer();
    if ({ std_variant_X__X_ptr__std_reference_wrapper_X__::index(LvalueRef::bind((v).clone())) })
        != (0_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_140(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer(),
    );
}
pub fn get_145(v: LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>) -> LvalueRef<Ptr<X>> {
    let v = v.as_pointer();
    if ({ std_variant_X__X_ptr__std_reference_wrapper_X__::index(LvalueRef::bind((v).clone())) })
        != (2_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_81(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer(),
    );
}
pub fn get_146(v: LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>) -> LvalueRef<Ptr<X>> {
    let v = v.as_pointer();
    if ({ std_variant_X__X_ptr__std_reference_wrapper_X__::index(LvalueRef::bind((v).clone())) })
        != (1_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_80(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer(),
    );
}
pub fn get_147(v: LvalueRef<std_variant_int__short_>) -> LvalueRef<i32> {
    let v = v.as_pointer();
    if ({ std_variant_int__short_::index(LvalueRef::bind((v).clone())) }) != (0_u64 as usize) {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_143(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer(),
    );
}
pub fn get_148(v: LvalueRef<std_variant_int__short_>) -> LvalueRef<i16> {
    let v = v.as_pointer();
    if ({ std_variant_int__short_::index(LvalueRef::bind((v).clone())) }) != (1_u64 as usize) {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_141(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_visitor_int_ref__1_ {}
impl std___cpp2rust_visitor_int_ref__1_ {
    pub fn visit_1_int_X_ptr_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref(
        f: RvalueRef<DataMemberPointer>,
        v: LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>,
    ) -> LvalueRef<i32> {
        let f = f.as_pointer();
        let v = v.as_pointer();
        return LvalueRef ::bind ( (  { std___cpp2rust_visitor_int_ref__1_::visit_from_2_0_int_X_ptr_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , ) }   ).as_pointer() ) ;
    }
    pub fn visit_from_2_0_int_X_ptr_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref(
        f: RvalueRef<DataMemberPointer>,
        v: LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>,
    ) -> LvalueRef<i32> {
        let f = f.as_pointer();
        let v = v.as_pointer();
        {
            if ({
                std_variant_X__X_ptr__std_reference_wrapper_X__::index(LvalueRef::bind((v).clone()))
            }) != (0_u64 as usize)
            {
                return LvalueRef ::bind ( (  { std___cpp2rust_visitor_int_ref__1_::visit_from_2_1_int_X_ptr_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , ) }   ).as_pointer() ) ;
            }
        }
        return LvalueRef::bind(
            ({
                std___cpp2rust_visitor_int_ref__0_::visit_1_int_X_ptr_struct_X_ref(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind(({ get_144(LvalueRef::bind((v).clone())) }).as_pointer()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn visit_from_2_1_int_X_ptr_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref(
        f: RvalueRef<DataMemberPointer>,
        v: LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>,
    ) -> LvalueRef<i32> {
        let f = f.as_pointer();
        let v = v.as_pointer();
        {
            if ({
                std_variant_X__X_ptr__std_reference_wrapper_X__::index(LvalueRef::bind((v).clone()))
            }) != (1_u64 as usize)
            {
                return LvalueRef ::bind ( (  { std___cpp2rust_visitor_int_ref__1_::visit_from_2_2_int_X_ptr_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , ) }   ).as_pointer() ) ;
            }
        }
        return LvalueRef::bind(
            ({
                std___cpp2rust_visitor_int_ref__0_::visit_1_int_X_ptr_struct_X_ptrref(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind(({ get_146(LvalueRef::bind((v).clone())) }).as_pointer()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn visit_from_2_2_int_X_ptr_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref(
        f: RvalueRef<DataMemberPointer>,
        v: LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>,
    ) -> LvalueRef<i32> {
        let f = f.as_pointer();
        let v = v.as_pointer();
        {}
        return LvalueRef ::bind ( (  { std___cpp2rust_visitor_int_ref__0_::visit_1_int_X_ptr_class_std_reference_wrapper_struct_X__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (  { get_145 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).as_pointer() ) , ) }   ).as_pointer() ) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_visitor_int_ref__0_ {}
impl std___cpp2rust_visitor_int_ref__0_ {
    pub fn visit_1_int_X_ptr_class_std_reference_wrapper_struct_X__ref(
        f: RvalueRef<DataMemberPointer>,
        args: LvalueRef<Ptr<X>>,
    ) -> LvalueRef<i32> {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            return LvalueRef::bind(
                ({
                    __invoke_21(
                        RvalueRef::bind((f).clone()),
                        LvalueRef::bind((args).clone()),
                    )
                })
                .as_pointer(),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn visit_1_int_X_ptr_struct_X_ptrref(
        f: RvalueRef<DataMemberPointer>,
        args: LvalueRef<Ptr<X>>,
    ) -> LvalueRef<i32> {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            return LvalueRef::bind(
                ({
                    __invoke_22(
                        RvalueRef::bind((f).clone()),
                        LvalueRef::bind((args).clone()),
                    )
                })
                .as_pointer(),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn visit_1_int_X_ptr_struct_X_ref(
        f: RvalueRef<DataMemberPointer>,
        args: LvalueRef<X>,
    ) -> LvalueRef<i32> {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            return LvalueRef::bind(
                ({
                    __invoke_20(
                        RvalueRef::bind((f).clone()),
                        LvalueRef::bind((args).clone()),
                    )
                })
                .as_pointer(),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_visitor_int__2_ {}
impl std___cpp2rust_visitor_int__2_ {
    pub fn visit_1_int__X_ptr__int__const_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref_class_std_variant_int__short__ref(
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        v: LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>,
        rest: LvalueRef<std_variant_int__short_>,
    ) -> i32 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        let rest = rest.as_pointer();
        return {
            std___cpp2rust_visitor_int__2_::visit_from_2_0_int__X_ptr__int__const_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref_class_std_variant_int__short__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , )
        };
    }
    pub fn visit_from_2_0_int__X_ptr__int__const_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref_class_std_variant_int__short__ref(
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        v: LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>,
        rest: LvalueRef<std_variant_int__short_>,
    ) -> i32 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        let rest = rest.as_pointer();
        {
            if ({
                std_variant_X__X_ptr__std_reference_wrapper_X__::index(LvalueRef::bind((v).clone()))
            }) != (0_u64 as usize)
            {
                return {
                    std___cpp2rust_visitor_int__2_::visit_from_2_1_int__X_ptr__int__const_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref_class_std_variant_int__short__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , )
                };
            }
        }
        return {
            std___cpp2rust_visitor_int__1_::visit_1_int__X_ptr__int__const_class_std_variant_int__short__ref_struct_X_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , LvalueRef ::bind ( (  { get_144 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).as_pointer() ) , )
        };
    }
    pub fn visit_from_2_1_int__X_ptr__int__const_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref_class_std_variant_int__short__ref(
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        v: LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>,
        rest: LvalueRef<std_variant_int__short_>,
    ) -> i32 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        let rest = rest.as_pointer();
        {
            if ({
                std_variant_X__X_ptr__std_reference_wrapper_X__::index(LvalueRef::bind((v).clone()))
            }) != (1_u64 as usize)
            {
                return {
                    std___cpp2rust_visitor_int__2_::visit_from_2_2_int__X_ptr__int__const_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref_class_std_variant_int__short__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , )
                };
            }
        }
        return {
            std___cpp2rust_visitor_int__1_::visit_1_int__X_ptr__int__const_class_std_variant_int__short__ref_struct_X_ptrref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , LvalueRef ::bind ( (  { get_146 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).as_pointer() ) , )
        };
    }
    pub fn visit_from_2_2_int__X_ptr__int__const_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref_class_std_variant_int__short__ref(
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        v: LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>,
        rest: LvalueRef<std_variant_int__short_>,
    ) -> i32 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        let rest = rest.as_pointer();
        {}
        return {
            std___cpp2rust_visitor_int__1_::visit_1_int__X_ptr__int__const_class_std_variant_int__short__ref_class_std_reference_wrapper_struct_X__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , LvalueRef ::bind ( (  { get_145 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).as_pointer() ) , )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_visitor_int__1_ {}
impl std___cpp2rust_visitor_int__1_ {
    pub fn visit_1_int__X_ptr__int__const_class_std_variant_int__short__ref_class_std_reference_wrapper_struct_X__ref(
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        v: LvalueRef<std_variant_int__short_>,
        rest: LvalueRef<Ptr<X>>,
    ) -> i32 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        let rest = rest.as_pointer();
        return {
            std___cpp2rust_visitor_int__1_::visit_from_2_0_int__X_ptr__int__const_class_std_variant_int__short__ref_class_std_reference_wrapper_struct_X__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , )
        };
    }
    pub fn visit_1_int__X_ptr__int__const_class_std_variant_int__short__ref_struct_X_ptrref(
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        v: LvalueRef<std_variant_int__short_>,
        rest: LvalueRef<Ptr<X>>,
    ) -> i32 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        let rest = rest.as_pointer();
        return {
            std___cpp2rust_visitor_int__1_::visit_from_2_0_int__X_ptr__int__const_class_std_variant_int__short__ref_struct_X_ptrref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , )
        };
    }
    pub fn visit_1_int__X_ptr__int__const_class_std_variant_int__short__ref_struct_X_ref(
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        v: LvalueRef<std_variant_int__short_>,
        rest: LvalueRef<X>,
    ) -> i32 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        let rest = rest.as_pointer();
        return {
            std___cpp2rust_visitor_int__1_::visit_from_2_0_int__X_ptr__int__const_class_std_variant_int__short__ref_struct_X_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , )
        };
    }
    pub fn visit_from_2_0_int__X_ptr__int__const_class_std_variant_int__short__ref_class_std_reference_wrapper_struct_X__ref(
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        v: LvalueRef<std_variant_int__short_>,
        rest: LvalueRef<Ptr<X>>,
    ) -> i32 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        let rest = rest.as_pointer();
        {
            if ({ std_variant_int__short_::index(LvalueRef::bind((v).clone())) })
                != (0_u64 as usize)
            {
                return {
                    std___cpp2rust_visitor_int__1_::visit_from_2_1_int__X_ptr__int__const_class_std_variant_int__short__ref_class_std_reference_wrapper_struct_X__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , )
                };
            }
        }
        return {
            std___cpp2rust_visitor_int__0_::visit_1_int__X_ptr__int__const_class_std_reference_wrapper_struct_X__ref_int_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , LvalueRef ::bind ( (  { get_147 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).as_pointer() ) , )
        };
    }
    pub fn visit_from_2_1_int__X_ptr__int__const_class_std_variant_int__short__ref_class_std_reference_wrapper_struct_X__ref(
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        v: LvalueRef<std_variant_int__short_>,
        rest: LvalueRef<Ptr<X>>,
    ) -> i32 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        let rest = rest.as_pointer();
        {}
        return {
            std___cpp2rust_visitor_int__0_::visit_1_int__X_ptr__int__const_class_std_reference_wrapper_struct_X__ref_short_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , LvalueRef ::bind ( (  { get_148 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).as_pointer() ) , )
        };
    }
    pub fn visit_from_2_0_int__X_ptr__int__const_class_std_variant_int__short__ref_struct_X_ptrref(
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        v: LvalueRef<std_variant_int__short_>,
        rest: LvalueRef<Ptr<X>>,
    ) -> i32 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        let rest = rest.as_pointer();
        {
            if ({ std_variant_int__short_::index(LvalueRef::bind((v).clone())) })
                != (0_u64 as usize)
            {
                return {
                    std___cpp2rust_visitor_int__1_::visit_from_2_1_int__X_ptr__int__const_class_std_variant_int__short__ref_struct_X_ptrref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , )
                };
            }
        }
        return {
            std___cpp2rust_visitor_int__0_::visit_1_int__X_ptr__int__const_struct_X_ptrref_int_ref(
                RvalueRef::bind((f).clone()),
                LvalueRef::bind((rest).clone()),
                LvalueRef::bind(({ get_147(LvalueRef::bind((v).clone())) }).as_pointer()),
            )
        };
    }
    pub fn visit_from_2_1_int__X_ptr__int__const_class_std_variant_int__short__ref_struct_X_ptrref(
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        v: LvalueRef<std_variant_int__short_>,
        rest: LvalueRef<Ptr<X>>,
    ) -> i32 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        let rest = rest.as_pointer();
        {}
        return {
            std___cpp2rust_visitor_int__0_::visit_1_int__X_ptr__int__const_struct_X_ptrref_short_ref(
                RvalueRef::bind((f).clone()),
                LvalueRef::bind((rest).clone()),
                LvalueRef::bind(({ get_148(LvalueRef::bind((v).clone())) }).as_pointer()),
            )
        };
    }
    pub fn visit_from_2_0_int__X_ptr__int__const_class_std_variant_int__short__ref_struct_X_ref(
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        v: LvalueRef<std_variant_int__short_>,
        rest: LvalueRef<X>,
    ) -> i32 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        let rest = rest.as_pointer();
        {
            if ({ std_variant_int__short_::index(LvalueRef::bind((v).clone())) })
                != (0_u64 as usize)
            {
                return {
                    std___cpp2rust_visitor_int__1_::visit_from_2_1_int__X_ptr__int__const_class_std_variant_int__short__ref_struct_X_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , LvalueRef ::bind ( (rest ).clone() ) , )
                };
            }
        }
        return {
            std___cpp2rust_visitor_int__0_::visit_1_int__X_ptr__int__const_struct_X_ref_int_ref(
                RvalueRef::bind((f).clone()),
                LvalueRef::bind((rest).clone()),
                LvalueRef::bind(({ get_147(LvalueRef::bind((v).clone())) }).as_pointer()),
            )
        };
    }
    pub fn visit_from_2_1_int__X_ptr__int__const_class_std_variant_int__short__ref_struct_X_ref(
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        v: LvalueRef<std_variant_int__short_>,
        rest: LvalueRef<X>,
    ) -> i32 {
        let f = f.as_pointer();
        let v = v.as_pointer();
        let rest = rest.as_pointer();
        {}
        return {
            std___cpp2rust_visitor_int__0_::visit_1_int__X_ptr__int__const_struct_X_ref_short_ref(
                RvalueRef::bind((f).clone()),
                LvalueRef::bind((rest).clone()),
                LvalueRef::bind(({ get_148(LvalueRef::bind((v).clone())) }).as_pointer()),
            )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_visitor_int__0_ {}
impl std___cpp2rust_visitor_int__0_ {
    pub fn visit_1_int__X_ptr__int__const_class_std_reference_wrapper_struct_X__ref_short_ref(
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        args_1: LvalueRef<Ptr<X>>,
        args_2: LvalueRef<i16>,
    ) -> i32 {
        let f = f.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        {
            return {
                __invoke_24(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn visit_1_int__X_ptr__int__const_class_std_reference_wrapper_struct_X__ref_int_ref(
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        args_1: LvalueRef<Ptr<X>>,
        args_2: LvalueRef<i32>,
    ) -> i32 {
        let f = f.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        {
            return {
                __invoke_25(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn visit_1_int__X_ptr__int__const_struct_X_ptrref_short_ref(
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        args_1: LvalueRef<Ptr<X>>,
        args_2: LvalueRef<i16>,
    ) -> i32 {
        let f = f.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        {
            return {
                __invoke_26(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn visit_1_int__X_ptr__int__const_struct_X_ptrref_int_ref(
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        args_1: LvalueRef<Ptr<X>>,
        args_2: LvalueRef<i32>,
    ) -> i32 {
        let f = f.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        {
            return {
                __invoke_27(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn visit_1_int__X_ptr__int__const_struct_X_ref_short_ref(
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        args_1: LvalueRef<X>,
        args_2: LvalueRef<i16>,
    ) -> i32 {
        let f = f.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        {
            return {
                __invoke_28(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn visit_1_int__X_ptr__int__const_struct_X_ref_int_ref(
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
        args_1: LvalueRef<X>,
        args_2: LvalueRef<i32>,
    ) -> i32 {
        let f = f.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        {
            return {
                __invoke_23(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub fn visit_149(
    f: RvalueRef<DataMemberPointer>,
    variants: LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>,
) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let variants = variants.as_pointer();
    if ({
        std_variant_X__X_ptr__std_reference_wrapper_X__::valueless_by_exception(LvalueRef::bind(
            (variants).clone(),
        ))
    }) || (false)
    {
        std::process::abort();
    }
    return LvalueRef ::bind ( (  { std___cpp2rust_visitor_int_ref__1_::visit_1_int_X_ptr_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (variants ).clone() ) , ) }   ).as_pointer() ) ;
}
pub fn visit_150(
    f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>,
    variants_1: LvalueRef<std_variant_X__X_ptr__std_reference_wrapper_X__>,
    variants_2: LvalueRef<std_variant_int__short_>,
) -> i32 {
    let f = f.as_pointer();
    let variants_1 = variants_1.as_pointer();
    let variants_2 = variants_2.as_pointer();
    if ({
        std_variant_X__X_ptr__std_reference_wrapper_X__::valueless_by_exception(LvalueRef::bind(
            (variants_1).clone(),
        ))
    }) || (({
        std_variant_int__short_::valueless_by_exception(LvalueRef::bind((variants_2).clone()))
    }) || (false))
    {
        std::process::abort();
    }
    return {
        std___cpp2rust_visitor_int__2_::visit_1_int__X_ptr__int__const_class_std_variant_struct_X__struct_X_ptr__class_std_reference_wrapper_struct_X____ref_class_std_variant_int__short__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (variants_1 ).clone() ) , LvalueRef ::bind ( (variants_2 ).clone() ) , )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_istream_iterator_int__char__std_char_traits_char___long_ {
    #[offset(0)]
    #[byte_size(8)]
    stream_: Ptr<Stream>,
    #[offset(8)]
    value_: i32,
}
impl std_istream_iterator_int__char__std_char_traits_char___long_ {
    pub fn constructor_3(this: Ptr<Self>, stream: LvalueRef<Stream>) {
        let stream = stream.as_pointer();
        field!(this, stream_).write((stream).clone());
        field!(this, value_).write(0_i32);
        {
            std_istream_iterator_int__char__std_char_traits_char___long_::__read(LvalueRef::bind(
                this.clone(),
            ))
        };
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, value_));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_istream_iterator_int__char__std_char_traits_char___long_> {
        let this = this.as_pointer();
        {
            std_istream_iterator_int__char__std_char_traits_char___long_::__read(LvalueRef::bind(
                this.clone(),
            ))
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn __at_end(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(this, stream_).cloned()).is_null();
    }
    fn __read(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if (!((field!(this, stream_).cloned()).is_null()))
            && ((*match (field!(this, stream_).cloned(),) {
                (__tmp_0,) => field!(this, value_).with_mut(|__b0| {
                    __tmp_0.with_mut(|__v: &mut Stream| __v.extract(__b0));
                    (__tmp_0).clone()
                }),
            }
            .upgrade()
            .deref())
            .is_failed())
        {
            field!(this, stream_).write(Ptr::null());
        }
    }
}
impl IteratorTraits for std_istream_iterator_int__char__std_char_traits_char___long_ {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = InputIteratorTag;
}
pub fn operator_eq_151(
    it: LvalueRef<Const<std_istream_iterator_int__char__std_char_traits_char___long_>>,
    mut _a1: std_default_sentinel_t,
) -> bool {
    let it = it.const_cast();
    return {
        std_istream_iterator_int__char__std_char_traits_char___long_::__at_end(LvalueRef::bind(
            (it).clone(),
        ))
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std___cpp2rust_tree_link {
    #[offset(0)]
    #[byte_size(8)]
    pub parent: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    #[byte_size(8)]
    pub left: Ptr<std___cpp2rust_tree_link>,
    #[offset(16)]
    #[byte_size(8)]
    pub right: Ptr<std___cpp2rust_tree_link>,
    #[offset(24)]
    pub red: bool,
}
impl std___cpp2rust_tree_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tree_link {
    fn default() -> Self {
        {
            std___cpp2rust_tree_link {
                parent: Ptr::<std___cpp2rust_tree_link>::null(),
                left: Ptr::<std___cpp2rust_tree_link>::null(),
                right: Ptr::<std___cpp2rust_tree_link>::null(),
                red: true,
            }
        }
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<i32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(field_ptr!(this, value), ((args).clone()).bind_rvalue());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(8)]
    pub value: (Value<i32>, Value<i32>),
}
pub fn __cpp2rust_tree_next_152(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if !((field!(link, right).cloned()).is_null()) {
        link = field!(link, right).cloned();
        'loop_: while !((field!(link, left).cloned()).is_null()) {
            link = field!(link, left).cloned();
        }
        return (link).clone();
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(link, parent).cloned();
    'loop_: while { (link).clone() } == { field!(parent, right).cloned() } {
        link = (parent).clone();
        parent = field!(parent, parent).cloned();
    }
    return if { field!(link, right).cloned() } != { (parent).clone() } {
        (parent).clone()
    } else {
        (link).clone()
    };
}
pub fn __cpp2rust_tree_previous_153(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if (field!(link, red).read())
        && (((field!(link, parent).cloned()).is_null())
            || ({ field!(field!(link, parent).cloned(), parent).cloned() } == { (link).clone() }))
    {
        return field!(link, right).cloned();
    }
    if !((field!(link, left).cloned()).is_null()) {
        link = field!(link, left).cloned();
        'loop_: while !((field!(link, right).cloned()).is_null()) {
            link = field!(link, right).cloned();
        }
        return (link).clone();
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(link, parent).cloned();
    'loop_: while { (link).clone() } == { field!(parent, left).cloned() } {
        link = (parent).clone();
        parent = field!(parent, parent).cloned();
    }
    return (parent).clone();
}
pub fn __cpp2rust_tree_replace_154(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut from: Ptr<std___cpp2rust_tree_link>,
    mut to: Ptr<std___cpp2rust_tree_link>,
) {
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(from, parent).cloned();
    if { (parent).clone() } == { (header).clone() } {
        field!(header, parent).write((to).clone());
    } else if { (from).clone() } == { field!(parent, left).cloned() } {
        field!(parent, left).write((to).clone());
    } else {
        field!(parent, right).write((to).clone());
    }
    if !((to).is_null()) {
        field!(to, parent).write((parent).clone());
    }
}
pub fn __cpp2rust_tree_rotate_left_155(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
    field!(link, right).write(field!(up, left).cloned());
    if !((field!(up, left).cloned()).is_null()) {
        field!(field!(up, left).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_154((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_156(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, left).cloned();
    field!(link, left).write(field!(up, right).cloned());
    if !((field!(up, right).cloned()).is_null()) {
        field!(field!(up, right).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_154((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_157(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut parent: Ptr<std___cpp2rust_tree_link>,
    mut left: bool,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    field!(link, parent).write((parent).clone());
    field!(link, left).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, right).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, red).write(true);
    if { (parent).clone() } == { (header).clone() } {
        field!(header, parent).write((link).clone());
        field!(header, left).write((link).clone());
        field!(header, right).write((link).clone());
    } else if left {
        field!(parent, left).write((link).clone());
        if { (parent).clone() } == { field!(header, left).cloned() } {
            field!(header, left).write((link).clone());
        }
    } else {
        field!(parent, right).write((link).clone());
        if { (parent).clone() } == { field!(header, right).cloned() } {
            field!(header, right).write((link).clone());
        }
    }
    'loop_: while ({ (link).clone() } != { field!(header, parent).cloned() })
        && (field!(field!(link, parent).cloned(), red).read())
    {
        parent = field!(link, parent).cloned();
        let mut grandparent: Ptr<std___cpp2rust_tree_link> = field!(parent, parent).cloned();
        let mut parent_left: bool = { (parent).clone() } == { field!(grandparent, left).cloned() };
        let mut uncle: Ptr<std___cpp2rust_tree_link> = if parent_left {
            field!(grandparent, right).cloned()
        } else {
            field!(grandparent, left).cloned()
        };
        if (!((uncle).is_null())) && (field!(uncle, red).read()) {
            field!(parent, red).write(false);
            field!(uncle, red).write(false);
            field!(grandparent, red).write(true);
            link = (grandparent).clone();
            continue 'loop_;
        }
        if parent_left {
            if { (link).clone() } == { field!(parent, right).cloned() } {
                {
                    __cpp2rust_tree_rotate_left_155((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_right_156((header).clone(), (grandparent).clone())
            };
        } else {
            if { (link).clone() } == { field!(parent, left).cloned() } {
                {
                    __cpp2rust_tree_rotate_right_156((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_left_155((header).clone(), (grandparent).clone())
            };
        }
    }
    field!(field!(header, parent).cloned(), red).write(false);
}
pub fn __cpp2rust_tree_is_black_158(mut link: Ptr<std___cpp2rust_tree_link>) -> bool {
    return ((link).is_null()) || (!(field!(link, red).read()));
}
pub fn __cpp2rust_tree_erase_159(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    if { (link).clone() } == { field!(header, left).cloned() } {
        let __rhs = if { field!(header, left).cloned() } == { field!(header, right).cloned() } {
            (header).clone()
        } else {
            { __cpp2rust_tree_next_152((link).clone()) }
        };
        field!(header, left).write(__rhs);
        if { field!(header, left).cloned() } == { (header).clone() } {
            field!(header, right).write((header).clone());
        }
    } else if { (link).clone() } == { field!(header, right).cloned() } {
        let __rhs = { __cpp2rust_tree_previous_153((link).clone()) };
        field!(header, right).write(__rhs);
    }
    let mut child: Ptr<std___cpp2rust_tree_link> = Ptr::<std___cpp2rust_tree_link>::null();
    let mut parent: Ptr<std___cpp2rust_tree_link> = Ptr::<std___cpp2rust_tree_link>::null();
    let mut was_black: bool = false;
    if ((field!(link, left).cloned()).is_null()) || ((field!(link, right).cloned()).is_null()) {
        child = if !((field!(link, left).cloned()).is_null()) {
            field!(link, left).cloned()
        } else {
            field!(link, right).cloned()
        };
        parent = field!(link, parent).cloned();
        was_black = !(field!(link, red).read());
        {
            __cpp2rust_tree_replace_154((header).clone(), (link).clone(), (child).clone())
        };
    } else {
        let mut next: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
        'loop_: while !((field!(next, left).cloned()).is_null()) {
            next = field!(next, left).cloned();
        }
        child = field!(next, right).cloned();
        was_black = !(field!(next, red).read());
        if { field!(next, parent).cloned() } == { (link).clone() } {
            parent = (next).clone();
        } else {
            parent = field!(next, parent).cloned();
            {
                __cpp2rust_tree_replace_154((header).clone(), (next).clone(), (child).clone())
            };
            field!(next, right).write(field!(link, right).cloned());
            field!(field!(next, right).cloned(), parent).write((next).clone());
        }
        ({ __cpp2rust_tree_replace_154((header).clone(), (link).clone(), (next).clone()) });
        field!(next, left).write(field!(link, left).cloned());
        field!(field!(next, left).cloned(), parent).write((next).clone());
        field!(next, red).write(field!(link, red).read());
    }
    if !(was_black) {
        return;
    }
    'loop_: while ({ (child).clone() } != { field!(header, parent).cloned() })
        && ({ __cpp2rust_tree_is_black_158((child).clone()) })
    {
        if { (child).clone() } == { field!(parent, left).cloned() } {
            let mut sibling: Ptr<std___cpp2rust_tree_link> = field!(parent, right).cloned();
            if field!(sibling, red).read() {
                field!(sibling, red).write(false);
                field!(parent, red).write(true);
                {
                    __cpp2rust_tree_rotate_left_155((header).clone(), (parent).clone())
                };
                sibling = field!(parent, right).cloned();
            }
            if ({ __cpp2rust_tree_is_black_158(field!(sibling, left).cloned()) })
                && ({ __cpp2rust_tree_is_black_158(field!(sibling, right).cloned()) })
            {
                field!(sibling, red).write(true);
                child = (parent).clone();
                parent = field!(parent, parent).cloned();
                continue 'loop_;
            }
            if { __cpp2rust_tree_is_black_158(field!(sibling, right).cloned()) } {
                field!(field!(sibling, left).cloned(), red).write(false);
                field!(sibling, red).write(true);
                {
                    __cpp2rust_tree_rotate_right_156((header).clone(), (sibling).clone())
                };
                sibling = field!(parent, right).cloned();
            }
            field!(sibling, red).write(field!(parent, red).read());
            field!(parent, red).write(false);
            field!(field!(sibling, right).cloned(), red).write(false);
            {
                __cpp2rust_tree_rotate_left_155((header).clone(), (parent).clone())
            };
        } else {
            let mut sibling: Ptr<std___cpp2rust_tree_link> = field!(parent, left).cloned();
            if field!(sibling, red).read() {
                field!(sibling, red).write(false);
                field!(parent, red).write(true);
                {
                    __cpp2rust_tree_rotate_right_156((header).clone(), (parent).clone())
                };
                sibling = field!(parent, left).cloned();
            }
            if ({ __cpp2rust_tree_is_black_158(field!(sibling, left).cloned()) })
                && ({ __cpp2rust_tree_is_black_158(field!(sibling, right).cloned()) })
            {
                field!(sibling, red).write(true);
                child = (parent).clone();
                parent = field!(parent, parent).cloned();
                continue 'loop_;
            }
            if { __cpp2rust_tree_is_black_158(field!(sibling, left).cloned()) } {
                field!(field!(sibling, right).cloned(), red).write(false);
                field!(sibling, red).write(true);
                {
                    __cpp2rust_tree_rotate_left_155((header).clone(), (sibling).clone())
                };
                sibling = field!(parent, left).cloned();
            }
            field!(sibling, red).write(field!(parent, red).read());
            field!(parent, red).write(false);
            field!(field!(sibling, left).cloned(), red).write(false);
            {
                __cpp2rust_tree_rotate_right_156((header).clone(), (parent).clone())
            };
        }
        break;
    }
    if !((child).is_null()) {
        field!(child, red).write(false);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_152(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = { __cpp2rust_tree_next_152(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(field!(other, __link_).cloned());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_160(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_int_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<i32>, Value<i32>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<i32>, Value<i32>)> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::insert_43_const_struct_std_pair_const_int__int__ptr_0 ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_50 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn get_allocator ( this: LvalueRef<Const<Self>> , __return: Ptr< CxxAllocator<(Value<i32>, Value<i32>)> > , ) { let this = this.const_cast(); __return .write ( Default::default() ) ;
return ;
;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn insert_37 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > , value: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() ,   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_79_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , value: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let value = value.const_cast(); { return { temporary!(__tmp_1: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_1,   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::insert_37 ( LvalueRef::bind(this.clone()) , __tmp_1.as_pointer() , LvalueRef ::bind ( (value ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } pub fn extract_51 ( this: LvalueRef<Self> , __return: Ptr< std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > , key: LvalueRef<Const<i32 >>, ) { let this = this.as_pointer(); let key = key.const_cast(); let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::find_56 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   )) ;
;
;
if { temporary!(__tmp_2: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_2 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))); operator_eq_160 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_2.as_pointer() ) , ) }   } { __return .write ( <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() ) ;
return ;
;
} std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_2(__return.clone(),   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__detach ( LvalueRef::bind(this.clone()) , { (*position.borrow()) . __link_ .clone() } , ) }   , LvalueRef::bind(field_ptr!(this , allocator_) )) ;
return ;
;
} pub fn find_56 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__find_85_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_83_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn __detach ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.as_pointer();   { __cpp2rust_tree_erase_159 ( field!(this , header_).cloned() , (link ).clone() , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_49 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_51 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { temporary!(__tmp_3 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_eq_160 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_3.as_pointer() ) , ) }   ) } { 'for_body: { { temporary!(__tmp_4: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_79_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return (parent ).clone() ;
} previous =   { __cpp2rust_tree_previous_153 ( (parent ).clone() , ) }   ;
} return if   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_157 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ =   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_5: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_5,   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_5.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_79_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return (top ).clone() ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} pub fn insert_43_const_struct_std_pair_const_int__int__ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< (Value<i32>, Value<i32>) > , mut last : Ptr< (Value<i32>, Value<i32>) > , ) { let this = this.as_pointer(); 'loop_: while  { (first ).clone() } != { (last ).clone() }  { { { temporary!(__tmp_6: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::insert_40 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (first ).clone() ) , ) }   } ;
} first . prefix_inc () ;
} } fn __new_79_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_47 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_79_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_48 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_83_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return (bound ).clone() ;
} fn __find_85_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_83_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
return if (  { (bound ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (bound ).clone() , ) }   ).const_cast() ) , ) }   ) { field!(this , header_).cloned() } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_54 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_52 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_53 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ , }
impl std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ {
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_11(
        this: Ptr<Self>,
        __a0: ParameterObject<CxxInitializerList<(Value<i32>, Value<i32>)>>,
    ) {
        let __a0 = __a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(__a0) ) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct X {
    #[offset(0)]
    pub n: i32,
}
impl X {
    pub fn sum(this: LvalueRef<Const<Self>>, mut i: i32) -> i32 {
        let this = this.const_cast();
        return i + field!(this, n).read();
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        m,
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___,
        |m| {
            temporary!(__tmp_8: Value<Box<[ (Value<i32>, Value<i32>) ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_7: Value<CxxInitializerList<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_11(m.clone(), ParameterObject::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_8 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new( 1  )), Rc::new(RefCell::new( 10  ))) , (Rc::new(RefCell::new( 2  )), Rc::new(RefCell::new( 20  ))) , ] ) ))).decay()  , 2) )))) )
        }
    );
    object!(node,  std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  , |node| { temporary!(__tmp_9: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_9 = Rc::new(RefCell::new(1 ))); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::extract_51 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , node.clone() , LvalueRef ::bind ( __tmp_9.as_pointer() ) , ) }    });
    {
        temporary!(__tmp_12: Value<CxxAllocator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<CxxAllocator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<CxxAllocator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<CxxAllocator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_11 = {
                        {
                            temporary!(__tmp_12, {
                                std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::get_allocator ( LvalueRef::bind(node .as_pointer() ) , __tmp_12.as_pointer() , )
                            });
                            temporary!(__tmp_13, {
                                std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::get_allocator ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , __tmp_13.as_pointer() , )
                            });
                            allocator_operator_EqualEqual_161(
                                LvalueRef::bind(__tmp_12.as_pointer()),
                                LvalueRef::bind(__tmp_13.as_pointer()),
                            )
                        }
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_11));
                    libcc2rs::cout()
                },
                {
                    !({
                        temporary!(__tmp_15, {
                            std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::get_allocator ( LvalueRef::bind(node .as_pointer() ) , __tmp_15.as_pointer() , )
                        });
                        temporary!(__tmp_16, {
                            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::get_allocator ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , __tmp_16.as_pointer() , )
                        });
                        allocator_operator_EqualEqual_161(
                            LvalueRef::bind(__tmp_15.as_pointer()),
                            LvalueRef::bind(__tmp_16.as_pointer()),
                        )
                    })
                },
            ) {
                (__tmp_10, mut __tmp_14) => {
                    __tmp_10.with_mut(|__v: &mut Stream| __v.put(__tmp_14));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    assign!(node = RvalueRef(node));
    {
        {
            let mut __tmp_17 = {
                {
                    std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::empty ( LvalueRef::bind(node .as_pointer() ) , )
                }
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_17));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        temporary!(__tmp_19: Value<Box<[ std_chars_format ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_18: Value<CxxInitializerList<std_chars_format> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<std_chars_format>> = temporary!(
            __tmp_18 = Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_19 = Rc::new(RefCell::new(Box::<[_]>::from([
                        std_chars_format_hex,
                        std_chars_format_general,
                        std_chars_format_fixed,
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
            {
                temporary!(__tmp_21: Value<Box<[ Ptr< i8 > ]> > = Rc::new(RefCell::new((0..5).map(|_| ZeroInitialization::zero_init()).collect())));
                temporary!(__tmp_20: Value<CxxInitializerList<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                let __range2: Ptr<CxxInitializerList<Ptr<i8>>> = temporary!(
                    __tmp_20 = Rc::new(RefCell::new(CxxInitializerList::new(
                        temporary!(
                            __tmp_21 = Rc::new(RefCell::new(Box::<[_]>::from([
                                Ptr::<i8>::from_string_literal(b"inf"),
                                Ptr::<i8>::from_string_literal(b"-INFINITY"),
                                Ptr::<i8>::from_string_literal(b"nan"),
                                Ptr::<i8>::from_string_literal(b"1.5"),
                                Ptr::<i8>::from_string_literal(b"a.8"),
                            ])))
                        )
                        .decay(),
                        5
                    )))
                );
                let __begin2: Value<Ptr<Ptr<i8>>> =
                    Rc::new(RefCell::new({ (*__range2.upgrade().deref()).begin() }));
                let __end2: Value<Ptr<Ptr<i8>>> =
                    Rc::new(RefCell::new({ (*__range2.upgrade().deref()).end() }));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
                        let mut __bytes = ({ (*__begin2.borrow()).read() }).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }));
                    let _dtor_s = DestroyGuard::new(&s);
                    let d: Value<f64> = Rc::new(RefCell::new(3_f64));
                    let mut r: std_from_chars_result = {
                        from_chars_10(
                            s.decay(),
                            { (s.decay()).offset(((*s.borrow()).len() - 1) as isize) },
                            LvalueRef::bind(d.as_pointer()),
                            f,
                        )
                    };
                    {
                        {
                            {
                                match (
                                    {
                                        let mut __tmp_23 = { r.ec == <std_errc>::default() };
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put(__tmp_23));
                                        libcc2rs::cout()
                                    },
                                    { ((r.ptr).clone() - (s.decay())) as i64 },
                                ) {
                                    (__tmp_22, mut __tmp_24) => {
                                        __tmp_22.with_mut(|__v: &mut Stream| __v.put(__tmp_24));
                                    }
                                };
                                {
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                                }
                            };
                            {
                                libcc2rs::cout()
                                    .with_mut(|__v: &mut Stream| __v.put({ *d.borrow() }));
                            }
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
                        }
                    };
                }
            }
        }
    }
    let p1: Value<ExceptionPtr> = Rc::new(RefCell::new({ make_exception_ptr_162(4) }));
    let _dtor_p1 = DestroyGuard::new(&p1);
    let p2: Value<ExceptionPtr> = Rc::new(RefCell::new(ExceptionPtr::default()));
    let _dtor_p2 = DestroyGuard::new(&p2);
    {
        (*p2.borrow_mut()) = { ::std::mem::take(&mut (*p1.borrow_mut())) };
    };
    {
        temporary!(__tmp_27: Value<ExceptionPtr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<ExceptionPtr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_26 = {
                        (*p1.borrow())
                            == (*temporary!(
                                __tmp_27 = Rc::new(RefCell::new(ExceptionPtr::default()))
                            )
                            .upgrade()
                            .deref())
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_26));
                    libcc2rs::cout()
                },
                {
                    (*p2.borrow())
                        == (*temporary!(__tmp_29 = Rc::new(RefCell::new(ExceptionPtr::default())))
                            .upgrade()
                            .deref())
                },
            ) {
                (__tmp_25, mut __tmp_28) => {
                    __tmp_25.with_mut(|__v: &mut Stream| __v.put(__tmp_28));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    (*p1.borrow_mut()) = (*p2.borrow()).clone();
    {
        {
            let mut __tmp_30 = { (*p1.borrow()) == (*p2.borrow()) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_30));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(mut v, CxxVector<i32>, |v| CxxVector::construct(
        v,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).begin()));
    object!(ci, RandomAccessIterator<i32>, |ci| Constructor::construct(
        ci.clone(),
        (((Rc::new(RefCell::new((v).begin()))).as_pointer()).bind_lvalue_const(),)
    ));
    {
        match (
            match (
                match (
                    match (
                        {
                            let mut __tmp_35 = {
                                !(Cpp17EqualityComparable::is_equal(
                                    (it.as_pointer()).bind_lvalue_const(),
                                    (ci.as_pointer()).bind_lvalue_const(),
                                ))
                            };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_35));
                            libcc2rs::cout()
                        },
                        {
                            !(Cpp17EqualityComparable::is_equal(
                                (ci.as_pointer()).bind_lvalue_const(),
                                (it.as_pointer()).bind_lvalue_const(),
                            ))
                        },
                    ) {
                        (__tmp_34, mut __tmp_36) => {
                            __tmp_34.with_mut(|__v: &mut Stream| __v.put(__tmp_36));
                            (__tmp_34).clone()
                        }
                    },
                    {
                        Cpp17EqualityComparable::is_equal(
                            (ci.as_pointer()).bind_lvalue_const(),
                            (it.as_pointer()).bind_lvalue_const(),
                        )
                    },
                ) {
                    (__tmp_33, mut __tmp_37) => {
                        __tmp_33.with_mut(|__v: &mut Stream| __v.put(__tmp_37));
                        (__tmp_33).clone()
                    }
                },
                {
                    libcc2rs::is_lt({
                        __normal_iterator_operator_Spaceship_163(
                            LvalueRef::bind(it.as_pointer()),
                            LvalueRef::bind(ci.as_pointer()),
                        )
                    })
                },
            ) {
                (__tmp_32, mut __tmp_38) => {
                    __tmp_32.with_mut(|__v: &mut Stream| __v.put(__tmp_38));
                    (__tmp_32).clone()
                }
            },
            {
                ({
                    __normal_iterator_operator_Minus_164(
                        LvalueRef::bind(ci.as_pointer()),
                        LvalueRef::bind(it.as_pointer()),
                    )
                }) as i64
            },
        ) {
            (__tmp_31, mut __tmp_39) => {
                __tmp_31.with_mut(|__v: &mut Stream| __v.put(__tmp_39));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    let x: Value<X> = Rc::new(RefCell::new(X { n: 4 }));
    object!(
        vobj,
        std_variant_X__X_ptr__std_reference_wrapper_X__,
        |vobj| {
            temporary!(__tmp_40: Value<X > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_variant_X__X_ptr__std_reference_wrapper_X__::constructor_4_1(
                vobj.clone(),
                RvalueRef::bind(temporary!(__tmp_40 = Rc::new(RefCell::new(X { n: 1 })))),
            )
        }
    );
    {
        temporary!(__tmp_42: Value<DataMemberPointer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __tmp_41 = {
                ({
                    temporary!(
                        __tmp_42 = Rc::new(RefCell::new(DataMemberPointer::from_offset(
                            offset_of_field!(X, n) as isize
                        )))
                    );
                    visit_149(
                        RvalueRef::bind(__tmp_42.as_pointer()),
                        LvalueRef::bind(vobj.as_pointer()),
                    )
                })
                .as_pointer()
                .read()
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_41));
        }
    };
    object!(varg, std_variant_int__short_, |varg| {
        temporary!(__tmp_43: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_variant_int__short_::constructor_4_1(
            varg.clone(),
            RvalueRef::bind(temporary!(__tmp_43 = Rc::new(RefCell::new(2)))),
        )
    });
    {
        temporary!(__tmp_45: Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<Const<X >>,i32 ,) -> i32 > > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __tmp_44 = {
                {
                    temporary!(
                        __tmp_45 = Rc::new(RefCell::new(MemberFunctionPointer::new(FnPtr::<
                            fn(LvalueRef<Const<X>>, i32) -> i32,
                        >::new(
                            X::sum
                        ))))
                    );
                    visit_150(
                        RvalueRef::bind(__tmp_45.as_pointer()),
                        LvalueRef::bind(vobj.as_pointer()),
                        LvalueRef::bind(varg.as_pointer()),
                    )
                }
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_44));
        }
    };
    {
        temporary!(__tmp_46: Value<Ptr< X > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_46 = Rc::new(RefCell::new(x.as_pointer())));
            std_variant_X__X_ptr__std_reference_wrapper_X__::operator_assign_11_struct_X_ptr_0_1_0(
                LvalueRef::bind(vobj.as_pointer()),
                RvalueRef::bind(__tmp_46.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_49: Value<DataMemberPointer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_51: Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<Const<X >>,i32 ,) -> i32 > > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_48 = {
                    ({
                        temporary!(
                            __tmp_49 = Rc::new(RefCell::new(DataMemberPointer::from_offset(
                                offset_of_field!(X, n) as isize
                            )))
                        );
                        visit_149(
                            RvalueRef::bind(__tmp_49.as_pointer()),
                            LvalueRef::bind(vobj.as_pointer()),
                        )
                    })
                    .as_pointer()
                    .read()
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_48));
                libcc2rs::cout()
            },
            {
                {
                    temporary!(
                        __tmp_51 = Rc::new(RefCell::new(MemberFunctionPointer::new(FnPtr::<
                            fn(LvalueRef<Const<X>>, i32) -> i32,
                        >::new(
                            X::sum
                        ))))
                    );
                    visit_150(
                        RvalueRef::bind(__tmp_51.as_pointer()),
                        LvalueRef::bind(vobj.as_pointer()),
                        LvalueRef::bind(varg.as_pointer()),
                    )
                }
            },
        ) {
            (__tmp_47, mut __tmp_50) => {
                __tmp_47.with_mut(|__v: &mut Stream| __v.put(__tmp_50));
            }
        }
    };
    {
        temporary!(__tmp_52: Value<Ptr<X> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_52 = Rc::new(RefCell::new({ ref_165(LvalueRef::bind(x.as_pointer()),) }))
            );
            std_variant_X__X_ptr__std_reference_wrapper_X__ :: operator_assign_11_class_std_reference_wrapper_struct_X__0_2_0 ( LvalueRef::bind(vobj .as_pointer() ) , RvalueRef ::bind ( __tmp_52.as_pointer() ) , )
        }
    };
    (*x.borrow_mut()).n = 7;
    {
        temporary!(__tmp_55: Value<DataMemberPointer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_57: Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<Const<X >>,i32 ,) -> i32 > > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_54 = {
                        ({
                            temporary!(
                                __tmp_55 = Rc::new(RefCell::new(DataMemberPointer::from_offset(
                                    offset_of_field!(X, n) as isize
                                )))
                            );
                            visit_149(
                                RvalueRef::bind(__tmp_55.as_pointer()),
                                LvalueRef::bind(vobj.as_pointer()),
                            )
                        })
                        .as_pointer()
                        .read()
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_54));
                    libcc2rs::cout()
                },
                {
                    {
                        temporary!(
                            __tmp_57 = Rc::new(RefCell::new(MemberFunctionPointer::new(FnPtr::<
                                fn(LvalueRef<Const<X>>, i32) -> i32,
                            >::new(
                                X::sum
                            ))))
                        );
                        visit_150(
                            RvalueRef::bind(__tmp_57.as_pointer()),
                            LvalueRef::bind(vobj.as_pointer()),
                            LvalueRef::bind(varg.as_pointer()),
                        )
                    }
                },
            ) {
                (__tmp_53, mut __tmp_56) => {
                    __tmp_53.with_mut(|__v: &mut Stream| __v.put(__tmp_56));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    let in_: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_58: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (temporary!(
            __tmp_58 = Rc::new(RefCell::new({
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"3 4 5")).to_c_bytes();
                __bytes.push(0);
                __bytes
            }))
        ))
        .with_mut(|__b0| {
            Stream::from_bytes(
                string_bytes(&std::mem::replace(__b0, vec![0])),
                (Stream::IN) | Stream::IN,
            )
        })
    }));
    let _dtor_in_ = DestroyGuard::new(&in_);
    let mut total: i32 = 0;
    {
        object!(
            i,
            std_istream_iterator_int__char__std_char_traits_char___long_::constructor_3(
                LvalueRef::bind(in_.as_pointer())
            )
        );
        'loop_: while !({
            operator_eq_151(
                LvalueRef::bind(i.as_pointer()),
                default_sentinel_3.with(|rc| *rc.borrow()),
            )
        }) {
            'for_body: {
                total += ({
                    std_istream_iterator_int__char__std_char_traits_char___long_::operator_deref(
                        LvalueRef::bind(i.as_pointer()),
                    )
                })
                .const_cast()
                .read();
            }
            std_istream_iterator_int__char__std_char_traits_char___long_::operator_inc_6(
                LvalueRef::bind(i.as_pointer()),
            );
        }
    }
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(total));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        temporary!(__tmp_63: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_64: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_62: Value<std_tuple_int__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_65: Value<Box<[i32]> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_67: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_68: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_66: Value<std_tuple_int__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_69: Value<Box<[i32]> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_71: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_72: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_70: Value<std_tuple_int__long_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_73: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match ({
                    let mut __tmp_61 = {
                        {
                            temporary!(
                                __tmp_62,
                                std_tuple_int__int_::constructor_3_1(
                                    __tmp_62.as_pointer(),
                                    RvalueRef::bind(temporary!(
                                        __tmp_63 = Rc::new(RefCell::new(1))
                                    )),
                                    RvalueRef::bind(temporary!(
                                        __tmp_64 = Rc::new(RefCell::new(2))
                                    ))
                                )
                            );
                            temporary!(
                                __tmp_65 = Rc::new(RefCell::new(Box::<[i32]>::from([1, 2,])))
                            );
                            operator_eq_44(
                                LvalueRef::bind(__tmp_62.as_pointer()),
                                LvalueRef::bind(__tmp_65.as_pointer()),
                            )
                        }
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_61));
                    libcc2rs::cout()
                },)
                {
                    (__tmp_60,) => {
                        __tmp_60.with_mut(|__v: &mut Stream| {
                            __v.put(libcc2rs::is_lt({
                                temporary!(
                                    __tmp_66,
                                    std_tuple_int__int_::constructor_3_1(
                                        __tmp_66.as_pointer(),
                                        RvalueRef::bind(temporary!(
                                            __tmp_67 = Rc::new(RefCell::new(1))
                                        )),
                                        RvalueRef::bind(temporary!(
                                            __tmp_68 = Rc::new(RefCell::new(2))
                                        ))
                                    )
                                );
                                temporary!(
                                    __tmp_69 = Rc::new(RefCell::new(Box::<[i32]>::from([1, 3,])))
                                );
                                operator_cmp_46(
                                    LvalueRef::bind(__tmp_66.as_pointer()),
                                    LvalueRef::bind(__tmp_69.as_pointer()),
                                )
                            }))
                        });
                        (__tmp_60).clone()
                    }
                },
            ) {
                (__tmp_59,) => {
                    __tmp_59.with_mut(|__v: &mut Stream| {
                        __v.put({
                            temporary!(
                                __tmp_70,
                                std_tuple_int__long_::constructor_3_1(
                                    __tmp_70.as_pointer(),
                                    RvalueRef::bind(temporary!(
                                        __tmp_71 = Rc::new(RefCell::new(1))
                                    )),
                                    RvalueRef::bind(temporary!(
                                        __tmp_72 = Rc::new(RefCell::new(2_i64))
                                    ))
                                )
                            );
                            temporary!(
                                __tmp_73 = Rc::new(RefCell::new((
                                    Rc::new(RefCell::new(1)),
                                    Rc::new(RefCell::new(2))
                                )))
                            );
                            operator_eq_45(
                                LvalueRef::bind(__tmp_70.as_pointer()),
                                LvalueRef::bind(__tmp_73.as_pointer()),
                            )
                        })
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    0
}
pub fn make_exception_ptr_162(mut object: i32) -> ExceptionPtr {
    match ::libcc2rs::catch::<()>(&["..."], || {
        ::libcc2rs::throw(Ptr::alloc(object), "int", [("i", |__p| Box::new(__p))]);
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
pub fn ref_165(object: LvalueRef<X>) -> Ptr<X> {
    let object = object.as_pointer();
    return ((object).clone()).bind_lvalue().as_pointer();
}
pub fn raw_address_166(object: LvalueRef<Ptr<X>>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_167(object: LvalueRef<Ptr<X>>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_168(
    object: LvalueRef<std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__>,
) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn allocator_operator_EqualEqual_161(
    _a0: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    _a1: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn construct_at_56(mut location: Ptr<Ptr<X>>, args: RvalueRef<Ptr<X>>) -> Ptr<Ptr<X>> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_166(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Ptr<X>>();
            (__p.clone()).write(args.read());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_58(mut location: Ptr<Ptr<X>>, args: RvalueRef<Ptr<X>>) -> Ptr<Ptr<X>> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_167(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Ptr<X>>();
            (__p.clone()).write((*args.upgrade().deref()).clone());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_169(
    mut location: Ptr<std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__>,
    args_1: LvalueRef<Const<std_in_place_index_t_1_>>,
    args_2: RvalueRef<Ptr<X>>,
) -> Ptr<std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__> {
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = ({ raw_address_168(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__>(
            );
            std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__::construct_2(
                __p.clone(),
                { *args_1.upgrade().deref() },
                RvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_170(
    mut location: Ptr<std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__>,
    args_1: LvalueRef<Const<std_in_place_index_t_2_>>,
    args_2: RvalueRef<Ptr<X>>,
) -> Ptr<std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__> {
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = ({ raw_address_168(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__>(
            );
            std___cpp2rust_union_true__X__X_ptr__std_reference_wrapper_X__::construct_3(
                __p.clone(),
                { *args_1.upgrade().deref() },
                RvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __normal_iterator_operator_Spaceship_163(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(({
            __normal_iterator_operator_Minus_171(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind((b).clone()),
            )
        }) as i64),
        &(0_i64),
    ));
}
pub fn __normal_iterator_operator_Minus_164(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_75: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_76: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_76,
                Constructor::construct(__tmp_76.as_pointer(), (((a).clone()).bind_lvalue_const(),))
            );
            match (temporary!(
                __tmp_75,
                Constructor::construct(__tmp_75.as_pointer(), (((b).clone()).bind_lvalue_const(),))
            ),)
            {
                (__tmp_74,) => {
                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                    Subtraction::subtraction(
                        __r.as_pointer(),
                        (__tmp_76.as_pointer()).bind_lvalue_const(),
                        ((__tmp_74).clone()).bind_lvalue_const(),
                    );
                    __r.as_pointer().read()
                }
            }
        }
    };
}
pub fn __normal_iterator_operator_Minus_171(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_78: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_79: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_79,
                Constructor::construct(__tmp_79.as_pointer(), (((b).clone()).bind_lvalue_const(),))
            );
            match (temporary!(
                __tmp_78,
                Constructor::construct(__tmp_78.as_pointer(), (((a).clone()).bind_lvalue_const(),))
            ),)
            {
                (__tmp_77,) => {
                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                    Subtraction::subtraction(
                        __r.as_pointer(),
                        ((__tmp_77).clone()).bind_lvalue_const(),
                        (__tmp_79.as_pointer()).bind_lvalue_const(),
                    );
                    __r.as_pointer().read()
                }
            }
        }
    };
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl CopyAssignable for std_tuple_int__int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int__long_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__long_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__long_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__long_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = in_place_index_1.with(|_| ());
    let _ = in_place_index_2.with(|_| ());
    let _ = default_sentinel_3.with(|_| ());
    let _ = variant_npos_59.with(|_| ());
    let _ = __trivial_60.with(|_| ());
    let _ = __copies_64.with(|_| ());
    let _ = __moves_68.with(|_| ());
    let _ = __copy_assigns_72.with(|_| ());
    let _ = __move_assigns_76.with(|_| ());
    let _ = __trivial_82.with(|_| ());
    let _ = __copies_85.with(|_| ());
    let _ = __moves_88.with(|_| ());
    let _ = __copy_assigns_91.with(|_| ());
    let _ = __move_assigns_94.with(|_| ());
    let _ = variant_size_v_97.with(|_| ());
    let _ = variant_size_v_99.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_101.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_103.with(|_| ());
    let _ = __cpp2rust_is_made_first_104.with(|_| ());
    let _ = __cpp2rust_is_made_first_108.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_63.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_62.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_61.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_84.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_83.with(|_| ());
}
