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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_t {
    __empty: EmptyObject,
}
pub static mut in_place_0: std::cell::LazyCell<std_in_place_t> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_t>::default() });
pub static mut in_place_index_1: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub unsafe fn operator_eq_2(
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
pub unsafe fn __charconv_digit_3(mut c: libc::c_char, mut base: i32) -> i32 {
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
pub unsafe fn from_chars_4(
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
            let mut digit: i32 = __charconv_digit_3(*p, base);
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
pub unsafe fn __cpp2rust_invoke_memfun_ref_5(
    f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<M>>) -> i32>>>,
    object: LvalueRef<Const<M>>,
) -> i32 {
    let f = f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<M>>) -> i32>>;
    let object = object.as_ptr() as *const M;
    return (*f).call(LvalueRef::bind(object));
}
pub unsafe fn __invoke_6(
    f: RvalueRef<FnPtr<fn(i32) -> std_optional_double_>>,
    args: RvalueRef<i32>,
) -> std_optional_double_ {
    let f = f.as_ptr() as *mut FnPtr<fn(i32) -> std_optional_double_>;
    let args = args.as_ptr() as *mut i32;
    {
        return (*f).call(*args);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_7(
    __return: *mut Vec<libc::c_char>,
    f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, f64)>>,
    args: RvalueRef<f64>,
) {
    let f = f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>, f64)>;
    let args = args.as_ptr() as *mut f64;
    {
        (*f).call(__return, *args);
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_8(
    f: RvalueRef<FnPtr<fn(ParameterObject<std_unique_ptr_int__std_default_delete_int__>) -> i32>>,
    args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) -> i32 {
    let f = f.as_ptr()
        as *mut FnPtr<fn(ParameterObject<std_unique_ptr_int__std_default_delete_int__>) -> i32>;
    let args = args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    {
        return {
            temporary!(__tmp_0: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_0,
                    std_unique_ptr_int__std_default_delete_int__::constructor_6(
                        &raw mut __tmp_0,
                        RvalueRef::bind(args)
                    )
                );
                (*f).call(ParameterObject::bind(&mut __tmp_0))
            }
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_9(
    __return: *mut Pinned,
    f: RvalueRef<FnPtr<fn(*mut Pinned, i32)>>,
    args: LvalueRef<i32>,
) {
    let f = f.as_ptr() as *mut FnPtr<fn(*mut Pinned, i32)>;
    let args = args.as_ptr() as *mut i32;
    {
        (*f).call(__return, *args);
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_10(
    f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<M>>) -> i32>>>,
    args: LvalueRef<Const<M>>,
) -> i32 {
    let f = f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<M>>) -> i32>>;
    let args = args.as_ptr() as *const M;
    {
        {
            return __cpp2rust_invoke_memfun_ref_5(RvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_11(
    f: RvalueRef<FnPtr<fn(LvalueRef<Const<M>>) -> i32>>,
    args: LvalueRef<Const<M>>,
) -> i32 {
    let f = f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<M>>) -> i32>;
    let args = args.as_ptr() as *const M;
    {
        return (*f).call(LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub static mut disable_sized_range_12: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub unsafe fn __cpp2rust_construct_13(
    object: LvalueRef<Vec<libc::c_char>>,
    args: RvalueRef<Vec<libc::c_char>>,
) {
    let object = object.as_ptr() as *mut Vec<libc::c_char>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    construct_at_14(object, RvalueRef::bind(args));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_int_ {
    __empty: EmptyObject,
}
impl std_default_delete_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = this.as_ptr() as *const std_default_delete_int_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<i32>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub pointer_: *mut i32,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut i32) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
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
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_15(
    __return: *mut std_unique_ptr_int__std_default_delete_int__,
    args: RvalueRef<i32>,
) {
    let args = args.as_ptr() as *mut i32;
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return,
        Box::leak(Box::new(*args)) as *mut i32,
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_nullopt_t {
    __empty: EmptyObject,
}
impl std_nullopt_t {
    pub unsafe fn constructor_1(this: *mut Self, mut _a0: i32) {}
}
pub static mut nullopt_16: std::cell::LazyCell<std_nullopt_t> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: std_nullopt_t = ZeroInitialization::zero_init();
            std_nullopt_t::constructor_1(&raw mut __v, 0);
            __v
        }
    });
impl std_optional_int_ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: RvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        std_cpp2rust_optional_storage_int__true_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
            RvalueRef::bind(value),
        );
    }
}
impl std_optional_int_ {
    unsafe fn constructor_11_2(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_t,
        f: RvalueRef<
            FnPtr<fn(ParameterObject<std_unique_ptr_int__std_default_delete_int__>) -> i32>,
        >,
        value: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let f = f.as_ptr()
            as *mut FnPtr<fn(ParameterObject<std_unique_ptr_int__std_default_delete_int__>) -> i32>;
        let value = value.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        std_cpp2rust_optional_storage_int__true_::constructor_3_2(
            &raw mut (*this).__base,
            <std_cpp2rust_invoke_t>::default(),
            RvalueRef::bind(f),
            RvalueRef::bind(value),
        );
    }
}
impl std_optional_int_ {
    unsafe fn constructor_11_3(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_t,
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<M>>) -> i32>>>,
        value: LvalueRef<Const<M>>,
    ) {
        let f =
            f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<M>>) -> i32>>;
        let value = value.as_ptr() as *const M;
        std_cpp2rust_optional_storage_int__true_::constructor_3_3(
            &raw mut (*this).__base,
            <std_cpp2rust_invoke_t>::default(),
            RvalueRef::bind(f),
            LvalueRef::bind(value),
        );
    }
}
impl std_optional_int_ {
    unsafe fn constructor_11_4(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_t,
        f: RvalueRef<FnPtr<fn(LvalueRef<Const<M>>) -> i32>>,
        value: LvalueRef<Const<M>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<M>>) -> i32>;
        let value = value.as_ptr() as *const M;
        std_cpp2rust_optional_storage_int__true_::constructor_3_4(
            &raw mut (*this).__base,
            <std_cpp2rust_invoke_t>::default(),
            RvalueRef::bind(f),
            LvalueRef::bind(value),
        );
    }
}
static mut trivial__18: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_optional_int_ {
    pub __base: std_cpp2rust_optional_storage_int__true_,
}
impl std_optional_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_cpp2rust_optional_storage_int__true_::constructor_1(&raw mut (*this).__base);
    }
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: std_nullopt_t) {
        std_cpp2rust_optional_storage_int__true_::constructor_1(&raw mut (*this).__base);
    }
    pub unsafe fn operator_deref_25(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_optional_int_;
        return LvalueRef::bind(&mut (*this).__base.anon_17.value_);
    }
    pub unsafe fn operator_deref_26(this: RvalueRef<Self>) -> RvalueRef<i32> {
        let this = this.as_ptr() as *mut std_optional_int_;
        return RvalueRef::bind(&mut (*this).__base.anon_17.value_);
    }
    pub unsafe fn value_32(this: RvalueRef<Self>) -> RvalueRef<i32> {
        let this = this.as_ptr() as *mut std_optional_int_;
        std_optional_int_::check(LvalueRef::bind((this).cast_const()));
        return RvalueRef::bind(&mut (*this).__base.anon_17.value_);
    }
    unsafe fn check(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_optional_int_;
        if !((*this).__base.has_value_) {
            std::process::abort();
        }
    }
    pub unsafe fn transform_37_class__lambda_at_optional_monadic_cpp_40_26_(
        this: LvalueRef<Self>,
        __return: *mut std_optional_Pinned_,
        f: RvalueRef<FnPtr<fn(*mut Pinned, i32)>>,
    ) {
        let this = this.as_ptr() as *mut std_optional_int_;
        let f = f.as_ptr() as *mut FnPtr<fn(*mut Pinned, i32)>;
        if (*this).__base.has_value_ {
            std_optional_Pinned_::constructor_11_1(
                __return,
                <std_cpp2rust_invoke_t>::default(),
                RvalueRef::bind(f),
                LvalueRef::bind(&mut (*this).__base.anon_17.value_),
            );
            return;
        }
        std_optional_Pinned_::constructor_1(__return);
        return;
    }
    pub unsafe fn and_then_40_class__lambda_at_optional_monadic_cpp_29_28_(
        this: RvalueRef<Self>,
        f: RvalueRef<FnPtr<fn(i32) -> std_optional_double_>>,
    ) -> std_optional_double_ {
        let this = this.as_ptr() as *mut std_optional_int_;
        let f = f.as_ptr() as *mut FnPtr<fn(i32) -> std_optional_double_>;
        const _: () = assert!(
            true,
            "cpp2rust_is_optional<__remove_cvref_t<Result>>::value"
        );;
        if (*this).__base.has_value_ {
            return __invoke_6(
                RvalueRef::bind(f),
                RvalueRef::bind(&mut (*this).__base.anon_17.value_),
            );
        }
        return {
            let mut __v: std_optional_double_ = ZeroInitialization::zero_init();
            std_optional_double_::constructor_1(&raw mut __v);
            __v
        };
    }
    pub unsafe fn or_else_45_class__lambda_at_optional_monadic_cpp_46_39_(
        this: RvalueRef<Self>,
        f: RvalueRef<FnPtr<fn() -> std_optional_int_>>,
    ) -> std_optional_int_ {
        let this = this.as_ptr() as *mut std_optional_int_;
        let f = f.as_ptr() as *mut FnPtr<fn() -> std_optional_int_>;
        if (*this).__base.has_value_ {
            return *this;
        }
        return (*f).call();
    }
}
impl std_optional_double_ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: RvalueRef<f64>) {
        let value = value.as_ptr() as *mut f64;
        std_cpp2rust_optional_storage_double__true_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
            RvalueRef::bind(value),
        );
    }
}
static mut trivial__21: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_optional_double_ {
    pub __base: std_cpp2rust_optional_storage_double__true_,
}
impl std_optional_double_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_cpp2rust_optional_storage_double__true_::constructor_1(&raw mut (*this).__base);
    }
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: std_nullopt_t) {
        std_cpp2rust_optional_storage_double__true_::constructor_1(&raw mut (*this).__base);
    }
    pub unsafe fn transform_41_class__lambda_at_optional_monadic_cpp_32_29_(
        this: RvalueRef<Self>,
        __return: *mut std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, f64)>>,
    ) {
        let this = this.as_ptr() as *mut std_optional_double_;
        let f = f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>, f64)>;
        if (*this).__base.has_value_ {
            std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_11_1(__return, <std_cpp2rust_invoke_t >::default() , RvalueRef::bind(f ), RvalueRef::bind(& mut ( * this ) . __base . anon_20 . value_ )) ;
            return;
        }
        std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(__return) ;
        return;
    }
}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_6_2(this: *mut Self, value: *const [libc::c_char; 5]) {
        std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0)  , value ) ;
    }
}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    unsafe fn constructor_11_1(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_t,
        f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, f64)>>,
        value: RvalueRef<f64>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>, f64)>;
        let value = value.as_ptr() as *mut f64;
        std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_3_2(&raw mut (*this).__base, <std_cpp2rust_invoke_t >::default() , RvalueRef::bind(f ), RvalueRef::bind(value )) ;
    }
}
static mut trivial__25: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
pub struct std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __base : std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        other: RvalueRef<
            std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let other =  other.as_ptr() as *mut std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_1(&raw mut (*this).__base) ;
        if (*other).__base.has_value_ {
            std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_47_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut (*(&raw const ( * other ) . __base . anon_23 . value_ ).cast_mut().cast::<Vec<libc::c_char> >()) ) , ) ;
        }
    }
    pub unsafe fn operator_deref_25(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this =  this.as_ptr() as *mut std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return LvalueRef::bind(
            &mut (*(&raw const (*this).__base.anon_23.value_)
                .cast_mut()
                .cast::<Vec<libc::c_char>>()),
        );
    }
    pub unsafe fn or_else_45_class__lambda_at_optional_monadic_cpp_33_27_(
        this: RvalueRef<Self>,
        __return: *mut std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        f: RvalueRef<FnPtr<fn(*mut std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ ,)> >,
    ) {
        let this =  this.as_ptr() as *mut std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let f =  f.as_ptr() as *mut FnPtr<fn(*mut std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ ,)>  ;
        if (*this).__base.has_value_ {
            std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_5(__return, RvalueRef::bind(& mut ( * this ) )) ;
            return;
        }
        (*f).call(__return);
        return;
    }
    unsafe fn construct_47_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<libc::c_char>>,
    ) {
        let this =  this.as_ptr() as *mut std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        __cpp2rust_construct_13(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_23.value_)
                    .cast_mut()
                    .cast::<Vec<libc::c_char>>()),
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.has_value_ = true;
    }
}
impl std_optional_std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn constructor_6_1(
        this: *mut Self,
        value: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let value = value.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_::constructor_2_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0)  , RvalueRef::bind(value )) ;
    }
}
static mut trivial__28: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
pub struct std_optional_std_unique_ptr_int__std_default_delete_int___ {
    pub __base: std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_,
}
impl std_optional_std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn transform_41_class__lambda_at_optional_monadic_cpp_38_30_(
        this: RvalueRef<Self>,
        f: RvalueRef<
            FnPtr<fn(ParameterObject<std_unique_ptr_int__std_default_delete_int__>) -> i32>,
        >,
    ) -> std_optional_int_ {
        let this = this.as_ptr() as *mut std_optional_std_unique_ptr_int__std_default_delete_int___;
        let f = f.as_ptr()
            as *mut FnPtr<fn(ParameterObject<std_unique_ptr_int__std_default_delete_int__>) -> i32>;
        if (*this).__base.has_value_ {
            return {
                let mut __v: std_optional_int_ = ZeroInitialization::zero_init();
                std_optional_int_::constructor_11_2(
                    &raw mut __v,
                    <std_cpp2rust_invoke_t>::default(),
                    RvalueRef::bind(f),
                    RvalueRef::bind(
                        &mut (*(&raw const (*this).__base.anon_27.value_)
                            .cast_mut()
                            .cast::<std_unique_ptr_int__std_default_delete_int__>()),
                    ),
                );
                __v
            };
        }
        return {
            let mut __v: std_optional_int_ = ZeroInitialization::zero_init();
            std_optional_int_::constructor_1(&raw mut __v);
            __v
        };
    }
}
impl std_optional_Pinned_ {
    unsafe fn constructor_11_1(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_t,
        f: RvalueRef<FnPtr<fn(*mut Pinned, i32)>>,
        value: LvalueRef<i32>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn(*mut Pinned, i32)>;
        let value = value.as_ptr() as *mut i32;
        std_cpp2rust_optional_storage_Pinned__true_::constructor_3_1(
            &raw mut (*this).__base,
            <std_cpp2rust_invoke_t>::default(),
            RvalueRef::bind(f),
            LvalueRef::bind(value),
        );
    }
}
static mut trivial__31: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_optional_Pinned_ {
    pub __base: std_cpp2rust_optional_storage_Pinned__true_,
}
impl std_optional_Pinned_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_cpp2rust_optional_storage_Pinned__true_::constructor_1(&raw mut (*this).__base);
    }
    pub unsafe fn operator_arrow_23(this: LvalueRef<Self>) -> *mut Pinned {
        let this = this.as_ptr() as *mut std_optional_Pinned_;
        return &mut (*this).__base.anon_30.value_;
    }
}
impl std_optional_M_ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: RvalueRef<M>) {
        let value = value.as_ptr() as *mut M;
        std_cpp2rust_optional_storage_M__true_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
            RvalueRef::bind(value),
        );
    }
}
static mut trivial__34: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_optional_M_ {
    pub __base: std_cpp2rust_optional_storage_M__true_,
}
impl std_optional_M_ {
    pub unsafe fn transform_39_int__M_ptr__void__const(
        this: LvalueRef<Const<Self>>,
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<M>>) -> i32>>>,
    ) -> std_optional_int_ {
        let this = this.as_ptr() as *const std_optional_M_;
        let f =
            f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<M>>) -> i32>>;
        if (*this).__base.has_value_ {
            return {
                let mut __v: std_optional_int_ = ZeroInitialization::zero_init();
                std_optional_int_::constructor_11_3(
                    &raw mut __v,
                    <std_cpp2rust_invoke_t>::default(),
                    RvalueRef::bind(f),
                    LvalueRef::bind(&(*this).__base.anon_33.value_),
                );
                __v
            };
        }
        return {
            let mut __v: std_optional_int_ = ZeroInitialization::zero_init();
            std_optional_int_::constructor_1(&raw mut __v);
            __v
        };
    }
    pub unsafe fn transform_39_class__lambda_at_optional_monadic_cpp_44_29_(
        this: LvalueRef<Const<Self>>,
        f: RvalueRef<FnPtr<fn(LvalueRef<Const<M>>) -> i32>>,
    ) -> std_optional_int_ {
        let this = this.as_ptr() as *const std_optional_M_;
        let f = f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<M>>) -> i32>;
        if (*this).__base.has_value_ {
            return {
                let mut __v: std_optional_int_ = ZeroInitialization::zero_init();
                std_optional_int_::constructor_11_4(
                    &raw mut __v,
                    <std_cpp2rust_invoke_t>::default(),
                    RvalueRef::bind(f),
                    LvalueRef::bind(&(*this).__base.anon_33.value_),
                );
                __v
            };
        }
        return {
            let mut __v: std_optional_int_ = ZeroInitialization::zero_init();
            std_optional_int_::constructor_1(&raw mut __v);
            __v
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_unusable_true_ {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_unusable_true_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_unusable_false_ {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_unusable_false_ {}
pub static mut cpp2rust_is_trivial_optional_19: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut cpp2rust_is_trivial_optional_22: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut cpp2rust_is_trivial_optional_26: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut cpp2rust_is_trivial_optional_29: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut cpp2rust_is_trivial_optional_32: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (true) });
pub static mut cpp2rust_is_trivial_optional_35: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_cpp2rust_invoke_t {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).anon_17).write(anon_17 { value_: (*args) });
        (&raw mut (*this).has_value_).write(true);
    }
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub unsafe fn constructor_3_2(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_t,
        f: RvalueRef<
            FnPtr<fn(ParameterObject<std_unique_ptr_int__std_default_delete_int__>) -> i32>,
        >,
        value: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let f = f.as_ptr()
            as *mut FnPtr<fn(ParameterObject<std_unique_ptr_int__std_default_delete_int__>) -> i32>;
        let value = value.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        (&raw mut (*this).anon_17).write(anon_17 {
            value_: __invoke_8(RvalueRef::bind(f), RvalueRef::bind(value)),
        });
        (&raw mut (*this).has_value_).write(true);
    }
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub unsafe fn constructor_3_3(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_t,
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<M>>) -> i32>>>,
        value: LvalueRef<Const<M>>,
    ) {
        let f =
            f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<M>>) -> i32>>;
        let value = value.as_ptr() as *const M;
        (&raw mut (*this).anon_17).write(anon_17 {
            value_: __invoke_10(RvalueRef::bind(f), LvalueRef::bind(value)),
        });
        (&raw mut (*this).has_value_).write(true);
    }
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub unsafe fn constructor_3_4(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_t,
        f: RvalueRef<FnPtr<fn(LvalueRef<Const<M>>) -> i32>>,
        value: LvalueRef<Const<M>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<M>>) -> i32>;
        let value = value.as_ptr() as *const M;
        (&raw mut (*this).anon_17).write(anon_17 {
            value_: __invoke_11(RvalueRef::bind(f), LvalueRef::bind(value)),
        });
        (&raw mut (*this).has_value_).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_17 {
    pub none_: libc::c_char,
    pub value_: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_storage_int__true_ {
    pub anon_17: anon_17,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_17).write(anon_17 {
            none_: (0 as libc::c_char),
        });
        (&raw mut (*this).has_value_).write(false);
    }
}
impl std_cpp2rust_optional_storage_double__true_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_in_place_t, args: RvalueRef<f64>) {
        let args = args.as_ptr() as *mut f64;
        (&raw mut (*this).anon_20).write(anon_20 { value_: (*args) });
        (&raw mut (*this).has_value_).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_20 {
    pub none_: libc::c_char,
    pub value_: f64,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_storage_double__true_ {
    pub anon_20: anon_20,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_double__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_20).write(anon_20 {
            none_: (0 as libc::c_char),
        });
        (&raw mut (*this).has_value_).write(false);
    }
}
impl std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_in_place_t , args: *const [ libc::c_char ; 5] , ) { (&raw mut (*this).anon_23).write(anon_23 { value_ : ::std::mem::ManuallyDrop::new ( { let mut __tmp_1 = { ( * args ) .as_ptr()  }; std::slice::from_raw_parts( __tmp_1  , (0..).take_while(|&i| *(__tmp_1 ).add(i) != 0).count() + 1).to_vec() } ) } ); (&raw mut (*this).has_value_).write(true ); } }
impl std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_3_2(this: *mut Self, mut _a0: std_cpp2rust_invoke_t , f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char> ,f64 ,)> >, value: RvalueRef<f64 >, ) { let f =  f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char> ,f64 ,)>  ; let value =  value.as_ptr() as *mut f64  ; (&raw mut (*this).anon_23).write(unsafe { std::mem::zeroed() }); __invoke_7 ( (&raw const (*(&raw mut (*this).anon_23)).value_).cast_mut().cast::<Vec<libc::c_char> >() , RvalueRef ::bind ( f ) , RvalueRef ::bind ( value ) , ) ;
(&raw mut (*this).has_value_).write(true ); } }
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_23 {
    pub none_: libc::c_char,
    pub value_: ::std::mem::ManuallyDrop<Vec<libc::c_char>>,
}
impl Default for anon_23 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    pub anon_23: anon_23,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).anon_23).write(anon_23 { none_ : (0 as libc::c_char) } ); (&raw mut (*this).has_value_).write(false ); } }
impl Destructible for std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  ; if ( * this ) . has_value_ { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*(&raw const ( * this ) . anon_23 . value_ ).cast_mut().cast::<Vec<libc::c_char> >()) )) ;
} Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_23));
} }
impl std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std_in_place_t,
        args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let args = args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        (&raw mut (*this).anon_27).write(unsafe { std::mem::zeroed() });
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            (&raw const (*(&raw mut (*this).anon_27)).value_)
                .cast_mut()
                .cast::<std_unique_ptr_int__std_default_delete_int__>(),
            RvalueRef::bind(args),
        );
        (&raw mut (*this).has_value_).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_27 {
    pub none_: libc::c_char,
    pub value_: ::std::mem::ManuallyDrop<std_unique_ptr_int__std_default_delete_int__>,
}
impl Default for anon_27 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_ {
    pub anon_27: anon_27,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_ {}
impl Destructible
    for std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_  ;
        if (*this).has_value_ {
            <std_unique_ptr_int__std_default_delete_int__ as Destructible>::destroy(
                LvalueRef::bind(
                    &raw mut (*(&raw const (*this).anon_27.value_)
                        .cast_mut()
                        .cast::<std_unique_ptr_int__std_default_delete_int__>()),
                ),
            );
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_27));
    }
}
impl std_cpp2rust_optional_storage_Pinned__true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_t,
        f: RvalueRef<FnPtr<fn(*mut Pinned, i32)>>,
        value: LvalueRef<i32>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn(*mut Pinned, i32)>;
        let value = value.as_ptr() as *mut i32;
        (&raw mut (*this).anon_30).write(unsafe { std::mem::zeroed() });
        __invoke_9(
            &raw mut (*(&raw mut (*this).anon_30)).value_,
            RvalueRef::bind(f),
            LvalueRef::bind(value),
        );
        (&raw mut (*this).has_value_).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub union anon_30 {
    pub none_: libc::c_char,
    pub value_: Pinned,
}
impl Default for anon_30 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_cpp2rust_optional_storage_Pinned__true_ {
    pub anon_30: anon_30,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_Pinned__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_30).write(anon_30 {
            none_: (0 as libc::c_char),
        });
        (&raw mut (*this).has_value_).write(false);
    }
}
impl std_cpp2rust_optional_storage_M__true_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_in_place_t, args: RvalueRef<M>) {
        let args = args.as_ptr() as *mut M;
        (&raw mut (*this).anon_33).write(anon_33 { value_: (*args) });
        (&raw mut (*this).has_value_).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_33 {
    pub none_: libc::c_char,
    pub value_: M,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_storage_M__true_ {
    pub anon_33: anon_33,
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
pub unsafe fn parse_66(s: LvalueRef<Const<Vec<libc::c_char>>>) -> std_optional_int_ {
    let s = s.as_ptr() as *const Vec<libc::c_char>;
    let mut v: i32 = 0;
    let mut __decomp_67: std_from_chars_result = {
        let _first: *const libc::c_char = (*s).as_ptr();
        let _last: *const libc::c_char = (*s).as_ptr().offset(((*s).len() - 1) as isize);
        from_chars_4(_first, _last, LvalueRef::bind(&mut v), 10)
    };
    if ((__decomp_67.ec) != (0_i32))
        || ((__decomp_67.ptr) != ((*s).as_ptr().offset(((*s).len() - 1) as isize)))
    {
        return {
            let mut __v: std_optional_int_ = ZeroInitialization::zero_init();
            std_optional_int_::constructor_2(
                &raw mut __v,
                *std::cell::LazyCell::force_mut(&mut *&raw mut nullopt_16),
            );
            __v
        };
    }
    return {
        let mut __v: std_optional_int_ = ZeroInitialization::zero_init();
        std_optional_int_::constructor_6_1(&raw mut __v, RvalueRef::bind(&mut v));
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct Pinned {
    pub v: i32,
}
impl Pinned {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32) {
        (&raw mut (*this).v).write(x);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct M {
    pub k: i32,
}
impl M {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const M;
        return (*this).k;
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
        temporary!(__tmp_3: [ *const libc::c_char ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_2: CxxInitializerList<*const libc::c_char> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<*const libc::c_char> = temporary!(
            __tmp_2 = CxxInitializerList::new(
                temporary!(__tmp_3 = [c"12".as_ptr(), c"x".as_ptr(), c"-7".as_ptr(),])
                    as *const *const libc::c_char,
                3
            )
        );
        let mut __begin1: *const *const libc::c_char = (*__range1).begin();
        let mut __end1: *const *const libc::c_char = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut s: Vec<libc::c_char> = {
                let mut __tmp_4 = { *__begin1 };
                std::slice::from_raw_parts(
                    __tmp_4,
                    (0..).take_while(|&i| *(__tmp_4).add(i) != 0).count() + 1,
                )
                .to_vec()
            };
            let _dtor_s = DestroyGuard::new(&raw mut s);
            object!(
                r,
                std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___,
                |r| {
                    temporary!(__tmp_7: std_optional_int_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_8: FnPtr<fn(i32 ,) -> std_optional_double_ > = ZeroInitialization::zero_init());
                    temporary!(__tmp_6: std_optional_double_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_10: FnPtr<fn(*mut Vec<libc::c_char> ,f64 ,)> = ZeroInitialization::zero_init());
                    temporary!(__tmp_5: std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());
                    temporary!(__tmp_11: FnPtr<fn(*mut std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ ,)> = ZeroInitialization::zero_init());
                    {
                        let __object = &mut (*(temporary!(__tmp_5, {
                            let __object = &mut (*(temporary!(
                                __tmp_6 = {
                                    let __object = &mut (*(temporary!(
                                        __tmp_7 = parse_66(LvalueRef::bind(&s),)
                                    )));
                                    temporary!(
                                        __tmp_8 = FnPtr::<fn(i32) -> std_optional_double_>::new(
                                            |mut i: i32| -> std_optional_double_ {
                                                unsafe {
                                                    return {
                                                        temporary!(__tmp_9: f64 = ZeroInitialization::zero_init());
                                                        if (i) > (0) {
                                                            {
                                                                let mut __v: std_optional_double_ =
                                                                    ZeroInitialization::zero_init();
                                                                std_optional_double_::constructor_6_1(&raw mut __v, RvalueRef::bind(temporary!(__tmp_9 =   (   i as f64   ) / ( 8_f64 )   ) )) ;
                                                                __v
                                                            }
                                                        } else {
                                                            {
                                                                let mut __v: std_optional_double_ =
                                                                    ZeroInitialization::zero_init();
                                                                std_optional_double_::constructor_2(
                                                                    &raw mut __v,
                                                                    *std::cell::LazyCell::force_mut(
                                                                        &mut *&raw mut nullopt_16,
                                                                    ),
                                                                );
                                                                __v
                                                            }
                                                        }
                                                    };
                                                }
                                            }
                                        )
                                    );
                                    std_optional_int_::and_then_40_class__lambda_at_optional_monadic_cpp_29_28_ ( RvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_8 ) , )
                                }
                            )));
                            temporary!(
                                __tmp_10 = FnPtr::<fn(*mut Vec<libc::c_char>, f64)>::new(
                                    |__return: *mut Vec<libc::c_char>, mut d: f64| {
                                        unsafe {
                                            __return.write(
                                                libcc2rs::format_c(
                                                    b"%f",
                                                    &[VaArg::Double((d) as f64)],
                                                )
                                                .into_iter()
                                                .map(|__b| __b as libc::c_char)
                                                .chain([0])
                                                .collect::<Vec<_>>(),
                                            );
                                            return;
                                        }
                                    }
                                )
                            );
                            std_optional_double_::transform_41_class__lambda_at_optional_monadic_cpp_32_29_ ( RvalueRef::bind(__object) , &raw mut __tmp_5 , RvalueRef ::bind ( & mut __tmp_10 ) , )
                        })));
                        temporary!(__tmp_11 = FnPtr::<fn(*mut std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ ,)>::new ( | __return: *mut std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ , | { unsafe { std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_6_2(__return, & std::mem::transmute(*b"none\0") ) ;
return ;
;
} } ) );
                        std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::or_else_45_class__lambda_at_optional_monadic_cpp_33_27_ ( RvalueRef::bind(__object) , r , RvalueRef ::bind ( & mut __tmp_11 ) , )
                    }
                }
            );
            {
                {
                    ( *libcc2rs::cout_unsafe()  ).put_str(&string_bytes( &( * ((std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_25 ( LvalueRef::bind(&raw mut r ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) )  ));
                };
                {
                    (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
                }
            };
        }
    }
    object!(
        p,
        std_optional_std_unique_ptr_int__std_default_delete_int___,
        |p| {
            temporary!(__tmp_13: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_12: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
            std_optional_std_unique_ptr_int__std_default_delete_int___::constructor_6_1(
                p,
                RvalueRef::bind(temporary!(__tmp_12, {
                    temporary!(__tmp_13 = 4);
                    make_unique_15(&raw mut __tmp_12, RvalueRef::bind(&mut __tmp_13))
                })),
            )
        }
    );
    let mut q: std_optional_int_ = {
        temporary!(__tmp_14: FnPtr<fn(ParameterObject<std_unique_ptr_int__std_default_delete_int__ >,) -> i32 > = ZeroInitialization::zero_init());
        {
            let __object = &raw mut p;
            temporary!(
                __tmp_14 = FnPtr::<
                    fn(ParameterObject<std_unique_ptr_int__std_default_delete_int__>) -> i32,
                >::new(
                    |u: ParameterObject<std_unique_ptr_int__std_default_delete_int__>| -> i32 {
                        unsafe {
                            let u = u.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
                            return (*((std_unique_ptr_int__std_default_delete_int__::operator_deref(
                                LvalueRef::bind(&raw const (*u)),
                            ))
                            .as_ptr() as *mut i32))
                                + (1);
                        }
                    }
                )
            );
            std_optional_std_unique_ptr_int__std_default_delete_int___::transform_41_class__lambda_at_optional_monadic_cpp_38_30_ ( RvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_14 ) , )
        }
    };
    {
        {
            let mut __tmp_15 = {
                *((std_optional_int_::operator_deref_25(LvalueRef::bind(&raw mut q))).as_ptr()
                    as *mut i32)
            };
            (*libcc2rs::cout_unsafe()).put(__tmp_15);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(pin, std_optional_Pinned_, |pin| {
        temporary!(__tmp_16: FnPtr<fn(*mut Pinned ,i32 ,)> = ZeroInitialization::zero_init());
        {
            let __object = &raw mut q;
            temporary!(
                __tmp_16 =
                    FnPtr::<fn(*mut Pinned, i32)>::new(|__return: *mut Pinned, mut i: i32| {
                        unsafe {
                            Pinned::constructor_1(__return, i);
                            return;
                        }
                    })
            );
            std_optional_int_::transform_37_class__lambda_at_optional_monadic_cpp_40_26_(
                LvalueRef::bind(__object),
                pin,
                RvalueRef::bind(&mut __tmp_16),
            )
        }
    });
    {
        {
            let mut __tmp_17 =
                { (*std_optional_Pinned_::operator_arrow_23(LvalueRef::bind(&raw mut pin))).v };
            (*libcc2rs::cout_unsafe()).put(__tmp_17);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(m, std_optional_M_, |m| {
        temporary!(__tmp_18: M = ZeroInitialization::zero_init());
        std_optional_M_::constructor_6_1(m, RvalueRef::bind(temporary!(__tmp_18 = M { k: 8 })))
    });
    {
        temporary!(__tmp_22: MemberFunctionPointer< Option<unsafe fn(LvalueRef<Const<M >>,) -> i32 > > = ZeroInitialization::zero_init());
        temporary!(__tmp_21: std_optional_int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_24: FnPtr<fn(LvalueRef<Const<M >>,) -> i32 > = ZeroInitialization::zero_init());
        temporary!(__tmp_23: std_optional_int_ = ZeroInitialization::zero_init());
        {
            match ({
                let mut __tmp_20 = {
                    *((std_optional_int_::value_32(RvalueRef::bind(
                        &mut (*(temporary!(
                            __tmp_21 = {
                                temporary!(
                                    __tmp_22 = MemberFunctionPointer::new(Some(
                                        M::get as unsafe fn(LvalueRef<Const<M>>) -> i32
                                    ))
                                );
                                std_optional_M_::transform_39_int__M_ptr__void__const(
                                    LvalueRef::bind(&raw const m),
                                    RvalueRef::bind(&mut __tmp_22),
                                )
                            }
                        ))),
                    )))
                    .as_ptr() as *mut i32)
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_20);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_19,) => {
                    (  * __tmp_19   ).put(   * ((std_optional_int_ :: operator_deref_26 ( RvalueRef::bind(&mut ( * (temporary!(__tmp_23 =   { temporary!(__tmp_24 = FnPtr::<fn(LvalueRef<Const<M >>,) -> i32 >::new ( | x: LvalueRef<Const<M >>, | -> i32 { unsafe { let x =  x.as_ptr() as *const M  ; return ( * x ) . k ;
} } ) ); std_optional_M_::transform_39_class__lambda_at_optional_monadic_cpp_44_29_ ( LvalueRef::bind(&raw const m ) , RvalueRef ::bind ( & mut __tmp_24 ) , ) }   ) ) ) ) , ) ).as_ptr() as *mut i32 )    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    {
        temporary!(__tmp_27: std_optional_int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_28: FnPtr<fn() -> std_optional_int_ > = ZeroInitialization::zero_init());
        temporary!(__tmp_26: std_optional_int_ = ZeroInitialization::zero_init());
        {
            {
                let mut __tmp_25 = {
                    * ((std_optional_int_::value_32 ( RvalueRef::bind(&mut ( * (temporary!(__tmp_26 =   { let __object = &mut ( * (temporary!(__tmp_27, std_optional_int_::constructor_1(&raw mut __tmp_27) ) ) ) ; temporary!(__tmp_28 = FnPtr::<fn() -> std_optional_int_ >::new ( | | -> std_optional_int_ { unsafe { return { temporary!(__tmp_29: i32 = ZeroInitialization::zero_init());{ let mut __v: std_optional_int_  = ZeroInitialization::zero_init(); std_optional_int_::constructor_6_1(&raw mut __v, RvalueRef::bind(temporary!(__tmp_29 = 3 ) )) ;
__v } } ;
} } ) ); std_optional_int_::or_else_45_class__lambda_at_optional_monadic_cpp_46_39_ ( RvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_28 ) , ) }   ) ) ) ) , ) ).as_ptr() as *mut i32 )
                };
                (*libcc2rs::cout_unsafe()).put(__tmp_25);
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    0
}
pub unsafe fn raw_address_68(object: LvalueRef<Vec<libc::c_char>>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut Vec<libc::c_char>;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn construct_at_14(
    mut location: *mut Vec<libc::c_char>,
    args: RvalueRef<Vec<libc::c_char>>,
) -> *mut Vec<libc::c_char> {
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        return {
            let __p: *mut Vec<libc::c_char> =
                (raw_address_68(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write(std::mem::replace(&mut (*args), vec![0]));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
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
impl MoveAssignable for std_optional_std_unique_ptr_int__std_default_delete_int___ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_unique_ptr_int__std_default_delete_int___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_0);
    std::cell::LazyCell::force(&*&raw const in_place_index_1);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_12);
    std::cell::LazyCell::force(&*&raw const nullopt_16);
    std::cell::LazyCell::force(&*&raw const trivial__18);
    std::cell::LazyCell::force(&*&raw const trivial__21);
    std::cell::LazyCell::force(&*&raw const trivial__25);
    std::cell::LazyCell::force(&*&raw const trivial__28);
    std::cell::LazyCell::force(&*&raw const trivial__31);
    std::cell::LazyCell::force(&*&raw const trivial__34);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_19);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_22);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_26);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_29);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_32);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_35);
}
