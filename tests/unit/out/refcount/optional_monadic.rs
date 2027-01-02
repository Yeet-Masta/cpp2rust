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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_t {}
thread_local!(
    pub static in_place_0: Value<std_in_place_t> =
        Rc::new(RefCell::new(<std_in_place_t>::default()));
);
thread_local!(
    pub static in_place_index_1: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
pub fn operator_eq_2(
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
pub fn __charconv_digit_3(mut c: i8, mut base: i32) -> i32 {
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
pub fn from_chars_4(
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
            let mut digit: i32 = { __charconv_digit_3(p.read(), base) };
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
pub fn __cpp2rust_invoke_memfun_ref_5(
    f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<M>>) -> i32>>>,
    object: LvalueRef<Const<M>>,
) -> i32 {
    let f = f.as_pointer();
    let object = object.const_cast();
    return { (f.read()).call(LvalueRef::bind((object).clone())) };
}
pub fn __invoke_6(
    f: RvalueRef<FnPtr<fn(i32) -> std_optional_double_>>,
    args: RvalueRef<i32>,
) -> std_optional_double_ {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return { ({ (*f.upgrade().deref()).clone() }).call(args.read()) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_7(
    __return: Ptr<Vec<i8>>,
    f: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>, f64)>>,
    args: RvalueRef<f64>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() }).call(__return.clone(), args.read())
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_8(
    f: RvalueRef<FnPtr<fn(ParameterObject<std_unique_ptr_int__std_default_delete_int__>) -> i32>>,
    args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return {
            temporary!(__tmp_0: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_0,
                    std_unique_ptr_int__std_default_delete_int__::constructor_6(
                        __tmp_0.as_pointer(),
                        RvalueRef::bind((args).clone())
                    )
                );
                ({ (*f.upgrade().deref()).clone() })
                    .call(ParameterObject::bind(__tmp_0.as_pointer()))
            }
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_9(
    __return: Ptr<Pinned>,
    f: RvalueRef<FnPtr<fn(Ptr<Pinned>, i32)>>,
    args: LvalueRef<i32>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() }).call(__return.clone(), args.read())
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_10(
    f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<M>>) -> i32>>>,
    args: LvalueRef<Const<M>>,
) -> i32 {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        {
            return {
                __cpp2rust_invoke_memfun_ref_5(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_11(
    f: RvalueRef<FnPtr<fn(LvalueRef<Const<M>>) -> i32>>,
    args: LvalueRef<Const<M>>,
) -> i32 {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        return { ({ (*f.upgrade().deref()).clone() }).call(LvalueRef::bind((args).clone())) };
    }
    panic!("ub: non-void function does not return a value")
}
thread_local!(
    pub static disable_sized_range_12: Value<bool> = Rc::new(RefCell::new(false));
);
pub fn __cpp2rust_construct_13(object: LvalueRef<Vec<i8>>, args: RvalueRef<Vec<i8>>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_14((object).clone(), RvalueRef::bind((args).clone()))
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_int_ {}
impl std_default_delete_int_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(::std::mem::size_of::<i32>() > 0_usize, "sizeof(T) > 0");;
        p.delete();
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i32>,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_int_> =
            Rc::new(RefCell::new(<std_default_delete_int_>::default()));
        std_default_delete_int_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_4_1(
            field_ptr!(this, data_),
            {
                std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            },
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(field!(this, data_), pointer_).cloned());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        return (p).clone();
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
pub fn make_unique_15(
    __return: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return.clone(),
        Ptr::alloc(args.read()),
    );
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_nullopt_t {}
impl std_nullopt_t {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: i32) {}
}
thread_local!(
    pub static nullopt_16: Value<std_nullopt_t> = Rc::new(RefCell::new({
        let __v: Value<std_nullopt_t> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_nullopt_t::constructor_1(__v.as_pointer(), 0);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
impl std_optional_int_ {
    pub fn constructor_6_1(this: Ptr<Self>, value: RvalueRef<i32>) {
        let value = value.as_pointer();
        std_cpp2rust_optional_storage_int__true_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
    }
}
impl std_optional_int_ {
    fn constructor_11_2(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_t,
        f: RvalueRef<
            FnPtr<fn(ParameterObject<std_unique_ptr_int__std_default_delete_int__>) -> i32>,
        >,
        value: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let f = f.as_pointer();
        let value = value.as_pointer();
        std_cpp2rust_optional_storage_int__true_::constructor_3_2(
            field_ptr!(this, __base),
            <std_cpp2rust_invoke_t>::default(),
            RvalueRef::bind((f).clone()),
            RvalueRef::bind((value).clone()),
        );
    }
}
impl std_optional_int_ {
    fn constructor_11_3(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_t,
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<M>>) -> i32>>>,
        value: LvalueRef<Const<M>>,
    ) {
        let f = f.as_pointer();
        let value = value.const_cast();
        std_cpp2rust_optional_storage_int__true_::constructor_3_3(
            field_ptr!(this, __base),
            <std_cpp2rust_invoke_t>::default(),
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((value).clone()),
        );
    }
}
impl std_optional_int_ {
    fn constructor_11_4(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_t,
        f: RvalueRef<FnPtr<fn(LvalueRef<Const<M>>) -> i32>>,
        value: LvalueRef<Const<M>>,
    ) {
        let f = f.as_pointer();
        let value = value.const_cast();
        std_cpp2rust_optional_storage_int__true_::constructor_3_4(
            field_ptr!(this, __base),
            <std_cpp2rust_invoke_t>::default(),
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((value).clone()),
        );
    }
}
thread_local!(
    static trivial__18: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_optional_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_cpp2rust_optional_storage_int__true_,
}
impl std_optional_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_cpp2rust_optional_storage_int__true_::constructor_1(field_ptr!(this, __base));
    }
    pub fn constructor_2(this: Ptr<Self>, mut _a0: std_nullopt_t) {
        std_cpp2rust_optional_storage_int__true_::constructor_1(field_ptr!(this, __base));
    }
    pub fn operator_deref_25(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (anon_17::value_(field_ptr!(field_ptr!(this, __base), anon_17))).clone(),
        );
    }
    pub fn operator_deref_26(this: RvalueRef<Self>) -> RvalueRef<i32> {
        let this = this.as_pointer();
        return RvalueRef::bind(
            (anon_17::value_(field_ptr!(field_ptr!(this, __base), anon_17))).clone(),
        );
    }
    pub fn value_32(this: RvalueRef<Self>) -> RvalueRef<i32> {
        let this = this.as_pointer();
        {
            std_optional_int_::check(LvalueRef::bind(this.clone()))
        };
        return RvalueRef::bind(
            (anon_17::value_(field_ptr!(field_ptr!(this, __base), anon_17))).clone(),
        );
    }
    fn check(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if !(field!(field!(this, __base), has_value_).read()) {
            std::process::abort();
        }
    }
    pub fn transform_37_class__lambda_at_optional_monadic_cpp_40_26_(
        this: LvalueRef<Self>,
        __return: Ptr<std_optional_Pinned_>,
        f: RvalueRef<FnPtr<fn(Ptr<Pinned>, i32)>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            std_optional_Pinned_::constructor_11_1(
                __return.clone(),
                <std_cpp2rust_invoke_t>::default(),
                RvalueRef::bind((f).clone()),
                LvalueRef::bind(
                    (anon_17::value_(field_ptr!(field_ptr!(this, __base), anon_17))).clone(),
                ),
            );
            return;
        }
        std_optional_Pinned_::constructor_1(__return.clone());
        return;
    }
    pub fn and_then_40_class__lambda_at_optional_monadic_cpp_29_28_(
        this: RvalueRef<Self>,
        f: RvalueRef<FnPtr<fn(i32) -> std_optional_double_>>,
    ) -> std_optional_double_ {
        let this = this.as_pointer();
        let f = f.as_pointer();
        const _: () = assert!(
            true,
            "cpp2rust_is_optional<__remove_cvref_t<Result>>::value"
        );;
        if field!(field!(this, __base), has_value_).read() {
            return {
                __invoke_6(
                    RvalueRef::bind((f).clone()),
                    RvalueRef::bind(
                        (anon_17::value_(field_ptr!(field_ptr!(this, __base), anon_17))).clone(),
                    ),
                )
            };
        }
        return {
            let __v: Value<std_optional_double_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_optional_double_::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn or_else_45_class__lambda_at_optional_monadic_cpp_46_39_(
        this: RvalueRef<Self>,
        f: RvalueRef<FnPtr<fn() -> std_optional_int_>>,
    ) -> std_optional_int_ {
        let this = this.as_pointer();
        let f = f.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            return (*this.upgrade().deref()).clone();
        }
        return { ({ (*f.upgrade().deref()).clone() }).call() };
    }
}
impl std_optional_double_ {
    pub fn constructor_6_1(this: Ptr<Self>, value: RvalueRef<f64>) {
        let value = value.as_pointer();
        std_cpp2rust_optional_storage_double__true_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
    }
}
thread_local!(
    static trivial__21: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_optional_double_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std_cpp2rust_optional_storage_double__true_,
}
impl std_optional_double_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_cpp2rust_optional_storage_double__true_::constructor_1(field_ptr!(this, __base));
    }
    pub fn constructor_2(this: Ptr<Self>, mut _a0: std_nullopt_t) {
        std_cpp2rust_optional_storage_double__true_::constructor_1(field_ptr!(this, __base));
    }
    pub fn transform_41_class__lambda_at_optional_monadic_cpp_32_29_(
        this: RvalueRef<Self>,
        __return: Ptr<
            std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
        f: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>, f64)>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_11_1(__return.clone(), <std_cpp2rust_invoke_t >::default() , RvalueRef::bind((f ).clone() ), RvalueRef::bind((anon_20::value_(field_ptr!(field_ptr!(this , __base) , anon_20) ) ).clone() )) ;
            return;
        }
        std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(__return.clone()) ;
        return;
    }
}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_6_2(this: Ptr<Self>, value: Ptr<i8>) {
        std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2_1(field_ptr!(this, __base), in_place_0 .with(|rc| *rc.borrow()) , (value ).clone() ) ;
    }
}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    fn constructor_11_1(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_t,
        f: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>, f64)>>,
        value: RvalueRef<f64>,
    ) {
        let f = f.as_pointer();
        let value = value.as_pointer();
        std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_3_2(field_ptr!(this, __base), <std_cpp2rust_invoke_t >::default() , RvalueRef::bind((f ).clone() ), RvalueRef::bind((value ).clone() )) ;
    }
}
thread_local!(
    static trivial__25: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[byte_size(40)]
pub struct std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(40)] pub __base : std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        other: RvalueRef<
            std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let other = other.as_pointer();
        std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_1(field_ptr!(this, __base)) ;
        if { (*other.upgrade().deref()).__base.has_value_ } {
            {
                std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_47_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (anon_23::value_(field_ptr!(field_ptr!(other , __base) , anon_23) ) ).clone() ) , )
            };
        }
    }
    pub fn operator_deref_25(this: LvalueRef<Self>) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (anon_23::value_(field_ptr!(field_ptr!(this, __base), anon_23))).clone(),
        );
    }
    pub fn or_else_45_class__lambda_at_optional_monadic_cpp_33_27_(
        this: RvalueRef<Self>,
        __return: Ptr<
            std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
        f: RvalueRef<FnPtr<fn(Ptr< std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ > ,)> >,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_5(__return.clone(), RvalueRef::bind((this ).clone() )) ;
            return;
        }
        ({ ({ (*f.upgrade().deref()).clone() }).call(__return.clone()) });
        return;
    }
    fn construct_47_class_std_basic_string_char_(this: LvalueRef<Self>, args: RvalueRef<Vec<i8>>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_13(
                LvalueRef::bind(
                    (anon_23::value_(field_ptr!(field_ptr!(this, __base), anon_23))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), has_value_).write(true);
    }
}
impl std_optional_std_unique_ptr_int__std_default_delete_int___ {
    pub fn constructor_6_1(
        this: Ptr<Self>,
        value: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let value = value.as_pointer();
        std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_::constructor_2_1(field_ptr!(this, __base), in_place_0 .with(|rc| *rc.borrow()) , RvalueRef::bind((value ).clone() )) ;
    }
}
thread_local!(
    static trivial__28: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_optional_std_unique_ptr_int__std_default_delete_int___ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_,
}
impl std_optional_std_unique_ptr_int__std_default_delete_int___ {
    pub fn transform_41_class__lambda_at_optional_monadic_cpp_38_30_(
        this: RvalueRef<Self>,
        f: RvalueRef<
            FnPtr<fn(ParameterObject<std_unique_ptr_int__std_default_delete_int__>) -> i32>,
        >,
    ) -> std_optional_int_ {
        let this = this.as_pointer();
        let f = f.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            return {
                let __v: Value<std_optional_int_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_optional_int_::constructor_11_2(
                    __v.as_pointer(),
                    <std_cpp2rust_invoke_t>::default(),
                    RvalueRef::bind((f).clone()),
                    RvalueRef::bind(
                        (anon_27::value_(field_ptr!(field_ptr!(this, __base), anon_27))).clone(),
                    ),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        return {
            let __v: Value<std_optional_int_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_optional_int_::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl std_optional_Pinned_ {
    fn constructor_11_1(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_t,
        f: RvalueRef<FnPtr<fn(Ptr<Pinned>, i32)>>,
        value: LvalueRef<i32>,
    ) {
        let f = f.as_pointer();
        let value = value.as_pointer();
        std_cpp2rust_optional_storage_Pinned__true_::constructor_3_1(
            field_ptr!(this, __base),
            <std_cpp2rust_invoke_t>::default(),
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((value).clone()),
        );
    }
}
thread_local!(
    static trivial__31: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_optional_Pinned_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_cpp2rust_optional_storage_Pinned__true_,
}
impl std_optional_Pinned_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_cpp2rust_optional_storage_Pinned__true_::constructor_1(field_ptr!(this, __base));
    }
    pub fn operator_arrow_23(this: LvalueRef<Self>) -> Ptr<Pinned> {
        let this = this.as_pointer();
        return (anon_30::value_(field_ptr!(field_ptr!(this, __base), anon_30))).clone();
    }
}
impl std_optional_M_ {
    pub fn constructor_6_1(this: Ptr<Self>, value: RvalueRef<M>) {
        let value = value.as_pointer();
        std_cpp2rust_optional_storage_M__true_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
    }
}
thread_local!(
    static trivial__34: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_optional_M_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_cpp2rust_optional_storage_M__true_,
}
impl std_optional_M_ {
    pub fn transform_39_int__M_ptr__void__const(
        this: LvalueRef<Const<Self>>,
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<M>>) -> i32>>>,
    ) -> std_optional_int_ {
        let this = this.const_cast();
        let f = f.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            return {
                let __v: Value<std_optional_int_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_optional_int_::constructor_11_3(
                    __v.as_pointer(),
                    <std_cpp2rust_invoke_t>::default(),
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind(
                        (anon_33::value_(field_ptr!(field_ptr!(this, __base), anon_33))).clone(),
                    ),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        return {
            let __v: Value<std_optional_int_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_optional_int_::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn transform_39_class__lambda_at_optional_monadic_cpp_44_29_(
        this: LvalueRef<Const<Self>>,
        f: RvalueRef<FnPtr<fn(LvalueRef<Const<M>>) -> i32>>,
    ) -> std_optional_int_ {
        let this = this.const_cast();
        let f = f.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            return {
                let __v: Value<std_optional_int_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_optional_int_::constructor_11_4(
                    __v.as_pointer(),
                    <std_cpp2rust_invoke_t>::default(),
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind(
                        (anon_33::value_(field_ptr!(field_ptr!(this, __base), anon_33))).clone(),
                    ),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        return {
            let __v: Value<std_optional_int_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_optional_int_::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_unusable_true_ {}
impl std_cpp2rust_optional_unusable_true_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_unusable_false_ {}
impl std_cpp2rust_optional_unusable_false_ {}
thread_local!(
    pub static cpp2rust_is_trivial_optional_19: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static cpp2rust_is_trivial_optional_22: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static cpp2rust_is_trivial_optional_26: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static cpp2rust_is_trivial_optional_29: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static cpp2rust_is_trivial_optional_32: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (true),
    ));
);
thread_local!(
    pub static cpp2rust_is_trivial_optional_35: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_cpp2rust_invoke_t {}
impl std_cpp2rust_optional_storage_int__true_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, anon_17).write({
            let __u: Value<anon_17> =
                Rc::new(RefCell::new(<anon_17 as ZeroInitialization>::zero_init()));
            anon_17::value_(__u.as_pointer()).write(args.read());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(true);
    }
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub fn constructor_3_2(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_t,
        f: RvalueRef<
            FnPtr<fn(ParameterObject<std_unique_ptr_int__std_default_delete_int__>) -> i32>,
        >,
        value: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let f = f.as_pointer();
        let value = value.as_pointer();
        field!(this, anon_17).write({
            let __u: Value<anon_17> =
                Rc::new(RefCell::new(<anon_17 as ZeroInitialization>::zero_init()));
            anon_17::value_(__u.as_pointer()).write({
                __invoke_8(
                    RvalueRef::bind((f).clone()),
                    RvalueRef::bind((value).clone()),
                )
            });
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(true);
    }
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub fn constructor_3_3(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_t,
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<M>>) -> i32>>>,
        value: LvalueRef<Const<M>>,
    ) {
        let f = f.as_pointer();
        let value = value.const_cast();
        field!(this, anon_17).write({
            let __u: Value<anon_17> =
                Rc::new(RefCell::new(<anon_17 as ZeroInitialization>::zero_init()));
            anon_17::value_(__u.as_pointer()).write({
                __invoke_10(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((value).clone()),
                )
            });
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(true);
    }
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub fn constructor_3_4(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_t,
        f: RvalueRef<FnPtr<fn(LvalueRef<Const<M>>) -> i32>>,
        value: LvalueRef<Const<M>>,
    ) {
        let f = f.as_pointer();
        let value = value.const_cast();
        field!(this, anon_17).write({
            let __u: Value<anon_17> =
                Rc::new(RefCell::new(<anon_17 as ZeroInitialization>::zero_init()));
            anon_17::value_(__u.as_pointer()).write({
                __invoke_11(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((value).clone()),
                )
            });
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(true);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct anon_17 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl anon_17 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_cpp2rust_optional_storage_int__true_ {
    #[offset(0)]
    #[byte_size(4)]
    pub anon_17: anon_17,
    #[offset(4)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_17).write({
            let __u: Value<anon_17> =
                Rc::new(RefCell::new(<anon_17 as ZeroInitialization>::zero_init()));
            anon_17::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(false);
    }
}
impl std_cpp2rust_optional_storage_double__true_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: RvalueRef<f64>) {
        let args = args.as_pointer();
        field!(this, anon_20).write({
            let __u: Value<anon_20> =
                Rc::new(RefCell::new(<anon_20 as ZeroInitialization>::zero_init()));
            anon_20::value_(__u.as_pointer()).write(args.read());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(true);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_20 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_20 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<f64> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_cpp2rust_optional_storage_double__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub anon_20: anon_20,
    #[offset(8)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_double__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_20).write({
            let __u: Value<anon_20> =
                Rc::new(RefCell::new(<anon_20 as ZeroInitialization>::zero_init()));
            anon_20::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(false);
    }
}
impl std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t , args: Ptr< i8 > , ) { field!(this, anon_23).write({ let __u: Value<anon_23> = Rc::new(RefCell::new(<anon_23 as ZeroInitialization>::zero_init())); anon_23::value_(__u.as_pointer()).write( {let mut __bytes = (args ).to_c_bytes(); __bytes.push(0); __bytes} ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); field!(this, has_value_).write(true ); } }
impl std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_3_2(this: Ptr<Self>, mut _a0: std_cpp2rust_invoke_t , f: RvalueRef<FnPtr<fn(Ptr< Vec<i8> > ,f64 ,)> >, value: RvalueRef<f64 >, ) { let f = f.as_pointer(); let value = value.as_pointer(); field!(this, anon_23).write(<anon_23 as ZeroInitialization>::zero_init());   { __invoke_7 ( anon_23::value_( field_ptr!(this, anon_23) ) , RvalueRef ::bind ( (f ).clone() ) , RvalueRef ::bind ( (value ).clone() ) , ) }   ;
field!(this, has_value_).write(true ); } }
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(32)]
pub struct anon_23 {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub value_: Vec<i8>,
}
impl anon_23 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<Vec<i8>> {
        field_ptr!(this, value_)
    }
}
impl Default for anon_23 {
    fn default() -> Self {
        <anon_23 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    #[offset(0)]
    #[byte_size(32)]
    pub anon_23: anon_23,
    #[offset(32)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, anon_23).write({ let __u: Value<anon_23> = Rc::new(RefCell::new(<anon_23 as ZeroInitialization>::zero_init())); anon_23::none_(__u.as_pointer()).write( 0_i8 ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); field!(this, has_value_).write(false ); } }
impl Destructible for std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if field!(this , has_value_).read() { Destructible::destroy(ReferenceBinding::bind_lvalue((anon_23::value_(field_ptr!(this , anon_23) ) ).clone())) ;
} Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_23)));
} }
impl std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std_in_place_t,
        args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let args = args.as_pointer();
        field!(this, anon_27).write(<anon_27 as ZeroInitialization>::zero_init());
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            anon_27::value_(field_ptr!(this, anon_27)),
            RvalueRef::bind((args).clone()),
        );
        field!(this, has_value_).write(true);
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(8)]
pub struct anon_27 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(8)]
    pub value_: std_unique_ptr_int__std_default_delete_int__,
}
impl anon_27 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<std_unique_ptr_int__std_default_delete_int__> {
        field_ptr!(this, value_)
    }
}
impl Default for anon_27 {
    fn default() -> Self {
        <anon_27 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub anon_27: anon_27,
    #[offset(8)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_ {}
impl Destructible
    for std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, has_value_).read() {
            {
                <std_unique_ptr_int__std_default_delete_int__ as Destructible>::destroy(
                    LvalueRef::bind((anon_27::value_(field_ptr!(this, anon_27))).clone()),
                )
            };
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_27)));
    }
}
impl std_cpp2rust_optional_storage_Pinned__true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        mut _a0: std_cpp2rust_invoke_t,
        f: RvalueRef<FnPtr<fn(Ptr<Pinned>, i32)>>,
        value: LvalueRef<i32>,
    ) {
        let f = f.as_pointer();
        let value = value.as_pointer();
        field!(this, anon_30).write(<anon_30 as ZeroInitialization>::zero_init());
        {
            __invoke_9(
                anon_30::value_(field_ptr!(this, anon_30)),
                RvalueRef::bind((f).clone()),
                LvalueRef::bind((value).clone()),
            )
        };
        field!(this, has_value_).write(true);
    }
}
#[derive(TypeTraits, VaArg, FnPtrArg, TriviallyCopyable, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct anon_30 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl anon_30 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<Pinned> {
        this.reinterpret_cast()
    }
}
impl Default for anon_30 {
    fn default() -> Self {
        <anon_30 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_cpp2rust_optional_storage_Pinned__true_ {
    #[offset(0)]
    #[byte_size(4)]
    pub anon_30: anon_30,
    #[offset(4)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_Pinned__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_30).write({
            let __u: Value<anon_30> =
                Rc::new(RefCell::new(<anon_30 as ZeroInitialization>::zero_init()));
            anon_30::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(false);
    }
}
impl std_cpp2rust_optional_storage_M__true_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: RvalueRef<M>) {
        let args = args.as_pointer();
        field!(this, anon_33).write({
            let __u: Value<anon_33> =
                Rc::new(RefCell::new(<anon_33 as ZeroInitialization>::zero_init()));
            anon_33::value_(__u.as_pointer()).write(*args.upgrade().deref());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(true);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct anon_33 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl anon_33 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<M> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_cpp2rust_optional_storage_M__true_ {
    #[offset(0)]
    #[byte_size(4)]
    pub anon_33: anon_33,
    #[offset(4)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_M__true_ {}
impl std_optional_int_ {}
impl std_optional_int_ {}
impl std_optional_int_ {}
impl std_optional_int_ {}
impl std_optional_double_ {}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_optional_std_unique_ptr_int__std_default_delete_int___ {}
impl std_optional_Pinned_ {}
impl std_optional_M_ {}
pub fn parse_66(s: LvalueRef<Const<Vec<i8>>>) -> std_optional_int_ {
    let s = s.const_cast();
    let v: Value<i32> = Rc::new(RefCell::new(0));
    let __decomp_67: Value<std_from_chars_result> = Rc::new(RefCell::new({
        from_chars_4(
            s.decay(),
            { (s.decay()).offset(((*s.upgrade().deref()).len() - 1) as isize) },
            LvalueRef::bind(v.as_pointer()),
            10,
        )
    }));
    if ({ (*__decomp_67.borrow()).ec } != <std_errc>::default())
        || ({ { (*__decomp_67.borrow()).ptr.clone() } } != {
            (s.decay()).offset(((*s.upgrade().deref()).len() - 1) as isize)
        })
    {
        return {
            let __v: Value<std_optional_int_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_optional_int_::constructor_2(__v.as_pointer(), nullopt_16.with(|rc| *rc.borrow()));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    return {
        let __v: Value<std_optional_int_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_optional_int_::constructor_6_1(__v.as_pointer(), RvalueRef::bind(v.as_pointer()));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct Pinned {
    #[offset(0)]
    pub v: i32,
}
impl Pinned {
    pub fn constructor_1(this: Ptr<Self>, mut x: i32) {
        field!(this, v).write(x);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct M {
    #[offset(0)]
    pub k: i32,
}
impl M {
    pub fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, k).read();
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_2: Value<Box<[ Ptr< i8 > ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_1: Value<CxxInitializerList<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<Ptr<i8>>> = temporary!(
            __tmp_1 = Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_2 = Rc::new(RefCell::new(Box::<[_]>::from([
                        Ptr::<i8>::from_string_literal(b"12"),
                        Ptr::<i8>::from_string_literal(b"x"),
                        Ptr::<i8>::from_string_literal(b"-7"),
                    ])))
                )
                .decay(),
                3
            )))
        );
        let __begin1: Value<Ptr<Ptr<i8>>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).begin() }));
        let __end1: Value<Ptr<Ptr<i8>>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).end() }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let s: Value<Vec<i8>> = Rc::new(RefCell::new({
                let mut __bytes = ({ (*__begin1.borrow()).read() }).to_c_bytes();
                __bytes.push(0);
                __bytes
            }));
            let _dtor_s = DestroyGuard::new(&s);
            object!(
                r,
                std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___,
                |r| {
                    temporary!(__tmp_5: Value<std_optional_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_6: Value<FnPtr<fn(i32 ,) -> std_optional_double_ > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_4: Value<std_optional_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_8: Value<FnPtr<fn(Ptr< Vec<i8> > ,f64 ,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_3: Value<std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_9: Value<FnPtr<fn(Ptr< std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ > ,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __object = temporary!(__tmp_3, {
                            let __object = temporary!(
                                __tmp_4 = Rc::new(RefCell::new({
                                    let __object = temporary!(
                                        __tmp_5 = Rc::new(RefCell::new({
                                            parse_66(LvalueRef::bind(s.as_pointer()))
                                        }))
                                    );
                                    temporary!(
                                        __tmp_6 = Rc::new(RefCell::new(FnPtr::<
                                            fn(i32) -> std_optional_double_,
                                        >::new(
                                            |mut i: i32| -> std_optional_double_ {
                                                {
                                                    return {
                                                        temporary!(__tmp_7: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                                        if i > 0 {
                                                            {
                                                                let __v: Value<
                                                                    std_optional_double_,
                                                                > = Rc::new(RefCell::new(
                                                                    ZeroInitialization::zero_init(),
                                                                ));
                                                                std_optional_double_::constructor_6_1(__v.as_pointer(), RvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(  ( i as f64 ) / 8_f64   ))) )) ;
                                                                Rc::try_unwrap(__v)
                                                                    .ok()
                                                                    .unwrap()
                                                                    .into_inner()
                                                            }
                                                        } else {
                                                            {
                                                                let __v: Value<
                                                                    std_optional_double_,
                                                                > = Rc::new(RefCell::new(
                                                                    ZeroInitialization::zero_init(),
                                                                ));
                                                                std_optional_double_::constructor_2(
                                                                    __v.as_pointer(),
                                                                    nullopt_16
                                                                        .with(|rc| *rc.borrow()),
                                                                );
                                                                Rc::try_unwrap(__v)
                                                                    .ok()
                                                                    .unwrap()
                                                                    .into_inner()
                                                            }
                                                        }
                                                    };
                                                }
                                            }
                                        )))
                                    );
                                    std_optional_int_::and_then_40_class__lambda_at_optional_monadic_cpp_29_28_ ( RvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_6.as_pointer() ) , )
                                }))
                            );
                            temporary!(
                                __tmp_8 =
                                    Rc::new(RefCell::new(FnPtr::<fn(Ptr<Vec<i8>>, f64)>::new(
                                        |__return: Ptr<Vec<i8>>, mut d: f64| {
                                            {
                                                __return.write(
                                                    libcc2rs::format_c(
                                                        b"%f",
                                                        &[VaArg::Double((d) as f64)],
                                                    )
                                                    .into_iter()
                                                    .map(|__b| __b as i8)
                                                    .chain([0])
                                                    .collect::<Vec<_>>(),
                                                );
                                                return;
                                            }
                                        }
                                    )))
                            );
                            std_optional_double_::transform_41_class__lambda_at_optional_monadic_cpp_32_29_ ( RvalueRef::bind(__object) , __tmp_3.as_pointer() , RvalueRef ::bind ( __tmp_8.as_pointer() ) , )
                        });
                        temporary!(__tmp_9 = Rc::new(RefCell::new(FnPtr::<fn(Ptr< std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ > ,)>::new ( | __return: Ptr< std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ > , | { { std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_6_2(__return.clone(), Ptr::<i8 >::from_string_literal(b"none" ) ) ;
return ;
;
} } ) )));
                        std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::or_else_45_class__lambda_at_optional_monadic_cpp_33_27_ ( RvalueRef::bind(__object) , r.clone() , RvalueRef ::bind ( __tmp_9.as_pointer() ) , )
                    }
                }
            );
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&string_bytes( &(*(  { std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_25 ( LvalueRef::bind(r .as_pointer() ) , ) }   ).as_pointer().upgrade().deref())  )));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
                }
            };
        }
    }
    object!(
        p,
        std_optional_std_unique_ptr_int__std_default_delete_int___,
        |p| {
            temporary!(__tmp_11: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_10: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_optional_std_unique_ptr_int__std_default_delete_int___::constructor_6_1(
                p.clone(),
                RvalueRef::bind(temporary!(__tmp_10, {
                    temporary!(__tmp_11 = Rc::new(RefCell::new(4)));
                    make_unique_15(
                        __tmp_10.as_pointer(),
                        RvalueRef::bind(__tmp_11.as_pointer()),
                    )
                })),
            )
        }
    );
    let q: Value<std_optional_int_> = Rc::new(RefCell::new({
        temporary!(__tmp_12: Value<FnPtr<fn(ParameterObject<std_unique_ptr_int__std_default_delete_int__ >,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = p.as_pointer();
            temporary!(
                __tmp_12 = Rc::new(RefCell::new(FnPtr::<
                    fn(ParameterObject<std_unique_ptr_int__std_default_delete_int__>) -> i32,
                >::new(
                    |u: ParameterObject<std_unique_ptr_int__std_default_delete_int__>| -> i32 {
                        {
                            let u = u.as_pointer();
                            return (({
                                std_unique_ptr_int__std_default_delete_int__::operator_deref(
                                    LvalueRef::bind((u).clone()),
                                )
                            })
                            .as_pointer()
                            .read())
                                + 1;
                        }
                    }
                )))
            );
            std_optional_std_unique_ptr_int__std_default_delete_int___::transform_41_class__lambda_at_optional_monadic_cpp_38_30_ ( RvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_12.as_pointer() ) , )
        }
    }));
    {
        {
            let mut __tmp_13 = {
                ({ std_optional_int_::operator_deref_25(LvalueRef::bind(q.as_pointer())) })
                    .as_pointer()
                    .read()
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_13));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(pin, std_optional_Pinned_, |pin| {
        temporary!(__tmp_14: Value<FnPtr<fn(Ptr< Pinned > ,i32 ,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = q.as_pointer();
            temporary!(
                __tmp_14 = Rc::new(RefCell::new(FnPtr::<fn(Ptr<Pinned>, i32)>::new(
                    |__return: Ptr<Pinned>, mut i: i32| {
                        {
                            Pinned::constructor_1(__return.clone(), i);
                            return;
                        }
                    }
                )))
            );
            std_optional_int_::transform_37_class__lambda_at_optional_monadic_cpp_40_26_(
                LvalueRef::bind(__object),
                pin.clone(),
                RvalueRef::bind(__tmp_14.as_pointer()),
            )
        }
    });
    {
        {
            let mut __tmp_15 = {
                field!(
                    { std_optional_Pinned_::operator_arrow_23(LvalueRef::bind(pin.as_pointer()),) },
                    v
                )
                .read()
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_15));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(m, std_optional_M_, |m| {
        temporary!(__tmp_16: Value<M > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_optional_M_::constructor_6_1(
            m.clone(),
            RvalueRef::bind(temporary!(__tmp_16 = Rc::new(RefCell::new(M { k: 8 })))),
        )
    });
    {
        temporary!(__tmp_20: Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<Const<M >>,) -> i32 > > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<std_optional_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<FnPtr<fn(LvalueRef<Const<M >>,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<std_optional_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_18 = {
                        ({
                            std_optional_int_::value_32(RvalueRef::bind(temporary!(
                                __tmp_19 = Rc::new(RefCell::new({
                                    temporary!(
                                        __tmp_20 =
                                            Rc::new(RefCell::new(MemberFunctionPointer::new(
                                                FnPtr::<fn(LvalueRef<Const<M>>) -> i32>::new(
                                                    M::get
                                                )
                                            )))
                                    );
                                    std_optional_M_::transform_39_int__M_ptr__void__const(
                                        LvalueRef::bind(m.as_pointer()),
                                        RvalueRef::bind(__tmp_20.as_pointer()),
                                    )
                                }))
                            )))
                        })
                        .as_pointer()
                        .read()
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_18));
                    libcc2rs::cout()
                },
                {
                    (  { std_optional_int_ :: operator_deref_26 ( RvalueRef::bind(temporary!(__tmp_22 = Rc::new(RefCell::new(  { temporary!(__tmp_23 = Rc::new(RefCell::new(FnPtr::<fn(LvalueRef<Const<M >>,) -> i32 >::new ( | x: LvalueRef<Const<M >>, | -> i32 { { let x = x.const_cast(); return field!(x, k).read() ;
} } ) ))); std_optional_M_::transform_39_class__lambda_at_optional_monadic_cpp_44_29_ ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_23.as_pointer() ) , ) }   )))) , ) }   ).as_pointer().read()
                },
            ) {
                (__tmp_17, mut __tmp_21) => {
                    __tmp_17.with_mut(|__v: &mut Stream| __v.put(__tmp_21));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    {
        temporary!(__tmp_26: Value<std_optional_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<FnPtr<fn() -> std_optional_int_ > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<std_optional_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                let mut __tmp_24 = {
                    (  { std_optional_int_::value_32 ( RvalueRef::bind(temporary!(__tmp_25 = Rc::new(RefCell::new(  { let __object = temporary!(__tmp_26, std_optional_int_::constructor_1(__tmp_26.as_pointer()) ); temporary!(__tmp_27 = Rc::new(RefCell::new(FnPtr::<fn() -> std_optional_int_ >::new ( | | -> std_optional_int_ { { return { temporary!(__tmp_28: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __v: Value<std_optional_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_optional_int_::constructor_6_1(__v.as_pointer(), RvalueRef::bind(temporary!(__tmp_28 = Rc::new(RefCell::new(3 ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} } ) ))); std_optional_int_::or_else_45_class__lambda_at_optional_monadic_cpp_46_39_ ( RvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_27.as_pointer() ) , ) }   )))) , ) }   ).as_pointer().read()
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_24));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    0
}
pub fn raw_address_68(object: LvalueRef<Vec<i8>>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn construct_at_14(mut location: Ptr<Vec<i8>>, args: RvalueRef<Vec<i8>>) -> Ptr<Vec<i8>> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_68(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
impl CopyAssignable
    for std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_optional_std_unique_ptr_int__std_default_delete_int___ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_unique_ptr_int__std_default_delete_int___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_0.with(|_| ());
    let _ = in_place_index_1.with(|_| ());
    let _ = disable_sized_range_12.with(|_| ());
    let _ = nullopt_16.with(|_| ());
    let _ = trivial__18.with(|_| ());
    let _ = trivial__21.with(|_| ());
    let _ = trivial__25.with(|_| ());
    let _ = trivial__28.with(|_| ());
    let _ = trivial__31.with(|_| ());
    let _ = trivial__34.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_19.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_22.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_26.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_29.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_32.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_35.with(|_| ());
}
