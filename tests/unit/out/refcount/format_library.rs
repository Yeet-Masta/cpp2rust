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
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std_exception {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_exception>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_exception>),
    pub __destroy: fn(Ptr<std_exception>),
    pub what: fn(LvalueRef<Const<std_exception>>) -> Ptr<i8>,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| std_exception::what(LvalueRef::bind(__this.const_cast())),
    };
    pub fn what_virtual(this: LvalueRef<Const<std_exception>>) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().what;
        __f(this)
    }
}
impl Polymorphic for std_exception {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_exception>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_exception {
    fn delete_virtual(__p: Ptr<std_exception>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_exception {
    fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::exception");
    }
}
impl Destructible for std_exception {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    #[offset(0)]
    #[byte_size(8)]
    container_: Ptr<Vec<i8>>,
}
impl std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1(this: Ptr<Self>, container: LvalueRef<Vec<i8>>) {
        let container = container.as_pointer();
        field!(this, container_).write((container).clone());
    }    pub fn operator_assign_2 ( this: LvalueRef<Self> , value: LvalueRef<Const<i8 >>, ) -> LvalueRef<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ >{
        let this = this.as_pointer();
        let value = value.const_cast();
        {
            let mut __tmp_0 = { field!(this, container_).cloned() };
            let mut __tmp_1 = { (value.read()) };
            __tmp_0.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push((__tmp_1));
                (*__b0).push(0)
            })
        };
        return LvalueRef::bind((this).clone());
    }    pub fn operator_assign_3 ( this: LvalueRef<Self> , value: RvalueRef<i8 >, ) -> LvalueRef<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ >{
        let this = this.as_pointer();
        let value = value.as_pointer();
        {
            let mut __tmp_2 = { field!(this, container_).cloned() };
            let mut __tmp_3 = { (value.read()) };
            __tmp_2.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push((__tmp_3));
                (*__b0).push(0)
            })
        };
        return LvalueRef::bind((this).clone());
    }    pub fn operator_deref ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ >{
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }    pub fn operator_inc_5 ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ >{
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_6(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_pointer();
        return (*this.upgrade().deref()).clone();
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___
{
    #[offset(0)]
    #[byte_size(8)]
    container_: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
}
impl std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ { pub  fn constructor_1(this: Ptr<Self>, container: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) { let container = container.as_pointer(); field!(this, container_).write((( container ) ).clone() ); } pub fn operator_assign_2 ( this: LvalueRef<Self> , value: LvalueRef<Const<i32 >>, ) -> LvalueRef<std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > { let this = this.as_pointer(); let value = value.const_cast(); ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(field!(this , container_).cloned() ) , (value.read()) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_deref ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > { let this = this.as_pointer(); return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_6 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ { let this = this.as_pointer(); return (( * this .upgrade().deref() ) ).clone() ;
} }
impl IteratorTraits for std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ { type DifferenceType = isize ; type ValueType = () ; type Pointer = () ; type Reference = () ; type IteratorCategory = OutputIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    #[offset(0)]
    #[byte_size(8)]
    container_: Ptr<CxxVector<i8>>,
}
impl std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    pub fn constructor_1(this: Ptr<Self>, container: LvalueRef<CxxVector<i8>>) {
        let container = container.as_pointer();
        field!(this, container_).write((container).clone());
    }
    pub fn operator_assign_2(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i8>>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_char__std_allocator_char___> {
        let this = this.as_pointer();
        let value = value.const_cast();
        CxxVector::push_back(
            (field!(this, container_).cloned()).bind_lvalue(),
            (value.read()),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_char__std_allocator_char___> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_char__std_allocator_char___> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    type DifferenceType = isize;
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub fn back_inserter_0(
    container: LvalueRef<Vec<i8>>,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let container = container.as_pointer();
    return {
        let __v: Value<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(__v.as_pointer(), LvalueRef::bind((container ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn back_inserter_1(
    container: LvalueRef<CxxVector<i8>>,
) -> std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    let container = container.as_pointer();
    return {
        let __v: Value<std_back_insert_iterator_std_vector_char__std_allocator_char___> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_back_insert_iterator_std_vector_char__std_allocator_char___::constructor_1(
            __v.as_pointer(),
            LvalueRef::bind((container).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}pub fn back_inserter_2 ( container: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
    let container = container.as_pointer();
    return {
        let __v: Value<std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___::constructor_1(__v.as_pointer(), LvalueRef::bind((container ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i8>,
}
impl std_reverse_iterator_const_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = i8;
    type Pointer = Ptr<i8>;
    type Reference = LvalueRef<Const<i8>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_wchar_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i32>,
}
impl std_reverse_iterator_const_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_wchar_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_wchar_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i32>,
}
impl std_reverse_iterator_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_wchar_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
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
pub fn operator_eq_3(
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
pub type std_chars_format = i32;
pub const std_chars_format_scientific: std_chars_format = 1;
pub const std_chars_format_fixed: std_chars_format = 2;
pub const std_chars_format_hex: std_chars_format = 4;
pub const std_chars_format_general: std_chars_format = 3;
pub fn to_chars_4(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: i32,
    mut base: i32,
) -> std_to_chars_result {
    let mut digits: [i8; 33] = [0_i8; 33];
    let mut size: i32 = 0;
    let mut negative: bool = (value < 0);
    let mut __do_while = true;
    'loop_: while __do_while || (value != 0) {
        __do_while = false;
        let mut digit: i32 = (value % base);
        if (digit < 0) {
            digit = -digit;
        }
        digits[(size.postfix_inc()) as usize] = (if (digit < 10) {
            ((('0' as i8) as i32) + digit)
        } else {
            (((('a' as i8) as i32) + digit) - 10)
        } as i8);
        value = ((value / base) as i32);
    }
    if negative {
        digits[(size.postfix_inc()) as usize] = ('-' as i8);
    }
    if ({ ((last).clone() - (first).clone()) as i64 } < { (size as i64) }) {
        return std_to_chars_result {
            ptr: (last).clone(),
            ec: std_errc_value_too_large,
        };
    }
    'loop_: while (size > 0) {
        first
            .postfix_inc()
            .write(digits[(*size.prefix_dec()) as usize]);
    }
    return std_to_chars_result {
        ptr: (first).clone(),
        ec: <std_errc>::default(),
    };
}
pub fn __charconv_parse_5(mut s: Ptr<i8>, mut end: Ptr<Ptr<i8>>, mut _a2: f32) -> f32 {
    return libcc2rs::c_strtof(((s).clone()), ((end).clone()));
}
pub fn __charconv_parse_6(mut s: Ptr<i8>, mut end: Ptr<Ptr<i8>>, mut _a2: f64) -> f64 {
    return libcc2rs::c_strtod(((s).clone()), ((end).clone()));
}
pub fn __charconv_parse_7(mut s: Ptr<i8>, mut end: Ptr<Ptr<i8>>, mut _a2: f64) -> f64 {
    return libcc2rs::c_strtod(((s).clone()), ((end).clone()));
}
pub fn __charconv_print_8(
    mut s: Ptr<i8>,
    mut n: usize,
    mut format: i8,
    mut precision: i32,
    mut value: f64,
) -> i32 {
    let spec: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        ('%' as i8),
        ('.' as i8),
        ('*' as i8),
        format,
        ('\0' as i8),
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
            elem!((s), __n).write(0);
        }
        __b.len() as i32
    };
}
pub fn __charconv_print_9(
    mut s: Ptr<i8>,
    mut n: usize,
    mut format: i8,
    mut precision: i32,
    mut value: f64,
) -> i32 {
    let spec: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        ('%' as i8),
        ('.' as i8),
        ('*' as i8),
        ('L' as i8),
        format,
        ('\0' as i8),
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
            elem!((s), __n).write(0);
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
pub fn __charconv_next_10(mut text: Ptr<i8>) -> bool {
    let mut p: Ptr<i8> = (text).clone();
    'loop_: while (((p.read()) as i32) != (('e' as i8) as i32)) {
        p.prefix_inc();
    }
    'loop_: while ({ (p).clone() } != { (text).clone() }) {
        p.prefix_dec();
        if (((p.read()) as i32) == (('.' as i8) as i32)) {
            continue 'loop_;
        }
        if (((p.read()) as i32) != (('9' as i8) as i32)) {
            p.with_mut(|__v| {
                __v.prefix_inc();
            });
            return true;
        }
        p.write(('0' as i8));
    }
    return false;
}
pub fn __charconv_shortest_11(mut value: f32) -> std___charconv_decimal {
    let mut result: std___charconv_decimal = <std___charconv_decimal>::default();
    let text: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let exponent: Value<i32> = Rc::new(RefCell::new(0));
    let mut power: bool = ({
        let (__result, __out) = libcc2rs::math::frexpf((value));
        (exponent.as_pointer()).write(__out);
        __result
    } == (0.5_f64 as f32));
    {
        let mut precision: i32 = 0;
        'loop_: while true {
            'for_body: {
                ({
                    __charconv_print_8(
                        text.decay(),
                        ::std::mem::size_of::<[i8; 64]>(),
                        ('e' as i8),
                        precision,
                        (value as f64),
                    )
                });
                if (precision >= 36)
                    || (({ __charconv_parse_5(text.decay(), Ptr::<Ptr<i8>>::null(), 0_f32) })
                        == value)
                {
                    break 'loop_;
                }
                if (power)
                    && ({ __charconv_next_10(text.decay()) })
                    && (({ __charconv_parse_5(text.decay(), Ptr::<Ptr<i8>>::null(), 0_f32) })
                        == value)
                {
                    break 'loop_;
                }
            }
            precision.prefix_inc();
        }
    }
    let mut p: Ptr<i8> = text.decay();
    'loop_: while (((p.read()) as i32) != (('e' as i8) as i32)) {
        'for_body: {
            if (((p.read()) as i32) >= (('0' as i8) as i32))
                && (((p.read()) as i32) <= (('9' as i8) as i32))
            {
                result.digits[(result.size.postfix_inc()) as usize] = (p.read());
            }
        }
        p.prefix_inc();
    }
    result.exponent = (libcc2rs::c_strtol((p.offset((1) as isize)), Ptr::null(), 10) as i32 + 1);
    'loop_: while (result.size > 1)
        && ((result.digits[(result.size - 1) as usize] as i32) == (('0' as i8) as i32))
    {
        result.size.prefix_dec();
    }
    return result;
}
pub fn __charconv_shortest_12(mut value: f64) -> std___charconv_decimal {
    let mut result: std___charconv_decimal = <std___charconv_decimal>::default();
    let text: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let exponent: Value<i32> = Rc::new(RefCell::new(0));
    let mut power: bool = ({
        let (__result, __out) = libcc2rs::math::frexp((value));
        (exponent.as_pointer()).write(__out);
        __result
    } == 0.5_f64);
    {
        let mut precision: i32 = 0;
        'loop_: while true {
            'for_body: {
                ({
                    __charconv_print_8(
                        text.decay(),
                        ::std::mem::size_of::<[i8; 64]>(),
                        ('e' as i8),
                        precision,
                        (value as f64),
                    )
                });
                if (precision >= 36)
                    || (({ __charconv_parse_6(text.decay(), Ptr::<Ptr<i8>>::null(), 0_f64) })
                        == value)
                {
                    break 'loop_;
                }
                if (power)
                    && ({ __charconv_next_10(text.decay()) })
                    && (({ __charconv_parse_6(text.decay(), Ptr::<Ptr<i8>>::null(), 0_f64) })
                        == value)
                {
                    break 'loop_;
                }
            }
            precision.prefix_inc();
        }
    }
    let mut p: Ptr<i8> = text.decay();
    'loop_: while (((p.read()) as i32) != (('e' as i8) as i32)) {
        'for_body: {
            if (((p.read()) as i32) >= (('0' as i8) as i32))
                && (((p.read()) as i32) <= (('9' as i8) as i32))
            {
                result.digits[(result.size.postfix_inc()) as usize] = (p.read());
            }
        }
        p.prefix_inc();
    }
    result.exponent = (libcc2rs::c_strtol((p.offset((1) as isize)), Ptr::null(), 10) as i32 + 1);
    'loop_: while (result.size > 1)
        && ((result.digits[(result.size - 1) as usize] as i32) == (('0' as i8) as i32))
    {
        result.size.prefix_dec();
    }
    return result;
}
pub fn __charconv_shortest_13(mut value: f64) -> std___charconv_decimal {
    let mut result: std___charconv_decimal = <std___charconv_decimal>::default();
    let text: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let exponent: Value<i32> = Rc::new(RefCell::new(0));
    let mut power: bool = ({
        let (__result, __out) = libcc2rs::math::frexp((value));
        (exponent.as_pointer()).write(__out);
        __result
    } == 0.5_f64);
    {
        let mut precision: i32 = 0;
        'loop_: while true {
            'for_body: {
                ({
                    __charconv_print_9(
                        text.decay(),
                        ::std::mem::size_of::<[i8; 64]>(),
                        ('e' as i8),
                        precision,
                        (value as f64),
                    )
                });
                if (precision >= 36)
                    || (({ __charconv_parse_7(text.decay(), Ptr::<Ptr<i8>>::null(), 0_f64) })
                        == value)
                {
                    break 'loop_;
                }
                if (power)
                    && ({ __charconv_next_10(text.decay()) })
                    && (({ __charconv_parse_7(text.decay(), Ptr::<Ptr<i8>>::null(), 0_f64) })
                        == value)
                {
                    break 'loop_;
                }
            }
            precision.prefix_inc();
        }
    }
    let mut p: Ptr<i8> = text.decay();
    'loop_: while (((p.read()) as i32) != (('e' as i8) as i32)) {
        'for_body: {
            if (((p.read()) as i32) >= (('0' as i8) as i32))
                && (((p.read()) as i32) <= (('9' as i8) as i32))
            {
                result.digits[(result.size.postfix_inc()) as usize] = (p.read());
            }
        }
        p.prefix_inc();
    }
    result.exponent = (libcc2rs::c_strtol((p.offset((1) as isize)), Ptr::null(), 10) as i32 + 1);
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
        if ({ field!(this, first).cloned() } == { field!(this, last).cloned() }) {
            field!(this, failed).write(true);
        } else {
            field!(this, first)
                .with_mut(|__v| __v.postfix_inc())
                .write(c);
        }
    }
    pub fn put_2(this: LvalueRef<Self>, mut s: Ptr<i8>) {
        let this = this.as_pointer();
        'loop_: while (((s.read()) as i32) != (('\0' as i8) as i32)) {
            'for_body: {
                ({ std___charconv_output::put_1(LvalueRef::bind(this.clone()), (s.read())) });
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
pub fn __charconv_put_special_14(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f32>,
) -> bool {
    let out = out.as_pointer();
    let value = value.as_pointer();
    if (value.read()).is_sign_negative() {
        ({ std___charconv_output::put_1(LvalueRef::bind((out).clone()), ('-' as i8)) });
        value.write(-(value.read()));
    }
    if (value.read()).is_nan() {
        ({
            std___charconv_output::put_2(
                LvalueRef::bind((out).clone()),
                Ptr::<i8>::from_string_literal(b"nan"),
            )
        });
        return true;
    }
    if (value.read()).is_infinite() {
        ({
            std___charconv_output::put_2(
                LvalueRef::bind((out).clone()),
                Ptr::<i8>::from_string_literal(b"inf"),
            )
        });
        return true;
    }
    return false;
}
pub fn __charconv_put_special_15(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f64>,
) -> bool {
    let out = out.as_pointer();
    let value = value.as_pointer();
    if (value.read()).is_sign_negative() {
        ({ std___charconv_output::put_1(LvalueRef::bind((out).clone()), ('-' as i8)) });
        value.write(-(value.read()));
    }
    if (value.read()).is_nan() {
        ({
            std___charconv_output::put_2(
                LvalueRef::bind((out).clone()),
                Ptr::<i8>::from_string_literal(b"nan"),
            )
        });
        return true;
    }
    if (value.read()).is_infinite() {
        ({
            std___charconv_output::put_2(
                LvalueRef::bind((out).clone()),
                Ptr::<i8>::from_string_literal(b"inf"),
            )
        });
        return true;
    }
    return false;
}
pub fn __charconv_put_special_16(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f64>,
) -> bool {
    let out = out.as_pointer();
    let value = value.as_pointer();
    if (value.read()).is_sign_negative() {
        ({ std___charconv_output::put_1(LvalueRef::bind((out).clone()), ('-' as i8)) });
        value.write(-(value.read()));
    }
    if (value.read()).is_nan() {
        ({
            std___charconv_output::put_2(
                LvalueRef::bind((out).clone()),
                Ptr::<i8>::from_string_literal(b"nan"),
            )
        });
        return true;
    }
    if (value.read()).is_infinite() {
        ({
            std___charconv_output::put_2(
                LvalueRef::bind((out).clone()),
                Ptr::<i8>::from_string_literal(b"inf"),
            )
        });
        return true;
    }
    return false;
}
pub fn __charconv_put_exponent_17(
    out: LvalueRef<std___charconv_output>,
    mut letter: i8,
    mut exponent: i32,
    mut min_digits: i32,
) {
    let out = out.as_pointer();
    ({ std___charconv_output::put_1(LvalueRef::bind((out).clone()), letter) });
    ({
        std___charconv_output::put_1(
            LvalueRef::bind((out).clone()),
            if (exponent < 0) {
                ('-' as i8)
            } else {
                ('+' as i8)
            },
        )
    });
    let digits: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..8).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut end: Ptr<i8> = {
        ({
            to_chars_4(
                digits.decay(),
                digits
                    .decay()
                    .offset((::std::mem::size_of::<[i8; 8]>()) as isize),
                if (exponent < 0) { -exponent } else { exponent },
                10,
            )
        })
        .ptr
        .clone()
    };
    if ({ ((end).clone() - digits.decay()) as i64 } < { (min_digits as i64) }) {
        ({ std___charconv_output::put_1(LvalueRef::bind((out).clone()), ('0' as i8)) });
    }
    {
        let mut p: Ptr<i8> = digits.decay();
        'loop_: while ({ (p).clone() } != { (end).clone() }) {
            'for_body: {
                ({ std___charconv_output::put_1(LvalueRef::bind((out).clone()), (p.read())) });
            }
            p.prefix_inc();
        }
    }
}
pub fn __charconv_put_hex_18(
    out: LvalueRef<std___charconv_output>,
    mut value: f32,
    mut precision: i32,
) {
    let out = out.as_pointer();
    let mut scale: i32 = 0;
    if (precision < 0) && (value != 0_f32) && (value < f32::MIN_POSITIVE) {
        scale = 200;
        value = libcc2rs::math::scalbnf((value), (scale));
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
    if (precision > 40) {
        precision = 40;
    }
    if (precision < 0) {
        {
            let mut __tmp_4 = { text.decay() };
            let __b = (format).with_c_bytes(|__fmt| {
                libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(value as f64).into()]))
            });
            if (::std::mem::size_of::<[i8; 64]>()) > 0 {
                let __n = ::std::cmp::min(__b.len(), (::std::mem::size_of::<[i8; 64]>()) - 1);
                (__tmp_4).write_c_bytes(&__b[..__n]);
                elem!((__tmp_4), __n).write(0);
            }
            __b.len() as i32
        };
    } else {
        ({
            __charconv_print_8(
                text.decay(),
                ::std::mem::size_of::<[i8; 64]>(),
                ('a' as i8),
                precision,
                (value as f64),
            )
        });
    }
    if (true) && (precision >= 0) && (value != 0_f32) && (value < f32::MIN_POSITIVE) {
        ({
            __charconv_print_8(
                text.decay(),
                ::std::mem::size_of::<[i8; 64]>(),
                ('a' as i8),
                precision,
                (1_f64 + libcc2rs::math::scalbn((value as f64), (126))),
            )
        });
        (*text.borrow_mut())[(2) as usize] =
            { (((*text.borrow())[(2) as usize] as i32) - 1) as i8 };
        scale = 126;
    }
    p += 2;
    'loop_: while (((p.read()) as i32) != (('p' as i8) as i32)) {
        'for_body: {
            ({ std___charconv_output::put_1(LvalueRef::bind((out).clone()), (p.read())) });
        }
        p.prefix_inc();
    }
    exponent =
        ({ libcc2rs::c_strtol((p.offset((1) as isize)), Ptr::null(), 10) as i32 } - { scale });
    ({ __charconv_put_exponent_17(LvalueRef::bind((out).clone()), ('p' as i8), exponent, 1) });
}
pub fn __charconv_put_hex_19(
    out: LvalueRef<std___charconv_output>,
    mut value: f64,
    mut precision: i32,
) {
    let out = out.as_pointer();
    let mut scale: i32 = 0;
    if (precision < 0) && (value != 0_f64) && (value < f64::MIN_POSITIVE) {
        scale = 200;
        value = libcc2rs::math::scalbn((value), (scale));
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
    if (precision > 40) {
        precision = 40;
    }
    if (precision < 0) {
        {
            let mut __tmp_5 = { text.decay() };
            let __b = (format).with_c_bytes(|__fmt| {
                libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(value as f64).into()]))
            });
            if (::std::mem::size_of::<[i8; 64]>()) > 0 {
                let __n = ::std::cmp::min(__b.len(), (::std::mem::size_of::<[i8; 64]>()) - 1);
                (__tmp_5).write_c_bytes(&__b[..__n]);
                elem!((__tmp_5), __n).write(0);
            }
            __b.len() as i32
        };
    } else {
        ({
            __charconv_print_8(
                text.decay(),
                ::std::mem::size_of::<[i8; 64]>(),
                ('a' as i8),
                precision,
                (value as f64),
            )
        });
    }
    {}
    p += 2;
    'loop_: while (((p.read()) as i32) != (('p' as i8) as i32)) {
        'for_body: {
            ({ std___charconv_output::put_1(LvalueRef::bind((out).clone()), (p.read())) });
        }
        p.prefix_inc();
    }
    exponent =
        ({ libcc2rs::c_strtol((p.offset((1) as isize)), Ptr::null(), 10) as i32 } - { scale });
    ({ __charconv_put_exponent_17(LvalueRef::bind((out).clone()), ('p' as i8), exponent, 1) });
}
pub fn __charconv_put_hex_20(
    out: LvalueRef<std___charconv_output>,
    mut value: f64,
    mut precision: i32,
) {
    let out = out.as_pointer();
    let mut scale: i32 = 0;
    if (precision < 0) && (value != 0_f64) && (value < f64::MIN_POSITIVE) {
        scale = 200;
        value = libcc2rs::math::scalbn((value), (scale));
    }
    let text: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut format: Ptr<i8> = if true {
        Ptr::<i8>::from_string_literal(b"%La")
    } else {
        Ptr::<i8>::from_string_literal(b"%a")
    };
    let mut p: Ptr<i8> = text.decay();
    let mut exponent: i32 = 0;
    if (precision > 40) {
        precision = 40;
    }
    if (precision < 0) {
        {
            let mut __tmp_6 = { text.decay() };
            let __b = (format).with_c_bytes(|__fmt| {
                libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(value as f64).into()]))
            });
            if (::std::mem::size_of::<[i8; 64]>()) > 0 {
                let __n = ::std::cmp::min(__b.len(), (::std::mem::size_of::<[i8; 64]>()) - 1);
                (__tmp_6).write_c_bytes(&__b[..__n]);
                elem!((__tmp_6), __n).write(0);
            }
            __b.len() as i32
        };
    } else {
        ({
            __charconv_print_9(
                text.decay(),
                ::std::mem::size_of::<[i8; 64]>(),
                ('a' as i8),
                precision,
                (value as f64),
            )
        });
    }
    {}
    p += 2;
    'loop_: while (((p.read()) as i32) != (('p' as i8) as i32)) {
        'for_body: {
            ({ std___charconv_output::put_1(LvalueRef::bind((out).clone()), (p.read())) });
        }
        p.prefix_inc();
    }
    exponent =
        ({ libcc2rs::c_strtol((p.offset((1) as isize)), Ptr::null(), 10) as i32 } - { scale });
    ({ __charconv_put_exponent_17(LvalueRef::bind((out).clone()), ('p' as i8), exponent, 1) });
}
pub fn __charconv_to_chars_21(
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
    if ({
        __charconv_put_special_14(
            LvalueRef::bind(out.as_pointer()),
            LvalueRef::bind(value.as_pointer()),
        )
    }) {
        return ({ std___charconv_output::result(LvalueRef::bind(out.as_pointer())) });
    }
    if (format == std_chars_format_hex) {
        ({
            __charconv_put_hex_18(
                LvalueRef::bind(out.as_pointer()),
                { (*value.borrow()) },
                -1_i32,
            )
        });
        return ({ std___charconv_output::result(LvalueRef::bind(out.as_pointer())) });
    }
    let mut decimal: std___charconv_decimal = ({ __charconv_shortest_11({ (*value.borrow()) }) });
    let mut exponent: i32 = if ((*value.borrow()) == 0_f32) {
        0
    } else {
        (decimal.exponent - 1)
    };
    let mut scientific: bool = (format == std_chars_format_scientific);
    if plain {
        let mut point: i32 = ((decimal.size > 1) as i32);
        let mut with_exponent: i32 = ((decimal.size + point)
            + (if (exponent >= 100) || (exponent <= -100_i32) {
                5
            } else {
                4
            }));
        let mut without: i32 = if (exponent < 0) {
            ((decimal.size + 1) - exponent)
        } else {
            if ((exponent + 1) >= decimal.size) {
                (exponent + 1)
            } else {
                (decimal.size + 1)
            }
        };
        scientific = (with_exponent < without);
    } else if (format == std_chars_format_general) {
        scientific = (exponent < -4_i32) || (exponent >= 6);
    }
    if scientific {
        ({
            std___charconv_output::put_1(
                LvalueRef::bind(out.as_pointer()),
                decimal.digits[(0) as usize],
            )
        });
        if (decimal.size > 1) {
            ({ std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), ('.' as i8)) });
            {
                let mut i: i32 = 1;
                'loop_: while (i < decimal.size) {
                    'for_body: {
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
        ({
            __charconv_put_exponent_17(LvalueRef::bind(out.as_pointer()), ('e' as i8), exponent, 2)
        });
    } else if (exponent < 0) {
        ({
            std___charconv_output::put_2(
                LvalueRef::bind(out.as_pointer()),
                Ptr::<i8>::from_string_literal(b"0."),
            )
        });
        {
            let mut i: i32 = -1_i32;
            'loop_: while (i > exponent) {
                'for_body: {
                    ({
                        std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), ('0' as i8))
                    });
                }
                i.prefix_dec();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i < decimal.size) {
                'for_body: {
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
    } else if ((exponent + 1) > decimal.size) {
        let mut size: i32 = ({
            __charconv_print_8(Ptr::<i8>::null(), 0_usize, ('f' as i8), 0, {
                ((*value.borrow()) as f64)
            })
        });
        let mut text: Ptr<i8> = Ptr::alloc_array(
            (0..((size + 1) as usize))
                .map(|_| 0_i8)
                .collect::<Box<[i8]>>(),
        );
        ({
            __charconv_print_8((text).clone(), ((size + 1) as usize), ('f' as i8), 0, {
                ((*value.borrow()) as f64)
            })
        });
        ({ std___charconv_output::put_2(LvalueRef::bind(out.as_pointer()), (text).clone()) });
        text.delete();
    } else {
        {
            let mut i: i32 = 0;
            'loop_: while (i < decimal.size) {
                'for_body: {
                    if (i == (exponent + 1)) {
                        ({
                            std___charconv_output::put_1(
                                LvalueRef::bind(out.as_pointer()),
                                ('.' as i8),
                            )
                        });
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
    return ({ std___charconv_output::result(LvalueRef::bind(out.as_pointer())) });
}
pub fn __charconv_to_chars_22(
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
    if ({
        __charconv_put_special_15(
            LvalueRef::bind(out.as_pointer()),
            LvalueRef::bind(value.as_pointer()),
        )
    }) {
        return ({ std___charconv_output::result(LvalueRef::bind(out.as_pointer())) });
    }
    if (format == std_chars_format_hex) {
        ({
            __charconv_put_hex_19(
                LvalueRef::bind(out.as_pointer()),
                { (*value.borrow()) },
                -1_i32,
            )
        });
        return ({ std___charconv_output::result(LvalueRef::bind(out.as_pointer())) });
    }
    let mut decimal: std___charconv_decimal = ({ __charconv_shortest_12({ (*value.borrow()) }) });
    let mut exponent: i32 = if ((*value.borrow()) == 0_f64) {
        0
    } else {
        (decimal.exponent - 1)
    };
    let mut scientific: bool = (format == std_chars_format_scientific);
    if plain {
        let mut point: i32 = ((decimal.size > 1) as i32);
        let mut with_exponent: i32 = ((decimal.size + point)
            + (if (exponent >= 100) || (exponent <= -100_i32) {
                5
            } else {
                4
            }));
        let mut without: i32 = if (exponent < 0) {
            ((decimal.size + 1) - exponent)
        } else {
            if ((exponent + 1) >= decimal.size) {
                (exponent + 1)
            } else {
                (decimal.size + 1)
            }
        };
        scientific = (with_exponent < without);
    } else if (format == std_chars_format_general) {
        scientific = (exponent < -4_i32) || (exponent >= 6);
    }
    if scientific {
        ({
            std___charconv_output::put_1(
                LvalueRef::bind(out.as_pointer()),
                decimal.digits[(0) as usize],
            )
        });
        if (decimal.size > 1) {
            ({ std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), ('.' as i8)) });
            {
                let mut i: i32 = 1;
                'loop_: while (i < decimal.size) {
                    'for_body: {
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
        ({
            __charconv_put_exponent_17(LvalueRef::bind(out.as_pointer()), ('e' as i8), exponent, 2)
        });
    } else if (exponent < 0) {
        ({
            std___charconv_output::put_2(
                LvalueRef::bind(out.as_pointer()),
                Ptr::<i8>::from_string_literal(b"0."),
            )
        });
        {
            let mut i: i32 = -1_i32;
            'loop_: while (i > exponent) {
                'for_body: {
                    ({
                        std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), ('0' as i8))
                    });
                }
                i.prefix_dec();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i < decimal.size) {
                'for_body: {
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
    } else if ((exponent + 1) > decimal.size) {
        let mut size: i32 = ({
            __charconv_print_8(Ptr::<i8>::null(), 0_usize, ('f' as i8), 0, {
                ((*value.borrow()) as f64)
            })
        });
        let mut text: Ptr<i8> = Ptr::alloc_array(
            (0..((size + 1) as usize))
                .map(|_| 0_i8)
                .collect::<Box<[i8]>>(),
        );
        ({
            __charconv_print_8((text).clone(), ((size + 1) as usize), ('f' as i8), 0, {
                ((*value.borrow()) as f64)
            })
        });
        ({ std___charconv_output::put_2(LvalueRef::bind(out.as_pointer()), (text).clone()) });
        text.delete();
    } else {
        {
            let mut i: i32 = 0;
            'loop_: while (i < decimal.size) {
                'for_body: {
                    if (i == (exponent + 1)) {
                        ({
                            std___charconv_output::put_1(
                                LvalueRef::bind(out.as_pointer()),
                                ('.' as i8),
                            )
                        });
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
    return ({ std___charconv_output::result(LvalueRef::bind(out.as_pointer())) });
}
pub fn __charconv_to_chars_23(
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
    if ({
        __charconv_put_special_16(
            LvalueRef::bind(out.as_pointer()),
            LvalueRef::bind(value.as_pointer()),
        )
    }) {
        return ({ std___charconv_output::result(LvalueRef::bind(out.as_pointer())) });
    }
    if (format == std_chars_format_hex) {
        ({
            __charconv_put_hex_20(
                LvalueRef::bind(out.as_pointer()),
                { (*value.borrow()) },
                -1_i32,
            )
        });
        return ({ std___charconv_output::result(LvalueRef::bind(out.as_pointer())) });
    }
    let mut decimal: std___charconv_decimal = ({ __charconv_shortest_13({ (*value.borrow()) }) });
    let mut exponent: i32 = if ((*value.borrow()) == 0_f64) {
        0
    } else {
        (decimal.exponent - 1)
    };
    let mut scientific: bool = (format == std_chars_format_scientific);
    if plain {
        let mut point: i32 = ((decimal.size > 1) as i32);
        let mut with_exponent: i32 = ((decimal.size + point)
            + (if (exponent >= 100) || (exponent <= -100_i32) {
                5
            } else {
                4
            }));
        let mut without: i32 = if (exponent < 0) {
            ((decimal.size + 1) - exponent)
        } else {
            if ((exponent + 1) >= decimal.size) {
                (exponent + 1)
            } else {
                (decimal.size + 1)
            }
        };
        scientific = (with_exponent < without);
    } else if (format == std_chars_format_general) {
        scientific = (exponent < -4_i32) || (exponent >= 6);
    }
    if scientific {
        ({
            std___charconv_output::put_1(
                LvalueRef::bind(out.as_pointer()),
                decimal.digits[(0) as usize],
            )
        });
        if (decimal.size > 1) {
            ({ std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), ('.' as i8)) });
            {
                let mut i: i32 = 1;
                'loop_: while (i < decimal.size) {
                    'for_body: {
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
        ({
            __charconv_put_exponent_17(LvalueRef::bind(out.as_pointer()), ('e' as i8), exponent, 2)
        });
    } else if (exponent < 0) {
        ({
            std___charconv_output::put_2(
                LvalueRef::bind(out.as_pointer()),
                Ptr::<i8>::from_string_literal(b"0."),
            )
        });
        {
            let mut i: i32 = -1_i32;
            'loop_: while (i > exponent) {
                'for_body: {
                    ({
                        std___charconv_output::put_1(LvalueRef::bind(out.as_pointer()), ('0' as i8))
                    });
                }
                i.prefix_dec();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i < decimal.size) {
                'for_body: {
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
    } else if ((exponent + 1) > decimal.size) {
        let mut size: i32 = ({
            __charconv_print_9(Ptr::<i8>::null(), 0_usize, ('f' as i8), 0, {
                ((*value.borrow()) as f64)
            })
        });
        let mut text: Ptr<i8> = Ptr::alloc_array(
            (0..((size + 1) as usize))
                .map(|_| 0_i8)
                .collect::<Box<[i8]>>(),
        );
        ({
            __charconv_print_9((text).clone(), ((size + 1) as usize), ('f' as i8), 0, {
                ((*value.borrow()) as f64)
            })
        });
        ({ std___charconv_output::put_2(LvalueRef::bind(out.as_pointer()), (text).clone()) });
        text.delete();
    } else {
        {
            let mut i: i32 = 0;
            'loop_: while (i < decimal.size) {
                'for_body: {
                    if (i == (exponent + 1)) {
                        ({
                            std___charconv_output::put_1(
                                LvalueRef::bind(out.as_pointer()),
                                ('.' as i8),
                            )
                        });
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
    return ({ std___charconv_output::result(LvalueRef::bind(out.as_pointer())) });
}
pub fn __charconv_to_chars_24(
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
    if ({
        __charconv_put_special_14(
            LvalueRef::bind(out.as_pointer()),
            LvalueRef::bind(value.as_pointer()),
        )
    }) {
        return ({ std___charconv_output::result(LvalueRef::bind(out.as_pointer())) });
    }
    if (precision < 0) {
        precision = 6;
    }
    if (format == std_chars_format_hex) {
        ({
            __charconv_put_hex_18(
                LvalueRef::bind(out.as_pointer()),
                { (*value.borrow()) },
                precision,
            )
        });
        return ({ std___charconv_output::result(LvalueRef::bind(out.as_pointer())) });
    };
    let mut letter: i8 = if (format == std_chars_format_scientific) {
        ('e' as i8)
    } else {
        if (format == std_chars_format_fixed) {
            ('f' as i8)
        } else {
            ('g' as i8)
        }
    };
    let mut size: i32 = ({
        __charconv_print_8(Ptr::<i8>::null(), 0_usize, letter, precision, {
            ((*value.borrow()) as f64)
        })
    });
    let mut text: Ptr<i8> = Ptr::alloc_array(
        (0..((size + 1) as usize))
            .map(|_| 0_i8)
            .collect::<Box<[i8]>>(),
    );
    ({
        __charconv_print_8((text).clone(), ((size + 1) as usize), letter, precision, {
            ((*value.borrow()) as f64)
        })
    });
    ({ std___charconv_output::put_2(LvalueRef::bind(out.as_pointer()), (text).clone()) });
    text.delete();
    return ({ std___charconv_output::result(LvalueRef::bind(out.as_pointer())) });
}
pub fn __charconv_to_chars_25(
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
    if ({
        __charconv_put_special_15(
            LvalueRef::bind(out.as_pointer()),
            LvalueRef::bind(value.as_pointer()),
        )
    }) {
        return ({ std___charconv_output::result(LvalueRef::bind(out.as_pointer())) });
    }
    if (precision < 0) {
        precision = 6;
    }
    if (format == std_chars_format_hex) {
        ({
            __charconv_put_hex_19(
                LvalueRef::bind(out.as_pointer()),
                { (*value.borrow()) },
                precision,
            )
        });
        return ({ std___charconv_output::result(LvalueRef::bind(out.as_pointer())) });
    };
    let mut letter: i8 = if (format == std_chars_format_scientific) {
        ('e' as i8)
    } else {
        if (format == std_chars_format_fixed) {
            ('f' as i8)
        } else {
            ('g' as i8)
        }
    };
    let mut size: i32 = ({
        __charconv_print_8(Ptr::<i8>::null(), 0_usize, letter, precision, {
            ((*value.borrow()) as f64)
        })
    });
    let mut text: Ptr<i8> = Ptr::alloc_array(
        (0..((size + 1) as usize))
            .map(|_| 0_i8)
            .collect::<Box<[i8]>>(),
    );
    ({
        __charconv_print_8((text).clone(), ((size + 1) as usize), letter, precision, {
            ((*value.borrow()) as f64)
        })
    });
    ({ std___charconv_output::put_2(LvalueRef::bind(out.as_pointer()), (text).clone()) });
    text.delete();
    return ({ std___charconv_output::result(LvalueRef::bind(out.as_pointer())) });
}
pub fn __charconv_to_chars_26(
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
    if ({
        __charconv_put_special_16(
            LvalueRef::bind(out.as_pointer()),
            LvalueRef::bind(value.as_pointer()),
        )
    }) {
        return ({ std___charconv_output::result(LvalueRef::bind(out.as_pointer())) });
    }
    if (precision < 0) {
        precision = 6;
    }
    if (format == std_chars_format_hex) {
        ({
            __charconv_put_hex_20(
                LvalueRef::bind(out.as_pointer()),
                { (*value.borrow()) },
                precision,
            )
        });
        return ({ std___charconv_output::result(LvalueRef::bind(out.as_pointer())) });
    };
    let mut letter: i8 = if (format == std_chars_format_scientific) {
        ('e' as i8)
    } else {
        if (format == std_chars_format_fixed) {
            ('f' as i8)
        } else {
            ('g' as i8)
        }
    };
    let mut size: i32 = ({
        __charconv_print_9(Ptr::<i8>::null(), 0_usize, letter, precision, {
            ((*value.borrow()) as f64)
        })
    });
    let mut text: Ptr<i8> = Ptr::alloc_array(
        (0..((size + 1) as usize))
            .map(|_| 0_i8)
            .collect::<Box<[i8]>>(),
    );
    ({
        __charconv_print_9((text).clone(), ((size + 1) as usize), letter, precision, {
            ((*value.borrow()) as f64)
        })
    });
    ({ std___charconv_output::put_2(LvalueRef::bind(out.as_pointer()), (text).clone()) });
    text.delete();
    return ({ std___charconv_output::result(LvalueRef::bind(out.as_pointer())) });
}
pub fn to_chars_27(mut first: Ptr<i8>, mut last: Ptr<i8>, mut value: f32) -> std_to_chars_result {
    return ({ __charconv_to_chars_21(first, last, value, <std_chars_format>::default(), true) });
}
pub fn to_chars_28(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: f32,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return ({ __charconv_to_chars_21(first, last, value, format, false) });
}
pub fn to_chars_29(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: f32,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return ({ __charconv_to_chars_24(first, last, value, format, precision) });
}
pub fn to_chars_30(mut first: Ptr<i8>, mut last: Ptr<i8>, mut value: f64) -> std_to_chars_result {
    return ({ __charconv_to_chars_22(first, last, value, <std_chars_format>::default(), true) });
}
pub fn to_chars_31(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: f64,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return ({ __charconv_to_chars_22(first, last, value, format, false) });
}
pub fn to_chars_32(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return ({ __charconv_to_chars_25(first, last, value, format, precision) });
}
pub fn to_chars_33(mut first: Ptr<i8>, mut last: Ptr<i8>, mut value: f64) -> std_to_chars_result {
    return ({ __charconv_to_chars_23(first, last, value, <std_chars_format>::default(), true) });
}
pub fn to_chars_34(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: f64,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return ({ __charconv_to_chars_23(first, last, value, format, false) });
}
pub fn to_chars_35(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return ({ __charconv_to_chars_26(first, last, value, format, precision) });
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub fn constructor_5_1(this: Ptr<Self>, mut first: Ptr<i8>, mut last: Ptr<i8>) {
        field!(this, data_).write(if ({ (first).clone() } == { (last).clone() }) {
            Ptr::<i8>::null()
        } else {
            (first).clone()
        });
        field!(this, size_).write(((((last).clone() - (first).clone()) as i64) as usize));
    }
}
libcc2rs::shared_static!(
    pub static npos_36: Value<usize> = Rc::new(RefCell::new((-1_i32 as usize)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i8>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i8>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn constructor_4(this: Ptr<Self>, mut chars: Ptr<i8>) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(
            ({ std_basic_string_view_char__std_char_traits_char__::__length((chars).clone()) }),
        );
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_)
            .cloned()
            .offset((field!(this, size_).read()) as isize);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut pos: usize) -> LvalueRef<Const<i8>> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, data_).cloned().offset((pos) as isize));
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn substr(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        if (pos > field!(this, size_).read()) {
            ({
                throwing___throw_out_of_range_37(Ptr::<i8>::from_string_literal(
                    b"basic_string_view::substr",
                ))
            });
        }
        return {
            let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                __v.as_pointer(),
                field!(this, data_).cloned().offset((pos) as isize),
                if (n < (field!(this, size_).read()).wrapping_sub(pos)) {
                    n
                } else {
                    (field!(this, size_).read()).wrapping_sub(pos)
                },
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn find_45(this: LvalueRef<Const<Self>>, c: i8, mut pos: usize) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        'loop_: while (pos < field!(this, size_).read()) {
            'for_body: {
                if ({
                    char_traits_eq_38(
                        LvalueRef::bind(field!(this, data_).cloned().offset((pos) as isize)),
                        LvalueRef::bind(c.as_pointer()),
                    )
                }) {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return (18446744073709551615 as usize);
    }
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_7: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_7 = Rc::new(RefCell::new(0_i8)));
                char_traits_eq_38(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_7.as_pointer()),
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
        {
            std_basic_string_view_char__std_char_traits_char__ {
                data_: Ptr::<i8>::null(),
                size_: 0_usize,
            }
        }
    }
}
impl std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    pub fn constructor_5_1(this: Ptr<Self>, mut first: Ptr<i32>, mut last: Ptr<i32>) {
        field!(this, data_).write(if ({ (first).clone() } == { (last).clone() }) {
            Ptr::<i32>::null()
        } else {
            (first).clone()
        });
        field!(this, size_).write(((((last).clone() - (first).clone()) as i64) as usize));
    }
}
libcc2rs::shared_static!(
    pub static npos_39: Value<usize> = Rc::new(RefCell::new((-1_i32 as usize)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i32>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn constructor_4(this: Ptr<Self>, mut chars: Ptr<i32>) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(
            ({
                std_basic_string_view_wchar_t__std_char_traits_wchar_t__::__length((chars).clone())
            }),
        );
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, data_)
            .cloned()
            .offset((field!(this, size_).read()) as isize);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut pos: usize) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, data_).cloned().offset((pos) as isize));
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn substr(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
    ) -> std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
        let this = this.const_cast();
        if (pos > field!(this, size_).read()) {
            ({
                throwing___throw_out_of_range_37(Ptr::<i8>::from_string_literal(
                    b"basic_string_view::substr",
                ))
            });
        }
        return {
            let __v: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_3(
                __v.as_pointer(),
                field!(this, data_).cloned().offset((pos) as isize),
                if (n < (field!(this, size_).read()).wrapping_sub(pos)) {
                    n
                } else {
                    (field!(this, size_).read()).wrapping_sub(pos)
                },
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < field!(this, size_).read()) && (i < other.size_) {
                'for_body: {
                    if ({
                        char_traits_lt_40(
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                        )
                    }) {
                        return -1_i32;
                    }
                    if ({
                        char_traits_lt_40(
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                        )
                    }) {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if (field!(this, size_).read() < other.size_) {
            -1_i32
        } else {
            if (field!(this, size_).read() > other.size_) {
                1
            } else {
                0
            }
        };
    }
    pub fn find_45(this: LvalueRef<Const<Self>>, c: i32, mut pos: usize) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        let c: Value<i32> = Rc::new(RefCell::new(c));
        'loop_: while (pos < field!(this, size_).read()) {
            'for_body: {
                if ({
                    char_traits_eq_41(
                        LvalueRef::bind(field!(this, data_).cloned().offset((pos) as isize)),
                        LvalueRef::bind(c.as_pointer()),
                    )
                }) {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return (18446744073709551615 as usize);
    }
    fn __length(mut chars: Ptr<i32>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_8: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_8 = Rc::new(RefCell::new(0_i32)));
                char_traits_eq_41(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_8.as_pointer()),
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
        {
            std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
                data_: Ptr::<i32>::null(),
                size_: 0_usize,
            }
        }
    }
}
pub fn operator_cmp_42(
    a: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    mut b: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
) -> libcc2rs::StrongOrdering {
    let a: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
        Rc::new(RefCell::new(a));
    let mut order: i32 = ({
        std_basic_string_view_wchar_t__std_char_traits_wchar_t__::compare_29(
            LvalueRef::bind(a.as_pointer()),
            (b).clone(),
        )
    });
    return if (order < 0) {
        (*libcc2rs::strong_ordering_less().upgrade().deref())
    } else {
        if (order > 0) {
            (*libcc2rs::strong_ordering_greater().upgrade().deref())
        } else {
            (*libcc2rs::strong_ordering_equivalent().upgrade().deref())
        }
    };
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub fn constructor_12_1(
        this: Ptr<Self>,
        mut first: Ptr<i8>,
        mut last: Ptr<i8>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_char_ptr_void ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , )
        });
    }
}
libcc2rs::shared_static!(
    pub static npos_43: Value<usize> = Rc::new(RefCell::new((-1_i32 as usize)));
);
pub fn operator_cmp_44(
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        operator_cmp_42(
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind((a ).clone()) , )
            }),
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind((b ).clone()) , )
            }),
        )
    });
}
pub type anon_45 = usize;
pub const anon_45___local: anon_45 = 3;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    capacity_: usize,
    #[offset(24)]
    empty_: i32,
    #[offset(28)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, data_).write(Ptr::<i32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(CxxAllocator::zero_init());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<i32>>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<i32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = other.as_pointer();
        field!(this, data_).write(field!(other, data_).cloned());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release(
                LvalueRef::bind((other).clone()),
            )
        });
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        mut chars: Ptr<i32>,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                n,
            )
        });
    }
    pub fn constructor_11(
        this: Ptr<Self>,
        mut n: usize,
        mut c: i32,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
                LvalueRef::bind(this.clone()),
                n,
                c,
            )
        });
    }
    pub fn to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return {
            let __v: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_3(
                __v.as_pointer(),
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this.clone()) , )
                }),
                field!(this, size_).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn begin_24(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        });
    }
    pub fn begin_25(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        });
    }
    pub fn end_26(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        })
        .offset((field!(this, size_).read()) as isize);
    }
    pub fn end_27(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        })
        .offset((field!(this, size_).read()) as isize);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return ((((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div((::std::mem::size_of::<i32>() as u64)) as u64)
            .wrapping_sub(1_u64) as usize);
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if (field!(this, capacity_).read() > (anon_45___local as usize)) {
            field!(this, capacity_).read()
        } else {
            (anon_45___local as usize)
        };
    }
    pub fn resize_41(this: LvalueRef<Self>, mut n: usize, mut c: i32) {
        let this = this.as_pointer();
        if (n > field!(this, size_).read()) {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60 ( LvalueRef::bind(this.clone()) , ( n ) . wrapping_sub ( field!(this , size_).read() ) , c , )
            });
        } else {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , n , )
            });
        }
    }
    pub fn resize_42(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::resize_41(
                LvalueRef::bind(this.clone()),
                n,
                0_i32,
            )
        });
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        if (n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read())) {
            let mut old_capacity: usize = field!(this, capacity_).read();
            let mut old: Ptr<i32> = ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__grow(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_add(n),
                )
            });
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    field!(this, data_)
                        .cloned()
                        .offset((field!(this, size_).read()) as isize),
                    (chars).clone(),
                    n,
                )
            });
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , (old ).clone() , old_capacity , )
            });
        } else {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    field!(this, data_)
                        .cloned()
                        .offset((field!(this, size_).read()) as isize),
                    (chars).clone(),
                    n,
                )
            });
        }
        if (n != 0_usize) {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this.clone()) , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) } ) , field!(other, size_).read() , ) } ) ).as_pointer() ) ;
    }
    pub fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        if (n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read())) {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__reallocate ( LvalueRef::bind(this.clone()) , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , ) } ) , )
            });
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < n) {
                'for_body: {
                    elem!(
                        field!(this, data_).cloned(),
                        (field!(this, size_).read()).wrapping_add(i)
                    )
                    .write(c);
                }
                i.prefix_inc();
            }
        }
        if (n != 0_usize) {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn push_back(this: LvalueRef<Self>, mut c: i32) {
        let this = this.as_pointer();
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
                LvalueRef::bind(this.clone()),
                1_usize,
                c,
            )
        });
    }
    pub fn insert_82(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut chars: Ptr<i32>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::insert"),
            )
        });
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::replace_96 ( LvalueRef::bind(this.clone()) , pos , 0_usize , chars , n , ) } ) ).as_pointer() ) ;
    }
    pub fn insert_84(
        this: LvalueRef<Self>,
        mut pos: usize,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_82 ( LvalueRef::bind(this.clone()) , pos , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) } ) , field!(other, size_).read() , ) } ) ).as_pointer() ) ;
    }
    pub fn insert_86(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_10: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_9: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( { temporary!(__tmp_9, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(__tmp_9.as_pointer(), n , c , LvalueRef::bind(temporary!(__tmp_10 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ); std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_84 ( LvalueRef::bind(this.clone()) , pos , LvalueRef ::bind ( __tmp_9.as_pointer() ) , ) } ) ).as_pointer()
        });
    }
    pub fn erase_93(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::erase"),
            )
        });
        n = ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        });
        if (n != 0_usize) {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    field!(this, data_).cloned().offset((pos) as isize),
                    field!(this, data_)
                        .cloned()
                        .offset((pos) as isize)
                        .offset((n) as isize),
                    ((field!(this, size_).read()).wrapping_sub(pos)).wrapping_sub(n),
                )
            });
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_sub ( n ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn replace_96(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: Ptr<i32>,
        mut chars_n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::replace"),
            )
        });
        n = ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        });
        if (chars_n == 0_usize) {
            return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::erase_93 ( LvalueRef::bind(this.clone()) , pos , n , ) } ) ).as_pointer() ) ;
        }
        let mut size: usize = ((field!(this, size_).read()).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if (size > field!(this, capacity_).read()) {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(this.clone()) , size , )
            })
        } else {
            field!(this, capacity_).read()
        };
        let mut replaced: Ptr<i32> = ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (replaced).clone(),
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114 ( LvalueRef::bind(this.clone()) , )
                }),
                pos,
            )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                replaced.offset((pos) as isize),
                (chars).clone(),
                chars_n,
            )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy ( replaced . offset ( ( pos ) as isize ) . offset ( ( chars_n ) as isize ) , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) , ( ( field!(this , size_).read() ) . wrapping_sub ( pos ) ) . wrapping_sub ( n ) , )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        });
        field!(this, capacity_).write(capacity);
        field!(this, data_).write((replaced).clone());
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
                LvalueRef::bind(this.clone()),
                size,
            )
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn c_str(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        });
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            (field_ptr!(this, empty_))
        };
    }
    pub fn data_114(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        });
    }
    fn __copy(mut to: Ptr<i32>, mut from: Ptr<i32>, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < n) {
                'for_body: {
                    elem!(to, i).write((elem!(from, i).read()));
                }
                i.prefix_inc();
            }
        }
    }
    fn __data(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            (field_ptr!(this, empty_))
        };
    }
    fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: Ptr<i8>) {
        let this = this.const_cast();
        if (pos > field!(this, size_).read()) {
            ({ throwing___throw_out_of_range_37((what).clone()) });
        }
    }
    fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = this.const_cast();
        return if (n < (field!(this, size_).read()).wrapping_sub(pos)) {
            n
        } else {
            (field!(this, size_).read()).wrapping_sub(pos)
        };
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(field!(this, data_).cloned()).is_null() {
            elem!(field!(this, data_).cloned(), n).write(0_i32);
        }
    }
    fn __release(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, data_).write(Ptr::<i32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
    }
    fn __allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        {
            return Ptr::alloc_array(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_i32)
                    .collect::<Box<[i32]>>(),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<i32>, mut n: usize) {
        let this = this.as_pointer();
        {
            allocated.delete();
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if (n
            > ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::max_size ( LvalueRef::bind(this.clone()) , )
            }))
        {
            ({
                throwing___throw_length_error_46(Ptr::<i8>::from_string_literal(
                    b"basic_string::_M_create",
                ))
            });
        }
        return if ( ( n < ( 2_usize ) . wrapping_mul ( ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity ( LvalueRef::bind(this.clone()) , ) } ) ) ) ) && ( ( n > ( anon_45___local as usize ) ) ) { ( 2_usize ) . wrapping_mul ( ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity ( LvalueRef::bind(this.clone()) , ) } ) ) } else { n } ;
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut capacity: usize = ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(this.clone()) , n , )
        });
        let mut grown: Ptr<i32> = ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (grown).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        });
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<i32> = field!(this, data_).cloned();
        field!(this, data_).write((grown).clone());
        return old;
    }
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<i32> = ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this.clone()),
                n,
            )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (moved).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        });
        field!(this, data_).write((moved).clone());
        field!(this, capacity_).write(n);
    }
    pub fn __resize_and_overwrite_43_class__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_bits_basic_string_h_4535_9_(
        this: LvalueRef<Self>,
        mut n: usize,
        f: FnPtr<fn(Ptr<i32>, i32) -> i32>,
    ) {
        let this = this.as_pointer();
        let f: Value<FnPtr<fn(Ptr<i32>, i32) -> i32>> = Rc::new(RefCell::new(f));
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::resize_42(
                LvalueRef::bind(this.clone()),
                n,
            )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
                LvalueRef::bind(this.clone()),
                {
                    (({
                        (*f.borrow()) .call ( ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data ( LvalueRef::bind(this.clone()) , ) } ) , ( n as i32 ) , )
                    }) as usize)
                },
            )
        });
    }
    pub fn append_61_const_char_ptr_void(
        this: LvalueRef<Self>,
        mut first: Ptr<i8>,
        mut last: Ptr<i8>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while ({ (first).clone() } != { (last).clone() }) {
            'for_body: {
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(chars .as_pointer() ) , ( ( first .read() ) as i32 ) , )
                });
            }
            first.prefix_inc();
        }
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( chars .as_pointer() ) , ) } ) ).as_pointer() ) ;
    }
    pub fn append_63_class_std_basic_string_view_wchar_t_(
        this: LvalueRef<Self>,
        chars: LvalueRef<Const<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let chars = chars.const_cast();
        let view: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
            Rc::new(RefCell::new(chars.read()));
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this.clone()) , ( { std_basic_string_view_wchar_t__std_char_traits_wchar_t__::data ( LvalueRef::bind(view .as_pointer() ) , ) } ) , ( { std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size ( LvalueRef::bind(view .as_pointer() ) , ) } ) , ) } ) ).as_pointer() ) ;
    }
}
impl Destructible for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        });
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_logic_error {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
    #[offset(8)]
    #[byte_size(32)]
    __what: Vec<i8>,
}
impl std_logic_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_logic_error>(c"St11logic_error"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_logic_error>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std_exception> for std_logic_error {
    fn upcast(__p: Ptr<std_logic_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_logic_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
        })
    }
}
impl Polymorphic for std_logic_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_logic_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_logic_error {
    fn delete_virtual(__p: Ptr<std_logic_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_logic_error {
    fn destroy_virtual(this: LvalueRef<std_logic_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_logic_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write((*what.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write({
            let mut __bytes = (what).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return (field_ref!(this, __what).decay());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_logic_error>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_logic_error>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what)
            .write(field!(_a0, __what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_length_error {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_logic_error,
}
impl std_length_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_length_error>(c"St12length_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_length_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
}
impl Upcast<std_logic_error> for std_length_error {
    fn upcast(__p: Ptr<std_length_error>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_length_error> for std_logic_error {
    fn downcast(__p: Ptr<std_logic_error>) -> Ptr<std_length_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base))
        })
    }
}
impl Upcast<std_exception> for std_length_error {
    fn upcast(__p: Ptr<std_length_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_length_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_length_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base))
        })
    }
}
impl Polymorphic for std_length_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_length_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_length_error {
    fn delete_virtual(__p: Ptr<std_length_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_length_error {
    fn destroy_virtual(this: LvalueRef<std_length_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_length_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_logic_error::constructor_1(field_ptr!(this, __base), LvalueRef::bind((what).clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_logic_error::constructor_2(field_ptr!(this, __base), (what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_length_error>>) {
        let _a0 = _a0.const_cast();
        std_logic_error::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_length_error>) {
        let _a0 = _a0.as_pointer();
        std_logic_error::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_length_error::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_out_of_range {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_logic_error,
}
impl std_out_of_range {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_out_of_range>(c"St12out_of_range"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_out_of_range>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
}
impl Upcast<std_logic_error> for std_out_of_range {
    fn upcast(__p: Ptr<std_out_of_range>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_out_of_range> for std_logic_error {
    fn downcast(__p: Ptr<std_logic_error>) -> Ptr<std_out_of_range> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base))
        })
    }
}
impl Upcast<std_exception> for std_out_of_range {
    fn upcast(__p: Ptr<std_out_of_range>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_out_of_range> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_out_of_range> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base))
        })
    }
}
impl Polymorphic for std_out_of_range {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_out_of_range>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_out_of_range {
    fn delete_virtual(__p: Ptr<std_out_of_range>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_out_of_range {
    fn destroy_virtual(this: LvalueRef<std_out_of_range>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_out_of_range {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_logic_error::constructor_1(field_ptr!(this, __base), LvalueRef::bind((what).clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_logic_error::constructor_2(field_ptr!(this, __base), (what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_out_of_range>>) {
        let _a0 = _a0.const_cast();
        std_logic_error::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_out_of_range>) {
        let _a0 = _a0.as_pointer();
        std_logic_error::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_runtime_error {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
    #[offset(8)]
    #[byte_size(32)]
    __what: Vec<i8>,
}
impl std_runtime_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_runtime_error>(c"St13runtime_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_runtime_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_runtime_error>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std_exception> for std_runtime_error {
    fn upcast(__p: Ptr<std_runtime_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_runtime_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_runtime_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
        })
    }
}
impl Polymorphic for std_runtime_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_runtime_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_runtime_error {
    fn delete_virtual(__p: Ptr<std_runtime_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_runtime_error {
    fn destroy_virtual(this: LvalueRef<std_runtime_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_runtime_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write((*what.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write({
            let mut __bytes = (what).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return (field_ref!(this, __what).decay());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what)
            .write(field!(_a0, __what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_monostate {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_format_error {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_runtime_error,
}
impl std_format_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_format_error>(c"St12format_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_format_error>(offset_of_field!(std_format_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_format_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_format_error>(offset_of_field!(std_format_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_format_error>(offset_of_field!(std_format_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_runtime_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base)),
            ))
        },
    };
}
impl Upcast<std_runtime_error> for std_format_error {
    fn upcast(__p: Ptr<std_format_error>) -> Ptr<std_runtime_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_format_error> for std_runtime_error {
    fn downcast(__p: Ptr<std_runtime_error>) -> Ptr<std_format_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_format_error>(offset_of_field!(std_format_error, __base))
        })
    }
}
impl Upcast<std_exception> for std_format_error {
    fn upcast(__p: Ptr<std_format_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_format_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_format_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_format_error>(offset_of_field!(std_format_error, __base))
        })
    }
}
impl Polymorphic for std_format_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_format_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_format_error {
    fn delete_virtual(__p: Ptr<std_format_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_format_error {
    fn destroy_virtual(this: LvalueRef<std_format_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_format_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_runtime_error::constructor_1(field_ptr!(this, __base), LvalueRef::bind((what).clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_format_error::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_runtime_error::constructor_2(field_ptr!(this, __base), (what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_format_error::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_format_error>>) {
        let _a0 = _a0.const_cast();
        std_runtime_error::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_format_error::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_format_error>) {
        let _a0 = _a0.as_pointer();
        std_runtime_error::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_format_error::__VTABLE_0));
    }
}
pub fn __throw_format_error_47(mut what: Ptr<i8>) {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_format_error as ZeroInitialization>::zero_init());
            std_format_error::constructor_2(__p.clone(), (what).clone());
            __p
        },
        "format_error",
        [
            ("St12format_error", |__p| Box::new(__p)),
            ("St13runtime_error", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(32)]
pub struct std_basic_format_parse_context_char_ {
    #[offset(0)]
    #[byte_size(8)]
    _M_begin: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    _M_end: Ptr<i8>,
    #[offset(16)]
    _M_next: usize,
    #[offset(24)]
    _M_indexing: i32,
}
impl std_basic_format_parse_context_char_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        format: std_basic_string_view_char__std_char_traits_char__,
        mut _a1: usize,
    ) {
        let format: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(format));
        field!(this, _M_begin).write(
            ({
                std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                    format.as_pointer(),
                ))
            }),
        );
        field!(this, _M_end).write(
            ({
                std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                    format.as_pointer(),
                ))
            }),
        );
        field!(this, _M_next).write(0_usize);
        field!(this, _M_indexing).write(0);
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, _M_begin).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, _M_end).cloned();
    }
    pub fn advance_to(this: LvalueRef<Self>, mut it: Ptr<i8>) {
        let this = this.as_pointer();
        field!(this, _M_begin).write((it).clone());
    }
    pub fn next_arg_id(this: LvalueRef<Self>) -> usize {
        let this = this.as_pointer();
        ({
            std_basic_format_parse_context_char_::_M_set_indexing(LvalueRef::bind(this.clone()), 1)
        });
        return field!(this, _M_next).with_mut(|__v| __v.postfix_inc());
    }
    pub fn check_arg_id(this: LvalueRef<Self>, mut _a0: usize) {
        let this = this.as_pointer();
        ({
            std_basic_format_parse_context_char_::_M_set_indexing(LvalueRef::bind(this.clone()), 2)
        });
    }
    fn _M_set_indexing(this: LvalueRef<Self>, mut indexing: i32) {
        let this = this.as_pointer();
        if (field!(this, _M_indexing).read() != 0) && (field!(this, _M_indexing).read() != indexing)
        {
            ({
                __throw_format_error_47(Ptr::<i8>::from_string_literal(
                    b"format error: conflicting indexing style in format string",
                ))
            });
        }
        field!(this, _M_indexing).write(indexing);
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(32)]
pub struct std_basic_format_parse_context_wchar_t_ {
    #[offset(0)]
    #[byte_size(8)]
    _M_begin: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    _M_end: Ptr<i32>,
    #[offset(16)]
    _M_next: usize,
    #[offset(24)]
    _M_indexing: i32,
}
impl std_basic_format_parse_context_wchar_t_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        format: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
        mut _a1: usize,
    ) {
        let format: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
            Rc::new(RefCell::new(format));
        field!(this, _M_begin).write(
            ({
                std_basic_string_view_wchar_t__std_char_traits_wchar_t__::begin(LvalueRef::bind(
                    format.as_pointer(),
                ))
            }),
        );
        field!(this, _M_end).write(
            ({
                std_basic_string_view_wchar_t__std_char_traits_wchar_t__::end(LvalueRef::bind(
                    format.as_pointer(),
                ))
            }),
        );
        field!(this, _M_next).write(0_usize);
        field!(this, _M_indexing).write(0);
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, _M_begin).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, _M_end).cloned();
    }
    pub fn advance_to(this: LvalueRef<Self>, mut it: Ptr<i32>) {
        let this = this.as_pointer();
        field!(this, _M_begin).write((it).clone());
    }
    pub fn next_arg_id(this: LvalueRef<Self>) -> usize {
        let this = this.as_pointer();
        ({
            std_basic_format_parse_context_wchar_t_::_M_set_indexing(
                LvalueRef::bind(this.clone()),
                1,
            )
        });
        return field!(this, _M_next).with_mut(|__v| __v.postfix_inc());
    }
    pub fn check_arg_id(this: LvalueRef<Self>, mut _a0: usize) {
        let this = this.as_pointer();
        ({
            std_basic_format_parse_context_wchar_t_::_M_set_indexing(
                LvalueRef::bind(this.clone()),
                2,
            )
        });
    }
    fn _M_set_indexing(this: LvalueRef<Self>, mut indexing: i32) {
        let this = this.as_pointer();
        if (field!(this, _M_indexing).read() != 0) && (field!(this, _M_indexing).read() != indexing)
        {
            ({
                __throw_format_error_47(Ptr::<i8>::from_string_literal(
                    b"format error: conflicting indexing style in format string",
                ))
            });
        }
        field!(this, _M_indexing).write(indexing);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_formatter_Point__char_ {
    #[offset(0)]
    pub kind: i8,
}
impl std_formatter_Point__char_ {
    pub fn parse(
        this: LvalueRef<Self>,
        c: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> Ptr<i8> {
        let this = this.as_pointer();
        let c = c.as_pointer();
        let mut it: Ptr<i8> =
            ({ std_basic_format_parse_context_char_::begin(LvalueRef::bind((c).clone())) });
        if ({ (it).clone() } != {
            ({ std_basic_format_parse_context_char_::end(LvalueRef::bind((c).clone())) })
        }) && (((it.read()) as i32) != (('}' as i8) as i32))
        {
            field!(this, kind).write((it.postfix_inc().read()));
        }
        return it;
    }
    pub fn format(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<Point>>,
        c: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let p = p.const_cast();
        let c = c.as_pointer();
        return if ((field!(this, kind).read() as i32) == (('p' as i8) as i32)) {
            ({
                format_to_48(
                    ({
                        std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::out ( LvalueRef::bind((c ).clone()) , )
                    }),
                    {
                        let __v: Value<
                            std_basic_format_string_char__const_int_ref__const_int_ref_,
                        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_basic_format_string_char__const_int_ref__const_int_ref_::constructor_1_1(__v.as_pointer(), Ptr::<i8 >::from_string_literal(b"({}, {})" ) ) ;
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    LvalueRef::bind(field_ptr!(p, x)),
                    LvalueRef::bind(field_ptr!(p, y)),
                )
            })
        } else {
            ({
                format_to_48(
                    ({
                        std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::out ( LvalueRef::bind((c ).clone()) , )
                    }),
                    {
                        let __v: Value<
                            std_basic_format_string_char__const_int_ref__const_int_ref_,
                        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_basic_format_string_char__const_int_ref__const_int_ref_::constructor_1_2(__v.as_pointer(), Ptr::<i8 >::from_string_literal(b"x={} y={}" ) ) ;
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    LvalueRef::bind(field_ptr!(p, x)),
                    LvalueRef::bind(field_ptr!(p, y)),
                )
            })
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_formatter_Point__char_ {
    fn default() -> Self {
        { std_formatter_Point__char_ { kind: ('p' as i8) } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_Color__char_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_formatter_std_basic_string_view_char__std_char_traits_char____char_,
}
impl Upcast<std_formatter_std_basic_string_view_char__std_char_traits_char____char_>
    for std_formatter_Color__char_
{
    fn upcast(
        __p: Ptr<std_formatter_Color__char_>,
    ) -> Ptr<std_formatter_std_basic_string_view_char__std_char_traits_char____char_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_formatter_Color__char_>
    for std_formatter_std_basic_string_view_char__std_char_traits_char____char_
{
    fn downcast(
        __p: Ptr<std_formatter_std_basic_string_view_char__std_char_traits_char____char_>,
    ) -> Ptr<std_formatter_Color__char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_formatter_Color__char_>(offset_of_field!(
                std_formatter_Color__char_,
                __base
            ))
        })
    }
}
impl Upcast<std___format___string_formatter_char_> for std_formatter_Color__char_ {
    fn upcast(__p: Ptr<std_formatter_Color__char_>) -> Ptr<std___format___string_formatter_char_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_formatter_Color__char_> for std___format___string_formatter_char_ {
    fn downcast(
        __p: Ptr<std___format___string_formatter_char_>,
    ) -> Ptr<std_formatter_Color__char_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std_formatter_std_basic_string_view_char__std_char_traits_char____char_>(offset_of_field!(std_formatter_std_basic_string_view_char__std_char_traits_char____char_, __base)).derived_ptr::<std_formatter_Color__char_>(offset_of_field!(std_formatter_Color__char_, __base)))
    }
}
impl std_formatter_Color__char_ {
    pub fn format(
        this: LvalueRef<Const<Self>>,
        mut c: Color,
        ctx: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let ctx = ctx.as_pointer();
        return ({
            std_formatter_std_basic_string_view_char__std_char_traits_char____char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_4(__v.as_pointer(), if ( c == Color_Red ) { Ptr::<i8 >::from_string_literal(b"red" ) } else { Ptr::<i8 >::from_string_literal(b"green" ) } ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (ctx ).clone() ) , )
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_formatter_Color__char_ {
    fn default() -> Self {
        {
            std_formatter_Color__char_ { __base : <std_formatter_std_basic_string_view_char__std_char_traits_char____char_ >::default() , }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___string_formatter_char_,
}
impl Upcast<std___format___string_formatter_char_>
    for std_formatter_std_basic_string_view_char__std_char_traits_char____char_
{
    fn upcast(
        __p: Ptr<std_formatter_std_basic_string_view_char__std_char_traits_char____char_>,
    ) -> Ptr<std___format___string_formatter_char_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_formatter_std_basic_string_view_char__std_char_traits_char____char_>
    for std___format___string_formatter_char_
{
    fn downcast(
        __p: Ptr<std___format___string_formatter_char_>,
    ) -> Ptr<std_formatter_std_basic_string_view_char__std_char_traits_char____char_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std_formatter_std_basic_string_view_char__std_char_traits_char____char_>(offset_of_field!(std_formatter_std_basic_string_view_char__std_char_traits_char____char_, __base)))
    }
}
impl std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let text: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(text));
        return ({
            std___format___string_formatter_char_::format_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_3(__v.as_pointer(), ( { std_basic_string_view_char__std_char_traits_char__::data ( LvalueRef::bind(text .as_pointer() ) , ) } ) , ( { std_basic_string_view_char__std_char_traits_char__::size ( LvalueRef::bind(text .as_pointer() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
}
impl Default for std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
    fn default() -> Self {
        {
            std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
                __base: <std___format___string_formatter_char_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_Hex__char_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_formatter_int__char_,
}
impl Upcast<std_formatter_int__char_> for std_formatter_Hex__char_ {
    fn upcast(__p: Ptr<std_formatter_Hex__char_>) -> Ptr<std_formatter_int__char_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_formatter_Hex__char_> for std_formatter_int__char_ {
    fn downcast(__p: Ptr<std_formatter_int__char_>) -> Ptr<std_formatter_Hex__char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_formatter_Hex__char_>(offset_of_field!(
                std_formatter_Hex__char_,
                __base
            ))
        })
    }
}
impl Upcast<std___format___integer_formatter_char___d__> for std_formatter_Hex__char_ {
    fn upcast(
        __p: Ptr<std_formatter_Hex__char_>,
    ) -> Ptr<std___format___integer_formatter_char___d__> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_formatter_Hex__char_> for std___format___integer_formatter_char___d__ {
    fn downcast(
        __p: Ptr<std___format___integer_formatter_char___d__>,
    ) -> Ptr<std_formatter_Hex__char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_formatter_int__char_>(offset_of_field!(
                std_formatter_int__char_,
                __base
            ))
            .derived_ptr::<std_formatter_Hex__char_>(offset_of_field!(
                std_formatter_Hex__char_,
                __base
            ))
        })
    }
}
impl std_formatter_Hex__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_(
        this: LvalueRef<Const<Self>>,
        h: LvalueRef<Const<Hex>>,
        ctx: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let h = h.const_cast();
        let ctx = ctx.as_pointer();
        let out : Value<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(( { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::out ( LvalueRef::bind((ctx ).clone()) , ) } ) )) ;
        {
            temporary!(__tmp_11: Value<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_12: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_12 = Rc::new(RefCell::new(('<' as i8))));
                std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_3 ( LvalueRef::bind((( { std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_11 = Rc::new(RefCell::new(( { std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_post_inc_6 ( LvalueRef::bind(out .as_pointer() ) , 0 , ) } ) )))) , ) } ) ).as_pointer() ) , RvalueRef ::bind ( __tmp_12.as_pointer() ) , )
            })
        };
        ({
            std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((ctx ).clone()) , { ((*out.borrow()) ).clone()  } , )
        });
        let __rhs = ({
            std_formatter_int__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , field!(h, v).read() , LvalueRef ::bind ( (ctx ).clone() ) , )
        });
        (*out.borrow_mut()) = __rhs;
        {
            temporary!(__tmp_13: Value<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_14: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_14 = Rc::new(RefCell::new(('>' as i8))));
                std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_3 ( LvalueRef::bind((( { std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(( { std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_post_inc_6 ( LvalueRef::bind(out .as_pointer() ) , 0 , ) } ) )))) , ) } ) ).as_pointer() ) , RvalueRef ::bind ( __tmp_14.as_pointer() ) , )
            })
        };
        return (*out.borrow()).clone();
    }
}
impl Default for std_formatter_Hex__char_ {
    fn default() -> Self {
        {
            std_formatter_Hex__char_ {
                __base: <std_formatter_int__char_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_int__char_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___integer_formatter_char___d__,
}
impl Upcast<std___format___integer_formatter_char___d__> for std_formatter_int__char_ {
    fn upcast(
        __p: Ptr<std_formatter_int__char_>,
    ) -> Ptr<std___format___integer_formatter_char___d__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_formatter_int__char_> for std___format___integer_formatter_char___d__ {
    fn downcast(
        __p: Ptr<std___format___integer_formatter_char___d__>,
    ) -> Ptr<std_formatter_int__char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_formatter_int__char_>(offset_of_field!(
                std_formatter_int__char_,
                __base
            ))
        })
    }
}
impl std_formatter_int__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: i32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        return ({
            std___format___integer_formatter_char___d__::_M_format_value_5_int_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , value , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
}
impl Default for std_formatter_int__char_ {
    fn default() -> Self {
        {
            std_formatter_int__char_ {
                __base: <std___format___integer_formatter_char___d__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_bool__char_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___integer_formatter_char___s__,
}
impl Upcast<std___format___integer_formatter_char___s__> for std_formatter_bool__char_ {
    fn upcast(
        __p: Ptr<std_formatter_bool__char_>,
    ) -> Ptr<std___format___integer_formatter_char___s__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_formatter_bool__char_> for std___format___integer_formatter_char___s__ {
    fn downcast(
        __p: Ptr<std___format___integer_formatter_char___s__>,
    ) -> Ptr<std_formatter_bool__char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_formatter_bool__char_>(offset_of_field!(
                std_formatter_bool__char_,
                __base
            ))
        })
    }
}
impl std_formatter_bool__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: bool,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        if ((field!(field!(field!(this, __base), _M_spec), type_).read() as i32)
            != (('s' as i8) as i32))
            && ((field!(field!(field!(this, __base), _M_spec), type_).read() as i32) != 0)
        {
            return ({
                std___format___integer_formatter_char___s__::_M_format_value_5_unsigned_int_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , ( value as u32 ) , LvalueRef ::bind ( (context ).clone() ) , )
            });
        }
        object!(
            name,
            std_basic_string_view_char__std_char_traits_char__::constructor_4(if value {
                Ptr::<i8>::from_string_literal(b"true")
            } else {
                Ptr::<i8>::from_string_literal(b"false")
            })
        );
        object!(text, (Vec<i8>), |text| {
            temporary!(__tmp_15: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_15 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_49(
                    text.clone(),
                    ({
                        std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                            name.as_pointer(),
                        ))
                    }),
                    ({
                        std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                            name.as_pointer(),
                        ))
                    }),
                    LvalueRef::bind(__tmp_15.as_pointer()),
                )
            })
        });
        return ({
            std___format___integer_formatter_char___s__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , ( { basic_string_convert_50 ( LvalueRef ::bind ( text .as_pointer() ) , ) } ) , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
}
impl Default for std_formatter_bool__char_ {
    fn default() -> Self {
        {
            std_formatter_bool__char_ {
                __base: <std___format___integer_formatter_char___s__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_char__char_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___integer_formatter_char___c__,
}
impl Upcast<std___format___integer_formatter_char___c__> for std_formatter_char__char_ {
    fn upcast(
        __p: Ptr<std_formatter_char__char_>,
    ) -> Ptr<std___format___integer_formatter_char___c__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_formatter_char__char_> for std___format___integer_formatter_char___c__ {
    fn downcast(
        __p: Ptr<std___format___integer_formatter_char___c__>,
    ) -> Ptr<std_formatter_char__char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_formatter_char__char_>(offset_of_field!(
                std_formatter_char__char_,
                __base
            ))
        })
    }
}
impl std_formatter_char__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut c: i8,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        if ((field!(field!(field!(this, __base), _M_spec), type_).read() as i32)
            == (('c' as i8) as i32))
            || ((field!(field!(field!(this, __base), _M_spec), type_).read() as i32)
                == (('?' as i8) as i32))
            || ((field!(field!(field!(this, __base), _M_spec), type_).read() as i32) == 0)
        {
            return ({
                std___format___integer_formatter_char___c__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , c , LvalueRef ::bind ( (context ).clone() ) , )
            });
        }
        return ({
            std___format___integer_formatter_char___c__::_M_format_value_5_unsigned_char_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , ( c as u8 ) , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
}
impl Default for std_formatter_char__char_ {
    fn default() -> Self {
        {
            std_formatter_char__char_ {
                __base: <std___format___integer_formatter_char___c__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter___int128__char_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___integer_formatter_char___d__,
}
impl Upcast<std___format___integer_formatter_char___d__> for std_formatter___int128__char_ {
    fn upcast(
        __p: Ptr<std_formatter___int128__char_>,
    ) -> Ptr<std___format___integer_formatter_char___d__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_formatter___int128__char_> for std___format___integer_formatter_char___d__ {
    fn downcast(
        __p: Ptr<std___format___integer_formatter_char___d__>,
    ) -> Ptr<std_formatter___int128__char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_formatter___int128__char_>(offset_of_field!(
                std_formatter___int128__char_,
                __base
            ))
        })
    }
}
impl std_formatter___int128__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: i128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        return ({
            std___format___integer_formatter_char___d__::_M_format_value_5___int128_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , value , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
}
impl Default for std_formatter___int128__char_ {
    fn default() -> Self {
        {
            std_formatter___int128__char_ {
                __base: <std___format___integer_formatter_char___d__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_unsigned___int128__char_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___integer_formatter_char___d__,
}
impl Upcast<std___format___integer_formatter_char___d__>
    for std_formatter_unsigned___int128__char_
{
    fn upcast(
        __p: Ptr<std_formatter_unsigned___int128__char_>,
    ) -> Ptr<std___format___integer_formatter_char___d__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_formatter_unsigned___int128__char_>
    for std___format___integer_formatter_char___d__
{
    fn downcast(
        __p: Ptr<std___format___integer_formatter_char___d__>,
    ) -> Ptr<std_formatter_unsigned___int128__char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_formatter_unsigned___int128__char_>(offset_of_field!(
                std_formatter_unsigned___int128__char_,
                __base
            ))
        })
    }
}
impl std_formatter_unsigned___int128__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        return ({
            std___format___integer_formatter_char___d__::_M_format_value_5_unsigned___int128_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , value , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
}
impl Default for std_formatter_unsigned___int128__char_ {
    fn default() -> Self {
        {
            std_formatter_unsigned___int128__char_ {
                __base: <std___format___integer_formatter_char___d__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_float__char_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___float_formatter_char_,
}
impl Upcast<std___format___float_formatter_char_> for std_formatter_float__char_ {
    fn upcast(__p: Ptr<std_formatter_float__char_>) -> Ptr<std___format___float_formatter_char_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_formatter_float__char_> for std___format___float_formatter_char_ {
    fn downcast(__p: Ptr<std___format___float_formatter_char_>) -> Ptr<std_formatter_float__char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_formatter_float__char_>(offset_of_field!(
                std_formatter_float__char_,
                __base
            ))
        })
    }
}
impl std_formatter_float__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        return ({
            std___format___float_formatter_char_::_M_format_value_2_float_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , value , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
}
impl Default for std_formatter_float__char_ {
    fn default() -> Self {
        {
            std_formatter_float__char_ {
                __base: <std___format___float_formatter_char_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_double__char_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___float_formatter_char_,
}
impl Upcast<std___format___float_formatter_char_> for std_formatter_double__char_ {
    fn upcast(__p: Ptr<std_formatter_double__char_>) -> Ptr<std___format___float_formatter_char_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_formatter_double__char_> for std___format___float_formatter_char_ {
    fn downcast(
        __p: Ptr<std___format___float_formatter_char_>,
    ) -> Ptr<std_formatter_double__char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_formatter_double__char_>(offset_of_field!(
                std_formatter_double__char_,
                __base
            ))
        })
    }
}
impl std_formatter_double__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        return ({
            std___format___float_formatter_char_::_M_format_value_2_double_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , value , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
}
impl Default for std_formatter_double__char_ {
    fn default() -> Self {
        {
            std_formatter_double__char_ {
                __base: <std___format___float_formatter_char_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_long_double__char_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___float_formatter_char_,
}
impl Upcast<std___format___float_formatter_char_> for std_formatter_long_double__char_ {
    fn upcast(
        __p: Ptr<std_formatter_long_double__char_>,
    ) -> Ptr<std___format___float_formatter_char_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_formatter_long_double__char_> for std___format___float_formatter_char_ {
    fn downcast(
        __p: Ptr<std___format___float_formatter_char_>,
    ) -> Ptr<std_formatter_long_double__char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_formatter_long_double__char_>(offset_of_field!(
                std_formatter_long_double__char_,
                __base
            ))
        })
    }
}
impl std_formatter_long_double__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        return ({
            std___format___float_formatter_char_::_M_format_value_2_long_double_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , value , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
}
impl Default for std_formatter_long_double__char_ {
    fn default() -> Self {
        {
            std_formatter_long_double__char_ {
                __base: <std___format___float_formatter_char_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_const_void_ptr__char_ {
    #[offset(0)]
    #[byte_size(40)]
    _M_spec: std___format___spec,
}
impl std_formatter_const_void_ptr__char_ {
    pub fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> Ptr<i8> {
        let this = this.as_pointer();
        let context = context.as_pointer();
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind((context).clone()))
        );
        ({
            std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(parser.as_pointer()))
        });
        let __rhs = ({
            std___format___spec_parser_char_::flag(
                LvalueRef::bind(parser.as_pointer()),
                ('0' as i8),
            )
        });
        (*parser.borrow_mut()).spec.zero = __rhs;
        ({ std___format___spec_parser_char_::width(LvalueRef::bind(parser.as_pointer())) });
        ({
            std___format___spec_parser_char_::type_(
                LvalueRef::bind(parser.as_pointer()),
                Ptr::<i8>::from_string_literal(b"pP"),
            )
        });
        field!(this, _M_spec).write({ (*parser.borrow()).spec });
        return { (*parser.borrow()).first.clone() };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_2_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut pointer: AnyPtr,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let buffer: Value<Box<[i8]>> =
            Rc::new(RefCell::new((0..18).map(|_| 0_i8).collect::<Box<[i8]>>()));
        let mut end: Ptr<i8> = buffer
            .decay()
            .offset((::std::mem::size_of::<[i8; 18]>()) as isize);
        let mut begin: Ptr<i8> = ({
            __write_digits_51(
                (end).clone(),
                ((pointer.to_int() as u64) as u128),
                16_u32,
                ((field!(field!(this, _M_spec), type_).read() as i32) == (('P' as i8) as i32)),
            )
        });
        (*begin.prefix_dec()).write(
            if ((field!(field!(this, _M_spec), type_).read() as i32) == (('P' as i8) as i32)) {
                ('X' as i8)
            } else {
                ('x' as i8)
            },
        );
        (*begin.prefix_dec()).write(('0' as i8));
        return ({
            __write_number_52(
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_3(
                        __v.as_pointer(),
                        (begin).clone(),
                        ((((end).clone() - (begin).clone()) as i64) as usize),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                2_usize,
                true,
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        });
    }
}
impl Default for std_formatter_const_void_ptr__char_ {
    fn default() -> Self {
        {
            std_formatter_const_void_ptr__char_ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_bool__wchar_t_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___integer_formatter_wchar_t___s__,
}
impl Upcast<std___format___integer_formatter_wchar_t___s__> for std_formatter_bool__wchar_t_ {
    fn upcast(
        __p: Ptr<std_formatter_bool__wchar_t_>,
    ) -> Ptr<std___format___integer_formatter_wchar_t___s__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_formatter_bool__wchar_t_> for std___format___integer_formatter_wchar_t___s__ {
    fn downcast(
        __p: Ptr<std___format___integer_formatter_wchar_t___s__>,
    ) -> Ptr<std_formatter_bool__wchar_t_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_formatter_bool__wchar_t_>(offset_of_field!(
                std_formatter_bool__wchar_t_,
                __base
            ))
        })
    }
}
impl std_formatter_bool__wchar_t_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : bool , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.const_cast();
        let context = context.as_pointer();
        if ((field!(field!(field!(this, __base), _M_spec), type_).read() as i32)
            != (('s' as i8) as i32))
            && ((field!(field!(field!(this, __base), _M_spec), type_).read() as i32) != 0)
        {
            return ({
                std___format___integer_formatter_wchar_t___s__::_M_format_value_5_unsigned_int_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(field_ptr!(this , __base) ) , ( value as u32 ) , LvalueRef ::bind ( (context ).clone() ) , )
            });
        }
        object!(
            name,
            std_basic_string_view_char__std_char_traits_char__::constructor_4(if value {
                Ptr::<i8>::from_string_literal(b"true")
            } else {
                Ptr::<i8>::from_string_literal(b"false")
            })
        );
        object!(
            text,
            (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__),
            |text| {
                temporary!(__tmp_16: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_12_1(text.clone(), ( { std_basic_string_view_char__std_char_traits_char__::begin ( LvalueRef::bind(name .as_pointer() ) , ) } ) , ( { std_basic_string_view_char__std_char_traits_char__::end ( LvalueRef::bind(name .as_pointer() ) , ) } ) , LvalueRef::bind(temporary!(__tmp_16 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
            }
        );
        return ({
            std___format___integer_formatter_wchar_t___s__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(field_ptr!(this , __base) ) , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind(text .as_pointer() ) , ) } ) , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
}
impl Default for std_formatter_bool__wchar_t_ {
    fn default() -> Self {
        {
            std_formatter_bool__wchar_t_ {
                __base: <std___format___integer_formatter_wchar_t___s__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_wchar_t__wchar_t_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___integer_formatter_wchar_t___c__,
}
impl Upcast<std___format___integer_formatter_wchar_t___c__> for std_formatter_wchar_t__wchar_t_ {
    fn upcast(
        __p: Ptr<std_formatter_wchar_t__wchar_t_>,
    ) -> Ptr<std___format___integer_formatter_wchar_t___c__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_formatter_wchar_t__wchar_t_> for std___format___integer_formatter_wchar_t___c__ {
    fn downcast(
        __p: Ptr<std___format___integer_formatter_wchar_t___c__>,
    ) -> Ptr<std_formatter_wchar_t__wchar_t_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_formatter_wchar_t__wchar_t_>(offset_of_field!(
                std_formatter_wchar_t__wchar_t_,
                __base
            ))
        })
    }
}
impl std_formatter_wchar_t__wchar_t_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut c : i32 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.const_cast();
        let context = context.as_pointer();
        if ((field!(field!(field!(this, __base), _M_spec), type_).read() as i32)
            == (('c' as i8) as i32))
            || ((field!(field!(field!(this, __base), _M_spec), type_).read() as i32)
                == (('?' as i8) as i32))
            || ((field!(field!(field!(this, __base), _M_spec), type_).read() as i32) == 0)
        {
            return ({
                std___format___integer_formatter_wchar_t___c__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(field_ptr!(this , __base) ) , c , LvalueRef ::bind ( (context ).clone() ) , )
            });
        }
        return ({
            std___format___integer_formatter_wchar_t___c__::_M_format_value_5_unsigned_int_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(field_ptr!(this , __base) ) , ( c as u32 ) , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
}
impl Default for std_formatter_wchar_t__wchar_t_ {
    fn default() -> Self {
        {
            std_formatter_wchar_t__wchar_t_ {
                __base: <std___format___integer_formatter_wchar_t___c__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter___int128__wchar_t_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___integer_formatter_wchar_t___d__,
}
impl Upcast<std___format___integer_formatter_wchar_t___d__> for std_formatter___int128__wchar_t_ {
    fn upcast(
        __p: Ptr<std_formatter___int128__wchar_t_>,
    ) -> Ptr<std___format___integer_formatter_wchar_t___d__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_formatter___int128__wchar_t_> for std___format___integer_formatter_wchar_t___d__ {
    fn downcast(
        __p: Ptr<std___format___integer_formatter_wchar_t___d__>,
    ) -> Ptr<std_formatter___int128__wchar_t_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_formatter___int128__wchar_t_>(offset_of_field!(
                std_formatter___int128__wchar_t_,
                __base
            ))
        })
    }
}
impl std_formatter___int128__wchar_t_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : i128 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.const_cast();
        let context = context.as_pointer();
        return ({
            std___format___integer_formatter_wchar_t___d__::_M_format_value_5___int128_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(field_ptr!(this , __base) ) , value , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
}
impl Default for std_formatter___int128__wchar_t_ {
    fn default() -> Self {
        {
            std_formatter___int128__wchar_t_ {
                __base: <std___format___integer_formatter_wchar_t___d__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_unsigned___int128__wchar_t_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___integer_formatter_wchar_t___d__,
}
impl Upcast<std___format___integer_formatter_wchar_t___d__>
    for std_formatter_unsigned___int128__wchar_t_
{
    fn upcast(
        __p: Ptr<std_formatter_unsigned___int128__wchar_t_>,
    ) -> Ptr<std___format___integer_formatter_wchar_t___d__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_formatter_unsigned___int128__wchar_t_>
    for std___format___integer_formatter_wchar_t___d__
{
    fn downcast(
        __p: Ptr<std___format___integer_formatter_wchar_t___d__>,
    ) -> Ptr<std_formatter_unsigned___int128__wchar_t_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_formatter_unsigned___int128__wchar_t_>(offset_of_field!(
                std_formatter_unsigned___int128__wchar_t_,
                __base
            ))
        })
    }
}
impl std_formatter_unsigned___int128__wchar_t_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : u128 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.const_cast();
        let context = context.as_pointer();
        return ({
            std___format___integer_formatter_wchar_t___d__::_M_format_value_5_unsigned___int128_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(field_ptr!(this , __base) ) , value , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
}
impl Default for std_formatter_unsigned___int128__wchar_t_ {
    fn default() -> Self {
        {
            std_formatter_unsigned___int128__wchar_t_ {
                __base: <std___format___integer_formatter_wchar_t___d__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_float__wchar_t_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___float_formatter_wchar_t_,
}
impl Upcast<std___format___float_formatter_wchar_t_> for std_formatter_float__wchar_t_ {
    fn upcast(
        __p: Ptr<std_formatter_float__wchar_t_>,
    ) -> Ptr<std___format___float_formatter_wchar_t_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_formatter_float__wchar_t_> for std___format___float_formatter_wchar_t_ {
    fn downcast(
        __p: Ptr<std___format___float_formatter_wchar_t_>,
    ) -> Ptr<std_formatter_float__wchar_t_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_formatter_float__wchar_t_>(offset_of_field!(
                std_formatter_float__wchar_t_,
                __base
            ))
        })
    }
}
impl std_formatter_float__wchar_t_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : f32 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.const_cast();
        let context = context.as_pointer();
        return ({
            std___format___float_formatter_wchar_t_::_M_format_value_2_float_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(field_ptr!(this , __base) ) , value , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
}
impl Default for std_formatter_float__wchar_t_ {
    fn default() -> Self {
        {
            std_formatter_float__wchar_t_ {
                __base: <std___format___float_formatter_wchar_t_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_double__wchar_t_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___float_formatter_wchar_t_,
}
impl Upcast<std___format___float_formatter_wchar_t_> for std_formatter_double__wchar_t_ {
    fn upcast(
        __p: Ptr<std_formatter_double__wchar_t_>,
    ) -> Ptr<std___format___float_formatter_wchar_t_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_formatter_double__wchar_t_> for std___format___float_formatter_wchar_t_ {
    fn downcast(
        __p: Ptr<std___format___float_formatter_wchar_t_>,
    ) -> Ptr<std_formatter_double__wchar_t_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_formatter_double__wchar_t_>(offset_of_field!(
                std_formatter_double__wchar_t_,
                __base
            ))
        })
    }
}
impl std_formatter_double__wchar_t_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : f64 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.const_cast();
        let context = context.as_pointer();
        return ({
            std___format___float_formatter_wchar_t_::_M_format_value_2_double_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(field_ptr!(this , __base) ) , value , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
}
impl Default for std_formatter_double__wchar_t_ {
    fn default() -> Self {
        {
            std_formatter_double__wchar_t_ {
                __base: <std___format___float_formatter_wchar_t_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_long_double__wchar_t_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___float_formatter_wchar_t_,
}
impl Upcast<std___format___float_formatter_wchar_t_> for std_formatter_long_double__wchar_t_ {
    fn upcast(
        __p: Ptr<std_formatter_long_double__wchar_t_>,
    ) -> Ptr<std___format___float_formatter_wchar_t_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_formatter_long_double__wchar_t_> for std___format___float_formatter_wchar_t_ {
    fn downcast(
        __p: Ptr<std___format___float_formatter_wchar_t_>,
    ) -> Ptr<std_formatter_long_double__wchar_t_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_formatter_long_double__wchar_t_>(offset_of_field!(
                std_formatter_long_double__wchar_t_,
                __base
            ))
        })
    }
}
impl std_formatter_long_double__wchar_t_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : f64 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.const_cast();
        let context = context.as_pointer();
        return ({
            std___format___float_formatter_wchar_t_::_M_format_value_2_long_double_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(field_ptr!(this , __base) ) , value , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
}
impl Default for std_formatter_long_double__wchar_t_ {
    fn default() -> Self {
        {
            std_formatter_long_double__wchar_t_ {
                __base: <std___format___float_formatter_wchar_t_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_std_basic_string_view_wchar_t__std_char_traits_wchar_t____wchar_t_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___format___string_formatter_wchar_t_,
}
impl Upcast<std___format___string_formatter_wchar_t_>
    for std_formatter_std_basic_string_view_wchar_t__std_char_traits_wchar_t____wchar_t_
{
    fn upcast(
        __p: Ptr<std_formatter_std_basic_string_view_wchar_t__std_char_traits_wchar_t____wchar_t_>,
    ) -> Ptr<std___format___string_formatter_wchar_t_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_formatter_std_basic_string_view_wchar_t__std_char_traits_wchar_t____wchar_t_>
    for std___format___string_formatter_wchar_t_
{
    fn downcast(
        __p: Ptr<std___format___string_formatter_wchar_t_>,
    ) -> Ptr<std_formatter_std_basic_string_view_wchar_t__std_char_traits_wchar_t____wchar_t_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std_formatter_std_basic_string_view_wchar_t__std_char_traits_wchar_t____wchar_t_>(offset_of_field!(std_formatter_std_basic_string_view_wchar_t__std_char_traits_wchar_t____wchar_t_, __base)))
    }
}
impl std_formatter_std_basic_string_view_wchar_t__std_char_traits_wchar_t____wchar_t_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }    pub fn format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , text : std_basic_string_view_wchar_t__std_char_traits_wchar_t__ , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.const_cast();
        let context = context.as_pointer();
        let text: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
            Rc::new(RefCell::new(text));
        return ({
            std___format___string_formatter_wchar_t_::format_2_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(field_ptr!(this , __base) ) , { let __v: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_3(__v.as_pointer(), ( { std_basic_string_view_wchar_t__std_char_traits_wchar_t__::data ( LvalueRef::bind(text .as_pointer() ) , ) } ) , ( { std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size ( LvalueRef::bind(text .as_pointer() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
}
impl Default for std_formatter_std_basic_string_view_wchar_t__std_char_traits_wchar_t____wchar_t_ {
    fn default() -> Self {
        {
            std_formatter_std_basic_string_view_wchar_t__std_char_traits_wchar_t____wchar_t_ {
                __base: <std___format___string_formatter_wchar_t_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_formatter_const_void_ptr__wchar_t_ {
    #[offset(0)]
    #[byte_size(40)]
    _M_spec: std___format___spec,
}
impl std_formatter_const_void_ptr__wchar_t_ {
    pub fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_wchar_t_>,
    ) -> Ptr<i32> {
        let this = this.as_pointer();
        let context = context.as_pointer();
        object!(
            parser,
            std___format___spec_parser_wchar_t_::constructor_1(LvalueRef::bind((context).clone()))
        );
        ({
            std___format___spec_parser_wchar_t_::fill_and_align(LvalueRef::bind(
                parser.as_pointer(),
            ))
        });
        let __rhs = ({
            std___format___spec_parser_wchar_t_::flag(
                LvalueRef::bind(parser.as_pointer()),
                ('0' as i8),
            )
        });
        (*parser.borrow_mut()).spec.zero = __rhs;
        ({ std___format___spec_parser_wchar_t_::width(LvalueRef::bind(parser.as_pointer())) });
        ({
            std___format___spec_parser_wchar_t_::type_(
                LvalueRef::bind(parser.as_pointer()),
                Ptr::<i8>::from_string_literal(b"pP"),
            )
        });
        field!(this, _M_spec).write({ (*parser.borrow()).spec });
        return { (*parser.borrow()).first.clone() };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }    pub fn format_2_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut pointer : AnyPtr , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.const_cast();
        let context = context.as_pointer();
        let buffer: Value<Box<[i8]>> =
            Rc::new(RefCell::new((0..18).map(|_| 0_i8).collect::<Box<[i8]>>()));
        let mut end: Ptr<i8> = buffer
            .decay()
            .offset((::std::mem::size_of::<[i8; 18]>()) as isize);
        let mut begin: Ptr<i8> = ({
            __write_digits_51(
                (end).clone(),
                ((pointer.to_int() as u64) as u128),
                16_u32,
                ((field!(field!(this, _M_spec), type_).read() as i32) == (('P' as i8) as i32)),
            )
        });
        (*begin.prefix_dec()).write(
            if ((field!(field!(this, _M_spec), type_).read() as i32) == (('P' as i8) as i32)) {
                ('X' as i8)
            } else {
                ('x' as i8)
            },
        );
        (*begin.prefix_dec()).write(('0' as i8));
        return ({
            __write_number_53(
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_3(
                        __v.as_pointer(),
                        (begin).clone(),
                        ((((end).clone() - (begin).clone()) as i64) as usize),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                2_usize,
                true,
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        });
    }
}
impl Default for std_formatter_const_void_ptr__wchar_t_ {
    fn default() -> Self {
        {
            std_formatter_const_void_ptr__wchar_t_ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t____wchar_t___handle { #[offset(0)] #[byte_size(8)] _M_object : AnyPtr , #[offset(8)] #[byte_size(8)] _M_format : FnPtr<fn(LvalueRef<std_basic_format_parse_context_wchar_t_ >,LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >,AnyPtr ,)> , }
impl std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t____wchar_t___handle { pub fn format ( this: LvalueRef<Const<Self>> , parse: LvalueRef<std_basic_format_parse_context_wchar_t_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) { let this = this.const_cast(); let parse = parse.as_pointer(); let context = context.as_pointer(); ( { field!(this , _M_format).cloned() .call ( LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , field!(this , _M_object).cloned() , ) } ) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t____wchar_t___handle { fn default() -> Self { { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t____wchar_t___handle { _M_object : AnyPtr::default() , _M_format : FnPtr::<fn(LvalueRef<std_basic_format_parse_context_wchar_t_ >,LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >,AnyPtr ,)>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(112)]
pub struct std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { #[offset(0)] #[byte_size(4)] _M_kind : std___format___kind , #[offset(4)] _M_char : i32 , #[offset(16)] _M_signed : i128 , #[offset(32)] _M_unsigned : u128 , #[offset(48)] #[byte_size(16)] _M_real : f64 , #[offset(64)] #[byte_size(16)] _M_text : std_basic_string_view_wchar_t__std_char_traits_wchar_t__ , #[offset(80)] #[byte_size(8)] _M_pointer : AnyPtr , #[offset(88)] #[byte_size(16)] _M_handle : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t____wchar_t___handle , }
impl std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn _M_format ( this: LvalueRef<Const<Self>> , parse: LvalueRef<std_basic_format_parse_context_wchar_t_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) { let this = this.const_cast(); let parse = parse.as_pointer(); let context = context.as_pointer(); ;
;
switch! ( match field!(this , _M_kind).read() { __v if __v == std___format___kind_none  => { ( { __invalid_arg_id_54 ( ) } ) ;
}, __v if __v == std___format___kind_boolean  => { ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_S_format_6__Bool ( ( field!(this , _M_unsigned).read() != 0_u128 ) , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_character  => { ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_S_format_6_wchar_t ( field!(this , _M_char).read() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_integer || __v == std___format___kind_long_integer || __v == std___format___kind_widest_integer  => { ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_S_format_6___int128 ( field!(this , _M_signed).read() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_unsigned_integer || __v == std___format___kind_unsigned_long_integer || __v == std___format___kind_unsigned_widest_integer  => { ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_S_format_6_unsigned___int128 ( field!(this , _M_unsigned).read() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_single  => { ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_S_format_6_float ( ( field!(this , _M_real).read() as f32 ) , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_real  => { ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_S_format_6_double ( field!(this , _M_real).read() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_long_real  => { ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_S_format_6_long_double ( field!(this , _M_real).read() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_c_string || __v == std___format___kind_string  => { ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_S_format_6_class_std_basic_string_view_wchar_t_ ( field!(this , _M_text).cloned() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_pointer  => { ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_S_format_6_const_void_ptr ( field!(this , _M_pointer).cloned() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_handle  => { ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t____wchar_t___handle::format ( LvalueRef::bind(field_ptr!(this , _M_handle) ) , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) } ) ;
},  _ => {} } ) ;
} pub fn _S_make_3_int ( value: LvalueRef<i32 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { let value = value.as_pointer(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ >::default() ;
;
;
{ { { { { arg . _M_kind = if ( ::std::mem::size_of::<i32>() <= ::std::mem::size_of::<i32>() ) { std___format___kind_integer } else { if ( ::std::mem::size_of::<i32>() <= ::std::mem::size_of::<i64>() ) { std___format___kind_long_integer } else { std___format___kind_widest_integer } } ;
arg . _M_signed = ( (value.read()) as i128 ) ;
} } } } } return arg ;
} pub fn _S_make_3_const_wchar_tarr3arr ( value : Ptr< i32 > , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ >::default() ;
;
;
{ { { { { { { { arg . _M_kind = std___format___kind_c_string ;
arg . _M_text = { let __v: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_4(__v.as_pointer(), (value ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} } } } } } } } return arg ;
} pub fn _S_make_3_double ( value: LvalueRef<f64 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { let value = value.as_pointer(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ >::default() ;
;
;
{ { { { { { arg . _M_kind = std___format___kind_real ;
arg . _M_real = (value.read()) ;
} } } } } } return arg ;
} pub fn _M_visit_4_class__lambda_at_format_1267_23_ ( this: LvalueRef<Const<Self>> , visitor: RvalueRef<FnPtr<Generic> >, ) -> usize { let this = this.const_cast(); let visitor = visitor.as_pointer(); ;
;
'switch: { match { field!(this , _M_kind).read()  } { __v if __v == std___format___kind_none  => { break 'switch ;
}, __v if __v == std___format___kind_boolean  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(bool ,) -> usize >(0) .call ( ( field!(this , _M_unsigned).read() != 0_u128 ) , ) } ) ;
}, __v if __v == std___format___kind_character  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(i32 ,) -> usize >(1) .call ( field!(this , _M_char).read() , ) } ) ;
}, __v if __v == std___format___kind_integer  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(i32 ,) -> usize >(2) .call ( ( field!(this , _M_signed).read() as i32 ) , ) } ) ;
}, __v if __v == std___format___kind_unsigned_integer  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(u32 ,) -> usize >(3) .call ( ( field!(this , _M_unsigned).read() as u32 ) , ) } ) ;
}, __v if __v == std___format___kind_long_integer  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(i64 ,) -> usize >(4) .call ( ( field!(this , _M_signed).read() as i64 ) , ) } ) ;
}, __v if __v == std___format___kind_unsigned_long_integer  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(u64 ,) -> usize >(5) .call ( ( field!(this , _M_unsigned).read() as u64 ) , ) } ) ;
}, __v if __v == std___format___kind_widest_integer  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(i128 ,) -> usize >(6) .call ( field!(this , _M_signed).read() , ) } ) ;
}, __v if __v == std___format___kind_unsigned_widest_integer  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(u128 ,) -> usize >(7) .call ( field!(this , _M_unsigned).read() , ) } ) ;
}, __v if __v == std___format___kind_single  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(f32 ,) -> usize >(8) .call ( ( field!(this , _M_real).read() as f32 ) , ) } ) ;
}, __v if __v == std___format___kind_real  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(f64 ,) -> usize >(9) .call ( field!(this , _M_real).read() , ) } ) ;
}, __v if __v == std___format___kind_long_real  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(f64 ,) -> usize >(10) .call ( field!(this , _M_real).read() , ) } ) ;
}, __v if __v == std___format___kind_c_string  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(Ptr< i32 > ,) -> usize >(11) .call ( ( { std_basic_string_view_wchar_t__std_char_traits_wchar_t__::data ( LvalueRef::bind(field_ptr!(this , _M_text) ) , ) } ) , ) } ) ;
}, __v if __v == std___format___kind_string  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ,) -> usize >(12) .call ( field!(this , _M_text).cloned() , ) } ) ;
}, __v if __v == std___format___kind_pointer  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(AnyPtr ,) -> usize >(13) .call ( field!(this , _M_pointer).cloned() , ) } ) ;
}, __v if __v == std___format___kind_handle  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t____wchar_t___handle ,) -> usize >(14) .call ( field!(this , _M_handle).cloned() , ) } ) ;
},  _ => {} } } ;
return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(std_monostate ,) -> usize >(15) .call ( <std_monostate >::default() , ) } ) ;
} fn _S_format_6__Bool ( mut value : bool , parse: LvalueRef<std_basic_format_parse_context_wchar_t_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_bool__wchar_t_ > = Rc::new(RefCell::new(<std_formatter_bool__wchar_t_ >::default() )) ;
;
;
( { std_basic_format_parse_context_wchar_t_::advance_to ( LvalueRef::bind((parse ).clone()) , ( { std___format___integer_formatter_wchar_t___s__::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) } ) , ) } ) ;
( { std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::advance_to ( LvalueRef::bind((context ).clone()) , ( { std_formatter_bool__wchar_t_::format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) } ) , ) } ) ;
} fn _S_format_6_wchar_t ( mut value : i32 , parse: LvalueRef<std_basic_format_parse_context_wchar_t_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_wchar_t__wchar_t_ > = Rc::new(RefCell::new(<std_formatter_wchar_t__wchar_t_ >::default() )) ;
;
;
( { std_basic_format_parse_context_wchar_t_::advance_to ( LvalueRef::bind((parse ).clone()) , ( { std___format___integer_formatter_wchar_t___c__::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) } ) , ) } ) ;
( { std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::advance_to ( LvalueRef::bind((context ).clone()) , ( { std_formatter_wchar_t__wchar_t_::format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) } ) , ) } ) ;
} fn _S_format_6___int128 ( mut value : i128 , parse: LvalueRef<std_basic_format_parse_context_wchar_t_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter___int128__wchar_t_ > = Rc::new(RefCell::new(<std_formatter___int128__wchar_t_ >::default() )) ;
;
;
( { std_basic_format_parse_context_wchar_t_::advance_to ( LvalueRef::bind((parse ).clone()) , ( { std___format___integer_formatter_wchar_t___d__::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) } ) , ) } ) ;
( { std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::advance_to ( LvalueRef::bind((context ).clone()) , ( { std_formatter___int128__wchar_t_::format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) } ) , ) } ) ;
} fn _S_format_6_unsigned___int128 ( mut value : u128 , parse: LvalueRef<std_basic_format_parse_context_wchar_t_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_unsigned___int128__wchar_t_ > = Rc::new(RefCell::new(<std_formatter_unsigned___int128__wchar_t_ >::default() )) ;
;
;
( { std_basic_format_parse_context_wchar_t_::advance_to ( LvalueRef::bind((parse ).clone()) , ( { std___format___integer_formatter_wchar_t___d__::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) } ) , ) } ) ;
( { std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::advance_to ( LvalueRef::bind((context ).clone()) , ( { std_formatter_unsigned___int128__wchar_t_::format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) } ) , ) } ) ;
} fn _S_format_6_float ( mut value : f32 , parse: LvalueRef<std_basic_format_parse_context_wchar_t_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_float__wchar_t_ > = Rc::new(RefCell::new(<std_formatter_float__wchar_t_ >::default() )) ;
;
;
( { std_basic_format_parse_context_wchar_t_::advance_to ( LvalueRef::bind((parse ).clone()) , ( { std___format___float_formatter_wchar_t_::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) } ) , ) } ) ;
( { std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::advance_to ( LvalueRef::bind((context ).clone()) , ( { std_formatter_float__wchar_t_::format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) } ) , ) } ) ;
} fn _S_format_6_double ( mut value : f64 , parse: LvalueRef<std_basic_format_parse_context_wchar_t_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_double__wchar_t_ > = Rc::new(RefCell::new(<std_formatter_double__wchar_t_ >::default() )) ;
;
;
( { std_basic_format_parse_context_wchar_t_::advance_to ( LvalueRef::bind((parse ).clone()) , ( { std___format___float_formatter_wchar_t_::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) } ) , ) } ) ;
( { std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::advance_to ( LvalueRef::bind((context ).clone()) , ( { std_formatter_double__wchar_t_::format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) } ) , ) } ) ;
} fn _S_format_6_long_double ( mut value : f64 , parse: LvalueRef<std_basic_format_parse_context_wchar_t_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_long_double__wchar_t_ > = Rc::new(RefCell::new(<std_formatter_long_double__wchar_t_ >::default() )) ;
;
;
( { std_basic_format_parse_context_wchar_t_::advance_to ( LvalueRef::bind((parse ).clone()) , ( { std___format___float_formatter_wchar_t_::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) } ) , ) } ) ;
( { std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::advance_to ( LvalueRef::bind((context ).clone()) , ( { std_formatter_long_double__wchar_t_::format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) } ) , ) } ) ;
} fn _S_format_6_class_std_basic_string_view_wchar_t_ ( mut value : std_basic_string_view_wchar_t__std_char_traits_wchar_t__ , parse: LvalueRef<std_basic_format_parse_context_wchar_t_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_std_basic_string_view_wchar_t__std_char_traits_wchar_t____wchar_t_ > = Rc::new(RefCell::new(<std_formatter_std_basic_string_view_wchar_t__std_char_traits_wchar_t____wchar_t_ >::default() )) ;
;
;
( { std_basic_format_parse_context_wchar_t_::advance_to ( LvalueRef::bind((parse ).clone()) , ( { std___format___string_formatter_wchar_t_::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) } ) , ) } ) ;
( { std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::advance_to ( LvalueRef::bind((context ).clone()) , ( { std_formatter_std_basic_string_view_wchar_t__std_char_traits_wchar_t____wchar_t_::format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(formatter .as_pointer() ) , (value ).clone() , LvalueRef ::bind ( (context ).clone() ) , ) } ) , ) } ) ;
} fn _S_format_6_const_void_ptr ( mut value : AnyPtr , parse: LvalueRef<std_basic_format_parse_context_wchar_t_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_const_void_ptr__wchar_t_ > = Rc::new(RefCell::new(<std_formatter_const_void_ptr__wchar_t_ >::default() )) ;
;
;
( { std_basic_format_parse_context_wchar_t_::advance_to ( LvalueRef::bind((parse ).clone()) , ( { std_formatter_const_void_ptr__wchar_t_::parse ( LvalueRef::bind(formatter .as_pointer() ) , LvalueRef ::bind ( (parse ).clone() ) , ) } ) , ) } ) ;
( { std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::advance_to ( LvalueRef::bind((context ).clone()) , ( { std_formatter_const_void_ptr__wchar_t_::format_2_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(formatter .as_pointer() ) , (value ).clone() , LvalueRef ::bind ( (context ).clone() ) , ) } ) , ) } ) ;
} }
impl Default for std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { fn default() -> Self { { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { _M_kind : std___format___kind_none , _M_char : 0_i32 , _M_signed : 0_i128 , _M_unsigned : 0_u128 , _M_real : 0_f64 , _M_text : <std_basic_string_view_wchar_t__std_char_traits_wchar_t__ >::default() , _M_pointer : AnyPtr::default() , _M_handle : <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t____wchar_t___handle >::default() , } } } }
libcc2rs::shared_static!(
    static _S_is_string_55: Value<bool> = Rc::new(RefCell::new(true));
);
libcc2rs::shared_static!(
    static _S_is_string_56: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    static _S_is_string_57: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    static _S_is_string_58: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    static _S_is_string_59: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    static _S_is_string_60: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    static _S_is_string_61: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { #[offset(0)] #[byte_size(8)] _M_object : AnyPtr , #[offset(8)] #[byte_size(8)] _M_format : FnPtr<fn(LvalueRef<std_basic_format_parse_context_char_ >,LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,AnyPtr ,)> , }
impl std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { pub fn format ( this: LvalueRef<Const<Self>> , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let this = this.const_cast(); let parse = parse.as_pointer(); let context = context.as_pointer(); ( { field!(this , _M_format).cloned() .call ( LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , field!(this , _M_object).cloned() , ) } ) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } fn _S_format_2_struct_Point ( parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, mut object : AnyPtr , ) { let parse = parse.as_pointer(); let context = context.as_pointer(); ;
;
let formatter : Value<std_formatter_Point__char_ > = Rc::new(RefCell::new(<std_formatter_Point__char_ >::default() )) ;
;
;
( { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) , ( { std_formatter_Point__char_::parse ( LvalueRef::bind(formatter .as_pointer() ) , LvalueRef ::bind ( (parse ).clone() ) , ) } ) , ) } ) ;
( { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) , ( { std_formatter_Point__char_::format ( LvalueRef::bind(formatter .as_pointer() ) , LvalueRef ::bind ( object .reinterpret_cast::<Point>() ) , LvalueRef ::bind ( (context ).clone() ) , ) } ) , ) } ) ;
} fn _S_format_2_enum_Color ( parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, mut object : AnyPtr , ) { let parse = parse.as_pointer(); let context = context.as_pointer(); ;
;
let formatter : Value<std_formatter_Color__char_ > = Rc::new(RefCell::new(<std_formatter_Color__char_ >::default() )) ;
;
;
( { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) , ( { std___format___string_formatter_char_::parse ( LvalueRef::bind(field_ptr!(field_ptr!(formatter .as_pointer() , __base) , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) } ) , ) } ) ;
( { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) , ( { std_formatter_Color__char_::format ( LvalueRef::bind(formatter .as_pointer() ) , ( object .reinterpret_cast::<Color>() .read() ) , LvalueRef ::bind ( (context ).clone() ) , ) } ) , ) } ) ;
} fn _S_format_2_struct_Hex ( parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, mut object : AnyPtr , ) { let parse = parse.as_pointer(); let context = context.as_pointer(); ;
;
let formatter : Value<std_formatter_Hex__char_ > = Rc::new(RefCell::new(<std_formatter_Hex__char_ >::default() )) ;
;
;
( { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) , ( { std___format___integer_formatter_char___d__::parse ( LvalueRef::bind(field_ptr!(field_ptr!(formatter .as_pointer() , __base) , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) } ) , ) } ) ;
( { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) , ( { std_formatter_Hex__char_::format_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(formatter .as_pointer() ) , LvalueRef ::bind ( object .reinterpret_cast::<Hex>() ) , LvalueRef ::bind ( (context ).clone() ) , ) } ) , ) } ) ;
} }
impl Default for std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { fn default() -> Self { { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { _M_object : AnyPtr::default() , _M_format : FnPtr::<fn(LvalueRef<std_basic_format_parse_context_char_ >,LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,AnyPtr ,)>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(112)]
pub struct std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { #[offset(0)] #[byte_size(4)] _M_kind : std___format___kind , #[offset(4)] _M_char : i8 , #[offset(16)] _M_signed : i128 , #[offset(32)] _M_unsigned : u128 , #[offset(48)] #[byte_size(16)] _M_real : f64 , #[offset(64)] #[byte_size(16)] _M_text : std_basic_string_view_char__std_char_traits_char__ , #[offset(80)] #[byte_size(8)] _M_pointer : AnyPtr , #[offset(88)] #[byte_size(16)] _M_handle : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle , }
impl std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn _M_format ( this: LvalueRef<Const<Self>> , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let this = this.const_cast(); let parse = parse.as_pointer(); let context = context.as_pointer(); ;
;
switch! ( match field!(this , _M_kind).read() { __v if __v == std___format___kind_none  => { ( { __invalid_arg_id_54 ( ) } ) ;
}, __v if __v == std___format___kind_boolean  => { ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6__Bool ( ( field!(this , _M_unsigned).read() != 0_u128 ) , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_character  => { ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_char ( field!(this , _M_char).read() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_integer || __v == std___format___kind_long_integer || __v == std___format___kind_widest_integer  => { ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6___int128 ( field!(this , _M_signed).read() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_unsigned_integer || __v == std___format___kind_unsigned_long_integer || __v == std___format___kind_unsigned_widest_integer  => { ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_unsigned___int128 ( field!(this , _M_unsigned).read() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_single  => { ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_float ( ( field!(this , _M_real).read() as f32 ) , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_real  => { ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_double ( field!(this , _M_real).read() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_long_real  => { ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_long_double ( field!(this , _M_real).read() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_c_string || __v == std___format___kind_string  => { ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_class_std_basic_string_view_char_ ( field!(this , _M_text).cloned() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_pointer  => { ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_const_void_ptr ( field!(this , _M_pointer).cloned() , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_handle  => { ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle::format ( LvalueRef::bind(field_ptr!(this , _M_handle) ) , LvalueRef ::bind ( (parse ).clone() ) , LvalueRef ::bind ( (context ).clone() ) , ) } ) ;
},  _ => {} } ) ;
} pub fn _S_make_3_const_int ( value: LvalueRef<Const<i32 >>, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = value.const_cast(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if ( ::std::mem::size_of::<i32>() <= ::std::mem::size_of::<i32>() ) { std___format___kind_integer } else { if ( ::std::mem::size_of::<i32>() <= ::std::mem::size_of::<i64>() ) { std___format___kind_long_integer } else { std___format___kind_widest_integer } } ;
arg . _M_signed = ( (value.read()) as i128 ) ;
} } } } } return arg ;
} pub fn _S_make_3_int ( value: LvalueRef<i32 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = value.as_pointer(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if ( ::std::mem::size_of::<i32>() <= ::std::mem::size_of::<i32>() ) { std___format___kind_integer } else { if ( ::std::mem::size_of::<i32>() <= ::std::mem::size_of::<i64>() ) { std___format___kind_long_integer } else { std___format___kind_widest_integer } } ;
arg . _M_signed = ( (value.read()) as i128 ) ;
} } } } } return arg ;
} pub fn _S_make_3_const_chararr2arr ( value : Ptr< i8 > , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { arg . _M_kind = std___format___kind_c_string ;
arg . _M_text = { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_4(__v.as_pointer(), (value ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} } } } } } } } return arg ;
} pub fn _S_make_3_char ( value: LvalueRef<i8 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = value.as_pointer(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { arg . _M_kind = std___format___kind_character ;
arg . _M_char = (value.read()) ;
} } return arg ;
} pub fn _S_make_3__Bool ( value: LvalueRef<bool >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = value.as_pointer(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ arg . _M_kind = std___format___kind_boolean ;
arg . _M_unsigned = ( (value.read()) as u128 ) ;
} return arg ;
} pub fn _S_make_3_const_chararr4arr ( value : Ptr< i8 > , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { arg . _M_kind = std___format___kind_c_string ;
arg . _M_text = { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_4(__v.as_pointer(), (value ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} } } } } } } } return arg ;
} pub fn _S_make_3_class_std_basic_string_char_ ( value: LvalueRef<Vec<i8> >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = value.as_pointer(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { { arg . _M_kind = std___format___kind_string ;
arg . _M_text = { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_3(__v.as_pointer(), (value .decay()) , { (((*value.upgrade().deref()) ).len() - 1)  }) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} } } } } } } } } return arg ;
} pub fn _S_make_3_long_long ( value: LvalueRef<i64 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = value.as_pointer(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if ( ::std::mem::size_of::<i64>() <= ::std::mem::size_of::<i32>() ) { std___format___kind_integer } else { if ( ::std::mem::size_of::<i64>() <= ::std::mem::size_of::<i64>() ) { std___format___kind_long_integer } else { std___format___kind_widest_integer } } ;
arg . _M_signed = ( (value.read()) as i128 ) ;
} } } } } return arg ;
} pub fn _S_make_3_unsigned_long_long ( value: LvalueRef<u64 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = value.as_pointer(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if ( ::std::mem::size_of::<u64>() <= ::std::mem::size_of::<i32>() ) { std___format___kind_unsigned_integer } else { if ( ::std::mem::size_of::<u64>() <= ::std::mem::size_of::<i64>() ) { std___format___kind_unsigned_long_integer } else { std___format___kind_unsigned_widest_integer } } ;
arg . _M_unsigned = ( (value.read()) as u128 ) ;
} } } } } return arg ;
} pub fn _S_make_3_short ( value: LvalueRef<i16 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = value.as_pointer(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if ( ::std::mem::size_of::<i16>() <= ::std::mem::size_of::<i32>() ) { std___format___kind_integer } else { if ( ::std::mem::size_of::<i16>() <= ::std::mem::size_of::<i64>() ) { std___format___kind_long_integer } else { std___format___kind_widest_integer } } ;
arg . _M_signed = ( (value.read()) as i128 ) ;
} } } } } return arg ;
} pub fn _S_make_3_unsigned_char ( value: LvalueRef<u8 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = value.as_pointer(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if ( ::std::mem::size_of::<u8>() <= ::std::mem::size_of::<i32>() ) { std___format___kind_unsigned_integer } else { if ( ::std::mem::size_of::<u8>() <= ::std::mem::size_of::<i64>() ) { std___format___kind_unsigned_long_integer } else { std___format___kind_unsigned_widest_integer } } ;
arg . _M_unsigned = ( (value.read()) as u128 ) ;
} } } } } return arg ;
} pub fn _S_make_3_signed_char ( value: LvalueRef<i8 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = value.as_pointer(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if ( ::std::mem::size_of::<i8>() <= ::std::mem::size_of::<i32>() ) { std___format___kind_integer } else { if ( ::std::mem::size_of::<i8>() <= ::std::mem::size_of::<i64>() ) { std___format___kind_long_integer } else { std___format___kind_widest_integer } } ;
arg . _M_signed = ( (value.read()) as i128 ) ;
} } } } } return arg ;
} pub fn _S_make_3_double ( value: LvalueRef<f64 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = value.as_pointer(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { arg . _M_kind = std___format___kind_real ;
arg . _M_real = (value.read()) ;
} } } } } } return arg ;
} pub fn _S_make_3_float ( value: LvalueRef<f32 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = value.as_pointer(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = std___format___kind_single ;
arg . _M_real = ( (value.read()) as f64 ) ;
} } } } } return arg ;
} pub fn _S_make_3_const_chararr7arr ( value : Ptr< i8 > , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { arg . _M_kind = std___format___kind_c_string ;
arg . _M_text = { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_4(__v.as_pointer(), (value ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} } } } } } } } return arg ;
} pub fn _S_make_3_nullptr_t ( value: LvalueRef<AnyPtr >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = value.as_pointer(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { { { arg . _M_kind = std___format___kind_pointer ;
} } } } } } } } } } return arg ;
} pub fn _S_make_3_void_ptr ( value: LvalueRef<AnyPtr >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = value.as_pointer(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { { { { arg . _M_kind = std___format___kind_pointer ;
arg . _M_pointer = (value.read()) ;
} } } } } } } } } } } return arg ;
} pub fn _S_make_3_struct_Point ( value: LvalueRef<Point >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = value.as_pointer(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { { { { arg . _M_kind = std___format___kind_handle ;
arg . _M_handle . _M_object = (((value ).clone()) ).to_any() ;
arg . _M_handle . _M_format = ( FnPtr::<fn(LvalueRef<std_basic_format_parse_context_char_ >,LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,AnyPtr ,)>::new(std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle::_S_format_2_struct_Point) ) ;
} } } } } } } } } } } return arg ;
} pub fn _S_make_3_enum_Color ( value: LvalueRef<Color >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = value.as_pointer(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { { { { arg . _M_kind = std___format___kind_handle ;
arg . _M_handle . _M_object = (((value ).clone()) ).to_any() ;
arg . _M_handle . _M_format = ( FnPtr::<fn(LvalueRef<std_basic_format_parse_context_char_ >,LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,AnyPtr ,)>::new(std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle::_S_format_2_enum_Color) ) ;
} } } } } } } } } } } return arg ;
} pub fn _S_make_3_struct_Hex ( value: LvalueRef<Hex >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = value.as_pointer(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { { { { arg . _M_kind = std___format___kind_handle ;
arg . _M_handle . _M_object = (((value ).clone()) ).to_any() ;
arg . _M_handle . _M_format = ( FnPtr::<fn(LvalueRef<std_basic_format_parse_context_char_ >,LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,AnyPtr ,)>::new(std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle::_S_format_2_struct_Hex) ) ;
} } } } } } } } } } } return arg ;
} pub fn _S_make_3_const_chararr3arr ( value : Ptr< i8 > , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { arg . _M_kind = std___format___kind_c_string ;
arg . _M_text = { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_4(__v.as_pointer(), (value ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} } } } } } } } return arg ;
} pub fn _S_make_3_const_chararr10arr ( value : Ptr< i8 > , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { arg . _M_kind = std___format___kind_c_string ;
arg . _M_text = { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_4(__v.as_pointer(), (value ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} } } } } } } } return arg ;
} pub fn _S_make_3___int128 ( value: LvalueRef<i128 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = value.as_pointer(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if ( ::std::mem::size_of::<i128>() <= ::std::mem::size_of::<i32>() ) { std___format___kind_integer } else { if ( ::std::mem::size_of::<i128>() <= ::std::mem::size_of::<i64>() ) { std___format___kind_long_integer } else { std___format___kind_widest_integer } } ;
arg . _M_signed = (value.read()) ;
} } } } } return arg ;
} pub fn _S_make_3_unsigned___int128 ( value: LvalueRef<u128 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = value.as_pointer(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if ( ::std::mem::size_of::<u128>() <= ::std::mem::size_of::<i32>() ) { std___format___kind_unsigned_integer } else { if ( ::std::mem::size_of::<u128>() <= ::std::mem::size_of::<i64>() ) { std___format___kind_unsigned_long_integer } else { std___format___kind_unsigned_widest_integer } } ;
arg . _M_unsigned = (value.read()) ;
} } } } } return arg ;
} pub fn _S_make_3_class_std_basic_string_view_char_ ( value: LvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = value.as_pointer(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { { arg . _M_kind = std___format___kind_string ;
arg . _M_text = { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_3(__v.as_pointer(), ( { std_basic_string_view_char__std_char_traits_char__::data ( LvalueRef::bind((value ).clone()) , ) } ) , ( { std_basic_string_view_char__std_char_traits_char__::size ( LvalueRef::bind((value ).clone()) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} } } } } } } } } return arg ;
} pub fn _S_make_3_const_char_ptr ( value: LvalueRef<Ptr< i8 > >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value = value.as_pointer(); ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { arg . _M_kind = std___format___kind_c_string ;
arg . _M_text = { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_4(__v.as_pointer(), (value.read()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} } } } } } } } return arg ;
} pub fn _M_visit_4_class__lambda_at_format_library_cpp_138_7_ ( this: LvalueRef<Const<Self>> , visitor: RvalueRef<FnPtr<Generic> >, ) { let this = this.const_cast(); let visitor = visitor.as_pointer(); ;
;
'switch: { match { field!(this , _M_kind).read()  } { __v if __v == std___format___kind_none  => { break 'switch ;
}, __v if __v == std___format___kind_boolean  => { ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(bool ,)>(0) .call ( ( field!(this , _M_unsigned).read() != 0_u128 ) , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_character  => { ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(i8 ,)>(1) .call ( field!(this , _M_char).read() , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_integer  => { ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(i32 ,)>(2) .call ( ( field!(this , _M_signed).read() as i32 ) , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_unsigned_integer  => { ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(u32 ,)>(3) .call ( ( field!(this , _M_unsigned).read() as u32 ) , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_long_integer  => { ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(i64 ,)>(4) .call ( ( field!(this , _M_signed).read() as i64 ) , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_unsigned_long_integer  => { ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(u64 ,)>(5) .call ( ( field!(this , _M_unsigned).read() as u64 ) , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_widest_integer  => { ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(i128 ,)>(6) .call ( field!(this , _M_signed).read() , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_unsigned_widest_integer  => { ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(u128 ,)>(7) .call ( field!(this , _M_unsigned).read() , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_single  => { ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(f32 ,)>(8) .call ( ( field!(this , _M_real).read() as f32 ) , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_real  => { ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(f64 ,)>(9) .call ( field!(this , _M_real).read() , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_long_real  => { ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(f64 ,)>(10) .call ( field!(this , _M_real).read() , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_c_string  => { ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(Ptr< i8 > ,)>(11) .call ( ( { std_basic_string_view_char__std_char_traits_char__::data ( LvalueRef::bind(field_ptr!(this , _M_text) ) , ) } ) , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_string  => { ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(std_basic_string_view_char__std_char_traits_char__ ,)>(12) .call ( field!(this , _M_text).cloned() , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_pointer  => { ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(AnyPtr ,)>(13) .call ( field!(this , _M_pointer).cloned() , ) } ) ;
return ;
;
}, __v if __v == std___format___kind_handle  => { ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle ,)>(14) .call ( field!(this , _M_handle).cloned() , ) } ) ;
return ;
;
},  _ => {} } } ;
( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(std_monostate ,)>(15) .call ( <std_monostate >::default() , ) } ) ;
return ;
;
} pub fn _M_visit_4_class__lambda_at_format_1267_23_ ( this: LvalueRef<Const<Self>> , visitor: RvalueRef<FnPtr<Generic> >, ) -> usize { let this = this.const_cast(); let visitor = visitor.as_pointer(); ;
;
'switch: { match { field!(this , _M_kind).read()  } { __v if __v == std___format___kind_none  => { break 'switch ;
}, __v if __v == std___format___kind_boolean  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(bool ,) -> usize >(0) .call ( ( field!(this , _M_unsigned).read() != 0_u128 ) , ) } ) ;
}, __v if __v == std___format___kind_character  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(i8 ,) -> usize >(1) .call ( field!(this , _M_char).read() , ) } ) ;
}, __v if __v == std___format___kind_integer  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(i32 ,) -> usize >(2) .call ( ( field!(this , _M_signed).read() as i32 ) , ) } ) ;
}, __v if __v == std___format___kind_unsigned_integer  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(u32 ,) -> usize >(3) .call ( ( field!(this , _M_unsigned).read() as u32 ) , ) } ) ;
}, __v if __v == std___format___kind_long_integer  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(i64 ,) -> usize >(4) .call ( ( field!(this , _M_signed).read() as i64 ) , ) } ) ;
}, __v if __v == std___format___kind_unsigned_long_integer  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(u64 ,) -> usize >(5) .call ( ( field!(this , _M_unsigned).read() as u64 ) , ) } ) ;
}, __v if __v == std___format___kind_widest_integer  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(i128 ,) -> usize >(6) .call ( field!(this , _M_signed).read() , ) } ) ;
}, __v if __v == std___format___kind_unsigned_widest_integer  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(u128 ,) -> usize >(7) .call ( field!(this , _M_unsigned).read() , ) } ) ;
}, __v if __v == std___format___kind_single  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(f32 ,) -> usize >(8) .call ( ( field!(this , _M_real).read() as f32 ) , ) } ) ;
}, __v if __v == std___format___kind_real  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(f64 ,) -> usize >(9) .call ( field!(this , _M_real).read() , ) } ) ;
}, __v if __v == std___format___kind_long_real  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(f64 ,) -> usize >(10) .call ( field!(this , _M_real).read() , ) } ) ;
}, __v if __v == std___format___kind_c_string  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(Ptr< i8 > ,) -> usize >(11) .call ( ( { std_basic_string_view_char__std_char_traits_char__::data ( LvalueRef::bind(field_ptr!(this , _M_text) ) , ) } ) , ) } ) ;
}, __v if __v == std___format___kind_string  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> usize >(12) .call ( field!(this , _M_text).cloned() , ) } ) ;
}, __v if __v == std___format___kind_pointer  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(AnyPtr ,) -> usize >(13) .call ( field!(this , _M_pointer).cloned() , ) } ) ;
}, __v if __v == std___format___kind_handle  => { return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle ,) -> usize >(14) .call ( field!(this , _M_handle).cloned() , ) } ) ;
},  _ => {} } } ;
return ( { ({ ((*visitor.upgrade().deref()) ).clone() }) .spec::<fn(std_monostate ,) -> usize >(15) .call ( <std_monostate >::default() , ) } ) ;
} fn _S_format_6__Bool ( mut value : bool , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_bool__char_ > = Rc::new(RefCell::new(<std_formatter_bool__char_ >::default() )) ;
;
;
( { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) , ( { std___format___integer_formatter_char___s__::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) } ) , ) } ) ;
( { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) , ( { std_formatter_bool__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) } ) , ) } ) ;
} fn _S_format_6_char ( mut value : i8 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_char__char_ > = Rc::new(RefCell::new(<std_formatter_char__char_ >::default() )) ;
;
;
( { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) , ( { std___format___integer_formatter_char___c__::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) } ) , ) } ) ;
( { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) , ( { std_formatter_char__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) } ) , ) } ) ;
} fn _S_format_6___int128 ( mut value : i128 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter___int128__char_ > = Rc::new(RefCell::new(<std_formatter___int128__char_ >::default() )) ;
;
;
( { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) , ( { std___format___integer_formatter_char___d__::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) } ) , ) } ) ;
( { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) , ( { std_formatter___int128__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) } ) , ) } ) ;
} fn _S_format_6_unsigned___int128 ( mut value : u128 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_unsigned___int128__char_ > = Rc::new(RefCell::new(<std_formatter_unsigned___int128__char_ >::default() )) ;
;
;
( { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) , ( { std___format___integer_formatter_char___d__::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) } ) , ) } ) ;
( { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) , ( { std_formatter_unsigned___int128__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) } ) , ) } ) ;
} fn _S_format_6_float ( mut value : f32 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_float__char_ > = Rc::new(RefCell::new(<std_formatter_float__char_ >::default() )) ;
;
;
( { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) , ( { std___format___float_formatter_char_::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) } ) , ) } ) ;
( { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) , ( { std_formatter_float__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) } ) , ) } ) ;
} fn _S_format_6_double ( mut value : f64 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_double__char_ > = Rc::new(RefCell::new(<std_formatter_double__char_ >::default() )) ;
;
;
( { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) , ( { std___format___float_formatter_char_::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) } ) , ) } ) ;
( { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) , ( { std_formatter_double__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) } ) , ) } ) ;
} fn _S_format_6_long_double ( mut value : f64 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_long_double__char_ > = Rc::new(RefCell::new(<std_formatter_long_double__char_ >::default() )) ;
;
;
( { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) , ( { std___format___float_formatter_char_::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) } ) , ) } ) ;
( { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) , ( { std_formatter_long_double__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(formatter .as_pointer() ) , value , LvalueRef ::bind ( (context ).clone() ) , ) } ) , ) } ) ;
} fn _S_format_6_class_std_basic_string_view_char_ ( mut value : std_basic_string_view_char__std_char_traits_char__ , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_std_basic_string_view_char__std_char_traits_char____char_ > = Rc::new(RefCell::new(<std_formatter_std_basic_string_view_char__std_char_traits_char____char_ >::default() )) ;
;
;
( { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) , ( { std___format___string_formatter_char_::parse ( LvalueRef::bind(field_ptr!(formatter .as_pointer() , __base) ) , LvalueRef ::bind ( (parse ).clone() ) , ) } ) , ) } ) ;
( { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) , ( { std_formatter_std_basic_string_view_char__std_char_traits_char____char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(formatter .as_pointer() ) , (value ).clone() , LvalueRef ::bind ( (context ).clone() ) , ) } ) , ) } ) ;
} fn _S_format_6_const_void_ptr ( mut value : AnyPtr , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse = parse.as_pointer(); let context = context.as_pointer(); let formatter : Value<std_formatter_const_void_ptr__char_ > = Rc::new(RefCell::new(<std_formatter_const_void_ptr__char_ >::default() )) ;
;
;
( { std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind((parse ).clone()) , ( { std_formatter_const_void_ptr__char_::parse ( LvalueRef::bind(formatter .as_pointer() ) , LvalueRef ::bind ( (parse ).clone() ) , ) } ) , ) } ) ;
( { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind((context ).clone()) , ( { std_formatter_const_void_ptr__char_::format_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(formatter .as_pointer() ) , (value ).clone() , LvalueRef ::bind ( (context ).clone() ) , ) } ) , ) } ) ;
} }
impl Default for std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { fn default() -> Self { { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { _M_kind : std___format___kind_none , _M_char : 0_i8 , _M_signed : 0_i128 , _M_unsigned : 0_u128 , _M_real : 0_f64 , _M_text : <std_basic_string_view_char__std_char_traits_char__ >::default() , _M_pointer : AnyPtr::default() , _M_handle : <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle >::default() , } } } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub  fn constructor_2_1(this: Ptr<Self>, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ >>, ) { let store = store.const_cast(); field!(this, _M_args).write(array_field_ptr!(store , _M_args) ); field!(this, _M_size).write(( 2_u64 as usize ) ); } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub  fn constructor_2_2(this: Ptr<Self>, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ >>, ) { let store = store.const_cast(); field!(this, _M_args).write(array_field_ptr!(store , _M_args) ); field!(this, _M_size).write(( 0_u64 as usize ) ); } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub  fn constructor_2_3(this: Ptr<Self>, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ >>, ) { let store = store.const_cast(); field!(this, _M_args).write(array_field_ptr!(store , _M_args) ); field!(this, _M_size).write(( 4_u64 as usize ) ); } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub  fn constructor_2_4(this: Ptr<Self>, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___9_ >>, ) { let store = store.const_cast(); field!(this, _M_args).write(array_field_ptr!(store , _M_args) ); field!(this, _M_size).write(( 9_u64 as usize ) ); } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub  fn constructor_2_5(this: Ptr<Self>, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___11_ >>, ) { let store = store.const_cast(); field!(this, _M_args).write(array_field_ptr!(store , _M_args) ); field!(this, _M_size).write(( 11_u64 as usize ) ); } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub  fn constructor_2_6(this: Ptr<Self>, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_ >>, ) { let store = store.const_cast(); field!(this, _M_args).write(array_field_ptr!(store , _M_args) ); field!(this, _M_size).write(( 5_u64 as usize ) ); } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub  fn constructor_2_7(this: Ptr<Self>, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___6_ >>, ) { let store = store.const_cast(); field!(this, _M_args).write(array_field_ptr!(store , _M_args) ); field!(this, _M_size).write(( 6_u64 as usize ) ); } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub  fn constructor_2_8(this: Ptr<Self>, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___7_ >>, ) { let store = store.const_cast(); field!(this, _M_args).write(array_field_ptr!(store , _M_args) ); field!(this, _M_size).write(( 7_u64 as usize ) ); } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub  fn constructor_2_9(this: Ptr<Self>, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___3_ >>, ) { let store = store.const_cast(); field!(this, _M_args).write(array_field_ptr!(store , _M_args) ); field!(this, _M_size).write(( 3_u64 as usize ) ); } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub  fn constructor_2_10(this: Ptr<Self>, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ >>, ) { let store = store.const_cast(); field!(this, _M_args).write(array_field_ptr!(store , _M_args) ); field!(this, _M_size).write(( 1_u64 as usize ) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { #[offset(0)] #[byte_size(8)] _M_args : Ptr< std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > , #[offset(8)] _M_size : usize , }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn get ( this: LvalueRef<Const<Self>> , mut i : usize , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let this = this.const_cast(); return if ( i < field!(this , _M_size).read() ) { elem!(field!(this , _M_args).cloned() , i ) .read() } else { <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() } ;
} }
impl Default for std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { fn default() -> Self { { std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { _M_args : Ptr::<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__>::null() , _M_size : 0_usize , } } } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { pub  fn constructor_2_1(this: Ptr<Self>, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t___3_ >>, ) { let store = store.const_cast(); field!(this, _M_args).write(array_field_ptr!(store , _M_args) ); field!(this, _M_size).write(( 3_u64 as usize ) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { #[offset(0)] #[byte_size(8)] _M_args : Ptr< std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ > , #[offset(8)] _M_size : usize , }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn get ( this: LvalueRef<Const<Self>> , mut i : usize , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { let this = this.const_cast(); return if ( i < field!(this , _M_size).read() ) { elem!(field!(this , _M_args).cloned() , i ) .read() } else { <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ >::default() } ;
} }
impl Default for std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { fn default() -> Self { { std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { _M_args : Ptr::<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__>::null() , _M_size : 0_usize , } } } }
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(24)]
pub struct std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ { #[offset(0)] #[byte_size(16)] _M_args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ , #[offset(16)] #[byte_size(8)] _M_out : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ , }
impl std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ { pub  fn constructor_1(this: Ptr<Self>, mut args: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ , mut out: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { field!(this, _M_args).write((args ).clone() ); field!(this, _M_out).write((out ).clone() ); } pub fn arg ( this: LvalueRef<Const<Self>> , mut id : usize , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let this = this.const_cast(); return ( { std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::get ( LvalueRef::bind(field_ptr!(this , _M_args) ) , id , ) } ) ;
} pub fn out ( this: LvalueRef<Self> , ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this = this.as_pointer(); return ((*this .upgrade().deref()) . _M_out ).clone() ;
} pub fn advance_to ( this: LvalueRef<Self> , mut it : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { let this = this.as_pointer(); field!(this , _M_out) .write( (it ).clone() ) ;
} }
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(24)]
pub struct std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ { #[offset(0)] #[byte_size(16)] _M_args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ , #[offset(16)] #[byte_size(8)] _M_out : std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ , }
impl std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ { pub  fn constructor_1(this: Ptr<Self>, mut args: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ , mut out: std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ , ) { field!(this, _M_args).write((args ).clone() ); field!(this, _M_out).write((out ).clone() ); } pub fn arg ( this: LvalueRef<Const<Self>> , mut id : usize , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { let this = this.const_cast(); return ( { std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::get ( LvalueRef::bind(field_ptr!(this , _M_args) ) , id , ) } ) ;
} pub fn out ( this: LvalueRef<Self> , ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ { let this = this.as_pointer(); return ((*this .upgrade().deref()) . _M_out ).clone() ;
} pub fn advance_to ( this: LvalueRef<Self> , mut it : std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ , ) { let this = this.as_pointer(); field!(this , _M_out) .write( (it ).clone() ) ;
} }
pub fn __unmatched_left_brace_62() {
    ({
        __throw_format_error_47(Ptr::<i8>::from_string_literal(
            b"format error: unmatched \'{\' in format string",
        ))
    });
}
pub fn __invalid_arg_id_54() {
    ({
        __throw_format_error_47(Ptr::<i8>::from_string_literal(
            b"format error: invalid arg-id in format string",
        ))
    });
}
pub fn __invalid_spec_63() {
    ({
        __throw_format_error_47(Ptr::<i8>::from_string_literal(
            b"format error: failed to parse format-spec",
        ))
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std___format___code_point {
    #[offset(0)]
    pub value: u32,
    #[offset(4)]
    pub size: i32,
}
pub fn __decode_64(
    text: std_basic_string_view_char__std_char_traits_char__,
    mut i: usize,
) -> std___format___code_point {
    let text: Value<std_basic_string_view_char__std_char_traits_char__> =
        Rc::new(RefCell::new(text));
    let unit: Value<FnPtr<fn(usize) -> u32>> = Rc::new(RefCell::new(lambda!(
        {
            let text: Ptr<std_basic_string_view_char__std_char_traits_char__> = text.as_pointer();
        },
        |mut j: usize| -> u32 {
            return if (j
                < ({
                    std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                        (text).clone(),
                    ))
                })) {
                (((({
                    std_basic_string_view_char__std_char_traits_char__::operator_index(
                        LvalueRef::bind((text).clone()),
                        j,
                    )
                })
                .const_cast()
                .read()) as u8) as u32)
            } else {
                0_u32
            };
        }
    )));
    let mut first: u32 = ({ (*unit.borrow()).call(i) });
    {
        let mut size: i32 = if (first < 194_u32) {
            1
        } else {
            if (first < 224_u32) {
                2
            } else {
                if (first < 240_u32) {
                    3
                } else {
                    if (first < 245_u32) { 4 } else { 1 }
                }
            }
        };
        if (size == 1) {
            return std___format___code_point {
                value: if (first < 128_u32) { first } else { 65533_u32 },
                size: 1,
            };
        }
        let mut value: u32 = (first & ((127 >> size) as u32));
        {
            let mut j: i32 = 1;
            'loop_: while (j < size) {
                'for_body: {
                    let mut next: u32 = ({ (*unit.borrow()).call((i).wrapping_add((j as usize))) });
                    if ((next & 192_u32) != 128_u32) {
                        return std___format___code_point {
                            value: 65533_u32,
                            size: j,
                        };
                    }
                    value = ((value << 6) | (next & 63_u32));
                }
                j.prefix_inc();
            }
        }
        let mut valid: bool = (size == 2)
            || ((size == 3) && (value >= 2048_u32) && ((value < 55296_u32) || (value > 57343_u32)))
            || ((size == 4) && (value >= 65536_u32) && (value <= 1114111_u32));
        return std___format___code_point {
            value: if valid { value } else { 65533_u32 },
            size: size,
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __decode_65(
    text: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    mut i: usize,
) -> std___format___code_point {
    let text: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
        Rc::new(RefCell::new(text));
    let unit: Value<FnPtr<fn(usize) -> u32>> = Rc::new(RefCell::new(lambda!(
        {
            let text: Ptr<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
                text.as_pointer();
        },
        |mut j: usize| -> u32 {
            return if (j
                < ({
                    std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size(LvalueRef::bind(
                        (text).clone(),
                    ))
                })) {
                ((({
                    std_basic_string_view_wchar_t__std_char_traits_wchar_t__::operator_index(
                        LvalueRef::bind((text).clone()),
                        j,
                    )
                })
                .const_cast()
                .read()) as u32)
            } else {
                0_u32
            };
        }
    )));
    let mut first: u32 = ({ (*unit.borrow()).call(i) });
    {
        return std___format___code_point {
            value: first,
            size: 1,
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __append_66(out: LvalueRef<Vec<i8>>, mut c: u32) {
    let out = out.as_pointer();
    if (c < 128_u32) || (::std::mem::size_of::<i8>() != 1_usize) {
        {
            let mut __tmp_17 = { (c as i8) };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push((__tmp_17));
                (*__b0).push(0)
            })
        };
    } else if (c < 2048_u32) {
        {
            let mut __tmp_18 = { ((192_u32 | (c >> 6)) as i8) };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push((__tmp_18));
                (*__b0).push(0)
            })
        };
        {
            let mut __tmp_19 = { ((128_u32 | (c & 63_u32)) as i8) };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push((__tmp_19));
                (*__b0).push(0)
            })
        };
    } else if (c < 65536_u32) {
        {
            let mut __tmp_20 = { ((224_u32 | (c >> 12)) as i8) };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push((__tmp_20));
                (*__b0).push(0)
            })
        };
        {
            let mut __tmp_21 = { ((128_u32 | ((c >> 6) & 63_u32)) as i8) };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push((__tmp_21));
                (*__b0).push(0)
            })
        };
        {
            let mut __tmp_22 = { ((128_u32 | (c & 63_u32)) as i8) };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push((__tmp_22));
                (*__b0).push(0)
            })
        };
    } else {
        {
            let mut __tmp_23 = { ((240_u32 | (c >> 18)) as i8) };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push((__tmp_23));
                (*__b0).push(0)
            })
        };
        {
            let mut __tmp_24 = { ((128_u32 | ((c >> 12) & 63_u32)) as i8) };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push((__tmp_24));
                (*__b0).push(0)
            })
        };
        {
            let mut __tmp_25 = { ((128_u32 | ((c >> 6) & 63_u32)) as i8) };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push((__tmp_25));
                (*__b0).push(0)
            })
        };
        {
            let mut __tmp_26 = { ((128_u32 | (c & 63_u32)) as i8) };
            out.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push((__tmp_26));
                (*__b0).push(0)
            })
        };
    }
}
pub fn __append_67(
    out: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    mut c: u32,
) {
    let out = out.as_pointer();
    {
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
                LvalueRef::bind((out).clone()),
                (c as i32),
            )
        });
    }
}
pub fn __is_wide_68(mut c: u32) -> bool {
    return (c >= 4352_u32)
        && ((c <= 4447_u32)
            || ((c >= 8986_u32) && (c <= 8987_u32))
            || (c == 9001_u32)
            || (c == 9002_u32)
            || ((c >= 9193_u32) && (c <= 9196_u32))
            || (c == 9200_u32)
            || (c == 9203_u32)
            || ((c >= 9725_u32) && (c <= 9726_u32))
            || ((c >= 9748_u32) && (c <= 9749_u32))
            || ((c >= 9800_u32) && (c <= 9811_u32))
            || (c == 9855_u32)
            || (c == 9875_u32)
            || (c == 9889_u32)
            || ((c >= 9898_u32) && (c <= 9899_u32))
            || ((c >= 9917_u32) && (c <= 9918_u32))
            || ((c >= 9924_u32) && (c <= 9925_u32))
            || (c == 9934_u32)
            || (c == 9940_u32)
            || (c == 9962_u32)
            || ((c >= 9970_u32) && (c <= 9971_u32))
            || (c == 9973_u32)
            || (c == 9978_u32)
            || (c == 9981_u32)
            || (c == 9989_u32)
            || ((c >= 9994_u32) && (c <= 9995_u32))
            || (c == 10024_u32)
            || (c == 10060_u32)
            || (c == 10062_u32)
            || ((c >= 10067_u32) && (c <= 10069_u32))
            || (c == 10071_u32)
            || ((c >= 10133_u32) && (c <= 10135_u32))
            || (c == 10160_u32)
            || (c == 10175_u32)
            || ((c >= 11035_u32) && (c <= 11036_u32))
            || (c == 11088_u32)
            || (c == 11093_u32)
            || ((c >= 11904_u32) && (c <= 12350_u32))
            || ((c >= 12353_u32) && (c <= 19903_u32))
            || ((c >= 19968_u32) && (c <= 42191_u32))
            || ((c >= 43360_u32) && (c <= 43391_u32))
            || ((c >= 44032_u32) && (c <= 55203_u32))
            || ((c >= 63744_u32) && (c <= 64255_u32))
            || ((c >= 65040_u32) && (c <= 65049_u32))
            || ((c >= 65072_u32) && (c <= 65135_u32))
            || ((c >= 65280_u32) && (c <= 65376_u32))
            || ((c >= 65504_u32) && (c <= 65510_u32))
            || ((c >= 94176_u32) && (c <= 101631_u32))
            || ((c >= 110576_u32) && (c <= 111359_u32))
            || (c == 126980_u32)
            || (c == 127183_u32)
            || (c == 127374_u32)
            || ((c >= 127377_u32) && (c <= 127386_u32))
            || ((c >= 127488_u32) && (c <= 127776_u32))
            || ((c >= 127789_u32) && (c <= 127797_u32))
            || ((c >= 127799_u32) && (c <= 127868_u32))
            || ((c >= 127870_u32) && (c <= 127891_u32))
            || ((c >= 127904_u32) && (c <= 127946_u32))
            || ((c >= 127951_u32) && (c <= 127955_u32))
            || ((c >= 127968_u32) && (c <= 127984_u32))
            || (c == 127988_u32)
            || ((c >= 127992_u32) && (c <= 128062_u32))
            || (c == 128064_u32)
            || ((c >= 128066_u32) && (c <= 128252_u32))
            || ((c >= 128255_u32) && (c <= 128317_u32))
            || ((c >= 128331_u32) && (c <= 128334_u32))
            || ((c >= 128336_u32) && (c <= 128359_u32))
            || (c == 128378_u32)
            || ((c >= 128405_u32) && (c <= 128406_u32))
            || (c == 128420_u32)
            || ((c >= 128507_u32) && (c <= 128591_u32))
            || ((c >= 128640_u32) && (c <= 128709_u32))
            || (c == 128716_u32)
            || ((c >= 128720_u32) && (c <= 128722_u32))
            || ((c >= 128725_u32) && (c <= 128727_u32))
            || ((c >= 128732_u32) && (c <= 128735_u32))
            || ((c >= 128747_u32) && (c <= 128748_u32))
            || ((c >= 128756_u32) && (c <= 128764_u32))
            || ((c >= 128992_u32) && (c <= 129003_u32))
            || (c == 129008_u32)
            || ((c >= 129292_u32) && (c <= 129338_u32))
            || ((c >= 129340_u32) && (c <= 129349_u32))
            || ((c >= 129351_u32) && (c <= 129535_u32))
            || ((c >= 129648_u32) && (c <= 129791_u32))
            || ((c >= 131072_u32) && (c <= 196605_u32))
            || ((c >= 196608_u32) && (c <= 262141_u32)));
}
pub fn __extends_grapheme_69(mut c: u32) -> bool {
    return (c >= 768_u32)
        && ((c <= 879_u32)
            || ((c >= 1155_u32) && (c <= 1161_u32))
            || ((c >= 1425_u32) && (c <= 1469_u32))
            || (c == 1471_u32)
            || (c == 1473_u32)
            || (c == 1474_u32)
            || (c == 1476_u32)
            || (c == 1477_u32)
            || (c == 1479_u32)
            || ((c >= 1552_u32) && (c <= 1562_u32))
            || ((c >= 1611_u32) && (c <= 1631_u32))
            || (c == 1648_u32)
            || ((c >= 1750_u32) && (c <= 1756_u32))
            || ((c >= 1759_u32) && (c <= 1764_u32))
            || ((c >= 2304_u32) && (c <= 2307_u32))
            || ((c >= 2362_u32) && (c <= 2364_u32))
            || ((c >= 2366_u32) && (c <= 2383_u32))
            || (c == 3633_u32)
            || ((c >= 3636_u32) && (c <= 3642_u32))
            || ((c >= 3655_u32) && (c <= 3662_u32))
            || ((c >= 4448_u32) && (c <= 4607_u32))
            || ((c >= 6832_u32) && (c <= 6862_u32))
            || ((c >= 7616_u32) && (c <= 7679_u32))
            || (c == 8204_u32)
            || (c == 8205_u32)
            || ((c >= 8400_u32) && (c <= 8432_u32))
            || ((c >= 12330_u32) && (c <= 12335_u32))
            || (c == 12441_u32)
            || (c == 12442_u32)
            || ((c >= 65024_u32) && (c <= 65039_u32))
            || ((c >= 65056_u32) && (c <= 65071_u32))
            || ((c >= 127995_u32) && (c <= 127999_u32))
            || ((c >= 917536_u32) && (c <= 917631_u32))
            || ((c >= 917760_u32) && (c <= 917999_u32)));
}
pub fn __truncate_70(
    text: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    mut limit: usize,
) -> usize {
    let text = text.as_pointer();
    let mut width: usize = 0_usize;
    let mut i: usize = 0_usize;
    let mut joined: bool = false;
    let mut flag: bool = false;
    'loop_: while ({ i } < {
        ({
            std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                (text).clone(),
            ))
        })
    }) {
        let mut c: std___format___code_point = ({ __decode_64(text.read(), i) });
        let mut region: bool = (c.value >= 127462_u32) && (c.value <= 127487_u32);
        if (i == 0_usize)
            || (!(({ __extends_grapheme_69(c.value) }) || (joined) || ((region) && (flag))))
        {
            let mut added: usize = (if ({ __is_wide_68(c.value) }) { 2 } else { 1 } as usize);
            if (added > (limit).wrapping_sub(width)) {
                let __rhs = ({
                    std_basic_string_view_char__std_char_traits_char__::substr(
                        LvalueRef::bind((text).clone()),
                        0_usize,
                        i,
                    )
                });
                text.write(__rhs);
                break;
            }
            width = { (width).wrapping_add(added) };
            flag = region;
        } else {
            flag = false;
        }
        joined = (c.value == 8205_u32);
        i = { (i).wrapping_add((c.size as usize)) };
    }
    return width;
}
pub fn __truncate_71(
    text: LvalueRef<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>,
    mut limit: usize,
) -> usize {
    let text = text.as_pointer();
    let mut width: usize = 0_usize;
    let mut i: usize = 0_usize;
    let mut joined: bool = false;
    let mut flag: bool = false;
    'loop_: while ({ i } < {
        ({
            std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size(LvalueRef::bind(
                (text).clone(),
            ))
        })
    }) {
        let mut c: std___format___code_point = ({ __decode_65(text.read(), i) });
        let mut region: bool = (c.value >= 127462_u32) && (c.value <= 127487_u32);
        if (i == 0_usize)
            || (!(({ __extends_grapheme_69(c.value) }) || (joined) || ((region) && (flag))))
        {
            let mut added: usize = (if ({ __is_wide_68(c.value) }) { 2 } else { 1 } as usize);
            if (added > (limit).wrapping_sub(width)) {
                let __rhs = ({
                    std_basic_string_view_wchar_t__std_char_traits_wchar_t__::substr(
                        LvalueRef::bind((text).clone()),
                        0_usize,
                        i,
                    )
                });
                text.write(__rhs);
                break;
            }
            width = { (width).wrapping_add(added) };
            flag = region;
        } else {
            flag = false;
        }
        joined = (c.value == 8205_u32);
        i = { (i).wrapping_add((c.size as usize)) };
    }
    return width;
}
pub fn __pad_72(out: LvalueRef<Vec<i8>>, mut n: usize, mut fill: u32) {
    let out = out.as_pointer();
    'loop_: while (n != 0_usize) {
        'for_body: {
            ({ __append_66(LvalueRef::bind((out).clone()), fill) });
        }
        n.prefix_dec();
    }
}
pub fn __pad_73(
    out: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    mut n: usize,
    mut fill: u32,
) {
    let out = out.as_pointer();
    'loop_: while (n != 0_usize) {
        'for_body: {
            ({ __append_67(LvalueRef::bind((out).clone()), fill) });
        }
        n.prefix_dec();
    }
}
pub fn __int_from_arg_74(
    arg: LvalueRef<Const<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >>,
) -> usize {
    let arg = arg.const_cast();
    return {
        temporary!(__tmp_27: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_27 = Rc::new(RefCell::new(lambda! ( Generic , { } , | mut value : bool , | -> usize { ;
;
{ { } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i8 , | -> usize { ;
;
{ { } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i32 , | -> usize { ;
;
{ { if ( value >= 0 ) { return ( value as usize ) ;
} } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u32 , | -> usize { ;
;
{ { if ( value >= 0_u32 ) { return ( value as usize ) ;
} } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i64 , | -> usize { ;
;
{ { if ( value >= 0_i64 ) { return ( value as usize ) ;
} } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u64 , | -> usize { ;
;
{ { if ( value >= 0_u64 ) { return ( value as usize ) ;
} } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i128 , | -> usize { ;
;
{ { } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u128 , | -> usize { ;
;
{ { } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f32 , | -> usize { ;
;
{ { } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f64 , | -> usize { ;
;
{ { } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f64 , | -> usize { ;
;
{ { } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : Ptr< i8 > , | -> usize { ;
;
{ { } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_basic_string_view_char__std_char_traits_char__ , | -> usize { ;
;
{ { } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : AnyPtr , | -> usize { ;
;
{ { } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle , | -> usize { ;
;
{ { } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_monostate , | -> usize { ;
;
{ ( { __invalid_arg_id_54 ( ) } ) ;
} ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } ) )));
            std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_M_visit_4_class__lambda_at_format_1267_23_ ( LvalueRef::bind((arg ).clone()) , RvalueRef ::bind ( __tmp_27.as_pointer() ) , )
        })
    };
}
pub fn __int_from_arg_75(
    arg: LvalueRef<Const<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ >>,
) -> usize {
    let arg = arg.const_cast();
    return {
        temporary!(__tmp_28: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_28 = Rc::new(RefCell::new(lambda! ( Generic , { } , | mut value : bool , | -> usize { ;
;
{ { } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i32 , | -> usize { ;
;
{ { } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i32 , | -> usize { ;
;
{ { if ( value >= 0 ) { return ( value as usize ) ;
} } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u32 , | -> usize { ;
;
{ { if ( value >= 0_u32 ) { return ( value as usize ) ;
} } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i64 , | -> usize { ;
;
{ { if ( value >= 0_i64 ) { return ( value as usize ) ;
} } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u64 , | -> usize { ;
;
{ { if ( value >= 0_u64 ) { return ( value as usize ) ;
} } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i128 , | -> usize { ;
;
{ { } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u128 , | -> usize { ;
;
{ { } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f32 , | -> usize { ;
;
{ { } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f64 , | -> usize { ;
;
{ { } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f64 , | -> usize { ;
;
{ { } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : Ptr< i32 > , | -> usize { ;
;
{ { } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_basic_string_view_wchar_t__std_char_traits_wchar_t__ , | -> usize { ;
;
{ { } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : AnyPtr , | -> usize { ;
;
{ { } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t____wchar_t___handle , | -> usize { ;
;
{ { } } ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_monostate , | -> usize { ;
;
{ ( { __invalid_arg_id_54 ( ) } ) ;
} ( { __throw_format_error_47 ( Ptr::<i8 >::from_string_literal(b"format error: argument used for width or precision must be a non-negative integer" ) , ) } ) ;
panic!("ub: non-void function does not return a value") } ) )));
            std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_M_visit_4_class__lambda_at_format_1267_23_ ( LvalueRef::bind((arg ).clone()) , RvalueRef ::bind ( __tmp_28.as_pointer() ) , )
        })
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___format___spec {
    #[offset(0)]
    pub fill: u32,
    #[offset(4)]
    pub align: i8,
    #[offset(5)]
    pub sign: i8,
    #[offset(6)]
    pub alternate: bool,
    #[offset(7)]
    pub zero: bool,
    #[offset(8)]
    pub localized: bool,
    #[offset(9)]
    pub width_is_arg: bool,
    #[offset(10)]
    pub has_width: bool,
    #[offset(11)]
    pub precision_is_arg: bool,
    #[offset(12)]
    pub has_precision: bool,
    #[offset(16)]
    pub width: usize,
    #[offset(24)]
    pub precision: usize,
    #[offset(32)]
    pub type_: i8,
}
impl std___format___spec {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn _M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_(
        this: LvalueRef<Const<Self>>,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> usize {
        let this = this.const_cast();
        let context = context.as_pointer();
        return {
            temporary!(__tmp_29: Value<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            if field!(this, width_is_arg).read() {
                ({
                    temporary!(
                        __tmp_29 = Rc::new(RefCell::new(
                            ({
                                std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::arg ( LvalueRef::bind((context ).clone()) , field!(this , width).read() , )
                            })
                        ))
                    );
                    __int_from_arg_74(LvalueRef::bind(__tmp_29.as_pointer()))
                })
            } else {
                field!(this, width).read()
            }
        };
    }
    pub fn _M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_wchar_t_____wchar_t_(
        this: LvalueRef<Const<Self>>,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >,
    ) -> usize {
        let this = this.const_cast();
        let context = context.as_pointer();
        return {
            temporary!(__tmp_30: Value<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            if field!(this, width_is_arg).read() {
                ({
                    temporary!(
                        __tmp_30 = Rc::new(RefCell::new(
                            ({
                                std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::arg ( LvalueRef::bind((context ).clone()) , field!(this , width).read() , )
                            })
                        ))
                    );
                    __int_from_arg_75(LvalueRef::bind(__tmp_30.as_pointer()))
                })
            } else {
                field!(this, width).read()
            }
        };
    }
    pub fn _M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_(
        this: LvalueRef<Const<Self>>,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> usize {
        let this = this.const_cast();
        let context = context.as_pointer();
        return {
            temporary!(__tmp_31: Value<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            if field!(this, precision_is_arg).read() {
                ({
                    temporary!(
                        __tmp_31 = Rc::new(RefCell::new(
                            ({
                                std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::arg ( LvalueRef::bind((context ).clone()) , field!(this , precision).read() , )
                            })
                        ))
                    );
                    __int_from_arg_74(LvalueRef::bind(__tmp_31.as_pointer()))
                })
            } else {
                field!(this, precision).read()
            }
        };
    }
    pub fn _M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_wchar_t_____wchar_t_(
        this: LvalueRef<Const<Self>>,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >,
    ) -> usize {
        let this = this.const_cast();
        let context = context.as_pointer();
        return {
            temporary!(__tmp_32: Value<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            if field!(this, precision_is_arg).read() {
                ({
                    temporary!(
                        __tmp_32 = Rc::new(RefCell::new(
                            ({
                                std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::arg ( LvalueRef::bind((context ).clone()) , field!(this , precision).read() , )
                            })
                        ))
                    );
                    __int_from_arg_75(LvalueRef::bind(__tmp_32.as_pointer()))
                })
            } else {
                field!(this, precision).read()
            }
        };
    }
}
impl Default for std___format___spec {
    fn default() -> Self {
        {
            std___format___spec {
                fill: ((' ' as i8) as u32),
                align: 0_i8,
                sign: 0_i8,
                alternate: false,
                zero: false,
                localized: false,
                width_is_arg: false,
                has_width: false,
                precision_is_arg: false,
                has_precision: false,
                width: 0_usize,
                precision: 0_usize,
                type_: 0_i8,
            }
        }
    }
}
pub fn __is_digit_76(mut c: i8) -> bool {
    return ((c as i32) >= (('0' as i8) as i32)) && ((c as i32) <= (('9' as i8) as i32));
}
pub fn __is_digit_77(mut c: i32) -> bool {
    return (c >= (('0' as i8) as i32)) && (c <= (('9' as i8) as i32));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(64)]
pub struct std___format___spec_parser_char_ {
    #[offset(0)]
    #[byte_size(8)]
    pub context: Ptr<std_basic_format_parse_context_char_>,
    #[offset(8)]
    #[byte_size(8)]
    pub first: Ptr<i8>,
    #[offset(16)]
    #[byte_size(8)]
    pub last: Ptr<i8>,
    #[offset(24)]
    #[byte_size(40)]
    pub spec: std___format___spec,
}
impl std___format___spec_parser_char_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) {
        let context = context.as_pointer();
        field!(this, context).write((context).clone());
        field!(this, first).write(
            ({ std_basic_format_parse_context_char_::begin(LvalueRef::bind((context).clone())) }),
        );
        field!(this, last).write(
            ({ std_basic_format_parse_context_char_::end(LvalueRef::bind((context).clone())) }),
        );
        field!(this, spec).write(<std___format___spec>::default());
    }
    pub fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ field!(this, first).cloned() } == { field!(this, last).cloned() })
            || (((field!(this, first).cloned().read()) as i32) == (('}' as i8) as i32));
    }
    pub fn to_align(mut c: i8) -> i8 {
        return if ((c as i32) == (('<' as i8) as i32))
            || ((c as i32) == (('>' as i8) as i32))
            || ((c as i32) == (('^' as i8) as i32))
        {
            (c as i8)
        } else {
            ('\0' as i8)
        };
    }
    pub fn fill_and_align(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if ({ std___format___spec_parser_char_::done(LvalueRef::bind(this.clone())) })
            || (((field!(this, first).cloned().read()) as i32) == (('{' as i8) as i32))
        {
            return;
        }
        object!(
            text,
            std_basic_string_view_char__std_char_traits_char__::constructor_5_1(
                field!(this, first).cloned(),
                field!(this, last).cloned()
            )
        );
        let mut c: std___format___code_point =
            ({ __decode_64({ (*text.borrow()).clone() }, 0_usize) });
        let mut size: usize = (c.size as usize);
        if (size
            < ({
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    text.as_pointer(),
                ))
            }))
            && (({
                std___format___spec_parser_char_::to_align(
                    (({
                        std_basic_string_view_char__std_char_traits_char__::operator_index(
                            LvalueRef::bind(text.as_pointer()),
                            size,
                        )
                    })
                    .const_cast()
                    .read()),
                )
            }) != 0)
        {
            field!(field!(this, spec), fill).write(c.value);
            let __rhs = ({
                std___format___spec_parser_char_::to_align(
                    (({
                        std_basic_string_view_char__std_char_traits_char__::operator_index(
                            LvalueRef::bind(text.as_pointer()),
                            size,
                        )
                    })
                    .const_cast()
                    .read()),
                )
            });
            field!(field!(this, spec), align).write(__rhs);
            {
                let _ptr = field!(this, first);
                _ptr.write(_ptr.read() + (size).wrapping_add(1_usize))
            };
        } else if (({
            std___format___spec_parser_char_::to_align((field!(this, first).cloned().read()))
        }) != 0)
        {
            let __rhs = ({
                std___format___spec_parser_char_::to_align((field!(this, first).cloned().read()))
            });
            field!(field!(this, spec), align).write(__rhs);
            field!(this, first).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
    }
    pub fn sign(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if (!({ std___format___spec_parser_char_::done(LvalueRef::bind(this.clone())) }))
            && ((((field!(this, first).cloned().read()) as i32) == (('+' as i8) as i32))
                || (((field!(this, first).cloned().read()) as i32) == (('-' as i8) as i32))
                || (((field!(this, first).cloned().read()) as i32) == ((' ' as i8) as i32)))
        {
            field!(field!(this, spec), sign).write(((field!(this, first).cloned().read()) as i8));
            field!(this, first).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
    }
    pub fn flag(this: LvalueRef<Self>, mut c: i8) -> bool {
        let this = this.as_pointer();
        if ({ std___format___spec_parser_char_::done(LvalueRef::bind(this.clone())) })
            || ({ ((field!(this, first).cloned().read()) as i32) } != { (c as i32) })
        {
            return false;
        }
        field!(this, first).with_mut(|__v| {
            __v.prefix_inc();
        });
        return true;
    }
    pub fn integer(this: LvalueRef<Self>) -> usize {
        let this = this.as_pointer();
        let mut value: usize = 0_usize;
        'loop_: while ({ field!(this, first).cloned() } != { field!(this, last).cloned() })
            && ({ __is_digit_76((field!(this, first).cloned().read())) })
        {
            'for_body: {
                value = ((value).wrapping_mul(10_usize)).wrapping_add(
                    ((((field!(this, first).cloned().read()) as i32) - (('0' as i8) as i32))
                        as usize),
                );
                if (value > 65535_usize) {
                    ({
                        __throw_format_error_47(Ptr::<i8>::from_string_literal(
                            b"format error: invalid width or precision in format-spec",
                        ))
                    });
                }
            }
            field!(this, first).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
        return value;
    }
    pub fn width_or_precision(
        this: LvalueRef<Self>,
        value: LvalueRef<usize>,
        is_arg: LvalueRef<bool>,
    ) -> bool {
        let this = this.as_pointer();
        let value = value.as_pointer();
        let is_arg = is_arg.as_pointer();
        if ({ field!(this, first).cloned() } == { field!(this, last).cloned() }) {
            return false;
        }
        if ({ __is_digit_76((field!(this, first).cloned().read())) }) {
            let __rhs =
                ({ std___format___spec_parser_char_::integer(LvalueRef::bind(this.clone())) });
            value.write(__rhs);
            return true;
        }
        if (((field!(this, first).cloned().read()) as i32) != (('{' as i8) as i32)) {
            return false;
        }
        is_arg.write(true);
        field!(this, first).with_mut(|__v| {
            __v.prefix_inc();
        });
        if ({ field!(this, first).cloned() } == { field!(this, last).cloned() }) {
            ({ __unmatched_left_brace_62() });
        }
        if (((field!(this, first).cloned().read()) as i32) == (('}' as i8) as i32)) {
            let __rhs = ({
                std_basic_format_parse_context_char_::next_arg_id(LvalueRef::bind(
                    (field!(this, context).cloned()).clone(),
                ))
            });
            value.write(__rhs);
        } else {
            let __rhs =
                ({ std___format___spec_parser_char_::arg_id(LvalueRef::bind(this.clone())) });
            value.write(__rhs);
            if ({ field!(this, first).cloned() } == { field!(this, last).cloned() })
                || (((field!(this, first).cloned().read()) as i32) != (('}' as i8) as i32))
            {
                ({ __invalid_arg_id_54() });
            }
        }
        field!(this, first).with_mut(|__v| {
            __v.prefix_inc();
        });
        return true;
    }
    pub fn arg_id(this: LvalueRef<Self>) -> usize {
        let this = this.as_pointer();
        let mut id: usize = 0_usize;
        if ({ field!(this, first).cloned() } == { field!(this, last).cloned() })
            || (!({ __is_digit_76((field!(this, first).cloned().read())) }))
        {
            ({ __invalid_arg_id_54() });
        }
        if (((field!(this, first).cloned().read()) as i32) == (('0' as i8) as i32)) {
            field!(this, first).with_mut(|__v| {
                __v.prefix_inc();
            });
        } else {
            'loop_: while ({ field!(this, first).cloned() } != { field!(this, last).cloned() })
                && ({ __is_digit_76((field!(this, first).cloned().read())) })
            {
                'for_body: {
                    id = ((id).wrapping_mul(10_usize)).wrapping_add(
                        ((((field!(this, first).cloned().read()) as i32) - (('0' as i8) as i32))
                            as usize),
                    );
                    if (id > 65535_usize) {
                        ({ __invalid_arg_id_54() });
                    }
                }
                field!(this, first).with_mut(|__v| {
                    __v.prefix_inc();
                });
            }
        }
        ({
            std_basic_format_parse_context_char_::check_arg_id(
                LvalueRef::bind((field!(this, context).cloned()).clone()),
                id,
            )
        });
        return id;
    }
    pub fn width(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if ({ std___format___spec_parser_char_::done(LvalueRef::bind(this.clone())) }) {
            return;
        }
        if (((field!(this, first).cloned().read()) as i32) == (('0' as i8) as i32)) {
            ({
                __throw_format_error_47(Ptr::<i8>::from_string_literal(
                    b"format error: width must be non-zero in format string",
                ))
            });
        }
        let __rhs = ({
            std___format___spec_parser_char_::width_or_precision(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(field_ptr!(field_ptr!(this, spec), width)),
                LvalueRef::bind(field_ptr!(field_ptr!(this, spec), width_is_arg)),
            )
        });
        field!(field!(this, spec), has_width).write(__rhs);
    }
    pub fn precision(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !({ std___format___spec_parser_char_::flag(LvalueRef::bind(this.clone()), ('.' as i8)) })
        {
            return;
        }
        if !({
            std___format___spec_parser_char_::width_or_precision(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(field_ptr!(field_ptr!(this, spec), precision)),
                LvalueRef::bind(field_ptr!(field_ptr!(this, spec), precision_is_arg)),
            )
        }) {
            ({
                __throw_format_error_47(Ptr::<i8>::from_string_literal(
                    b"format error: missing precision after \'.\' in format string",
                ))
            });
        }
        field!(field!(this, spec), has_precision).write(true);
    }
    pub fn type_(this: LvalueRef<Self>, mut types: Ptr<i8>) {
        let this = this.as_pointer();
        if ({ std___format___spec_parser_char_::done(LvalueRef::bind(this.clone())) }) {
            return;
        }
        'loop_: while (((types.read()) as i32) != (('\0' as i8) as i32)) {
            'for_body: {
                if ({ ((field!(this, first).cloned().read()) as i32) } == {
                    ((types.read()) as i32)
                }) {
                    field!(field!(this, spec), type_).write((types.read()));
                    field!(this, first).with_mut(|__v| {
                        __v.prefix_inc();
                    });
                    break 'loop_;
                }
            }
            types.prefix_inc();
        }
        if !({ std___format___spec_parser_char_::done(LvalueRef::bind(this.clone())) }) {
            ({ __invalid_spec_63() });
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(64)]
pub struct std___format___spec_parser_wchar_t_ {
    #[offset(0)]
    #[byte_size(8)]
    pub context: Ptr<std_basic_format_parse_context_wchar_t_>,
    #[offset(8)]
    #[byte_size(8)]
    pub first: Ptr<i32>,
    #[offset(16)]
    #[byte_size(8)]
    pub last: Ptr<i32>,
    #[offset(24)]
    #[byte_size(40)]
    pub spec: std___format___spec,
}
impl std___format___spec_parser_wchar_t_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        context: LvalueRef<std_basic_format_parse_context_wchar_t_>,
    ) {
        let context = context.as_pointer();
        field!(this, context).write((context).clone());
        field!(this, first).write(
            ({
                std_basic_format_parse_context_wchar_t_::begin(LvalueRef::bind((context).clone()))
            }),
        );
        field!(this, last).write(
            ({ std_basic_format_parse_context_wchar_t_::end(LvalueRef::bind((context).clone())) }),
        );
        field!(this, spec).write(<std___format___spec>::default());
    }
    pub fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ field!(this, first).cloned() } == { field!(this, last).cloned() })
            || ((field!(this, first).cloned().read()) == (('}' as i8) as i32));
    }
    pub fn to_align(mut c: i32) -> i8 {
        return if (c == (('<' as i8) as i32))
            || (c == (('>' as i8) as i32))
            || (c == (('^' as i8) as i32))
        {
            (c as i8)
        } else {
            ('\0' as i8)
        };
    }
    pub fn fill_and_align(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if ({ std___format___spec_parser_wchar_t_::done(LvalueRef::bind(this.clone())) })
            || ((field!(this, first).cloned().read()) == (('{' as i8) as i32))
        {
            return;
        }
        object!(
            text,
            std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_5_1(
                field!(this, first).cloned(),
                field!(this, last).cloned()
            )
        );
        let mut c: std___format___code_point =
            ({ __decode_65({ (*text.borrow()).clone() }, 0_usize) });
        let mut size: usize = (c.size as usize);
        if (size
            < ({
                std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size(LvalueRef::bind(
                    text.as_pointer(),
                ))
            }))
            && (({
                std___format___spec_parser_wchar_t_::to_align(
                    (({
                        std_basic_string_view_wchar_t__std_char_traits_wchar_t__::operator_index(
                            LvalueRef::bind(text.as_pointer()),
                            size,
                        )
                    })
                    .const_cast()
                    .read()),
                )
            }) != 0)
        {
            field!(field!(this, spec), fill).write(c.value);
            let __rhs = ({
                std___format___spec_parser_wchar_t_::to_align(
                    (({
                        std_basic_string_view_wchar_t__std_char_traits_wchar_t__::operator_index(
                            LvalueRef::bind(text.as_pointer()),
                            size,
                        )
                    })
                    .const_cast()
                    .read()),
                )
            });
            field!(field!(this, spec), align).write(__rhs);
            {
                let _ptr = field!(this, first);
                _ptr.write(_ptr.read() + (size).wrapping_add(1_usize))
            };
        } else if (({
            std___format___spec_parser_wchar_t_::to_align((field!(this, first).cloned().read()))
        }) != 0)
        {
            let __rhs = ({
                std___format___spec_parser_wchar_t_::to_align((field!(this, first).cloned().read()))
            });
            field!(field!(this, spec), align).write(__rhs);
            field!(this, first).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
    }
    pub fn sign(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if (!({ std___format___spec_parser_wchar_t_::done(LvalueRef::bind(this.clone())) }))
            && (((field!(this, first).cloned().read()) == (('+' as i8) as i32))
                || ((field!(this, first).cloned().read()) == (('-' as i8) as i32))
                || ((field!(this, first).cloned().read()) == ((' ' as i8) as i32)))
        {
            field!(field!(this, spec), sign).write(((field!(this, first).cloned().read()) as i8));
            field!(this, first).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
    }
    pub fn flag(this: LvalueRef<Self>, mut c: i8) -> bool {
        let this = this.as_pointer();
        if ({ std___format___spec_parser_wchar_t_::done(LvalueRef::bind(this.clone())) })
            || ({ (field!(this, first).cloned().read()) } != { (c as i32) })
        {
            return false;
        }
        field!(this, first).with_mut(|__v| {
            __v.prefix_inc();
        });
        return true;
    }
    pub fn integer(this: LvalueRef<Self>) -> usize {
        let this = this.as_pointer();
        let mut value: usize = 0_usize;
        'loop_: while ({ field!(this, first).cloned() } != { field!(this, last).cloned() })
            && ({ __is_digit_77((field!(this, first).cloned().read())) })
        {
            'for_body: {
                value = ((value).wrapping_mul(10_usize)).wrapping_add(
                    (((field!(this, first).cloned().read()) - (('0' as i8) as i32)) as usize),
                );
                if (value > 65535_usize) {
                    ({
                        __throw_format_error_47(Ptr::<i8>::from_string_literal(
                            b"format error: invalid width or precision in format-spec",
                        ))
                    });
                }
            }
            field!(this, first).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
        return value;
    }
    pub fn width_or_precision(
        this: LvalueRef<Self>,
        value: LvalueRef<usize>,
        is_arg: LvalueRef<bool>,
    ) -> bool {
        let this = this.as_pointer();
        let value = value.as_pointer();
        let is_arg = is_arg.as_pointer();
        if ({ field!(this, first).cloned() } == { field!(this, last).cloned() }) {
            return false;
        }
        if ({ __is_digit_77((field!(this, first).cloned().read())) }) {
            let __rhs =
                ({ std___format___spec_parser_wchar_t_::integer(LvalueRef::bind(this.clone())) });
            value.write(__rhs);
            return true;
        }
        if ((field!(this, first).cloned().read()) != (('{' as i8) as i32)) {
            return false;
        }
        is_arg.write(true);
        field!(this, first).with_mut(|__v| {
            __v.prefix_inc();
        });
        if ({ field!(this, first).cloned() } == { field!(this, last).cloned() }) {
            ({ __unmatched_left_brace_62() });
        }
        if ((field!(this, first).cloned().read()) == (('}' as i8) as i32)) {
            let __rhs = ({
                std_basic_format_parse_context_wchar_t_::next_arg_id(LvalueRef::bind(
                    (field!(this, context).cloned()).clone(),
                ))
            });
            value.write(__rhs);
        } else {
            let __rhs =
                ({ std___format___spec_parser_wchar_t_::arg_id(LvalueRef::bind(this.clone())) });
            value.write(__rhs);
            if ({ field!(this, first).cloned() } == { field!(this, last).cloned() })
                || ((field!(this, first).cloned().read()) != (('}' as i8) as i32))
            {
                ({ __invalid_arg_id_54() });
            }
        }
        field!(this, first).with_mut(|__v| {
            __v.prefix_inc();
        });
        return true;
    }
    pub fn arg_id(this: LvalueRef<Self>) -> usize {
        let this = this.as_pointer();
        let mut id: usize = 0_usize;
        if ({ field!(this, first).cloned() } == { field!(this, last).cloned() })
            || (!({ __is_digit_77((field!(this, first).cloned().read())) }))
        {
            ({ __invalid_arg_id_54() });
        }
        if ((field!(this, first).cloned().read()) == (('0' as i8) as i32)) {
            field!(this, first).with_mut(|__v| {
                __v.prefix_inc();
            });
        } else {
            'loop_: while ({ field!(this, first).cloned() } != { field!(this, last).cloned() })
                && ({ __is_digit_77((field!(this, first).cloned().read())) })
            {
                'for_body: {
                    id = ((id).wrapping_mul(10_usize)).wrapping_add(
                        (((field!(this, first).cloned().read()) - (('0' as i8) as i32)) as usize),
                    );
                    if (id > 65535_usize) {
                        ({ __invalid_arg_id_54() });
                    }
                }
                field!(this, first).with_mut(|__v| {
                    __v.prefix_inc();
                });
            }
        }
        ({
            std_basic_format_parse_context_wchar_t_::check_arg_id(
                LvalueRef::bind((field!(this, context).cloned()).clone()),
                id,
            )
        });
        return id;
    }
    pub fn width(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if ({ std___format___spec_parser_wchar_t_::done(LvalueRef::bind(this.clone())) }) {
            return;
        }
        if ((field!(this, first).cloned().read()) == (('0' as i8) as i32)) {
            ({
                __throw_format_error_47(Ptr::<i8>::from_string_literal(
                    b"format error: width must be non-zero in format string",
                ))
            });
        }
        let __rhs = ({
            std___format___spec_parser_wchar_t_::width_or_precision(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(field_ptr!(field_ptr!(this, spec), width)),
                LvalueRef::bind(field_ptr!(field_ptr!(this, spec), width_is_arg)),
            )
        });
        field!(field!(this, spec), has_width).write(__rhs);
    }
    pub fn precision(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !({
            std___format___spec_parser_wchar_t_::flag(LvalueRef::bind(this.clone()), ('.' as i8))
        }) {
            return;
        }
        if !({
            std___format___spec_parser_wchar_t_::width_or_precision(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(field_ptr!(field_ptr!(this, spec), precision)),
                LvalueRef::bind(field_ptr!(field_ptr!(this, spec), precision_is_arg)),
            )
        }) {
            ({
                __throw_format_error_47(Ptr::<i8>::from_string_literal(
                    b"format error: missing precision after \'.\' in format string",
                ))
            });
        }
        field!(field!(this, spec), has_precision).write(true);
    }
    pub fn type_(this: LvalueRef<Self>, mut types: Ptr<i8>) {
        let this = this.as_pointer();
        if ({ std___format___spec_parser_wchar_t_::done(LvalueRef::bind(this.clone())) }) {
            return;
        }
        'loop_: while (((types.read()) as i32) != (('\0' as i8) as i32)) {
            'for_body: {
                if ({ (field!(this, first).cloned().read()) } == { ((types.read()) as i32) }) {
                    field!(field!(this, spec), type_).write((types.read()));
                    field!(this, first).with_mut(|__v| {
                        __v.prefix_inc();
                    });
                    break 'loop_;
                }
            }
            types.prefix_inc();
        }
        if !({ std___format___spec_parser_wchar_t_::done(LvalueRef::bind(this.clone())) }) {
            ({ __invalid_spec_63() });
        }
    }
}
pub fn __write_padded_78(
    text: std_basic_string_view_char__std_char_traits_char__,
    mut text_width: usize,
    context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    spec: LvalueRef<Const<std___format___spec>>,
    mut align: i8,
    mut fill: u32,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let context = context.as_pointer();
    let spec = spec.const_cast();
    let text: Value<std_basic_string_view_char__std_char_traits_char__> =
        Rc::new(RefCell::new(text));
    let mut width: usize = ({
        std___format___spec::_M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind((spec ).clone()) , LvalueRef ::bind ( (context ).clone() ) , )
    });
    let out : Value<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(( { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::out ( LvalueRef::bind((context ).clone()) , ) } ) )) ;
    if (width <= text_width) {
        {
            let __begin0: Value<Ptr<i8>> = Rc::new(RefCell::new(
                ({
                    std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                        text.as_pointer(),
                    ))
                }),
            ));
            let __end0: Value<Ptr<i8>> = Rc::new(RefCell::new(
                ({
                    std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                        text.as_pointer(),
                    ))
                }),
            ));
            'loop_: for _ in Iterator::new(
                (__begin0.as_pointer()).bind_lvalue(),
                (__end0.as_pointer()).bind_lvalue_const(),
            ) {
                let c: Value<i8> = Rc::new(RefCell::new(((*__begin0.borrow()).read())));
                {
                    temporary!(__tmp_33: Value<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_2 ( LvalueRef::bind((( { std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_33 = Rc::new(RefCell::new(( { std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_post_inc_6 ( LvalueRef::bind(out .as_pointer() ) , 0 , ) } ) )))) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( c .as_pointer() ) , )
                };
            }
        }
        return (*out.borrow()).clone();
    }
    let mut padding: usize = (width).wrapping_sub(text_width);
    let mut before: usize = if ((align as i32) == (('>' as i8) as i32)) {
        padding
    } else {
        if ((align as i32) == (('^' as i8) as i32)) {
            (padding).wrapping_div(2_usize)
        } else {
            0_usize
        }
    };
    let padded: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_padded = DestroyGuard::new(&padded);
    ({ __pad_72(LvalueRef::bind(padded.as_pointer()), before, fill) });
    ({
        basic_string_append_79(
            LvalueRef::bind(padded.as_pointer()),
            LvalueRef::bind(text.as_pointer()),
        )
    });
    ({
        __pad_72(
            LvalueRef::bind(padded.as_pointer()),
            (padding).wrapping_sub(before),
            fill,
        )
    });
    {
        let __begin0: Value<RandomAccessIterator<i8>> =
            Rc::new(RefCell::new(RandomAccessIterator::Vec((padded.decay()))));
        let __end0: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
            RandomAccessIterator::Vec((padded.decay()).to_last()),
        ));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let c: Value<i8> = Rc::new(RefCell::new(
                ((Indirection::indirection((__begin0.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read()),
            ));
            {
                temporary!(__tmp_34: Value<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_2 ( LvalueRef::bind((( { std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_34 = Rc::new(RefCell::new(( { std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_post_inc_6 ( LvalueRef::bind(out .as_pointer() ) , 0 , ) } ) )))) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( c .as_pointer() ) , )
            };
        }
    }
    return (*out.borrow()).clone();
}pub fn __write_padded_80 ( text : std_basic_string_view_wchar_t__std_char_traits_wchar_t__ , mut text_width : usize , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, spec: LvalueRef<Const<std___format___spec >>, mut align : i8 , mut fill : u32 , ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
    let context = context.as_pointer();
    let spec = spec.const_cast();
    let text: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
        Rc::new(RefCell::new(text));
    let mut width: usize = ({
        std___format___spec::_M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_wchar_t_____wchar_t_ ( LvalueRef::bind((spec ).clone()) , LvalueRef ::bind ( (context ).clone() ) , )
    });
    let out : Value<std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > = Rc::new(RefCell::new(( { std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::out ( LvalueRef::bind((context ).clone()) , ) } ) )) ;
    if (width <= text_width) {
        {
            let __begin0: Value<Ptr<i32>> = Rc::new(RefCell::new(
                ({
                    std_basic_string_view_wchar_t__std_char_traits_wchar_t__::begin(
                        LvalueRef::bind(text.as_pointer()),
                    )
                }),
            ));
            let __end0: Value<Ptr<i32>> = Rc::new(RefCell::new(
                ({
                    std_basic_string_view_wchar_t__std_char_traits_wchar_t__::end(LvalueRef::bind(
                        text.as_pointer(),
                    ))
                }),
            ));
            'loop_: for _ in Iterator::new(
                (__begin0.as_pointer()).bind_lvalue(),
                (__end0.as_pointer()).bind_lvalue_const(),
            ) {
                let c: Value<i32> = Rc::new(RefCell::new(((*__begin0.borrow()).read())));
                {
                    temporary!(__tmp_35: Value<std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_assign_2 ( LvalueRef::bind((( { std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_35 = Rc::new(RefCell::new(( { std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_post_inc_6 ( LvalueRef::bind(out .as_pointer() ) , 0 , ) } ) )))) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( c .as_pointer() ) , )
                };
            }
        }
        return (*out.borrow()).clone();
    }
    let mut padding: usize = (width).wrapping_sub(text_width);
    let mut before: usize = if ((align as i32) == (('>' as i8) as i32)) {
        padding
    } else {
        if ((align as i32) == (('^' as i8) as i32)) {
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
    ({ __pad_73(LvalueRef::bind(padded.as_pointer()), before, fill) });
    ({
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_63_class_std_basic_string_view_wchar_t_ ( LvalueRef::bind(padded .as_pointer() ) , LvalueRef ::bind ( text .as_pointer() ) , )
    });
    ({
        __pad_73(
            LvalueRef::bind(padded.as_pointer()),
            (padding).wrapping_sub(before),
            fill,
        )
    });
    {
        let __begin0: Value<Ptr<i32>> = Rc::new(RefCell::new(
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(padded .as_pointer() ) , )
            }),
        ));
        let __end0: Value<Ptr<i32>> = Rc::new(RefCell::new(
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_26(
                    LvalueRef::bind(padded.as_pointer()),
                )
            }),
        ));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let c: Value<i32> = Rc::new(RefCell::new(((*__begin0.borrow()).read())));
            {
                temporary!(__tmp_36: Value<std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_assign_2 ( LvalueRef::bind((( { std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_36 = Rc::new(RefCell::new(( { std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_post_inc_6 ( LvalueRef::bind(out .as_pointer() ) , 0 , ) } ) )))) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( c .as_pointer() ) , )
            };
        }
    }
    return (*out.borrow()).clone();
}
pub fn __write_number_52(
    number: std_basic_string_view_char__std_char_traits_char__,
    mut prefix: usize,
    mut pads_with_zeros: bool,
    context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    spec: LvalueRef<Const<std___format___spec>>,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let context = context.as_pointer();
    let spec = spec.const_cast();
    let number: Value<std_basic_string_view_char__std_char_traits_char__> =
        Rc::new(RefCell::new(number));
    object!(text, (Vec<i8>), |text| {
        temporary!(__tmp_37: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_37 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            basic_string_construct_49(
                text.clone(),
                ({
                    std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                        number.as_pointer(),
                    ))
                }),
                ({
                    std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                        number.as_pointer(),
                    ))
                }),
                LvalueRef::bind(__tmp_37.as_pointer()),
            )
        })
    });
    if (!(field!(spec, align).read() != 0)) && (field!(spec, zero).read()) && (pads_with_zeros) {
        let mut width: usize = ({
            std___format___spec::_M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind((spec ).clone()) , LvalueRef ::bind ( (context ).clone() ) , )
        });
        if (width > ((*text.borrow()).len() - 1)) {
            ({
                throwing_basic_string_insert_81(
                    LvalueRef::bind(text.as_pointer()),
                    prefix,
                    { (width).wrapping_sub(((*text.borrow()).len() - 1)) },
                    (('0' as i8) as i8),
                )
            });
        }
    }
    return ({
        __write_padded_78(
            ({ basic_string_convert_50(LvalueRef::bind(text.as_pointer())) }),
            { ((*text.borrow()).len() - 1) },
            LvalueRef::bind((context).clone()),
            LvalueRef::bind((spec).clone()),
            if (field!(spec, align).read() != 0) {
                field!(spec, align).read()
            } else {
                ('>' as i8)
            },
            if (field!(spec, align).read() != 0) {
                field!(spec, fill).read()
            } else {
                (32 as u32)
            },
        )
    });
}pub fn __write_number_53 ( number : std_basic_string_view_char__std_char_traits_char__ , mut prefix : usize , mut pads_with_zeros : bool , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, spec: LvalueRef<Const<std___format___spec >>, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
    let context = context.as_pointer();
    let spec = spec.const_cast();
    let number: Value<std_basic_string_view_char__std_char_traits_char__> =
        Rc::new(RefCell::new(number));
    object!(
        text,
        (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__),
        |text| {
            temporary!(__tmp_38: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_12_1(text.clone(), ( { std_basic_string_view_char__std_char_traits_char__::begin ( LvalueRef::bind(number .as_pointer() ) , ) } ) , ( { std_basic_string_view_char__std_char_traits_char__::end ( LvalueRef::bind(number .as_pointer() ) , ) } ) , LvalueRef::bind(temporary!(__tmp_38 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        }
    );
    if (!(field!(spec, align).read() != 0)) && (field!(spec, zero).read()) && (pads_with_zeros) {
        let mut width: usize = ({
            std___format___spec::_M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_wchar_t_____wchar_t_ ( LvalueRef::bind((spec ).clone()) , LvalueRef ::bind ( (context ).clone() ) , )
        });
        if (width
            > ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
                    LvalueRef::bind(text.as_pointer()),
                )
            }))
        {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_86 ( LvalueRef::bind(text .as_pointer() ) , prefix , ( width ) . wrapping_sub ( ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind(text .as_pointer() ) , ) } ) ) , ( ( '0' as i8 ) as i32 ) , )
            });
        }
    }
    return ({
        __write_padded_80(
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind(text .as_pointer() ) , )
            }),
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
                    LvalueRef::bind(text.as_pointer()),
                )
            }),
            LvalueRef::bind((context).clone()),
            LvalueRef::bind((spec).clone()),
            if (field!(spec, align).read() != 0) {
                field!(spec, align).read()
            } else {
                ('>' as i8)
            },
            if (field!(spec, align).read() != 0) {
                field!(spec, fill).read()
            } else {
                (32 as u32)
            },
        )
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___format___string_formatter_char_ {
    #[offset(0)]
    #[byte_size(40)]
    _M_spec: std___format___spec,
}
impl std___format___string_formatter_char_ {
    pub fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> Ptr<i8> {
        let this = this.as_pointer();
        let context = context.as_pointer();
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind((context).clone()))
        );
        ({
            std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(parser.as_pointer()))
        });
        ({ std___format___spec_parser_char_::width(LvalueRef::bind(parser.as_pointer())) });
        ({ std___format___spec_parser_char_::precision(LvalueRef::bind(parser.as_pointer())) });
        ({
            std___format___spec_parser_char_::type_(
                LvalueRef::bind(parser.as_pointer()),
                Ptr::<i8>::from_string_literal(b"s"),
            )
        });
        field!(this, _M_spec).write({ (*parser.borrow()).spec });
        return { (*parser.borrow()).first.clone() };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn format_2_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        return ({
            std___format___string_formatter_char_::_M_format_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , text , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
    fn _M_format_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let text: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(text));
        let mut width: usize = 0_usize;
        if (field!(field!(this, _M_spec), has_width).read())
            || (field!(field!(this, _M_spec), has_precision).read())
        {
            width = ({
                __truncate_70(
                    LvalueRef::bind(text.as_pointer()),
                    if field!(field!(this, _M_spec), has_precision).read() {
                        ({
                            std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(field_ptr!(this , _M_spec) ) , LvalueRef ::bind ( (context ).clone() ) , )
                        })
                    } else {
                        (-1_i32 as usize)
                    },
                )
            });
        }
        return ({
            __write_padded_78(
                { (*text.borrow()).clone() },
                width,
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
                if (field!(field!(this, _M_spec), align).read() != 0) {
                    field!(field!(this, _M_spec), align).read()
                } else {
                    ('<' as i8)
                },
                field!(field!(this, _M_spec), fill).read(),
            )
        });
    }
}
impl Default for std___format___string_formatter_char_ {
    fn default() -> Self {
        {
            std___format___string_formatter_char_ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___format___string_formatter_wchar_t_ {
    #[offset(0)]
    #[byte_size(40)]
    _M_spec: std___format___spec,
}
impl std___format___string_formatter_wchar_t_ {
    pub fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_wchar_t_>,
    ) -> Ptr<i32> {
        let this = this.as_pointer();
        let context = context.as_pointer();
        object!(
            parser,
            std___format___spec_parser_wchar_t_::constructor_1(LvalueRef::bind((context).clone()))
        );
        ({
            std___format___spec_parser_wchar_t_::fill_and_align(LvalueRef::bind(
                parser.as_pointer(),
            ))
        });
        ({ std___format___spec_parser_wchar_t_::width(LvalueRef::bind(parser.as_pointer())) });
        ({ std___format___spec_parser_wchar_t_::precision(LvalueRef::bind(parser.as_pointer())) });
        ({
            std___format___spec_parser_wchar_t_::type_(
                LvalueRef::bind(parser.as_pointer()),
                Ptr::<i8>::from_string_literal(b"s"),
            )
        });
        field!(this, _M_spec).write({ (*parser.borrow()).spec });
        return { (*parser.borrow()).first.clone() };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }    pub fn format_2_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut text : std_basic_string_view_wchar_t__std_char_traits_wchar_t__ , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.const_cast();
        let context = context.as_pointer();
        return ({
            std___format___string_formatter_wchar_t_::_M_format_3_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(this.clone()) , text , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }    fn _M_format_3_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , text : std_basic_string_view_wchar_t__std_char_traits_wchar_t__ , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.const_cast();
        let context = context.as_pointer();
        let text: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
            Rc::new(RefCell::new(text));
        let mut width: usize = 0_usize;
        if (field!(field!(this, _M_spec), has_width).read())
            || (field!(field!(this, _M_spec), has_precision).read())
        {
            width = ({
                __truncate_71(
                    LvalueRef::bind(text.as_pointer()),
                    if field!(field!(this, _M_spec), has_precision).read() {
                        ({
                            std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_wchar_t_____wchar_t_ ( LvalueRef::bind(field_ptr!(this , _M_spec) ) , LvalueRef ::bind ( (context ).clone() ) , )
                        })
                    } else {
                        (-1_i32 as usize)
                    },
                )
            });
        }
        return ({
            __write_padded_80(
                { (*text.borrow()).clone() },
                width,
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
                if (field!(field!(this, _M_spec), align).read() != 0) {
                    field!(field!(this, _M_spec), align).read()
                } else {
                    ('<' as i8)
                },
                field!(field!(this, _M_spec), fill).read(),
            )
        });
    }
}
impl Default for std___format___string_formatter_wchar_t_ {
    fn default() -> Self {
        {
            std___format___string_formatter_wchar_t_ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
pub fn __write_digits_51(mut end: Ptr<i8>, mut value: u128, mut base: u32, upper: bool) -> Ptr<i8> {
    let upper: Value<bool> = Rc::new(RefCell::new(upper));
    let digit: Value<FnPtr<fn(u32) -> i8>> = Rc::new(RefCell::new(lambda!(
        {
            let upper: Ptr<bool> = upper.as_pointer();
        },
        |mut n: u32| -> i8 {
            return (if (n < 10_u32) {
                (('0' as i8) as u32).wrapping_add(n)
            } else {
                (((if (upper.read()) {
                    ('A' as i8)
                } else {
                    ('a' as i8)
                }) as u32)
                    .wrapping_add(n))
                .wrapping_sub(10_u32)
            } as i8);
        }
    )));
    'loop_: while (value > ((<u64>::MAX) as u128)) {
        let __rhs = ({ (*digit.borrow()).call((((value).wrapping_rem((base as u128))) as u32)) });
        (*end.prefix_dec()).write(__rhs);
        value = { (value).wrapping_div((base as u128)) };
    }
    let mut rest: u64 = (value as u64);
    let mut __do_while = true;
    'loop_: while __do_while || (rest != 0_u64) {
        __do_while = false;
        let __rhs = ({ (*digit.borrow()).call((((rest).wrapping_rem((base as u64))) as u32)) });
        (*end.prefix_dec()).write(__rhs);
        rest = { (rest).wrapping_div((base as u64)) };
    }
    return end;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___format___integer_formatter_wchar_t___c__ {
    #[offset(0)]
    #[byte_size(40)]
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_wchar_t___c__ {
    pub fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_wchar_t_>,
    ) -> Ptr<i32> {
        let this = this.as_pointer();
        let context = context.as_pointer();
        object!(
            parser,
            std___format___spec_parser_wchar_t_::constructor_1(LvalueRef::bind((context).clone()))
        );
        ({
            std___format___spec_parser_wchar_t_::fill_and_align(LvalueRef::bind(
                parser.as_pointer(),
            ))
        });
        ({ std___format___spec_parser_wchar_t_::sign(LvalueRef::bind(parser.as_pointer())) });
        let __rhs = ({
            std___format___spec_parser_wchar_t_::flag(
                LvalueRef::bind(parser.as_pointer()),
                ('#' as i8),
            )
        });
        (*parser.borrow_mut()).spec.alternate = __rhs;
        let __rhs = ({
            std___format___spec_parser_wchar_t_::flag(
                LvalueRef::bind(parser.as_pointer()),
                ('0' as i8),
            )
        });
        (*parser.borrow_mut()).spec.zero = __rhs;
        ({ std___format___spec_parser_wchar_t_::width(LvalueRef::bind(parser.as_pointer())) });
        let __rhs = ({
            std___format___spec_parser_wchar_t_::flag(
                LvalueRef::bind(parser.as_pointer()),
                ('L' as i8),
            )
        });
        (*parser.borrow_mut()).spec.localized = __rhs;
        ({
            std___format___spec_parser_wchar_t_::type_(
                LvalueRef::bind(parser.as_pointer()),
                if ((('c' as i8) as i32) == (('s' as i8) as i32)) {
                    Ptr::<i8>::from_string_literal(b"bBdoxXs")
                } else {
                    Ptr::<i8>::from_string_literal(b"bBcdoxX")
                },
            )
        });
        field!(this, _M_spec).write({ (*parser.borrow()).spec });
        if ((field!(field!(this, _M_spec), type_).read() as i32) == 0) {
            field!(field!(this, _M_spec), type_).write(('c' as i8));
        }
        if ((('c' as i8) as i32) != (('d' as i8) as i32))
            && (((field!(field!(this, _M_spec), type_).read() as i32) == (('c' as i8) as i32))
                || ((field!(field!(this, _M_spec), type_).read() as i32) == (('?' as i8) as i32)))
            && ((field!(field!(this, _M_spec), sign).read() != 0)
                || (field!(field!(this, _M_spec), alternate).read())
                || (field!(field!(this, _M_spec), zero).read()))
        {
            ({
                __throw_format_error_47(if ((('c' as i8) as i32) == (('s' as i8) as i32)) {
                    Ptr::<i8 >::from_string_literal(b"format error: format-spec contains invalid formatting options for \'bool\'" )
                } else {
                    Ptr::<i8 >::from_string_literal(b"format error: format-spec contains invalid formatting options for \'charT\'" )
                })
            });
        }
        return { (*parser.borrow()).first.clone() };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }    pub fn _M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , text : std_basic_string_view_wchar_t__std_char_traits_wchar_t__ , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.const_cast();
        let context = context.as_pointer();
        let text: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
            Rc::new(RefCell::new(text));
        return ({
            __write_padded_80(
                { (*text.borrow()).clone() },
                ({
                    std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size(LvalueRef::bind(
                        text.as_pointer(),
                    ))
                }),
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
                if (field!(field!(this, _M_spec), align).read() != 0) {
                    field!(field!(this, _M_spec), align).read()
                } else {
                    ('<' as i8)
                },
                field!(field!(this, _M_spec), fill).read(),
            )
        });
    }    pub fn _M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , c : i32 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.const_cast();
        let context = context.as_pointer();
        let c: Value<i32> = Rc::new(RefCell::new(c));
        return ({
            std___format___integer_formatter_wchar_t___c__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(this.clone()) , { let __v: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_3(__v.as_pointer(), ( c .as_pointer() ) , 1_usize ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }    pub fn _M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut negative : bool , mut value : u128 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut type_: i8 = field!(field!(this, _M_spec), type_).read();
        if ((type_ as i32) == (('c' as i8) as i32)) {
            let mut limit: u128 = ((<i32>::MAX) as u128);
            if if negative {
                (!(true)) || (value > (limit).wrapping_add(1_u128))
            } else {
                (value > limit)
            } {
                ({
                    __throw_format_error_47(Ptr::<i8>::from_string_literal(
                        b"format error: integer not representable as character",
                    ))
                });
            }
            let mut c: i32 = (value as i32);
            return ({
                std___format___integer_formatter_wchar_t___c__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(this.clone()) , if negative { - c } else { c } , LvalueRef ::bind ( (context ).clone() ) , )
            });
        }
        let buffer: Value<Box<[i8]>> =
            Rc::new(RefCell::new((0..131).map(|_| 0_i8).collect::<Box<[i8]>>()));
        let mut end: Ptr<i8> = buffer
            .decay()
            .offset((::std::mem::size_of::<[i8; 131]>()) as isize);
        let mut base: u32 = (if ((type_ as i32) == (('b' as i8) as i32))
            || ((type_ as i32) == (('B' as i8) as i32))
        {
            2
        } else {
            if ((type_ as i32) == (('o' as i8) as i32)) {
                8
            } else {
                if ((type_ as i32) == (('x' as i8) as i32))
                    || ((type_ as i32) == (('X' as i8) as i32))
                {
                    16
                } else {
                    10
                }
            }
        } as u32);
        let mut digits: Ptr<i8> = ({
            __write_digits_51(
                (end).clone(),
                value,
                base,
                ((type_ as i32) == (('X' as i8) as i32)),
            )
        });
        let mut begin: Ptr<i8> = (digits).clone();
        if (field!(field!(this, _M_spec), alternate).read())
            && (base != 10_u32)
            && (!((base == 8_u32) && (value == 0_u128)))
        {
            if (base != 8_u32) {
                (*begin.prefix_dec()).write(type_);
            }
            (*begin.prefix_dec()).write(('0' as i8));
        }
        if negative {
            (*begin.prefix_dec()).write(('-' as i8));
        } else if ((field!(field!(this, _M_spec), sign).read() as i32) == (('+' as i8) as i32))
            || ((field!(field!(this, _M_spec), sign).read() as i32) == ((' ' as i8) as i32))
        {
            (*begin.prefix_dec()).write(field!(field!(this, _M_spec), sign).read());
        }
        return ({
            __write_number_53(
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_3(
                        __v.as_pointer(),
                        (begin).clone(),
                        ((((end).clone() - (begin).clone()) as i64) as usize),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                (((digits - (begin).clone()) as i64) as usize),
                true,
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        });
    }    pub fn _M_format_value_5_unsigned_int_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : u32 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut magnitude: u128 = (value as u128);
        let mut negative: bool = (value < 0_u32);
        return ({
            std___format___integer_formatter_wchar_t___c__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(this.clone()) , negative , if negative { ( 0_u128 ) . wrapping_sub ( magnitude ) } else { magnitude } , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
}
impl Default for std___format___integer_formatter_wchar_t___c__ {
    fn default() -> Self {
        {
            std___format___integer_formatter_wchar_t___c__ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___format___integer_formatter_char___d__ {
    #[offset(0)]
    #[byte_size(40)]
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_char___d__ {
    pub fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> Ptr<i8> {
        let this = this.as_pointer();
        let context = context.as_pointer();
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind((context).clone()))
        );
        ({
            std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(parser.as_pointer()))
        });
        ({ std___format___spec_parser_char_::sign(LvalueRef::bind(parser.as_pointer())) });
        let __rhs = ({
            std___format___spec_parser_char_::flag(
                LvalueRef::bind(parser.as_pointer()),
                ('#' as i8),
            )
        });
        (*parser.borrow_mut()).spec.alternate = __rhs;
        let __rhs = ({
            std___format___spec_parser_char_::flag(
                LvalueRef::bind(parser.as_pointer()),
                ('0' as i8),
            )
        });
        (*parser.borrow_mut()).spec.zero = __rhs;
        ({ std___format___spec_parser_char_::width(LvalueRef::bind(parser.as_pointer())) });
        let __rhs = ({
            std___format___spec_parser_char_::flag(
                LvalueRef::bind(parser.as_pointer()),
                ('L' as i8),
            )
        });
        (*parser.borrow_mut()).spec.localized = __rhs;
        ({
            std___format___spec_parser_char_::type_(
                LvalueRef::bind(parser.as_pointer()),
                if ((('d' as i8) as i32) == (('s' as i8) as i32)) {
                    Ptr::<i8>::from_string_literal(b"bBdoxXs")
                } else {
                    Ptr::<i8>::from_string_literal(b"bBcdoxX")
                },
            )
        });
        field!(this, _M_spec).write({ (*parser.borrow()).spec });
        if ((field!(field!(this, _M_spec), type_).read() as i32) == 0) {
            field!(field!(this, _M_spec), type_).write(('d' as i8));
        }
        {}
        return { (*parser.borrow()).first.clone() };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn _M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let text: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(text));
        return ({
            __write_padded_78(
                { (*text.borrow()).clone() },
                ({
                    std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                        text.as_pointer(),
                    ))
                }),
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
                if (field!(field!(this, _M_spec), align).read() != 0) {
                    field!(field!(this, _M_spec), align).read()
                } else {
                    ('<' as i8)
                },
                field!(field!(this, _M_spec), fill).read(),
            )
        });
    }
    pub fn _M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        c: i8,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        return ({
            std___format___integer_formatter_char___d__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_3(__v.as_pointer(), ( c .as_pointer() ) , 1_usize ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
    pub fn _M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut negative: bool,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut type_: i8 = field!(field!(this, _M_spec), type_).read();
        if ((type_ as i32) == (('c' as i8) as i32)) {
            let mut limit: u128 = ((<i8>::MAX) as u128);
            if if negative {
                (!(true)) || (value > (limit).wrapping_add(1_u128))
            } else {
                (value > limit)
            } {
                ({
                    __throw_format_error_47(Ptr::<i8>::from_string_literal(
                        b"format error: integer not representable as character",
                    ))
                });
            }
            let mut c: i8 = (value as i8);
            return ({
                std___format___integer_formatter_char___d__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , if negative { ( - ( c as i32 ) as i8 ) } else { c } , LvalueRef ::bind ( (context ).clone() ) , )
            });
        }
        let buffer: Value<Box<[i8]>> =
            Rc::new(RefCell::new((0..131).map(|_| 0_i8).collect::<Box<[i8]>>()));
        let mut end: Ptr<i8> = buffer
            .decay()
            .offset((::std::mem::size_of::<[i8; 131]>()) as isize);
        let mut base: u32 = (if ((type_ as i32) == (('b' as i8) as i32))
            || ((type_ as i32) == (('B' as i8) as i32))
        {
            2
        } else {
            if ((type_ as i32) == (('o' as i8) as i32)) {
                8
            } else {
                if ((type_ as i32) == (('x' as i8) as i32))
                    || ((type_ as i32) == (('X' as i8) as i32))
                {
                    16
                } else {
                    10
                }
            }
        } as u32);
        let mut digits: Ptr<i8> = ({
            __write_digits_51(
                (end).clone(),
                value,
                base,
                ((type_ as i32) == (('X' as i8) as i32)),
            )
        });
        let mut begin: Ptr<i8> = (digits).clone();
        if (field!(field!(this, _M_spec), alternate).read())
            && (base != 10_u32)
            && (!((base == 8_u32) && (value == 0_u128)))
        {
            if (base != 8_u32) {
                (*begin.prefix_dec()).write(type_);
            }
            (*begin.prefix_dec()).write(('0' as i8));
        }
        if negative {
            (*begin.prefix_dec()).write(('-' as i8));
        } else if ((field!(field!(this, _M_spec), sign).read() as i32) == (('+' as i8) as i32))
            || ((field!(field!(this, _M_spec), sign).read() as i32) == ((' ' as i8) as i32))
        {
            (*begin.prefix_dec()).write(field!(field!(this, _M_spec), sign).read());
        }
        return ({
            __write_number_52(
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_3(
                        __v.as_pointer(),
                        (begin).clone(),
                        ((((end).clone() - (begin).clone()) as i64) as usize),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                (((digits - (begin).clone()) as i64) as usize),
                true,
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        });
    }
    pub fn _M_format_value_5___int128_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: i128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut magnitude: u128 = (value as u128);
        let mut negative: bool = (value < 0_i128);
        return ({
            std___format___integer_formatter_char___d__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , negative , if negative { ( 0_u128 ) . wrapping_sub ( magnitude ) } else { magnitude } , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
    pub fn _M_format_value_5_unsigned___int128_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut magnitude: u128 = (value as u128);
        let mut negative: bool = (value < 0_u128);
        return ({
            std___format___integer_formatter_char___d__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , negative , if negative { ( 0_u128 ) . wrapping_sub ( magnitude ) } else { magnitude } , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
    pub fn _M_format_value_5_int_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: i32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut magnitude: u128 = (value as u128);
        let mut negative: bool = (value < 0);
        return ({
            std___format___integer_formatter_char___d__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , negative , if negative { ( 0_u128 ) . wrapping_sub ( magnitude ) } else { magnitude } , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
}
impl Default for std___format___integer_formatter_char___d__ {
    fn default() -> Self {
        {
            std___format___integer_formatter_char___d__ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___format___integer_formatter_char___s__ {
    #[offset(0)]
    #[byte_size(40)]
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_char___s__ {
    pub fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> Ptr<i8> {
        let this = this.as_pointer();
        let context = context.as_pointer();
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind((context).clone()))
        );
        ({
            std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(parser.as_pointer()))
        });
        ({ std___format___spec_parser_char_::sign(LvalueRef::bind(parser.as_pointer())) });
        let __rhs = ({
            std___format___spec_parser_char_::flag(
                LvalueRef::bind(parser.as_pointer()),
                ('#' as i8),
            )
        });
        (*parser.borrow_mut()).spec.alternate = __rhs;
        let __rhs = ({
            std___format___spec_parser_char_::flag(
                LvalueRef::bind(parser.as_pointer()),
                ('0' as i8),
            )
        });
        (*parser.borrow_mut()).spec.zero = __rhs;
        ({ std___format___spec_parser_char_::width(LvalueRef::bind(parser.as_pointer())) });
        let __rhs = ({
            std___format___spec_parser_char_::flag(
                LvalueRef::bind(parser.as_pointer()),
                ('L' as i8),
            )
        });
        (*parser.borrow_mut()).spec.localized = __rhs;
        ({
            std___format___spec_parser_char_::type_(
                LvalueRef::bind(parser.as_pointer()),
                if ((('s' as i8) as i32) == (('s' as i8) as i32)) {
                    Ptr::<i8>::from_string_literal(b"bBdoxXs")
                } else {
                    Ptr::<i8>::from_string_literal(b"bBcdoxX")
                },
            )
        });
        field!(this, _M_spec).write({ (*parser.borrow()).spec });
        if ((field!(field!(this, _M_spec), type_).read() as i32) == 0) {
            field!(field!(this, _M_spec), type_).write(('s' as i8));
        }
        if ((('s' as i8) as i32) != (('d' as i8) as i32))
            && (((field!(field!(this, _M_spec), type_).read() as i32) == (('s' as i8) as i32))
                || ((field!(field!(this, _M_spec), type_).read() as i32) == (('?' as i8) as i32)))
            && ((field!(field!(this, _M_spec), sign).read() != 0)
                || (field!(field!(this, _M_spec), alternate).read())
                || (field!(field!(this, _M_spec), zero).read()))
        {
            ({
                __throw_format_error_47(if ((('s' as i8) as i32) == (('s' as i8) as i32)) {
                    Ptr::<i8 >::from_string_literal(b"format error: format-spec contains invalid formatting options for \'bool\'" )
                } else {
                    Ptr::<i8 >::from_string_literal(b"format error: format-spec contains invalid formatting options for \'charT\'" )
                })
            });
        }
        return { (*parser.borrow()).first.clone() };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn _M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let text: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(text));
        return ({
            __write_padded_78(
                { (*text.borrow()).clone() },
                ({
                    std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                        text.as_pointer(),
                    ))
                }),
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
                if (field!(field!(this, _M_spec), align).read() != 0) {
                    field!(field!(this, _M_spec), align).read()
                } else {
                    ('<' as i8)
                },
                field!(field!(this, _M_spec), fill).read(),
            )
        });
    }
    pub fn _M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        c: i8,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        return ({
            std___format___integer_formatter_char___s__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_3(__v.as_pointer(), ( c .as_pointer() ) , 1_usize ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
    pub fn _M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut negative: bool,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut type_: i8 = field!(field!(this, _M_spec), type_).read();
        if ((type_ as i32) == (('c' as i8) as i32)) {
            let mut limit: u128 = ((<i8>::MAX) as u128);
            if if negative {
                (!(true)) || (value > (limit).wrapping_add(1_u128))
            } else {
                (value > limit)
            } {
                ({
                    __throw_format_error_47(Ptr::<i8>::from_string_literal(
                        b"format error: integer not representable as character",
                    ))
                });
            }
            let mut c: i8 = (value as i8);
            return ({
                std___format___integer_formatter_char___s__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , if negative { ( - ( c as i32 ) as i8 ) } else { c } , LvalueRef ::bind ( (context ).clone() ) , )
            });
        }
        let buffer: Value<Box<[i8]>> =
            Rc::new(RefCell::new((0..131).map(|_| 0_i8).collect::<Box<[i8]>>()));
        let mut end: Ptr<i8> = buffer
            .decay()
            .offset((::std::mem::size_of::<[i8; 131]>()) as isize);
        let mut base: u32 = (if ((type_ as i32) == (('b' as i8) as i32))
            || ((type_ as i32) == (('B' as i8) as i32))
        {
            2
        } else {
            if ((type_ as i32) == (('o' as i8) as i32)) {
                8
            } else {
                if ((type_ as i32) == (('x' as i8) as i32))
                    || ((type_ as i32) == (('X' as i8) as i32))
                {
                    16
                } else {
                    10
                }
            }
        } as u32);
        let mut digits: Ptr<i8> = ({
            __write_digits_51(
                (end).clone(),
                value,
                base,
                ((type_ as i32) == (('X' as i8) as i32)),
            )
        });
        let mut begin: Ptr<i8> = (digits).clone();
        if (field!(field!(this, _M_spec), alternate).read())
            && (base != 10_u32)
            && (!((base == 8_u32) && (value == 0_u128)))
        {
            if (base != 8_u32) {
                (*begin.prefix_dec()).write(type_);
            }
            (*begin.prefix_dec()).write(('0' as i8));
        }
        if negative {
            (*begin.prefix_dec()).write(('-' as i8));
        } else if ((field!(field!(this, _M_spec), sign).read() as i32) == (('+' as i8) as i32))
            || ((field!(field!(this, _M_spec), sign).read() as i32) == ((' ' as i8) as i32))
        {
            (*begin.prefix_dec()).write(field!(field!(this, _M_spec), sign).read());
        }
        return ({
            __write_number_52(
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_3(
                        __v.as_pointer(),
                        (begin).clone(),
                        ((((end).clone() - (begin).clone()) as i64) as usize),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                (((digits - (begin).clone()) as i64) as usize),
                true,
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        });
    }
    pub fn _M_format_value_5_unsigned_int_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut magnitude: u128 = (value as u128);
        let mut negative: bool = (value < 0_u32);
        return ({
            std___format___integer_formatter_char___s__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , negative , if negative { ( 0_u128 ) . wrapping_sub ( magnitude ) } else { magnitude } , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
}
impl Default for std___format___integer_formatter_char___s__ {
    fn default() -> Self {
        {
            std___format___integer_formatter_char___s__ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___format___integer_formatter_char___c__ {
    #[offset(0)]
    #[byte_size(40)]
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_char___c__ {
    pub fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> Ptr<i8> {
        let this = this.as_pointer();
        let context = context.as_pointer();
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind((context).clone()))
        );
        ({
            std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(parser.as_pointer()))
        });
        ({ std___format___spec_parser_char_::sign(LvalueRef::bind(parser.as_pointer())) });
        let __rhs = ({
            std___format___spec_parser_char_::flag(
                LvalueRef::bind(parser.as_pointer()),
                ('#' as i8),
            )
        });
        (*parser.borrow_mut()).spec.alternate = __rhs;
        let __rhs = ({
            std___format___spec_parser_char_::flag(
                LvalueRef::bind(parser.as_pointer()),
                ('0' as i8),
            )
        });
        (*parser.borrow_mut()).spec.zero = __rhs;
        ({ std___format___spec_parser_char_::width(LvalueRef::bind(parser.as_pointer())) });
        let __rhs = ({
            std___format___spec_parser_char_::flag(
                LvalueRef::bind(parser.as_pointer()),
                ('L' as i8),
            )
        });
        (*parser.borrow_mut()).spec.localized = __rhs;
        ({
            std___format___spec_parser_char_::type_(
                LvalueRef::bind(parser.as_pointer()),
                if ((('c' as i8) as i32) == (('s' as i8) as i32)) {
                    Ptr::<i8>::from_string_literal(b"bBdoxXs")
                } else {
                    Ptr::<i8>::from_string_literal(b"bBcdoxX")
                },
            )
        });
        field!(this, _M_spec).write({ (*parser.borrow()).spec });
        if ((field!(field!(this, _M_spec), type_).read() as i32) == 0) {
            field!(field!(this, _M_spec), type_).write(('c' as i8));
        }
        if ((('c' as i8) as i32) != (('d' as i8) as i32))
            && (((field!(field!(this, _M_spec), type_).read() as i32) == (('c' as i8) as i32))
                || ((field!(field!(this, _M_spec), type_).read() as i32) == (('?' as i8) as i32)))
            && ((field!(field!(this, _M_spec), sign).read() != 0)
                || (field!(field!(this, _M_spec), alternate).read())
                || (field!(field!(this, _M_spec), zero).read()))
        {
            ({
                __throw_format_error_47(if ((('c' as i8) as i32) == (('s' as i8) as i32)) {
                    Ptr::<i8 >::from_string_literal(b"format error: format-spec contains invalid formatting options for \'bool\'" )
                } else {
                    Ptr::<i8 >::from_string_literal(b"format error: format-spec contains invalid formatting options for \'charT\'" )
                })
            });
        }
        return { (*parser.borrow()).first.clone() };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn _M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let text: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(text));
        return ({
            __write_padded_78(
                { (*text.borrow()).clone() },
                ({
                    std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                        text.as_pointer(),
                    ))
                }),
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
                if (field!(field!(this, _M_spec), align).read() != 0) {
                    field!(field!(this, _M_spec), align).read()
                } else {
                    ('<' as i8)
                },
                field!(field!(this, _M_spec), fill).read(),
            )
        });
    }
    pub fn _M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        c: i8,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        return ({
            std___format___integer_formatter_char___c__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_3(__v.as_pointer(), ( c .as_pointer() ) , 1_usize ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
    pub fn _M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut negative: bool,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut type_: i8 = field!(field!(this, _M_spec), type_).read();
        if ((type_ as i32) == (('c' as i8) as i32)) {
            let mut limit: u128 = ((<i8>::MAX) as u128);
            if if negative {
                (!(true)) || (value > (limit).wrapping_add(1_u128))
            } else {
                (value > limit)
            } {
                ({
                    __throw_format_error_47(Ptr::<i8>::from_string_literal(
                        b"format error: integer not representable as character",
                    ))
                });
            }
            let mut c: i8 = (value as i8);
            return ({
                std___format___integer_formatter_char___c__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , if negative { ( - ( c as i32 ) as i8 ) } else { c } , LvalueRef ::bind ( (context ).clone() ) , )
            });
        }
        let buffer: Value<Box<[i8]>> =
            Rc::new(RefCell::new((0..131).map(|_| 0_i8).collect::<Box<[i8]>>()));
        let mut end: Ptr<i8> = buffer
            .decay()
            .offset((::std::mem::size_of::<[i8; 131]>()) as isize);
        let mut base: u32 = (if ((type_ as i32) == (('b' as i8) as i32))
            || ((type_ as i32) == (('B' as i8) as i32))
        {
            2
        } else {
            if ((type_ as i32) == (('o' as i8) as i32)) {
                8
            } else {
                if ((type_ as i32) == (('x' as i8) as i32))
                    || ((type_ as i32) == (('X' as i8) as i32))
                {
                    16
                } else {
                    10
                }
            }
        } as u32);
        let mut digits: Ptr<i8> = ({
            __write_digits_51(
                (end).clone(),
                value,
                base,
                ((type_ as i32) == (('X' as i8) as i32)),
            )
        });
        let mut begin: Ptr<i8> = (digits).clone();
        if (field!(field!(this, _M_spec), alternate).read())
            && (base != 10_u32)
            && (!((base == 8_u32) && (value == 0_u128)))
        {
            if (base != 8_u32) {
                (*begin.prefix_dec()).write(type_);
            }
            (*begin.prefix_dec()).write(('0' as i8));
        }
        if negative {
            (*begin.prefix_dec()).write(('-' as i8));
        } else if ((field!(field!(this, _M_spec), sign).read() as i32) == (('+' as i8) as i32))
            || ((field!(field!(this, _M_spec), sign).read() as i32) == ((' ' as i8) as i32))
        {
            (*begin.prefix_dec()).write(field!(field!(this, _M_spec), sign).read());
        }
        return ({
            __write_number_52(
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_3(
                        __v.as_pointer(),
                        (begin).clone(),
                        ((((end).clone() - (begin).clone()) as i64) as usize),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                (((digits - (begin).clone()) as i64) as usize),
                true,
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        });
    }
    pub fn _M_format_value_5_unsigned_char_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u8,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut magnitude: u128 = (value as u128);
        let mut negative: bool = ((value as i32) < 0);
        return ({
            std___format___integer_formatter_char___c__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , negative , if negative { ( 0_u128 ) . wrapping_sub ( magnitude ) } else { magnitude } , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
}
impl Default for std___format___integer_formatter_char___c__ {
    fn default() -> Self {
        {
            std___format___integer_formatter_char___c__ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___format___integer_formatter_wchar_t___s__ {
    #[offset(0)]
    #[byte_size(40)]
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_wchar_t___s__ {
    pub fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_wchar_t_>,
    ) -> Ptr<i32> {
        let this = this.as_pointer();
        let context = context.as_pointer();
        object!(
            parser,
            std___format___spec_parser_wchar_t_::constructor_1(LvalueRef::bind((context).clone()))
        );
        ({
            std___format___spec_parser_wchar_t_::fill_and_align(LvalueRef::bind(
                parser.as_pointer(),
            ))
        });
        ({ std___format___spec_parser_wchar_t_::sign(LvalueRef::bind(parser.as_pointer())) });
        let __rhs = ({
            std___format___spec_parser_wchar_t_::flag(
                LvalueRef::bind(parser.as_pointer()),
                ('#' as i8),
            )
        });
        (*parser.borrow_mut()).spec.alternate = __rhs;
        let __rhs = ({
            std___format___spec_parser_wchar_t_::flag(
                LvalueRef::bind(parser.as_pointer()),
                ('0' as i8),
            )
        });
        (*parser.borrow_mut()).spec.zero = __rhs;
        ({ std___format___spec_parser_wchar_t_::width(LvalueRef::bind(parser.as_pointer())) });
        let __rhs = ({
            std___format___spec_parser_wchar_t_::flag(
                LvalueRef::bind(parser.as_pointer()),
                ('L' as i8),
            )
        });
        (*parser.borrow_mut()).spec.localized = __rhs;
        ({
            std___format___spec_parser_wchar_t_::type_(
                LvalueRef::bind(parser.as_pointer()),
                if ((('s' as i8) as i32) == (('s' as i8) as i32)) {
                    Ptr::<i8>::from_string_literal(b"bBdoxXs")
                } else {
                    Ptr::<i8>::from_string_literal(b"bBcdoxX")
                },
            )
        });
        field!(this, _M_spec).write({ (*parser.borrow()).spec });
        if ((field!(field!(this, _M_spec), type_).read() as i32) == 0) {
            field!(field!(this, _M_spec), type_).write(('s' as i8));
        }
        if ((('s' as i8) as i32) != (('d' as i8) as i32))
            && (((field!(field!(this, _M_spec), type_).read() as i32) == (('s' as i8) as i32))
                || ((field!(field!(this, _M_spec), type_).read() as i32) == (('?' as i8) as i32)))
            && ((field!(field!(this, _M_spec), sign).read() != 0)
                || (field!(field!(this, _M_spec), alternate).read())
                || (field!(field!(this, _M_spec), zero).read()))
        {
            ({
                __throw_format_error_47(if ((('s' as i8) as i32) == (('s' as i8) as i32)) {
                    Ptr::<i8 >::from_string_literal(b"format error: format-spec contains invalid formatting options for \'bool\'" )
                } else {
                    Ptr::<i8 >::from_string_literal(b"format error: format-spec contains invalid formatting options for \'charT\'" )
                })
            });
        }
        return { (*parser.borrow()).first.clone() };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }    pub fn _M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , text : std_basic_string_view_wchar_t__std_char_traits_wchar_t__ , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.const_cast();
        let context = context.as_pointer();
        let text: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
            Rc::new(RefCell::new(text));
        return ({
            __write_padded_80(
                { (*text.borrow()).clone() },
                ({
                    std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size(LvalueRef::bind(
                        text.as_pointer(),
                    ))
                }),
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
                if (field!(field!(this, _M_spec), align).read() != 0) {
                    field!(field!(this, _M_spec), align).read()
                } else {
                    ('<' as i8)
                },
                field!(field!(this, _M_spec), fill).read(),
            )
        });
    }    pub fn _M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , c : i32 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.const_cast();
        let context = context.as_pointer();
        let c: Value<i32> = Rc::new(RefCell::new(c));
        return ({
            std___format___integer_formatter_wchar_t___s__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(this.clone()) , { let __v: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_3(__v.as_pointer(), ( c .as_pointer() ) , 1_usize ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }    pub fn _M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut negative : bool , mut value : u128 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut type_: i8 = field!(field!(this, _M_spec), type_).read();
        if ((type_ as i32) == (('c' as i8) as i32)) {
            let mut limit: u128 = ((<i32>::MAX) as u128);
            if if negative {
                (!(true)) || (value > (limit).wrapping_add(1_u128))
            } else {
                (value > limit)
            } {
                ({
                    __throw_format_error_47(Ptr::<i8>::from_string_literal(
                        b"format error: integer not representable as character",
                    ))
                });
            }
            let mut c: i32 = (value as i32);
            return ({
                std___format___integer_formatter_wchar_t___s__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(this.clone()) , if negative { - c } else { c } , LvalueRef ::bind ( (context ).clone() ) , )
            });
        }
        let buffer: Value<Box<[i8]>> =
            Rc::new(RefCell::new((0..131).map(|_| 0_i8).collect::<Box<[i8]>>()));
        let mut end: Ptr<i8> = buffer
            .decay()
            .offset((::std::mem::size_of::<[i8; 131]>()) as isize);
        let mut base: u32 = (if ((type_ as i32) == (('b' as i8) as i32))
            || ((type_ as i32) == (('B' as i8) as i32))
        {
            2
        } else {
            if ((type_ as i32) == (('o' as i8) as i32)) {
                8
            } else {
                if ((type_ as i32) == (('x' as i8) as i32))
                    || ((type_ as i32) == (('X' as i8) as i32))
                {
                    16
                } else {
                    10
                }
            }
        } as u32);
        let mut digits: Ptr<i8> = ({
            __write_digits_51(
                (end).clone(),
                value,
                base,
                ((type_ as i32) == (('X' as i8) as i32)),
            )
        });
        let mut begin: Ptr<i8> = (digits).clone();
        if (field!(field!(this, _M_spec), alternate).read())
            && (base != 10_u32)
            && (!((base == 8_u32) && (value == 0_u128)))
        {
            if (base != 8_u32) {
                (*begin.prefix_dec()).write(type_);
            }
            (*begin.prefix_dec()).write(('0' as i8));
        }
        if negative {
            (*begin.prefix_dec()).write(('-' as i8));
        } else if ((field!(field!(this, _M_spec), sign).read() as i32) == (('+' as i8) as i32))
            || ((field!(field!(this, _M_spec), sign).read() as i32) == ((' ' as i8) as i32))
        {
            (*begin.prefix_dec()).write(field!(field!(this, _M_spec), sign).read());
        }
        return ({
            __write_number_53(
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_3(
                        __v.as_pointer(),
                        (begin).clone(),
                        ((((end).clone() - (begin).clone()) as i64) as usize),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                (((digits - (begin).clone()) as i64) as usize),
                true,
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        });
    }    pub fn _M_format_value_5_unsigned_int_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : u32 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut magnitude: u128 = (value as u128);
        let mut negative: bool = (value < 0_u32);
        return ({
            std___format___integer_formatter_wchar_t___s__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(this.clone()) , negative , if negative { ( 0_u128 ) . wrapping_sub ( magnitude ) } else { magnitude } , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
}
impl Default for std___format___integer_formatter_wchar_t___s__ {
    fn default() -> Self {
        {
            std___format___integer_formatter_wchar_t___s__ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___format___integer_formatter_wchar_t___d__ {
    #[offset(0)]
    #[byte_size(40)]
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_wchar_t___d__ {
    pub fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_wchar_t_>,
    ) -> Ptr<i32> {
        let this = this.as_pointer();
        let context = context.as_pointer();
        object!(
            parser,
            std___format___spec_parser_wchar_t_::constructor_1(LvalueRef::bind((context).clone()))
        );
        ({
            std___format___spec_parser_wchar_t_::fill_and_align(LvalueRef::bind(
                parser.as_pointer(),
            ))
        });
        ({ std___format___spec_parser_wchar_t_::sign(LvalueRef::bind(parser.as_pointer())) });
        let __rhs = ({
            std___format___spec_parser_wchar_t_::flag(
                LvalueRef::bind(parser.as_pointer()),
                ('#' as i8),
            )
        });
        (*parser.borrow_mut()).spec.alternate = __rhs;
        let __rhs = ({
            std___format___spec_parser_wchar_t_::flag(
                LvalueRef::bind(parser.as_pointer()),
                ('0' as i8),
            )
        });
        (*parser.borrow_mut()).spec.zero = __rhs;
        ({ std___format___spec_parser_wchar_t_::width(LvalueRef::bind(parser.as_pointer())) });
        let __rhs = ({
            std___format___spec_parser_wchar_t_::flag(
                LvalueRef::bind(parser.as_pointer()),
                ('L' as i8),
            )
        });
        (*parser.borrow_mut()).spec.localized = __rhs;
        ({
            std___format___spec_parser_wchar_t_::type_(
                LvalueRef::bind(parser.as_pointer()),
                if ((('d' as i8) as i32) == (('s' as i8) as i32)) {
                    Ptr::<i8>::from_string_literal(b"bBdoxXs")
                } else {
                    Ptr::<i8>::from_string_literal(b"bBcdoxX")
                },
            )
        });
        field!(this, _M_spec).write({ (*parser.borrow()).spec });
        if ((field!(field!(this, _M_spec), type_).read() as i32) == 0) {
            field!(field!(this, _M_spec), type_).write(('d' as i8));
        }
        {}
        return { (*parser.borrow()).first.clone() };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }    pub fn _M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , text : std_basic_string_view_wchar_t__std_char_traits_wchar_t__ , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.const_cast();
        let context = context.as_pointer();
        let text: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
            Rc::new(RefCell::new(text));
        return ({
            __write_padded_80(
                { (*text.borrow()).clone() },
                ({
                    std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size(LvalueRef::bind(
                        text.as_pointer(),
                    ))
                }),
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
                if (field!(field!(this, _M_spec), align).read() != 0) {
                    field!(field!(this, _M_spec), align).read()
                } else {
                    ('<' as i8)
                },
                field!(field!(this, _M_spec), fill).read(),
            )
        });
    }    pub fn _M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , c : i32 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.const_cast();
        let context = context.as_pointer();
        let c: Value<i32> = Rc::new(RefCell::new(c));
        return ({
            std___format___integer_formatter_wchar_t___d__::_M_format_text_2_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(this.clone()) , { let __v: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_3(__v.as_pointer(), ( c .as_pointer() ) , 1_usize ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }    pub fn _M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut negative : bool , mut value : u128 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut type_: i8 = field!(field!(this, _M_spec), type_).read();
        if ((type_ as i32) == (('c' as i8) as i32)) {
            let mut limit: u128 = ((<i32>::MAX) as u128);
            if if negative {
                (!(true)) || (value > (limit).wrapping_add(1_u128))
            } else {
                (value > limit)
            } {
                ({
                    __throw_format_error_47(Ptr::<i8>::from_string_literal(
                        b"format error: integer not representable as character",
                    ))
                });
            }
            let mut c: i32 = (value as i32);
            return ({
                std___format___integer_formatter_wchar_t___d__::_M_format_char_3_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(this.clone()) , if negative { - c } else { c } , LvalueRef ::bind ( (context ).clone() ) , )
            });
        }
        let buffer: Value<Box<[i8]>> =
            Rc::new(RefCell::new((0..131).map(|_| 0_i8).collect::<Box<[i8]>>()));
        let mut end: Ptr<i8> = buffer
            .decay()
            .offset((::std::mem::size_of::<[i8; 131]>()) as isize);
        let mut base: u32 = (if ((type_ as i32) == (('b' as i8) as i32))
            || ((type_ as i32) == (('B' as i8) as i32))
        {
            2
        } else {
            if ((type_ as i32) == (('o' as i8) as i32)) {
                8
            } else {
                if ((type_ as i32) == (('x' as i8) as i32))
                    || ((type_ as i32) == (('X' as i8) as i32))
                {
                    16
                } else {
                    10
                }
            }
        } as u32);
        let mut digits: Ptr<i8> = ({
            __write_digits_51(
                (end).clone(),
                value,
                base,
                ((type_ as i32) == (('X' as i8) as i32)),
            )
        });
        let mut begin: Ptr<i8> = (digits).clone();
        if (field!(field!(this, _M_spec), alternate).read())
            && (base != 10_u32)
            && (!((base == 8_u32) && (value == 0_u128)))
        {
            if (base != 8_u32) {
                (*begin.prefix_dec()).write(type_);
            }
            (*begin.prefix_dec()).write(('0' as i8));
        }
        if negative {
            (*begin.prefix_dec()).write(('-' as i8));
        } else if ((field!(field!(this, _M_spec), sign).read() as i32) == (('+' as i8) as i32))
            || ((field!(field!(this, _M_spec), sign).read() as i32) == ((' ' as i8) as i32))
        {
            (*begin.prefix_dec()).write(field!(field!(this, _M_spec), sign).read());
        }
        return ({
            __write_number_53(
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_3(
                        __v.as_pointer(),
                        (begin).clone(),
                        ((((end).clone() - (begin).clone()) as i64) as usize),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                (((digits - (begin).clone()) as i64) as usize),
                true,
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        });
    }    pub fn _M_format_value_5___int128_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : i128 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut magnitude: u128 = (value as u128);
        let mut negative: bool = (value < 0_i128);
        return ({
            std___format___integer_formatter_wchar_t___d__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(this.clone()) , negative , if negative { ( 0_u128 ) . wrapping_sub ( magnitude ) } else { magnitude } , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }    pub fn _M_format_value_5_unsigned___int128_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : u128 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut magnitude: u128 = (value as u128);
        let mut negative: bool = (value < 0_u128);
        return ({
            std___format___integer_formatter_wchar_t___d__::_M_format_integer_4_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(this.clone()) , negative , if negative { ( 0_u128 ) . wrapping_sub ( magnitude ) } else { magnitude } , LvalueRef ::bind ( (context ).clone() ) , )
        });
    }
}
impl Default for std___format___integer_formatter_wchar_t___d__ {
    fn default() -> Self {
        {
            std___format___integer_formatter_wchar_t___d__ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___format___float_formatter_char_ {
    #[offset(0)]
    #[byte_size(40)]
    _M_spec: std___format___spec,
}
impl std___format___float_formatter_char_ {
    pub fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> Ptr<i8> {
        let this = this.as_pointer();
        let context = context.as_pointer();
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind((context).clone()))
        );
        ({
            std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(parser.as_pointer()))
        });
        ({ std___format___spec_parser_char_::sign(LvalueRef::bind(parser.as_pointer())) });
        let __rhs = ({
            std___format___spec_parser_char_::flag(
                LvalueRef::bind(parser.as_pointer()),
                ('#' as i8),
            )
        });
        (*parser.borrow_mut()).spec.alternate = __rhs;
        let __rhs = ({
            std___format___spec_parser_char_::flag(
                LvalueRef::bind(parser.as_pointer()),
                ('0' as i8),
            )
        });
        (*parser.borrow_mut()).spec.zero = __rhs;
        ({ std___format___spec_parser_char_::width(LvalueRef::bind(parser.as_pointer())) });
        ({ std___format___spec_parser_char_::precision(LvalueRef::bind(parser.as_pointer())) });
        let __rhs = ({
            std___format___spec_parser_char_::flag(
                LvalueRef::bind(parser.as_pointer()),
                ('L' as i8),
            )
        });
        (*parser.borrow_mut()).spec.localized = __rhs;
        ({
            std___format___spec_parser_char_::type_(
                LvalueRef::bind(parser.as_pointer()),
                Ptr::<i8>::from_string_literal(b"aAeEfFgG"),
            )
        });
        field!(this, _M_spec).write({ (*parser.borrow()).spec });
        return { (*parser.borrow()).first.clone() };
    }
    fn _M_type(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return if ((field!(field!(this, _M_spec), type_).read() as i32) >= (('A' as i8) as i32))
            && ((field!(field!(this, _M_spec), type_).read() as i32) <= (('G' as i8) as i32))
        {
            ((((field!(field!(this, _M_spec), type_).read() as i32) - (('A' as i8) as i32))
                + (('a' as i8) as i32)) as i8)
        } else {
            field!(field!(this, _M_spec), type_).read()
        };
    }
    fn _M_complete(
        this: LvalueRef<Const<Self>>,
        text: LvalueRef<Vec<i8>>,
        mut prefix: usize,
        mut precision: usize,
    ) {
        let this = this.const_cast();
        let text = text.as_pointer();
        let mut exponent: usize = {
            let mut __tmp_39 = {
                if ((({
                    std___format___float_formatter_char_::_M_type(LvalueRef::bind(this.clone()))
                }) as i32)
                    == (('a' as i8) as i32))
                {
                    ('p' as i8)
                } else {
                    ('e' as i8)
                }
            };
            (*text.upgrade().deref()).find_chars(&[(__tmp_39)], (0_usize))
        };
        if (exponent == usize::MAX) {
            exponent = {
                let mut __tmp_40 = {
                    if ((({
                        std___format___float_formatter_char_::_M_type(LvalueRef::bind(this.clone()))
                    }) as i32)
                        == (('a' as i8) as i32))
                    {
                        ('P' as i8)
                    } else {
                        ('E' as i8)
                    }
                };
                (*text.upgrade().deref()).find_chars(&[(__tmp_40)], (0_usize))
            };
        }
        if (exponent == usize::MAX) {
            exponent = ((*text.upgrade().deref()).len() - 1);
        }
        let mut digits: usize = 0_usize;
        let mut significant: bool = false;
        let mut point: bool = false;
        {
            let mut i: usize = prefix;
            'loop_: while (i < exponent) {
                'for_body: {
                    if (((index!(text, i).read()) as i32) == (('.' as i8) as i32)) {
                        point = true;
                    } else {
                        significant = (significant)
                            || (((index!(text, i).read()) as i32) != (('0' as i8) as i32));
                        digits = { (digits).wrapping_add((significant as usize)) };
                    }
                }
                i.prefix_inc();
            }
        }
        if !(significant) {
            digits = 1_usize;
        }
        let added: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_added = DestroyGuard::new(&added);
        if !(point) {
            added.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(('.' as i8));
                (*__b0).push(0)
            });
        }
        if ((({ std___format___float_formatter_char_::_M_type(LvalueRef::bind(this.clone())) })
            as i32)
            == (('g' as i8) as i32))
        {
            'loop_: while (digits < precision) {
                'for_body: {
                    added.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(('0' as i8));
                        (*__b0).push(0)
                    });
                }
                digits.prefix_inc();
            }
        }
        ({
            throwing_basic_string_insert_82(
                LvalueRef::bind((text).clone()),
                exponent,
                LvalueRef::bind(added.as_pointer()),
            )
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn _M_format_value_2_float_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut precision: usize = if field!(field!(this, _M_spec), has_precision).read() {
            ({
                std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(field_ptr!(this , _M_spec) ) , LvalueRef ::bind ( (context ).clone() ) , )
            })
        } else {
            6_usize
        };
        object!(text, (Vec<i8>), |text| ({
            std___format___float_formatter_char_::_M_convert_4_float(
                LvalueRef::bind(this.clone()),
                text.clone(),
                value,
                (precision as i32),
            )
        }));
        if ((field!(field!(this, _M_spec), type_).read() as i32) >= (('A' as i8) as i32))
            && ((field!(field!(this, _M_spec), type_).read() as i32) <= (('G' as i8) as i32))
        {
            {
                let __begin4: Value<RandomAccessIterator<i8>> =
                    Rc::new(RefCell::new(RandomAccessIterator::Vec((text.decay()))));
                let __end4: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
                    RandomAccessIterator::Vec((text.decay()).to_last()),
                ));
                'loop_: for _ in Iterator::new(
                    (__begin4.as_pointer()).bind_lvalue(),
                    (__end4.as_pointer()).bind_lvalue_const(),
                ) {
                    let c: Ptr<i8> =
                        (Indirection::indirection((__begin4.as_pointer()).bind_lvalue_const()))
                            .as_pointer();
                    if (((c.read()) as i32) >= (('a' as i8) as i32))
                        && (((c.read()) as i32) <= (('z' as i8) as i32))
                    {
                        c.write(
                            (((((c.read()) as i32) - (('a' as i8) as i32)) + (('A' as i8) as i32))
                                as i8),
                        );
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && (((field!(field!(this, _M_spec), sign).read() as i32) == (('+' as i8) as i32))
                || ((field!(field!(this, _M_spec), sign).read() as i32) == ((' ' as i8) as i32)))
        {
            {
                temporary!(__tmp_41: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __v: Value<RandomAccessIterator<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    ({
                        temporary!(
                            __tmp_41,
                            Constructor::construct(
                                (__tmp_41.as_pointer()),
                                (((Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                    (text.decay())
                                ))))
                                .as_pointer())
                                .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_83(
                            __v.as_pointer(),
                            LvalueRef::bind(text.as_pointer()),
                            ParameterObject::bind(__tmp_41.as_pointer()),
                            field!(field!(this, _M_spec), sign).read(),
                        )
                    });
                }
            };
        }
        let mut prefix: usize = (((!((*text.borrow()).len() <= 1))
            && ((({ (*text.borrow())[0_usize] } as i32) == (('-' as i8) as i32))
                || (({ (*text.borrow())[0_usize] } as i32) == (('+' as i8) as i32))
                || (({ (*text.borrow())[0_usize] } as i32) == ((' ' as i8) as i32))))
            as usize);
        if (field!(field!(this, _M_spec), alternate).read()) && ((value).is_finite()) {
            ({
                std___format___float_formatter_char_::_M_complete(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(text.as_pointer()),
                    prefix,
                    precision,
                )
            });
        }
        return ({
            __write_number_52(
                ({ basic_string_convert_50(LvalueRef::bind(text.as_pointer())) }),
                prefix,
                (value).is_finite(),
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        });
    }
    pub fn _M_format_value_2_double_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut precision: usize = if field!(field!(this, _M_spec), has_precision).read() {
            ({
                std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(field_ptr!(this , _M_spec) ) , LvalueRef ::bind ( (context ).clone() ) , )
            })
        } else {
            6_usize
        };
        object!(text, (Vec<i8>), |text| ({
            std___format___float_formatter_char_::_M_convert_4_double(
                LvalueRef::bind(this.clone()),
                text.clone(),
                value,
                (precision as i32),
            )
        }));
        if ((field!(field!(this, _M_spec), type_).read() as i32) >= (('A' as i8) as i32))
            && ((field!(field!(this, _M_spec), type_).read() as i32) <= (('G' as i8) as i32))
        {
            {
                let __begin4: Value<RandomAccessIterator<i8>> =
                    Rc::new(RefCell::new(RandomAccessIterator::Vec((text.decay()))));
                let __end4: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
                    RandomAccessIterator::Vec((text.decay()).to_last()),
                ));
                'loop_: for _ in Iterator::new(
                    (__begin4.as_pointer()).bind_lvalue(),
                    (__end4.as_pointer()).bind_lvalue_const(),
                ) {
                    let c: Ptr<i8> =
                        (Indirection::indirection((__begin4.as_pointer()).bind_lvalue_const()))
                            .as_pointer();
                    if (((c.read()) as i32) >= (('a' as i8) as i32))
                        && (((c.read()) as i32) <= (('z' as i8) as i32))
                    {
                        c.write(
                            (((((c.read()) as i32) - (('a' as i8) as i32)) + (('A' as i8) as i32))
                                as i8),
                        );
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && (((field!(field!(this, _M_spec), sign).read() as i32) == (('+' as i8) as i32))
                || ((field!(field!(this, _M_spec), sign).read() as i32) == ((' ' as i8) as i32)))
        {
            {
                temporary!(__tmp_42: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __v: Value<RandomAccessIterator<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    ({
                        temporary!(
                            __tmp_42,
                            Constructor::construct(
                                (__tmp_42.as_pointer()),
                                (((Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                    (text.decay())
                                ))))
                                .as_pointer())
                                .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_83(
                            __v.as_pointer(),
                            LvalueRef::bind(text.as_pointer()),
                            ParameterObject::bind(__tmp_42.as_pointer()),
                            field!(field!(this, _M_spec), sign).read(),
                        )
                    });
                }
            };
        }
        let mut prefix: usize = (((!((*text.borrow()).len() <= 1))
            && ((({ (*text.borrow())[0_usize] } as i32) == (('-' as i8) as i32))
                || (({ (*text.borrow())[0_usize] } as i32) == (('+' as i8) as i32))
                || (({ (*text.borrow())[0_usize] } as i32) == ((' ' as i8) as i32))))
            as usize);
        if (field!(field!(this, _M_spec), alternate).read()) && ((value).is_finite()) {
            ({
                std___format___float_formatter_char_::_M_complete(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(text.as_pointer()),
                    prefix,
                    precision,
                )
            });
        }
        return ({
            __write_number_52(
                ({ basic_string_convert_50(LvalueRef::bind(text.as_pointer())) }),
                prefix,
                (value).is_finite(),
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        });
    }
    pub fn _M_format_value_2_long_double_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut precision: usize = if field!(field!(this, _M_spec), has_precision).read() {
            ({
                std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(field_ptr!(this , _M_spec) ) , LvalueRef ::bind ( (context ).clone() ) , )
            })
        } else {
            6_usize
        };
        object!(text, (Vec<i8>), |text| ({
            std___format___float_formatter_char_::_M_convert_4_long_double(
                LvalueRef::bind(this.clone()),
                text.clone(),
                value,
                (precision as i32),
            )
        }));
        if ((field!(field!(this, _M_spec), type_).read() as i32) >= (('A' as i8) as i32))
            && ((field!(field!(this, _M_spec), type_).read() as i32) <= (('G' as i8) as i32))
        {
            {
                let __begin4: Value<RandomAccessIterator<i8>> =
                    Rc::new(RefCell::new(RandomAccessIterator::Vec((text.decay()))));
                let __end4: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
                    RandomAccessIterator::Vec((text.decay()).to_last()),
                ));
                'loop_: for _ in Iterator::new(
                    (__begin4.as_pointer()).bind_lvalue(),
                    (__end4.as_pointer()).bind_lvalue_const(),
                ) {
                    let c: Ptr<i8> =
                        (Indirection::indirection((__begin4.as_pointer()).bind_lvalue_const()))
                            .as_pointer();
                    if (((c.read()) as i32) >= (('a' as i8) as i32))
                        && (((c.read()) as i32) <= (('z' as i8) as i32))
                    {
                        c.write(
                            (((((c.read()) as i32) - (('a' as i8) as i32)) + (('A' as i8) as i32))
                                as i8),
                        );
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && (((field!(field!(this, _M_spec), sign).read() as i32) == (('+' as i8) as i32))
                || ((field!(field!(this, _M_spec), sign).read() as i32) == ((' ' as i8) as i32)))
        {
            {
                temporary!(__tmp_43: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __v: Value<RandomAccessIterator<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    ({
                        temporary!(
                            __tmp_43,
                            Constructor::construct(
                                (__tmp_43.as_pointer()),
                                (((Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                    (text.decay())
                                ))))
                                .as_pointer())
                                .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_83(
                            __v.as_pointer(),
                            LvalueRef::bind(text.as_pointer()),
                            ParameterObject::bind(__tmp_43.as_pointer()),
                            field!(field!(this, _M_spec), sign).read(),
                        )
                    });
                }
            };
        }
        let mut prefix: usize = (((!((*text.borrow()).len() <= 1))
            && ((({ (*text.borrow())[0_usize] } as i32) == (('-' as i8) as i32))
                || (({ (*text.borrow())[0_usize] } as i32) == (('+' as i8) as i32))
                || (({ (*text.borrow())[0_usize] } as i32) == ((' ' as i8) as i32))))
            as usize);
        if (field!(field!(this, _M_spec), alternate).read()) && ((value).is_finite()) {
            ({
                std___format___float_formatter_char_::_M_complete(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(text.as_pointer()),
                    prefix,
                    precision,
                )
            });
        }
        return ({
            __write_number_52(
                ({ basic_string_convert_50(LvalueRef::bind(text.as_pointer())) }),
                prefix,
                (value).is_finite(),
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        });
    }
    fn _M_convert_4_float(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        mut value: f32,
        mut precision: i32,
    ) {
        let this = this.const_cast();
        let mut type_: i8 =
            ({ std___format___float_formatter_char_::_M_type(LvalueRef::bind(this.clone())) });
        let mut format: std_chars_format = if ((type_ as i32) == (('a' as i8) as i32)) {
            std_chars_format_hex
        } else {
            if ((type_ as i32) == (('e' as i8) as i32)) {
                std_chars_format_scientific
            } else {
                if ((type_ as i32) == (('f' as i8) as i32)) {
                    std_chars_format_fixed
                } else {
                    std_chars_format_general
                }
            }
        };
        let text: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_text = DestroyGuard::new(&text);
        {
            let mut size: usize = 64_usize;
            'loop_: while true {
                'for_body: {
                    text.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).resize((size) as usize, 0);
                        (*__b0).push(0)
                    });
                    let mut begin: Ptr<i8> = (text.decay());
                    let mut end: Ptr<i8> = begin.offset((size) as isize);
                    let mut result: std_to_chars_result =
                        if (field!(field!(this, _M_spec), has_precision).read())
                            || (((type_ as i32) != 0) && ((type_ as i32) != (('a' as i8) as i32)))
                        {
                            ({
                                to_chars_29(
                                    (begin).clone(),
                                    (end).clone(),
                                    value,
                                    format,
                                    precision,
                                )
                            })
                        } else {
                            if ((type_ as i32) == (('a' as i8) as i32)) {
                                ({ to_chars_28((begin).clone(), (end).clone(), value, format) })
                            } else {
                                ({ to_chars_27((begin).clone(), (end).clone(), value) })
                            }
                        };
                    if (result.ec == <std_errc>::default()) {
                        {
                            let mut __tmp_44 =
                                { ((((result.ptr).clone() - (begin).clone()) as i64) as usize) };
                            text.with_mut(|__b0| {
                                (*__b0).pop();
                                (*__b0).resize((__tmp_44) as usize, 0);
                                (*__b0).push(0)
                            })
                        };
                        __return.write((*text.borrow_mut()).take_chars());
                        return;
                    }
                }
                size = { (size).wrapping_mul(4_usize) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _M_convert_4_double(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        mut value: f64,
        mut precision: i32,
    ) {
        let this = this.const_cast();
        let mut type_: i8 =
            ({ std___format___float_formatter_char_::_M_type(LvalueRef::bind(this.clone())) });
        let mut format: std_chars_format = if ((type_ as i32) == (('a' as i8) as i32)) {
            std_chars_format_hex
        } else {
            if ((type_ as i32) == (('e' as i8) as i32)) {
                std_chars_format_scientific
            } else {
                if ((type_ as i32) == (('f' as i8) as i32)) {
                    std_chars_format_fixed
                } else {
                    std_chars_format_general
                }
            }
        };
        let text: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_text = DestroyGuard::new(&text);
        {
            let mut size: usize = 64_usize;
            'loop_: while true {
                'for_body: {
                    text.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).resize((size) as usize, 0);
                        (*__b0).push(0)
                    });
                    let mut begin: Ptr<i8> = (text.decay());
                    let mut end: Ptr<i8> = begin.offset((size) as isize);
                    let mut result: std_to_chars_result =
                        if (field!(field!(this, _M_spec), has_precision).read())
                            || (((type_ as i32) != 0) && ((type_ as i32) != (('a' as i8) as i32)))
                        {
                            ({
                                to_chars_32(
                                    (begin).clone(),
                                    (end).clone(),
                                    value,
                                    format,
                                    precision,
                                )
                            })
                        } else {
                            if ((type_ as i32) == (('a' as i8) as i32)) {
                                ({ to_chars_31((begin).clone(), (end).clone(), value, format) })
                            } else {
                                ({ to_chars_30((begin).clone(), (end).clone(), value) })
                            }
                        };
                    if (result.ec == <std_errc>::default()) {
                        {
                            let mut __tmp_45 =
                                { ((((result.ptr).clone() - (begin).clone()) as i64) as usize) };
                            text.with_mut(|__b0| {
                                (*__b0).pop();
                                (*__b0).resize((__tmp_45) as usize, 0);
                                (*__b0).push(0)
                            })
                        };
                        __return.write((*text.borrow_mut()).take_chars());
                        return;
                    }
                }
                size = { (size).wrapping_mul(4_usize) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _M_convert_4_long_double(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        mut value: f64,
        mut precision: i32,
    ) {
        let this = this.const_cast();
        let mut type_: i8 =
            ({ std___format___float_formatter_char_::_M_type(LvalueRef::bind(this.clone())) });
        let mut format: std_chars_format = if ((type_ as i32) == (('a' as i8) as i32)) {
            std_chars_format_hex
        } else {
            if ((type_ as i32) == (('e' as i8) as i32)) {
                std_chars_format_scientific
            } else {
                if ((type_ as i32) == (('f' as i8) as i32)) {
                    std_chars_format_fixed
                } else {
                    std_chars_format_general
                }
            }
        };
        let text: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_text = DestroyGuard::new(&text);
        {
            let mut size: usize = 64_usize;
            'loop_: while true {
                'for_body: {
                    text.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).resize((size) as usize, 0);
                        (*__b0).push(0)
                    });
                    let mut begin: Ptr<i8> = (text.decay());
                    let mut end: Ptr<i8> = begin.offset((size) as isize);
                    let mut result: std_to_chars_result =
                        if (field!(field!(this, _M_spec), has_precision).read())
                            || (((type_ as i32) != 0) && ((type_ as i32) != (('a' as i8) as i32)))
                        {
                            ({
                                to_chars_35(
                                    (begin).clone(),
                                    (end).clone(),
                                    value,
                                    format,
                                    precision,
                                )
                            })
                        } else {
                            if ((type_ as i32) == (('a' as i8) as i32)) {
                                ({ to_chars_34((begin).clone(), (end).clone(), value, format) })
                            } else {
                                ({ to_chars_33((begin).clone(), (end).clone(), value) })
                            }
                        };
                    if (result.ec == <std_errc>::default()) {
                        {
                            let mut __tmp_46 =
                                { ((((result.ptr).clone() - (begin).clone()) as i64) as usize) };
                            text.with_mut(|__b0| {
                                (*__b0).pop();
                                (*__b0).resize((__tmp_46) as usize, 0);
                                (*__b0).push(0)
                            })
                        };
                        __return.write((*text.borrow_mut()).take_chars());
                        return;
                    }
                }
                size = { (size).wrapping_mul(4_usize) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl Default for std___format___float_formatter_char_ {
    fn default() -> Self {
        {
            std___format___float_formatter_char_ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___format___float_formatter_wchar_t_ {
    #[offset(0)]
    #[byte_size(40)]
    _M_spec: std___format___spec,
}
impl std___format___float_formatter_wchar_t_ {
    pub fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_wchar_t_>,
    ) -> Ptr<i32> {
        let this = this.as_pointer();
        let context = context.as_pointer();
        object!(
            parser,
            std___format___spec_parser_wchar_t_::constructor_1(LvalueRef::bind((context).clone()))
        );
        ({
            std___format___spec_parser_wchar_t_::fill_and_align(LvalueRef::bind(
                parser.as_pointer(),
            ))
        });
        ({ std___format___spec_parser_wchar_t_::sign(LvalueRef::bind(parser.as_pointer())) });
        let __rhs = ({
            std___format___spec_parser_wchar_t_::flag(
                LvalueRef::bind(parser.as_pointer()),
                ('#' as i8),
            )
        });
        (*parser.borrow_mut()).spec.alternate = __rhs;
        let __rhs = ({
            std___format___spec_parser_wchar_t_::flag(
                LvalueRef::bind(parser.as_pointer()),
                ('0' as i8),
            )
        });
        (*parser.borrow_mut()).spec.zero = __rhs;
        ({ std___format___spec_parser_wchar_t_::width(LvalueRef::bind(parser.as_pointer())) });
        ({ std___format___spec_parser_wchar_t_::precision(LvalueRef::bind(parser.as_pointer())) });
        let __rhs = ({
            std___format___spec_parser_wchar_t_::flag(
                LvalueRef::bind(parser.as_pointer()),
                ('L' as i8),
            )
        });
        (*parser.borrow_mut()).spec.localized = __rhs;
        ({
            std___format___spec_parser_wchar_t_::type_(
                LvalueRef::bind(parser.as_pointer()),
                Ptr::<i8>::from_string_literal(b"aAeEfFgG"),
            )
        });
        field!(this, _M_spec).write({ (*parser.borrow()).spec });
        return { (*parser.borrow()).first.clone() };
    }
    fn _M_type(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return if ((field!(field!(this, _M_spec), type_).read() as i32) >= (('A' as i8) as i32))
            && ((field!(field!(this, _M_spec), type_).read() as i32) <= (('G' as i8) as i32))
        {
            ((((field!(field!(this, _M_spec), type_).read() as i32) - (('A' as i8) as i32))
                + (('a' as i8) as i32)) as i8)
        } else {
            field!(field!(this, _M_spec), type_).read()
        };
    }
    fn _M_complete(
        this: LvalueRef<Const<Self>>,
        text: LvalueRef<Vec<i8>>,
        mut prefix: usize,
        mut precision: usize,
    ) {
        let this = this.const_cast();
        let text = text.as_pointer();
        let mut exponent: usize = {
            let mut __tmp_47 = {
                if ((({
                    std___format___float_formatter_wchar_t_::_M_type(LvalueRef::bind(this.clone()))
                }) as i32)
                    == (('a' as i8) as i32))
                {
                    ('p' as i8)
                } else {
                    ('e' as i8)
                }
            };
            (*text.upgrade().deref()).find_chars(&[(__tmp_47)], (0_usize))
        };
        if (exponent == usize::MAX) {
            exponent = {
                let mut __tmp_48 = {
                    if ((({
                        std___format___float_formatter_wchar_t_::_M_type(LvalueRef::bind(
                            this.clone(),
                        ))
                    }) as i32)
                        == (('a' as i8) as i32))
                    {
                        ('P' as i8)
                    } else {
                        ('E' as i8)
                    }
                };
                (*text.upgrade().deref()).find_chars(&[(__tmp_48)], (0_usize))
            };
        }
        if (exponent == usize::MAX) {
            exponent = ((*text.upgrade().deref()).len() - 1);
        }
        let mut digits: usize = 0_usize;
        let mut significant: bool = false;
        let mut point: bool = false;
        {
            let mut i: usize = prefix;
            'loop_: while (i < exponent) {
                'for_body: {
                    if (((index!(text, i).read()) as i32) == (('.' as i8) as i32)) {
                        point = true;
                    } else {
                        significant = (significant)
                            || (((index!(text, i).read()) as i32) != (('0' as i8) as i32));
                        digits = { (digits).wrapping_add((significant as usize)) };
                    }
                }
                i.prefix_inc();
            }
        }
        if !(significant) {
            digits = 1_usize;
        }
        let added: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_added = DestroyGuard::new(&added);
        if !(point) {
            added.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(('.' as i8));
                (*__b0).push(0)
            });
        }
        if ((({ std___format___float_formatter_wchar_t_::_M_type(LvalueRef::bind(this.clone())) })
            as i32)
            == (('g' as i8) as i32))
        {
            'loop_: while (digits < precision) {
                'for_body: {
                    added.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(('0' as i8));
                        (*__b0).push(0)
                    });
                }
                digits.prefix_inc();
            }
        }
        ({
            throwing_basic_string_insert_82(
                LvalueRef::bind((text).clone()),
                exponent,
                LvalueRef::bind(added.as_pointer()),
            )
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }    pub fn _M_format_value_2_float_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : f32 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut precision: usize = if field!(field!(this, _M_spec), has_precision).read() {
            ({
                std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_wchar_t_____wchar_t_ ( LvalueRef::bind(field_ptr!(this , _M_spec) ) , LvalueRef ::bind ( (context ).clone() ) , )
            })
        } else {
            6_usize
        };
        object!(text, (Vec<i8>), |text| ({
            std___format___float_formatter_wchar_t_::_M_convert_4_float(
                LvalueRef::bind(this.clone()),
                text.clone(),
                value,
                (precision as i32),
            )
        }));
        if ((field!(field!(this, _M_spec), type_).read() as i32) >= (('A' as i8) as i32))
            && ((field!(field!(this, _M_spec), type_).read() as i32) <= (('G' as i8) as i32))
        {
            {
                let __begin4: Value<RandomAccessIterator<i8>> =
                    Rc::new(RefCell::new(RandomAccessIterator::Vec((text.decay()))));
                let __end4: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
                    RandomAccessIterator::Vec((text.decay()).to_last()),
                ));
                'loop_: for _ in Iterator::new(
                    (__begin4.as_pointer()).bind_lvalue(),
                    (__end4.as_pointer()).bind_lvalue_const(),
                ) {
                    let c: Ptr<i8> =
                        (Indirection::indirection((__begin4.as_pointer()).bind_lvalue_const()))
                            .as_pointer();
                    if (((c.read()) as i32) >= (('a' as i8) as i32))
                        && (((c.read()) as i32) <= (('z' as i8) as i32))
                    {
                        c.write(
                            (((((c.read()) as i32) - (('a' as i8) as i32)) + (('A' as i8) as i32))
                                as i8),
                        );
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && (((field!(field!(this, _M_spec), sign).read() as i32) == (('+' as i8) as i32))
                || ((field!(field!(this, _M_spec), sign).read() as i32) == ((' ' as i8) as i32)))
        {
            {
                temporary!(__tmp_49: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __v: Value<RandomAccessIterator<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    ({
                        temporary!(
                            __tmp_49,
                            Constructor::construct(
                                (__tmp_49.as_pointer()),
                                (((Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                    (text.decay())
                                ))))
                                .as_pointer())
                                .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_83(
                            __v.as_pointer(),
                            LvalueRef::bind(text.as_pointer()),
                            ParameterObject::bind(__tmp_49.as_pointer()),
                            field!(field!(this, _M_spec), sign).read(),
                        )
                    });
                }
            };
        }
        let mut prefix: usize = (((!((*text.borrow()).len() <= 1))
            && ((({ (*text.borrow())[0_usize] } as i32) == (('-' as i8) as i32))
                || (({ (*text.borrow())[0_usize] } as i32) == (('+' as i8) as i32))
                || (({ (*text.borrow())[0_usize] } as i32) == ((' ' as i8) as i32))))
            as usize);
        if (field!(field!(this, _M_spec), alternate).read()) && ((value).is_finite()) {
            ({
                std___format___float_formatter_wchar_t_::_M_complete(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(text.as_pointer()),
                    prefix,
                    precision,
                )
            });
        }
        return ({
            __write_number_53(
                ({ basic_string_convert_50(LvalueRef::bind(text.as_pointer())) }),
                prefix,
                (value).is_finite(),
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        });
    }    pub fn _M_format_value_2_double_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : f64 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut precision: usize = if field!(field!(this, _M_spec), has_precision).read() {
            ({
                std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_wchar_t_____wchar_t_ ( LvalueRef::bind(field_ptr!(this , _M_spec) ) , LvalueRef ::bind ( (context ).clone() ) , )
            })
        } else {
            6_usize
        };
        object!(text, (Vec<i8>), |text| ({
            std___format___float_formatter_wchar_t_::_M_convert_4_double(
                LvalueRef::bind(this.clone()),
                text.clone(),
                value,
                (precision as i32),
            )
        }));
        if ((field!(field!(this, _M_spec), type_).read() as i32) >= (('A' as i8) as i32))
            && ((field!(field!(this, _M_spec), type_).read() as i32) <= (('G' as i8) as i32))
        {
            {
                let __begin4: Value<RandomAccessIterator<i8>> =
                    Rc::new(RefCell::new(RandomAccessIterator::Vec((text.decay()))));
                let __end4: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
                    RandomAccessIterator::Vec((text.decay()).to_last()),
                ));
                'loop_: for _ in Iterator::new(
                    (__begin4.as_pointer()).bind_lvalue(),
                    (__end4.as_pointer()).bind_lvalue_const(),
                ) {
                    let c: Ptr<i8> =
                        (Indirection::indirection((__begin4.as_pointer()).bind_lvalue_const()))
                            .as_pointer();
                    if (((c.read()) as i32) >= (('a' as i8) as i32))
                        && (((c.read()) as i32) <= (('z' as i8) as i32))
                    {
                        c.write(
                            (((((c.read()) as i32) - (('a' as i8) as i32)) + (('A' as i8) as i32))
                                as i8),
                        );
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && (((field!(field!(this, _M_spec), sign).read() as i32) == (('+' as i8) as i32))
                || ((field!(field!(this, _M_spec), sign).read() as i32) == ((' ' as i8) as i32)))
        {
            {
                temporary!(__tmp_50: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __v: Value<RandomAccessIterator<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    ({
                        temporary!(
                            __tmp_50,
                            Constructor::construct(
                                (__tmp_50.as_pointer()),
                                (((Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                    (text.decay())
                                ))))
                                .as_pointer())
                                .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_83(
                            __v.as_pointer(),
                            LvalueRef::bind(text.as_pointer()),
                            ParameterObject::bind(__tmp_50.as_pointer()),
                            field!(field!(this, _M_spec), sign).read(),
                        )
                    });
                }
            };
        }
        let mut prefix: usize = (((!((*text.borrow()).len() <= 1))
            && ((({ (*text.borrow())[0_usize] } as i32) == (('-' as i8) as i32))
                || (({ (*text.borrow())[0_usize] } as i32) == (('+' as i8) as i32))
                || (({ (*text.borrow())[0_usize] } as i32) == ((' ' as i8) as i32))))
            as usize);
        if (field!(field!(this, _M_spec), alternate).read()) && ((value).is_finite()) {
            ({
                std___format___float_formatter_wchar_t_::_M_complete(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(text.as_pointer()),
                    prefix,
                    precision,
                )
            });
        }
        return ({
            __write_number_53(
                ({ basic_string_convert_50(LvalueRef::bind(text.as_pointer())) }),
                prefix,
                (value).is_finite(),
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        });
    }    pub fn _M_format_value_2_long_double_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : f64 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.const_cast();
        let context = context.as_pointer();
        let mut precision: usize = if field!(field!(this, _M_spec), has_precision).read() {
            ({
                std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_wchar_t_____wchar_t_ ( LvalueRef::bind(field_ptr!(this , _M_spec) ) , LvalueRef ::bind ( (context ).clone() ) , )
            })
        } else {
            6_usize
        };
        object!(text, (Vec<i8>), |text| ({
            std___format___float_formatter_wchar_t_::_M_convert_4_long_double(
                LvalueRef::bind(this.clone()),
                text.clone(),
                value,
                (precision as i32),
            )
        }));
        if ((field!(field!(this, _M_spec), type_).read() as i32) >= (('A' as i8) as i32))
            && ((field!(field!(this, _M_spec), type_).read() as i32) <= (('G' as i8) as i32))
        {
            {
                let __begin4: Value<RandomAccessIterator<i8>> =
                    Rc::new(RefCell::new(RandomAccessIterator::Vec((text.decay()))));
                let __end4: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
                    RandomAccessIterator::Vec((text.decay()).to_last()),
                ));
                'loop_: for _ in Iterator::new(
                    (__begin4.as_pointer()).bind_lvalue(),
                    (__end4.as_pointer()).bind_lvalue_const(),
                ) {
                    let c: Ptr<i8> =
                        (Indirection::indirection((__begin4.as_pointer()).bind_lvalue_const()))
                            .as_pointer();
                    if (((c.read()) as i32) >= (('a' as i8) as i32))
                        && (((c.read()) as i32) <= (('z' as i8) as i32))
                    {
                        c.write(
                            (((((c.read()) as i32) - (('a' as i8) as i32)) + (('A' as i8) as i32))
                                as i8),
                        );
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && (((field!(field!(this, _M_spec), sign).read() as i32) == (('+' as i8) as i32))
                || ((field!(field!(this, _M_spec), sign).read() as i32) == ((' ' as i8) as i32)))
        {
            {
                temporary!(__tmp_51: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __v: Value<RandomAccessIterator<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    ({
                        temporary!(
                            __tmp_51,
                            Constructor::construct(
                                (__tmp_51.as_pointer()),
                                (((Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                    (text.decay())
                                ))))
                                .as_pointer())
                                .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_83(
                            __v.as_pointer(),
                            LvalueRef::bind(text.as_pointer()),
                            ParameterObject::bind(__tmp_51.as_pointer()),
                            field!(field!(this, _M_spec), sign).read(),
                        )
                    });
                }
            };
        }
        let mut prefix: usize = (((!((*text.borrow()).len() <= 1))
            && ((({ (*text.borrow())[0_usize] } as i32) == (('-' as i8) as i32))
                || (({ (*text.borrow())[0_usize] } as i32) == (('+' as i8) as i32))
                || (({ (*text.borrow())[0_usize] } as i32) == ((' ' as i8) as i32))))
            as usize);
        if (field!(field!(this, _M_spec), alternate).read()) && ((value).is_finite()) {
            ({
                std___format___float_formatter_wchar_t_::_M_complete(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(text.as_pointer()),
                    prefix,
                    precision,
                )
            });
        }
        return ({
            __write_number_53(
                ({ basic_string_convert_50(LvalueRef::bind(text.as_pointer())) }),
                prefix,
                (value).is_finite(),
                LvalueRef::bind((context).clone()),
                LvalueRef::bind(field_ptr!(this, _M_spec)),
            )
        });
    }
    fn _M_convert_4_float(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        mut value: f32,
        mut precision: i32,
    ) {
        let this = this.const_cast();
        let mut type_: i8 =
            ({ std___format___float_formatter_wchar_t_::_M_type(LvalueRef::bind(this.clone())) });
        let mut format: std_chars_format = if ((type_ as i32) == (('a' as i8) as i32)) {
            std_chars_format_hex
        } else {
            if ((type_ as i32) == (('e' as i8) as i32)) {
                std_chars_format_scientific
            } else {
                if ((type_ as i32) == (('f' as i8) as i32)) {
                    std_chars_format_fixed
                } else {
                    std_chars_format_general
                }
            }
        };
        let text: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_text = DestroyGuard::new(&text);
        {
            let mut size: usize = 64_usize;
            'loop_: while true {
                'for_body: {
                    text.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).resize((size) as usize, 0);
                        (*__b0).push(0)
                    });
                    let mut begin: Ptr<i8> = (text.decay());
                    let mut end: Ptr<i8> = begin.offset((size) as isize);
                    let mut result: std_to_chars_result =
                        if (field!(field!(this, _M_spec), has_precision).read())
                            || (((type_ as i32) != 0) && ((type_ as i32) != (('a' as i8) as i32)))
                        {
                            ({
                                to_chars_29(
                                    (begin).clone(),
                                    (end).clone(),
                                    value,
                                    format,
                                    precision,
                                )
                            })
                        } else {
                            if ((type_ as i32) == (('a' as i8) as i32)) {
                                ({ to_chars_28((begin).clone(), (end).clone(), value, format) })
                            } else {
                                ({ to_chars_27((begin).clone(), (end).clone(), value) })
                            }
                        };
                    if (result.ec == <std_errc>::default()) {
                        {
                            let mut __tmp_52 =
                                { ((((result.ptr).clone() - (begin).clone()) as i64) as usize) };
                            text.with_mut(|__b0| {
                                (*__b0).pop();
                                (*__b0).resize((__tmp_52) as usize, 0);
                                (*__b0).push(0)
                            })
                        };
                        __return.write((*text.borrow_mut()).take_chars());
                        return;
                    }
                }
                size = { (size).wrapping_mul(4_usize) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _M_convert_4_double(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        mut value: f64,
        mut precision: i32,
    ) {
        let this = this.const_cast();
        let mut type_: i8 =
            ({ std___format___float_formatter_wchar_t_::_M_type(LvalueRef::bind(this.clone())) });
        let mut format: std_chars_format = if ((type_ as i32) == (('a' as i8) as i32)) {
            std_chars_format_hex
        } else {
            if ((type_ as i32) == (('e' as i8) as i32)) {
                std_chars_format_scientific
            } else {
                if ((type_ as i32) == (('f' as i8) as i32)) {
                    std_chars_format_fixed
                } else {
                    std_chars_format_general
                }
            }
        };
        let text: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_text = DestroyGuard::new(&text);
        {
            let mut size: usize = 64_usize;
            'loop_: while true {
                'for_body: {
                    text.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).resize((size) as usize, 0);
                        (*__b0).push(0)
                    });
                    let mut begin: Ptr<i8> = (text.decay());
                    let mut end: Ptr<i8> = begin.offset((size) as isize);
                    let mut result: std_to_chars_result =
                        if (field!(field!(this, _M_spec), has_precision).read())
                            || (((type_ as i32) != 0) && ((type_ as i32) != (('a' as i8) as i32)))
                        {
                            ({
                                to_chars_32(
                                    (begin).clone(),
                                    (end).clone(),
                                    value,
                                    format,
                                    precision,
                                )
                            })
                        } else {
                            if ((type_ as i32) == (('a' as i8) as i32)) {
                                ({ to_chars_31((begin).clone(), (end).clone(), value, format) })
                            } else {
                                ({ to_chars_30((begin).clone(), (end).clone(), value) })
                            }
                        };
                    if (result.ec == <std_errc>::default()) {
                        {
                            let mut __tmp_53 =
                                { ((((result.ptr).clone() - (begin).clone()) as i64) as usize) };
                            text.with_mut(|__b0| {
                                (*__b0).pop();
                                (*__b0).resize((__tmp_53) as usize, 0);
                                (*__b0).push(0)
                            })
                        };
                        __return.write((*text.borrow_mut()).take_chars());
                        return;
                    }
                }
                size = { (size).wrapping_mul(4_usize) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _M_convert_4_long_double(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        mut value: f64,
        mut precision: i32,
    ) {
        let this = this.const_cast();
        let mut type_: i8 =
            ({ std___format___float_formatter_wchar_t_::_M_type(LvalueRef::bind(this.clone())) });
        let mut format: std_chars_format = if ((type_ as i32) == (('a' as i8) as i32)) {
            std_chars_format_hex
        } else {
            if ((type_ as i32) == (('e' as i8) as i32)) {
                std_chars_format_scientific
            } else {
                if ((type_ as i32) == (('f' as i8) as i32)) {
                    std_chars_format_fixed
                } else {
                    std_chars_format_general
                }
            }
        };
        let text: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_text = DestroyGuard::new(&text);
        {
            let mut size: usize = 64_usize;
            'loop_: while true {
                'for_body: {
                    text.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).resize((size) as usize, 0);
                        (*__b0).push(0)
                    });
                    let mut begin: Ptr<i8> = (text.decay());
                    let mut end: Ptr<i8> = begin.offset((size) as isize);
                    let mut result: std_to_chars_result =
                        if (field!(field!(this, _M_spec), has_precision).read())
                            || (((type_ as i32) != 0) && ((type_ as i32) != (('a' as i8) as i32)))
                        {
                            ({
                                to_chars_35(
                                    (begin).clone(),
                                    (end).clone(),
                                    value,
                                    format,
                                    precision,
                                )
                            })
                        } else {
                            if ((type_ as i32) == (('a' as i8) as i32)) {
                                ({ to_chars_34((begin).clone(), (end).clone(), value, format) })
                            } else {
                                ({ to_chars_33((begin).clone(), (end).clone(), value) })
                            }
                        };
                    if (result.ec == <std_errc>::default()) {
                        {
                            let mut __tmp_54 =
                                { ((((result.ptr).clone() - (begin).clone()) as i64) as usize) };
                            text.with_mut(|__b0| {
                                (*__b0).pop();
                                (*__b0).resize((__tmp_54) as usize, 0);
                                (*__b0).push(0)
                            })
                        };
                        __return.write((*text.borrow_mut()).take_chars());
                        return;
                    }
                }
                size = { (size).wrapping_mul(4_usize) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl Default for std___format___float_formatter_wchar_t_ {
    fn default() -> Self {
        {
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
pub fn visit_format_arg_84(
    visitor: RvalueRef<FnPtr<Generic>>,
    arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
) {
    let visitor = visitor.as_pointer();
    let arg : Value<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >  = Rc::new(RefCell::new(arg)) ;
    ({
        std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_M_visit_4_class__lambda_at_format_library_cpp_138_7_ ( LvalueRef::bind(arg .as_pointer() ) , RvalueRef ::bind ( (visitor ).clone() ) , )
    });
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(112)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { #[offset(0)] #[byte_size(112)] #[array_len(1)] pub _M_args : Box<[ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]> , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { fn default() -> Self { { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : (0..1).map(|_| <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default()).collect::<Box<[std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]>>() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(224)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { #[offset(0)] #[byte_size(224)] #[array_len(2)] pub _M_args : Box<[ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]> , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { fn default() -> Self { { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : (0..2).map(|_| <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default()).collect::<Box<[std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]>>() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(112)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ { #[offset(0)] #[byte_size(112)] #[array_len(1)] pub _M_args : Box<[ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]> , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ { fn default() -> Self { { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ { _M_args : (0..1).map(|_| <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default()).collect::<Box<[std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]>>() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(448)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ { #[offset(0)] #[byte_size(448)] #[array_len(4)] pub _M_args : Box<[ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]> , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ { fn default() -> Self { { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ { _M_args : (0..4).map(|_| <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default()).collect::<Box<[std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]>>() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1008)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___9_ { #[offset(0)] #[byte_size(1008)] #[array_len(9)] pub _M_args : Box<[ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]> , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___9_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___9_ { fn default() -> Self { { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___9_ { _M_args : (0..9).map(|_| <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default()).collect::<Box<[std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]>>() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1232)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___11_ { #[offset(0)] #[byte_size(1232)] #[array_len(11)] pub _M_args : Box<[ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]> , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___11_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___11_ { fn default() -> Self { { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___11_ { _M_args : (0..11).map(|_| <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default()).collect::<Box<[std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]>>() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(560)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_ { #[offset(0)] #[byte_size(560)] #[array_len(5)] pub _M_args : Box<[ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]> , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_ { fn default() -> Self { { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_ { _M_args : (0..5).map(|_| <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default()).collect::<Box<[std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]>>() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(672)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___6_ { #[offset(0)] #[byte_size(672)] #[array_len(6)] pub _M_args : Box<[ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]> , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___6_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___6_ { fn default() -> Self { { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___6_ { _M_args : (0..6).map(|_| <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default()).collect::<Box<[std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]>>() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(784)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___7_ { #[offset(0)] #[byte_size(784)] #[array_len(7)] pub _M_args : Box<[ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]> , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___7_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___7_ { fn default() -> Self { { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___7_ { _M_args : (0..7).map(|_| <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default()).collect::<Box<[std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]>>() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(336)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___3_ { #[offset(0)] #[byte_size(336)] #[array_len(3)] pub _M_args : Box<[ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]> , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___3_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___3_ { fn default() -> Self { { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___3_ { _M_args : (0..3).map(|_| <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default()).collect::<Box<[std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ]>>() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(336)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t___3_ { #[offset(0)] #[byte_size(336)] #[array_len(3)] pub _M_args : Box<[ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ ]> , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t___3_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t___3_ { fn default() -> Self { { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t___3_ { _M_args : (0..3).map(|_| <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ >::default()).collect::<Box<[std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ ]>>() , } } } }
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
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { }pub fn make_format_args_85 ( args: LvalueRef<Vec<i8> >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = args.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_class_std_basic_string_char_ ( LvalueRef ::bind ( (args ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_86 ( args_0: LvalueRef<Const<i32 >>, args_1: LvalueRef<Const<i32 >>, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = args_0.const_cast();
    let args_1 = args_1.const_cast();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_int ( LvalueRef ::bind ( (args_0 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_int ( LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_87 ( ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_{
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ { _M_args : Box::<[_]>::from( [ <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() , ] ) , } ;
}pub fn make_format_args_88 ( args_0: LvalueRef<i32 >, args_1: LvalueRef<i32 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_0 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_89 ( args_0 : Ptr< i8 > , args_1: LvalueRef<i8 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_1 = args_1.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr2arr ( (args_0 ).clone() , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_char ( LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_90 ( args_0: LvalueRef<bool >, args_1: LvalueRef<i8 >, args_2 : Ptr< i8 > , args_3: LvalueRef<Vec<i8> >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_{
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_3 = args_3.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3__Bool ( LvalueRef ::bind ( (args_0 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_char ( LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr4arr ( (args_2 ).clone() , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_class_std_basic_string_char_ ( LvalueRef ::bind ( (args_3 ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_91 ( args_0: LvalueRef<i32 >, args_1: LvalueRef<i32 >, args_2: LvalueRef<i32 >, args_3: LvalueRef<i32 >, args_4: LvalueRef<i32 >, args_5: LvalueRef<i32 >, args_6: LvalueRef<i32 >, args_7: LvalueRef<i32 >, args_8: LvalueRef<i32 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___9_{
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    let args_5 = args_5.as_pointer();
    let args_6 = args_6.as_pointer();
    let args_7 = args_7.as_pointer();
    let args_8 = args_8.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___9_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_0 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_3 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_4 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_5 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_6 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_7 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_8 ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_92 ( args_0: LvalueRef<i32 >, args_1: LvalueRef<i32 >, args_2: LvalueRef<i32 >, args_3: LvalueRef<i32 >, args_4: LvalueRef<i32 >, args_5: LvalueRef<i32 >, args_6: LvalueRef<i32 >, args_7: LvalueRef<i32 >, args_8: LvalueRef<i32 >, args_9: LvalueRef<i32 >, args_10: LvalueRef<i32 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___11_{
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    let args_5 = args_5.as_pointer();
    let args_6 = args_6.as_pointer();
    let args_7 = args_7.as_pointer();
    let args_8 = args_8.as_pointer();
    let args_9 = args_9.as_pointer();
    let args_10 = args_10.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___11_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_0 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_3 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_4 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_5 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_6 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_7 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_8 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_9 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_10 ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_93 ( args_0: LvalueRef<i8 >, args_1: LvalueRef<i8 >, args_2: LvalueRef<i8 >, args_3: LvalueRef<i8 >, args_4: LvalueRef<i8 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_{
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_char ( LvalueRef ::bind ( (args_0 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_char ( LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_char ( LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_char ( LvalueRef ::bind ( (args_3 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_char ( LvalueRef ::bind ( (args_4 ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_94 ( args_0: LvalueRef<bool >, args_1: LvalueRef<bool >, args_2: LvalueRef<bool >, args_3: LvalueRef<bool >, args_4: LvalueRef<bool >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_{
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3__Bool ( LvalueRef ::bind ( (args_0 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3__Bool ( LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3__Bool ( LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3__Bool ( LvalueRef ::bind ( (args_3 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3__Bool ( LvalueRef ::bind ( (args_4 ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_95 ( args_0: LvalueRef<i64 >, args_1: LvalueRef<u64 >, args_2: LvalueRef<i32 >, args_3: LvalueRef<i16 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_{
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_long_long ( LvalueRef ::bind ( (args_0 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_unsigned_long_long ( LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_short ( LvalueRef ::bind ( (args_3 ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_96 ( args_0: LvalueRef<u8 >, args_1: LvalueRef<i8 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_unsigned_char ( LvalueRef ::bind ( (args_0 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_signed_char ( LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_97 ( args_0: LvalueRef<f64 >, args_1: LvalueRef<f32 >, args_2: LvalueRef<f64 >, args_3: LvalueRef<f64 >, args_4: LvalueRef<f64 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_{
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_0 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_float ( LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_3 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_4 ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_98 ( args_0: LvalueRef<f64 >, args_1: LvalueRef<f64 >, args_2: LvalueRef<f64 >, args_3: LvalueRef<f64 >, args_4: LvalueRef<f64 >, args_5: LvalueRef<f64 >, args_6: LvalueRef<f64 >, args_7: LvalueRef<f64 >, args_8: LvalueRef<f64 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___9_{
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    let args_5 = args_5.as_pointer();
    let args_6 = args_6.as_pointer();
    let args_7 = args_7.as_pointer();
    let args_8 = args_8.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___9_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_0 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_3 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_4 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_5 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_6 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_7 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_8 ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_99 ( args_0: LvalueRef<f64 >, args_1: LvalueRef<f64 >, args_2: LvalueRef<i32 >, args_3: LvalueRef<f64 >, args_4: LvalueRef<f64 >, args_5: LvalueRef<f64 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___6_{
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    let args_5 = args_5.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___6_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_0 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_3 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_4 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_5 ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_100 ( args_0: LvalueRef<f64 >, args_1: LvalueRef<f64 >, args_2: LvalueRef<f64 >, args_3: LvalueRef<f64 >, args_4: LvalueRef<f64 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_{
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_0 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_3 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_4 ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_101 ( args_0: LvalueRef<i32 >, args_1: LvalueRef<i32 >, args_2: LvalueRef<f64 >, args_3: LvalueRef<i32 >, args_4: LvalueRef<f64 >, args_5: LvalueRef<i32 >, args_6: LvalueRef<i32 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___7_{
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    let args_5 = args_5.as_pointer();
    let args_6 = args_6.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___7_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_0 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_3 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_4 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_5 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_6 ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_102 ( args_0: LvalueRef<i32 >, args_1: LvalueRef<i32 >, args_2: LvalueRef<f64 >, args_3: LvalueRef<i32 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_{
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_0 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_3 ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_103 ( args_0 : Ptr< i8 > , args_1 : Ptr< i8 > , args_2 : Ptr< i8 > , args_3 : Ptr< i8 > , args_4 : Ptr< i8 > , args_5 : Ptr< i8 > , args_6 : Ptr< i8 > , ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___7_{
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___7_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr4arr ( (args_0 ).clone() , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr4arr ( (args_1 ).clone() , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr4arr ( (args_2 ).clone() , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr4arr ( (args_3 ).clone() , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr7arr ( (args_4 ).clone() , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr7arr ( (args_5 ).clone() , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr2arr ( (args_6 ).clone() , ) } ) , ] ) , } ;
}pub fn make_format_args_104 ( args_0: LvalueRef<AnyPtr >, args_1: LvalueRef<AnyPtr >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_nullptr_t ( LvalueRef ::bind ( (args_0 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_void_ptr ( LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_105 ( args_0: LvalueRef<Point >, args_1: LvalueRef<Point >, args_2: LvalueRef<Color >, args_3: LvalueRef<Color >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_{
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_struct_Point ( LvalueRef ::bind ( (args_0 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_struct_Point ( LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_enum_Color ( LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_enum_Color ( LvalueRef ::bind ( (args_3 ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_106 ( args_0: LvalueRef<Hex >, args_1: LvalueRef<Hex >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_struct_Hex ( LvalueRef ::bind ( (args_0 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_struct_Hex ( LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_107 ( args_0 : Ptr< i8 > , args_1: LvalueRef<i32 >, args_2 : Ptr< i8 > , args_3 : Ptr< i8 > , ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_{
    let args_1 = args_1.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr3arr ( (args_0 ).clone() , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr7arr ( (args_2 ).clone() , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr10arr ( (args_3 ).clone() , ) } ) , ] ) , } ;
}pub fn make_format_args_108 ( args_0: LvalueRef<i128 >, args_1: LvalueRef<u128 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3___int128 ( LvalueRef ::bind ( (args_0 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_unsigned___int128 ( LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_109 ( args_0: LvalueRef<i32 >, args_1: LvalueRef<bool >, args_2: LvalueRef<f64 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___3_{
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___3_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_0 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3__Bool ( LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_110 ( args: LvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = args.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_class_std_basic_string_view_char_ ( LvalueRef ::bind ( (args ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_111 ( args: LvalueRef<i32 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = args.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_112 ( args: LvalueRef<f64 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = args.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_113 ( args: LvalueRef<Ptr< i8 > >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = args.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_char_ptr ( LvalueRef ::bind ( (args ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_114 ( args_0: LvalueRef<i32 >, args_1: LvalueRef<Ptr< i8 > >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( (args_0 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_char_ptr ( LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_115 ( args: LvalueRef<bool >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = args.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3__Bool ( LvalueRef ::bind ( (args ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_116 ( args: LvalueRef<i8 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = args.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_char ( LvalueRef ::bind ( (args ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_117 ( args_0: LvalueRef<f64 >, args_1: LvalueRef<f64 >, args_2: LvalueRef<f64 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___3_{
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___3_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_0 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_format_args_118 ( args_0: LvalueRef<f64 >, args_1: LvalueRef<f64 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_0 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) , ] ) , } ;
}pub fn make_wformat_args_119 ( args_0: LvalueRef<i32 >, args_1 : Ptr< i32 > , args_2: LvalueRef<f64 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t___3_{
    let args_0 = args_0.as_pointer();
    let args_2 = args_2.as_pointer();
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t___3_ { _M_args : Box::<[_]>::from( [ ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_S_make_3_int ( LvalueRef ::bind ( (args_0 ).clone() ) , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_S_make_3_const_wchar_tarr3arr ( (args_1 ).clone() , ) } ) , ( { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_S_make_3_double ( LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) , ] ) , } ;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___format___runtime_string_char_ {
    #[offset(0)]
    #[byte_size(16)]
    pub _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std___format___runtime_string_char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___format___runtime_string_char_ {
    fn default() -> Self {
        {
            std___format___runtime_string_char_ {
                _M_text: <std_basic_string_view_char__std_char_traits_char__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___format___runtime_string_wchar_t_ {
    #[offset(0)]
    #[byte_size(16)]
    pub _M_text: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
}
impl std___format___runtime_string_wchar_t_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___format___runtime_string_wchar_t_ {
    fn default() -> Self {
        {
            std___format___runtime_string_wchar_t_ {
                _M_text: <std_basic_string_view_wchar_t__std_char_traits_wchar_t__>::default(),
            }
        }
    }
}
pub fn __format_to_120(
    out: LvalueRef<Vec<i8>>,
    mut format: std_basic_string_view_char__std_char_traits_char__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
) {
    let out = out.as_pointer();
    object!(
        parse,
        std_basic_format_parse_context_char_::constructor_1((format).clone(), 0_usize)
    );
    object!(context, std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::constructor_1((args ).clone() , ( { back_inserter_0 ( LvalueRef ::bind ( (out ).clone() ) , ) } ) ));
    'loop_: while (({
        std_basic_format_parse_context_char_::begin(LvalueRef::bind(parse.as_pointer()))
    }) != ({
        std_basic_format_parse_context_char_::end(LvalueRef::bind(parse.as_pointer()))
    })) {
        let mut it: Ptr<i8> =
            ({ std_basic_format_parse_context_char_::begin(LvalueRef::bind(parse.as_pointer())) });
        let mut c: i8 = (it.read());
        if ((c as i32) != (('{' as i8) as i32)) && ((c as i32) != (('}' as i8) as i32)) {
            {
                let mut __tmp_55 = { c };
                out.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push((__tmp_55));
                    (*__b0).push(0)
                })
            };
            ({
                std_basic_format_parse_context_char_::advance_to(
                    LvalueRef::bind(parse.as_pointer()),
                    it.offset((1) as isize),
                )
            });
            continue 'loop_;
        }
        it.prefix_inc();
        if ({ (it).clone() } != {
            ({ std_basic_format_parse_context_char_::end(LvalueRef::bind(parse.as_pointer())) })
        }) && ({ ((it.read()) as i32) } == { (c as i32) })
        {
            {
                let mut __tmp_56 = { c };
                out.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push((__tmp_56));
                    (*__b0).push(0)
                })
            };
            ({
                std_basic_format_parse_context_char_::advance_to(
                    LvalueRef::bind(parse.as_pointer()),
                    it.offset((1) as isize),
                )
            });
            continue 'loop_;
        }
        if ((c as i32) == (('}' as i8) as i32)) {
            ({
                __throw_format_error_47(Ptr::<i8>::from_string_literal(
                    b"format error: unmatched \'}\' in format string",
                ))
            });
        }
        if {
            temporary!(__tmp_57: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                ({
                    std_basic_string_view_char__std_char_traits_char__::find_45(
                        LvalueRef::bind(temporary!(
                            __tmp_57,
                            std_basic_string_view_char__std_char_traits_char__::constructor_5_1(
                                __tmp_57.as_pointer(),
                                (it).clone(),
                                ({
                                    std_basic_format_parse_context_char_::end(LvalueRef::bind(
                                        parse.as_pointer(),
                                    ))
                                })
                            )
                        )),
                        ('}' as i8),
                        0_usize,
                    )
                })
            } == { (18446744073709551615 as usize) })
        } {
            ({ __unmatched_left_brace_62() });
        }
        let mut id: usize = 0_usize;
        if (((it.read()) as i32) == (('}' as i8) as i32))
            || (((it.read()) as i32) == ((':' as i8) as i32))
        {
            id = ({
                std_basic_format_parse_context_char_::next_arg_id(LvalueRef::bind(
                    parse.as_pointer(),
                ))
            });
        } else {
            ({
                std_basic_format_parse_context_char_::advance_to(
                    LvalueRef::bind(parse.as_pointer()),
                    (it).clone(),
                )
            });
            object!(
                parser,
                std___format___spec_parser_char_::constructor_1(LvalueRef::bind(
                    parse.as_pointer()
                ))
            );
            id = ({
                std___format___spec_parser_char_::arg_id(LvalueRef::bind(parser.as_pointer()))
            });
            it = { (*parser.borrow()).first.clone() };
            if ({ (it).clone() } == {
                ({ std_basic_format_parse_context_char_::end(LvalueRef::bind(parse.as_pointer())) })
            }) || ((((it.read()) as i32) != (('}' as i8) as i32))
                && (((it.read()) as i32) != ((':' as i8) as i32)))
            {
                ({ __invalid_arg_id_54() });
            }
        }
        if (((it.read()) as i32) == ((':' as i8) as i32)) {
            it.prefix_inc();
        }
        ({
            std_basic_format_parse_context_char_::advance_to(
                LvalueRef::bind(parse.as_pointer()),
                (it).clone(),
            )
        });
        {
            temporary!(__tmp_58: Value<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_M_format ( LvalueRef::bind(temporary!(__tmp_58 = Rc::new(RefCell::new(( { std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::arg ( LvalueRef::bind(context .as_pointer() ) , id , ) } ) )))) , LvalueRef ::bind ( parse .as_pointer() ) , LvalueRef ::bind ( context .as_pointer() ) , )
            })
        };
        if (({ std_basic_format_parse_context_char_::begin(LvalueRef::bind(parse.as_pointer())) })
            == ({ std_basic_format_parse_context_char_::end(LvalueRef::bind(parse.as_pointer())) }))
            || (((({
                std_basic_format_parse_context_char_::begin(LvalueRef::bind(parse.as_pointer()))
            })
            .read()) as i32)
                != (('}' as i8) as i32))
        {
            ({ __unmatched_left_brace_62() });
        }
        ({
            std_basic_format_parse_context_char_::advance_to(
                LvalueRef::bind(parse.as_pointer()),
                ({
                    std_basic_format_parse_context_char_::begin(LvalueRef::bind(parse.as_pointer()))
                })
                .offset((1) as isize),
            )
        });
    }
}
pub fn __format_to_121(
    out: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    mut format: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__,
) {
    let out = out.as_pointer();
    object!(
        parse,
        std_basic_format_parse_context_wchar_t_::constructor_1((format).clone(), 0_usize)
    );
    object!(context, std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::constructor_1((args ).clone() , ( { back_inserter_2 ( LvalueRef ::bind ( (out ).clone() ) , ) } ) ));
    'loop_: while (({
        std_basic_format_parse_context_wchar_t_::begin(LvalueRef::bind(parse.as_pointer()))
    }) != ({
        std_basic_format_parse_context_wchar_t_::end(LvalueRef::bind(parse.as_pointer()))
    })) {
        let mut it: Ptr<i32> = ({
            std_basic_format_parse_context_wchar_t_::begin(LvalueRef::bind(parse.as_pointer()))
        });
        let mut c: i32 = (it.read());
        if (c != (('{' as i8) as i32)) && (c != (('}' as i8) as i32)) {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind((out ).clone()) , c , )
            });
            ({
                std_basic_format_parse_context_wchar_t_::advance_to(
                    LvalueRef::bind(parse.as_pointer()),
                    it.offset((1) as isize),
                )
            });
            continue 'loop_;
        }
        it.prefix_inc();
        if ({ (it).clone() } != {
            ({ std_basic_format_parse_context_wchar_t_::end(LvalueRef::bind(parse.as_pointer())) })
        }) && ({ (it.read()) } == { c })
        {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind((out ).clone()) , c , )
            });
            ({
                std_basic_format_parse_context_wchar_t_::advance_to(
                    LvalueRef::bind(parse.as_pointer()),
                    it.offset((1) as isize),
                )
            });
            continue 'loop_;
        }
        if (c == (('}' as i8) as i32)) {
            ({
                __throw_format_error_47(Ptr::<i8>::from_string_literal(
                    b"format error: unmatched \'}\' in format string",
                ))
            });
        }
        if {
            temporary!(__tmp_59: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                ({
                    std_basic_string_view_wchar_t__std_char_traits_wchar_t__::find_45 ( LvalueRef::bind(temporary!(__tmp_59, std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_5_1(__tmp_59.as_pointer(), (it ).clone() , ( { std_basic_format_parse_context_wchar_t_::end ( LvalueRef::bind(parse .as_pointer() ) , ) } ) ) )) , ( ( '}' as i8 ) as i32 ) , 0_usize , )
                })
            } == { (18446744073709551615 as usize) })
        } {
            ({ __unmatched_left_brace_62() });
        }
        let mut id: usize = 0_usize;
        if ((it.read()) == (('}' as i8) as i32)) || ((it.read()) == ((':' as i8) as i32)) {
            id = ({
                std_basic_format_parse_context_wchar_t_::next_arg_id(LvalueRef::bind(
                    parse.as_pointer(),
                ))
            });
        } else {
            ({
                std_basic_format_parse_context_wchar_t_::advance_to(
                    LvalueRef::bind(parse.as_pointer()),
                    (it).clone(),
                )
            });
            object!(
                parser,
                std___format___spec_parser_wchar_t_::constructor_1(LvalueRef::bind(
                    parse.as_pointer()
                ))
            );
            id = ({
                std___format___spec_parser_wchar_t_::arg_id(LvalueRef::bind(parser.as_pointer()))
            });
            it = { (*parser.borrow()).first.clone() };
            if ({ (it).clone() } == {
                ({
                    std_basic_format_parse_context_wchar_t_::end(LvalueRef::bind(
                        parse.as_pointer(),
                    ))
                })
            }) || (((it.read()) != (('}' as i8) as i32))
                && ((it.read()) != ((':' as i8) as i32)))
            {
                ({ __invalid_arg_id_54() });
            }
        }
        if ((it.read()) == ((':' as i8) as i32)) {
            it.prefix_inc();
        }
        ({
            std_basic_format_parse_context_wchar_t_::advance_to(
                LvalueRef::bind(parse.as_pointer()),
                (it).clone(),
            )
        });
        {
            temporary!(__tmp_60: Value<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_M_format ( LvalueRef::bind(temporary!(__tmp_60 = Rc::new(RefCell::new(( { std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::arg ( LvalueRef::bind(context .as_pointer() ) , id , ) } ) )))) , LvalueRef ::bind ( parse .as_pointer() ) , LvalueRef ::bind ( context .as_pointer() ) , )
            })
        };
        if (({
            std_basic_format_parse_context_wchar_t_::begin(LvalueRef::bind(parse.as_pointer()))
        }) == ({
            std_basic_format_parse_context_wchar_t_::end(LvalueRef::bind(parse.as_pointer()))
        })) || ((({
            std_basic_format_parse_context_wchar_t_::begin(LvalueRef::bind(parse.as_pointer()))
        })
        .read())
            != (('}' as i8) as i32))
        {
            ({ __unmatched_left_brace_62() });
        }
        ({
            std_basic_format_parse_context_wchar_t_::advance_to(
                LvalueRef::bind(parse.as_pointer()),
                ({
                    std_basic_format_parse_context_wchar_t_::begin(LvalueRef::bind(
                        parse.as_pointer(),
                    ))
                })
                .offset((1) as isize),
            )
        });
    }
}
pub fn __copy_122(
    text: LvalueRef<Const<Vec<i8>>>,
    out : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let text = text.const_cast();
    let out : Value<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ >  = Rc::new(RefCell::new(out)) ;
    {
        let __begin0: Value<RandomAccessIterator<i8>> =
            Rc::new(RefCell::new(RandomAccessIterator::Vec((text.decay()))));
        let __end0: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
            RandomAccessIterator::Vec((text.decay()).to_last()),
        ));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let c: Value<i8> = Rc::new(RefCell::new(
                ((Indirection::indirection((__begin0.as_pointer()).bind_lvalue_const()))
                    .const_cast()
                    .read()),
            ));
            std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_2 ( LvalueRef::bind((( { std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( c .as_pointer() ) , ) ;
            std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_inc_5 ( LvalueRef::bind(out .as_pointer() ) , ) ;
        }
    }
    return (*out.borrow()).clone();
}
pub fn __copy_123(
    text: LvalueRef<Const<Vec<i8>>>,
    out: std_back_insert_iterator_std_vector_char__std_allocator_char___,
) -> std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    let text = text.const_cast();
    let out: Value<std_back_insert_iterator_std_vector_char__std_allocator_char___> =
        Rc::new(RefCell::new(out));
    {
        let __begin0: Value<RandomAccessIterator<i8>> =
            Rc::new(RefCell::new(RandomAccessIterator::Vec((text.decay()))));
        let __end0: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
            RandomAccessIterator::Vec((text.decay()).to_last()),
        ));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let c: Value<i8> = Rc::new(RefCell::new(
                ((Indirection::indirection((__begin0.as_pointer()).bind_lvalue_const()))
                    .const_cast()
                    .read()),
            ));
            std_back_insert_iterator_std_vector_char__std_allocator_char___ :: operator_assign_2 ( LvalueRef::bind((( { std_back_insert_iterator_std_vector_char__std_allocator_char___ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( c .as_pointer() ) , ) ;
            std_back_insert_iterator_std_vector_char__std_allocator_char___::operator_inc_5(
                LvalueRef::bind(out.as_pointer()),
            );
        }
    }
    return (*out.borrow()).clone();
}
pub fn __copy_124(text: LvalueRef<Const<Vec<i8>>>, mut out: Ptr<i8>) -> Ptr<i8> {
    let text = text.const_cast();
    {
        let __begin0: Value<RandomAccessIterator<i8>> =
            Rc::new(RefCell::new(RandomAccessIterator::Vec((text.decay()))));
        let __end0: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
            RandomAccessIterator::Vec((text.decay()).to_last()),
        ));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let mut c: i8 =
                ((Indirection::indirection((__begin0.as_pointer()).bind_lvalue_const()))
                    .const_cast()
                    .read());
            out.write(c);
            out.prefix_inc();
        }
    }
    return out;
}
impl std_basic_format_string_char__const_int_ref__const_int_ref_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
impl std_basic_format_string_char__const_int_ref__const_int_ref_ {
    pub fn constructor_1_2(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__const_int_ref__const_int_ref_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__const_int_ref__const_int_ref_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__int__int_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
impl std_basic_format_string_char__int__int_ {
    pub fn constructor_1_2(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__int__int_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__int__int_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__const_char__ref_arr2arr__char_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__const_char__ref_arr2arr__char_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__const_char__ref_arr2arr__char_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__bool__char__const_char__ref_arr4arr__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub  fn constructor_1_1(this: Ptr<Self>, text: Ptr< i8 > , ) { std_basic_string_view_char__std_char_traits_char__::constructor_4(field_ptr!(this, _M_text), (text ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__bool__char__const_char__ref_arr4arr__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__bool__char__const_char__ref_arr4arr__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub fn get ( this: LvalueRef<Const<Self>> , ) -> std_basic_string_view_char__std_char_traits_char__ { let this = this.const_cast(); return field!(this , _M_text).cloned() ;
} }
impl std_basic_format_string_char__int__int__int__int__int__int__int__int__int_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__int__int__int__int__int__int__int__int__int_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__int__int__int__int__int__int__int__int__int_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__int__int__int__int__int__int__int__int__int__int__int_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__int__int__int__int__int__int__int__int__int__int__int_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__int__int__int__int__int__int__int__int__int__int__int_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__char__char__char__char__char_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__char__char__char__char__char_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__char__char__char__char__char_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__bool__bool__bool__bool__bool_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__bool__bool__bool__bool__bool_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__bool__bool__bool__bool__bool_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__long_long__unsigned_long_long__int__short_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__long_long__unsigned_long_long__int__short_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__long_long__unsigned_long_long__int__short_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__unsigned_char__signed_char_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__unsigned_char__signed_char_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__unsigned_char__signed_char_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__double__float__double__double__double_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__double__float__double__double__double_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__double__float__double__double__double_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__double__double__double__double__double__double__double__double__double_ { pub  fn constructor_1_1(this: Ptr<Self>, text: Ptr< i8 > , ) { std_basic_string_view_char__std_char_traits_char__::constructor_4(field_ptr!(this, _M_text), (text ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__double__double__double__double__double__double__double__double__double_
{
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__double__double__double__double__double__double__double__double__double_ { pub fn get ( this: LvalueRef<Const<Self>> , ) -> std_basic_string_view_char__std_char_traits_char__ { let this = this.const_cast(); return field!(this , _M_text).cloned() ;
} }
impl std_basic_format_string_char__double__double__int__double__double__double_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__double__double__int__double__double__double_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__double__double__int__double__double__double_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__double__double__double__double__double_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
impl std_basic_format_string_char__double__double__double__double__double_ {
    pub fn constructor_1_2(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__double__double__double__double__double_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__double__double__double__double__double_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__int__int__double__int__double__int__int_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__int__int__double__int__double__int__int_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__int__int__double__int__double__int__int_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__int__int__double__int_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__int__int__double__int_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__int__int__double__int_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr7arr__const_char__ref_arr7arr__const_char__ref_arr2arr_ { pub  fn constructor_1_1(this: Ptr<Self>, text: Ptr< i8 > , ) { std_basic_string_view_char__std_char_traits_char__::constructor_4(field_ptr!(this, _M_text), (text ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr7arr__const_char__ref_arr7arr__const_char__ref_arr2arr_
{
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr7arr__const_char__ref_arr7arr__const_char__ref_arr2arr_ { pub fn get ( this: LvalueRef<Const<Self>> , ) -> std_basic_string_view_char__std_char_traits_char__ { let this = this.const_cast(); return field!(this , _M_text).cloned() ;
} }
impl std_basic_format_string_char__std_nullptr_t__void_ptr_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__std_nullptr_t__void_ptr_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__std_nullptr_t__void_ptr_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__Point__Point__Color__Color_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__Point__Point__Color__Color_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__Point__Point__Color__Color_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__Hex__Hex_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__Hex__Hex_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__Hex__Hex_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__const_char__ref_arr3arr__int__const_char__ref_arr7arr__const_char__ref_arr10arr_ { pub  fn constructor_1_1(this: Ptr<Self>, text: Ptr< i8 > , ) { std_basic_string_view_char__std_char_traits_char__::constructor_4(field_ptr!(this, _M_text), (text ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__const_char__ref_arr3arr__int__const_char__ref_arr7arr__const_char__ref_arr10arr_
{
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__const_char__ref_arr3arr__int__const_char__ref_arr7arr__const_char__ref_arr10arr_ { pub fn get ( this: LvalueRef<Const<Self>> , ) -> std_basic_string_view_char__std_char_traits_char__ { let this = this.const_cast(); return field!(this , _M_text).cloned() ;
} }
impl std_basic_format_string_char____int128__unsigned___int128_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char____int128__unsigned___int128_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char____int128__unsigned___int128_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__int__bool__double_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__int__bool__double_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__int__bool__double_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__std_basic_string_view_char__std_char_traits_char___ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__std_basic_string_view_char__std_char_traits_char___ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__std_basic_string_view_char__std_char_traits_char___ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__int_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
impl std_basic_format_string_char__int_ {
    pub fn constructor_1_2(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__int_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__int_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__double_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
impl std_basic_format_string_char__double_ {
    pub fn constructor_1_2(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__double_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__double_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_wchar_t__int__const_wchar_t__ref_arr3arr__double_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i32>) {
        std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_wchar_t__int__const_wchar_t__ref_arr3arr__double_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
}
impl std_basic_format_string_wchar_t__int__const_wchar_t__ref_arr3arr__double_ {
    pub fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__double_ref_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__double_ref_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__double_ref_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__double__double__double_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__double__double__double_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__double__double__double_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
impl std_basic_format_string_char__double__double_ {
    pub fn constructor_1_1(this: Ptr<Self>, text: Ptr<i8>) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            field_ptr!(this, _M_text),
            (text).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_format_string_char__double__double_ {
    #[offset(0)]
    #[byte_size(16)]
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__double__double_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return field!(this, _M_text).cloned();
    }
}
pub fn vformat_125(
    __return: Ptr<Vec<i8>>,
    mut format: std_basic_string_view_char__std_char_traits_char__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
) {
    let out: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_out = DestroyGuard::new(&out);
    ({
        __format_to_120(
            LvalueRef::bind(out.as_pointer()),
            (format).clone(),
            (args).clone(),
        )
    });
    __return.write((*out.borrow_mut()).take_chars());
    return;
}
pub fn vformat_126(
    __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    mut format: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__,
) {
    object!(
        out,
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
        )
    );
    ({
        __format_to_121(
            LvalueRef::bind(out.as_pointer()),
            (format).clone(),
            (args).clone(),
        )
    });
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(
        __return.clone(),
        RvalueRef::bind(out.as_pointer()),
    );
    return;
}
pub fn format_127(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__double_ref_,
    args: LvalueRef<f64>,
) {
    let args = args.as_pointer();
    let format: Value<std_basic_format_string_char__double_ref_> = Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_61: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({
                    std_basic_format_string_char__double_ref_::get(LvalueRef::bind(
                        format.as_pointer(),
                    ))
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_10(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_61 = Rc::new(RefCell::new(( { make_format_args_112 ( LvalueRef ::bind ( (args ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_128(__return: Ptr<Vec<i8>>, format: std_basic_format_string_char_) {
    let format: Value<std_basic_format_string_char_> = Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_62: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({ std_basic_format_string_char_::get(LvalueRef::bind(format.as_pointer())) }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_62 = Rc::new(RefCell::new(( { make_format_args_87 ( ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_129(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__int__int_,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
) {
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let format: Value<std_basic_format_string_char__int__int_> = Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_63: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({
                    std_basic_format_string_char__int__int_::get(LvalueRef::bind(
                        format.as_pointer(),
                    ))
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_63 = Rc::new(RefCell::new(( { make_format_args_88 ( LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_130(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__const_char__ref_arr2arr__char_,
    args_1: Ptr<i8>,
    args_2: RvalueRef<i8>,
) {
    let args_2 = args_2.as_pointer();
    let format: Value<std_basic_format_string_char__const_char__ref_arr2arr__char_> =
        Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_64: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({
                    std_basic_format_string_char__const_char__ref_arr2arr__char_::get(
                        LvalueRef::bind(format.as_pointer()),
                    )
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_64 = Rc::new(RefCell::new(( { make_format_args_89 ( (args_1 ).clone() , LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_131(
    __return: Ptr<Vec<i8>>,
    format : std_basic_format_string_char__bool__char__const_char__ref_arr4arr__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    args_1: RvalueRef<bool>,
    args_2: RvalueRef<i8>,
    args_3: Ptr<i8>,
    args_4: RvalueRef<Vec<i8>>,
) {
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_4 = args_4.as_pointer();
    let format : Value<std_basic_format_string_char__bool__char__const_char__ref_arr4arr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >  = Rc::new(RefCell::new(format)) ;
    {
        temporary!(__tmp_65: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({
                    std_basic_format_string_char__bool__char__const_char__ref_arr4arr__std_basic_string_char__std_char_traits_char___std_allocator_char___::get ( LvalueRef::bind(format .as_pointer() ) , )
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_3(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_65 = Rc::new(RefCell::new(( { make_format_args_90 ( LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , (args_3 ).clone() , LvalueRef ::bind ( (args_4 ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_132(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__int__int__int__int__int__int__int__int__int_,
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
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    let args_5 = args_5.as_pointer();
    let args_6 = args_6.as_pointer();
    let args_7 = args_7.as_pointer();
    let args_8 = args_8.as_pointer();
    let args_9 = args_9.as_pointer();
    let format: Value<std_basic_format_string_char__int__int__int__int__int__int__int__int__int_> =
        Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_66: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___9_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({
                    std_basic_format_string_char__int__int__int__int__int__int__int__int__int_::get(
                        LvalueRef::bind(format.as_pointer()),
                    )
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_4(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_66 = Rc::new(RefCell::new(( { make_format_args_91 ( LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , LvalueRef ::bind ( (args_3 ).clone() ) , LvalueRef ::bind ( (args_4 ).clone() ) , LvalueRef ::bind ( (args_5 ).clone() ) , LvalueRef ::bind ( (args_6 ).clone() ) , LvalueRef ::bind ( (args_7 ).clone() ) , LvalueRef ::bind ( (args_8 ).clone() ) , LvalueRef ::bind ( (args_9 ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_133(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__int__int__int__int__int__int__int__int__int__int__int_,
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
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    let args_5 = args_5.as_pointer();
    let args_6 = args_6.as_pointer();
    let args_7 = args_7.as_pointer();
    let args_8 = args_8.as_pointer();
    let args_9 = args_9.as_pointer();
    let args_10 = args_10.as_pointer();
    let args_11 = args_11.as_pointer();
    let format: Value<
        std_basic_format_string_char__int__int__int__int__int__int__int__int__int__int__int_,
    > = Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_67: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___11_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({
                    std_basic_format_string_char__int__int__int__int__int__int__int__int__int__int__int_::get ( LvalueRef::bind(format .as_pointer() ) , )
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_5(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_67 = Rc::new(RefCell::new(( { make_format_args_92 ( LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , LvalueRef ::bind ( (args_3 ).clone() ) , LvalueRef ::bind ( (args_4 ).clone() ) , LvalueRef ::bind ( (args_5 ).clone() ) , LvalueRef ::bind ( (args_6 ).clone() ) , LvalueRef ::bind ( (args_7 ).clone() ) , LvalueRef ::bind ( (args_8 ).clone() ) , LvalueRef ::bind ( (args_9 ).clone() ) , LvalueRef ::bind ( (args_10 ).clone() ) , LvalueRef ::bind ( (args_11 ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_134(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__char__char__char__char__char_,
    args_1: RvalueRef<i8>,
    args_2: RvalueRef<i8>,
    args_3: RvalueRef<i8>,
    args_4: RvalueRef<i8>,
    args_5: RvalueRef<i8>,
) {
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    let args_5 = args_5.as_pointer();
    let format: Value<std_basic_format_string_char__char__char__char__char__char_> =
        Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_68: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({
                    std_basic_format_string_char__char__char__char__char__char_::get(
                        LvalueRef::bind(format.as_pointer()),
                    )
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_6(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_68 = Rc::new(RefCell::new(( { make_format_args_93 ( LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , LvalueRef ::bind ( (args_3 ).clone() ) , LvalueRef ::bind ( (args_4 ).clone() ) , LvalueRef ::bind ( (args_5 ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_135(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__bool__bool__bool__bool__bool_,
    args_1: RvalueRef<bool>,
    args_2: RvalueRef<bool>,
    args_3: RvalueRef<bool>,
    args_4: RvalueRef<bool>,
    args_5: RvalueRef<bool>,
) {
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    let args_5 = args_5.as_pointer();
    let format: Value<std_basic_format_string_char__bool__bool__bool__bool__bool_> =
        Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_69: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({
                    std_basic_format_string_char__bool__bool__bool__bool__bool_::get(
                        LvalueRef::bind(format.as_pointer()),
                    )
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_6(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_69 = Rc::new(RefCell::new(( { make_format_args_94 ( LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , LvalueRef ::bind ( (args_3 ).clone() ) , LvalueRef ::bind ( (args_4 ).clone() ) , LvalueRef ::bind ( (args_5 ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_136(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__long_long__unsigned_long_long__int__short_,
    args_1: RvalueRef<i64>,
    args_2: RvalueRef<u64>,
    args_3: RvalueRef<i32>,
    args_4: RvalueRef<i16>,
) {
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    let format: Value<std_basic_format_string_char__long_long__unsigned_long_long__int__short_> =
        Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_70: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({
                    std_basic_format_string_char__long_long__unsigned_long_long__int__short_::get(
                        LvalueRef::bind(format.as_pointer()),
                    )
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_3(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_70 = Rc::new(RefCell::new(( { make_format_args_95 ( LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , LvalueRef ::bind ( (args_3 ).clone() ) , LvalueRef ::bind ( (args_4 ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_137(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__unsigned_char__signed_char_,
    args_1: RvalueRef<u8>,
    args_2: RvalueRef<i8>,
) {
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let format: Value<std_basic_format_string_char__unsigned_char__signed_char_> =
        Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_71: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({
                    std_basic_format_string_char__unsigned_char__signed_char_::get(LvalueRef::bind(
                        format.as_pointer(),
                    ))
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_71 = Rc::new(RefCell::new(( { make_format_args_96 ( LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_138(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__double__float__double__double__double_,
    args_1: RvalueRef<f64>,
    args_2: RvalueRef<f32>,
    args_3: RvalueRef<f64>,
    args_4: RvalueRef<f64>,
    args_5: RvalueRef<f64>,
) {
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    let args_5 = args_5.as_pointer();
    let format: Value<std_basic_format_string_char__double__float__double__double__double_> =
        Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_72: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({
                    std_basic_format_string_char__double__float__double__double__double_::get(
                        LvalueRef::bind(format.as_pointer()),
                    )
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_6(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_72 = Rc::new(RefCell::new(( { make_format_args_97 ( LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , LvalueRef ::bind ( (args_3 ).clone() ) , LvalueRef ::bind ( (args_4 ).clone() ) , LvalueRef ::bind ( (args_5 ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_139(
    __return: Ptr<Vec<i8>>,
    format : std_basic_format_string_char__double__double__double__double__double__double__double__double__double_,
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
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    let args_5 = args_5.as_pointer();
    let args_6 = args_6.as_pointer();
    let args_7 = args_7.as_pointer();
    let args_8 = args_8.as_pointer();
    let args_9 = args_9.as_pointer();
    let format : Value<std_basic_format_string_char__double__double__double__double__double__double__double__double__double_ >  = Rc::new(RefCell::new(format)) ;
    {
        temporary!(__tmp_73: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___9_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({
                    std_basic_format_string_char__double__double__double__double__double__double__double__double__double_::get ( LvalueRef::bind(format .as_pointer() ) , )
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_4(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_73 = Rc::new(RefCell::new(( { make_format_args_98 ( LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , LvalueRef ::bind ( (args_3 ).clone() ) , LvalueRef ::bind ( (args_4 ).clone() ) , LvalueRef ::bind ( (args_5 ).clone() ) , LvalueRef ::bind ( (args_6 ).clone() ) , LvalueRef ::bind ( (args_7 ).clone() ) , LvalueRef ::bind ( (args_8 ).clone() ) , LvalueRef ::bind ( (args_9 ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_140(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__double__double__int__double__double__double_,
    args_1: RvalueRef<f64>,
    args_2: RvalueRef<f64>,
    args_3: RvalueRef<i32>,
    args_4: RvalueRef<f64>,
    args_5: RvalueRef<f64>,
    args_6: RvalueRef<f64>,
) {
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    let args_5 = args_5.as_pointer();
    let args_6 = args_6.as_pointer();
    let format: Value<std_basic_format_string_char__double__double__int__double__double__double_> =
        Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_74: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___6_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({
                    std_basic_format_string_char__double__double__int__double__double__double_::get(
                        LvalueRef::bind(format.as_pointer()),
                    )
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_7(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_74 = Rc::new(RefCell::new(( { make_format_args_99 ( LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , LvalueRef ::bind ( (args_3 ).clone() ) , LvalueRef ::bind ( (args_4 ).clone() ) , LvalueRef ::bind ( (args_5 ).clone() ) , LvalueRef ::bind ( (args_6 ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_141(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__double__double__double__double__double_,
    args_1: RvalueRef<f64>,
    args_2: RvalueRef<f64>,
    args_3: RvalueRef<f64>,
    args_4: RvalueRef<f64>,
    args_5: RvalueRef<f64>,
) {
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    let args_5 = args_5.as_pointer();
    let format: Value<std_basic_format_string_char__double__double__double__double__double_> =
        Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_75: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___5_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({
                    std_basic_format_string_char__double__double__double__double__double_::get(
                        LvalueRef::bind(format.as_pointer()),
                    )
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_6(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_75 = Rc::new(RefCell::new(( { make_format_args_100 ( LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , LvalueRef ::bind ( (args_3 ).clone() ) , LvalueRef ::bind ( (args_4 ).clone() ) , LvalueRef ::bind ( (args_5 ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_142(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__int__int__double__int__double__int__int_,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<f64>,
    args_4: RvalueRef<i32>,
    args_5: RvalueRef<f64>,
    args_6: RvalueRef<i32>,
    args_7: RvalueRef<i32>,
) {
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    let args_5 = args_5.as_pointer();
    let args_6 = args_6.as_pointer();
    let args_7 = args_7.as_pointer();
    let format: Value<std_basic_format_string_char__int__int__double__int__double__int__int_> =
        Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_76: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___7_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({
                    std_basic_format_string_char__int__int__double__int__double__int__int_::get(
                        LvalueRef::bind(format.as_pointer()),
                    )
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_8(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_76 = Rc::new(RefCell::new(( { make_format_args_101 ( LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , LvalueRef ::bind ( (args_3 ).clone() ) , LvalueRef ::bind ( (args_4 ).clone() ) , LvalueRef ::bind ( (args_5 ).clone() ) , LvalueRef ::bind ( (args_6 ).clone() ) , LvalueRef ::bind ( (args_7 ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_143(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__int__int__double__int_,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<f64>,
    args_4: RvalueRef<i32>,
) {
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    let format: Value<std_basic_format_string_char__int__int__double__int_> =
        Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_77: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({
                    std_basic_format_string_char__int__int__double__int_::get(LvalueRef::bind(
                        format.as_pointer(),
                    ))
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_3(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_77 = Rc::new(RefCell::new(( { make_format_args_102 ( LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , LvalueRef ::bind ( (args_3 ).clone() ) , LvalueRef ::bind ( (args_4 ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_144(
    __return: Ptr<Vec<i8>>,
    format : std_basic_format_string_char__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr7arr__const_char__ref_arr7arr__const_char__ref_arr2arr_,
    args_1: Ptr<i8>,
    args_2: Ptr<i8>,
    args_3: Ptr<i8>,
    args_4: Ptr<i8>,
    args_5: Ptr<i8>,
    args_6: Ptr<i8>,
    args_7: Ptr<i8>,
) {
    let format : Value<std_basic_format_string_char__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr7arr__const_char__ref_arr7arr__const_char__ref_arr2arr_ >  = Rc::new(RefCell::new(format)) ;
    {
        temporary!(__tmp_78: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___7_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({
                    std_basic_format_string_char__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr7arr__const_char__ref_arr7arr__const_char__ref_arr2arr_::get ( LvalueRef::bind(format .as_pointer() ) , )
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_8(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_78 = Rc::new(RefCell::new(( { make_format_args_103 ( (args_1 ).clone() , (args_2 ).clone() , (args_3 ).clone() , (args_4 ).clone() , (args_5 ).clone() , (args_6 ).clone() , (args_7 ).clone() , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_145(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__std_nullptr_t__void_ptr_,
    args_1: RvalueRef<AnyPtr>,
    args_2: RvalueRef<AnyPtr>,
) {
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let format: Value<std_basic_format_string_char__std_nullptr_t__void_ptr_> =
        Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_79: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({
                    std_basic_format_string_char__std_nullptr_t__void_ptr_::get(LvalueRef::bind(
                        format.as_pointer(),
                    ))
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_79 = Rc::new(RefCell::new(( { make_format_args_104 ( LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_146(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__Point__Point__Color__Color_,
    args_1: RvalueRef<Point>,
    args_2: RvalueRef<Point>,
    args_3: RvalueRef<Color>,
    args_4: RvalueRef<Color>,
) {
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    let format: Value<std_basic_format_string_char__Point__Point__Color__Color_> =
        Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_80: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({
                    std_basic_format_string_char__Point__Point__Color__Color_::get(LvalueRef::bind(
                        format.as_pointer(),
                    ))
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_3(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_80 = Rc::new(RefCell::new(( { make_format_args_105 ( LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , LvalueRef ::bind ( (args_3 ).clone() ) , LvalueRef ::bind ( (args_4 ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_147(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__Hex__Hex_,
    args_1: RvalueRef<Hex>,
    args_2: RvalueRef<Hex>,
) {
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let format: Value<std_basic_format_string_char__Hex__Hex_> = Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_81: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({
                    std_basic_format_string_char__Hex__Hex_::get(LvalueRef::bind(
                        format.as_pointer(),
                    ))
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_81 = Rc::new(RefCell::new(( { make_format_args_106 ( LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_148(
    __return: Ptr<Vec<i8>>,
    format : std_basic_format_string_char__const_char__ref_arr3arr__int__const_char__ref_arr7arr__const_char__ref_arr10arr_,
    args_1: Ptr<i8>,
    args_2: RvalueRef<i32>,
    args_3: Ptr<i8>,
    args_4: Ptr<i8>,
) {
    let args_2 = args_2.as_pointer();
    let format : Value<std_basic_format_string_char__const_char__ref_arr3arr__int__const_char__ref_arr7arr__const_char__ref_arr10arr_ >  = Rc::new(RefCell::new(format)) ;
    {
        temporary!(__tmp_82: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___4_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({
                    std_basic_format_string_char__const_char__ref_arr3arr__int__const_char__ref_arr7arr__const_char__ref_arr10arr_::get ( LvalueRef::bind(format .as_pointer() ) , )
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_3(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_82 = Rc::new(RefCell::new(( { make_format_args_107 ( (args_1 ).clone() , LvalueRef ::bind ( (args_2 ).clone() ) , (args_3 ).clone() , (args_4 ).clone() , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_149(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char____int128__unsigned___int128_,
    args_1: RvalueRef<i128>,
    args_2: RvalueRef<u128>,
) {
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let format: Value<std_basic_format_string_char____int128__unsigned___int128_> =
        Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_83: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({
                    std_basic_format_string_char____int128__unsigned___int128_::get(
                        LvalueRef::bind(format.as_pointer()),
                    )
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_83 = Rc::new(RefCell::new(( { make_format_args_108 ( LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_150(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__int__bool__double_,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<bool>,
    args_3: RvalueRef<f64>,
) {
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let format: Value<std_basic_format_string_char__int__bool__double_> =
        Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_84: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___3_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({
                    std_basic_format_string_char__int__bool__double_::get(LvalueRef::bind(
                        format.as_pointer(),
                    ))
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_9(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_84 = Rc::new(RefCell::new(( { make_format_args_109 ( LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , LvalueRef ::bind ( (args_3 ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_151(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__std_basic_string_view_char__std_char_traits_char___,
    args: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
) {
    let args = args.as_pointer();
    let format: Value<
        std_basic_format_string_char__std_basic_string_view_char__std_char_traits_char___,
    > = Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_85: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({
                    std_basic_format_string_char__std_basic_string_view_char__std_char_traits_char___::get ( LvalueRef::bind(format .as_pointer() ) , )
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_10(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_85 = Rc::new(RefCell::new(( { make_format_args_110 ( LvalueRef ::bind ( (args ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_152(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__double_,
    args: RvalueRef<f64>,
) {
    let args = args.as_pointer();
    let format: Value<std_basic_format_string_char__double_> = Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_86: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({
                    std_basic_format_string_char__double_::get(LvalueRef::bind(format.as_pointer()))
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_10(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_86 = Rc::new(RefCell::new(( { make_format_args_112 ( LvalueRef ::bind ( (args ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_153(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__double__double__double_,
    args_1: RvalueRef<f64>,
    args_2: RvalueRef<f64>,
    args_3: RvalueRef<f64>,
) {
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let format: Value<std_basic_format_string_char__double__double__double_> =
        Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_87: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___3_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({
                    std_basic_format_string_char__double__double__double_::get(LvalueRef::bind(
                        format.as_pointer(),
                    ))
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_9(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_87 = Rc::new(RefCell::new(( { make_format_args_117 ( LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , LvalueRef ::bind ( (args_3 ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_154(
    __return: Ptr<Vec<i8>>,
    format: std_basic_format_string_char__double__double_,
    args_1: RvalueRef<f64>,
    args_2: RvalueRef<f64>,
) {
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let format: Value<std_basic_format_string_char__double__double_> =
        Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_88: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_125(
                __return.clone(),
                ({
                    std_basic_format_string_char__double__double_::get(LvalueRef::bind(
                        format.as_pointer(),
                    ))
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_88 = Rc::new(RefCell::new(( { make_format_args_118 ( LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn format_155(
    __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    format: std_basic_format_string_wchar_t__int__const_wchar_t__ref_arr3arr__double_,
    args_1: RvalueRef<i32>,
    args_2: Ptr<i32>,
    args_3: RvalueRef<f64>,
) {
    let args_1 = args_1.as_pointer();
    let args_3 = args_3.as_pointer();
    let format: Value<std_basic_format_string_wchar_t__int__const_wchar_t__ref_arr3arr__double_> =
        Rc::new(RefCell::new(format));
    {
        temporary!(__tmp_89: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t___3_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_126(
                __return.clone(),
                ({
                    std_basic_format_string_wchar_t__int__const_wchar_t__ref_arr3arr__double_::get(
                        LvalueRef::bind(format.as_pointer()),
                    )
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::constructor_2_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_89 = Rc::new(RefCell::new(( { make_wformat_args_119 ( LvalueRef ::bind ( (args_1 ).clone() ) , (args_2 ).clone() , LvalueRef ::bind ( (args_3 ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    return;
}
pub fn vformat_to_156(
    mut out : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    mut format: std_basic_string_view_char__std_char_traits_char__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    return {
        temporary!(__tmp_90: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_90,
                ({ vformat_125(__tmp_90.as_pointer(), format, args,) })
            );
            __copy_122(LvalueRef::bind(__tmp_90.as_pointer()), (out).clone())
        })
    };
}
pub fn vformat_to_157(
    mut out: std_back_insert_iterator_std_vector_char__std_allocator_char___,
    mut format: std_basic_string_view_char__std_char_traits_char__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
) -> std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    return {
        temporary!(__tmp_91: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_91,
                ({ vformat_125(__tmp_91.as_pointer(), format, args,) })
            );
            __copy_123(LvalueRef::bind(__tmp_91.as_pointer()), (out).clone())
        })
    };
}
pub fn vformat_to_158(
    mut out: Ptr<i8>,
    mut format: std_basic_string_view_char__std_char_traits_char__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
) -> Ptr<i8> {
    return {
        temporary!(__tmp_92: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_92,
                ({ vformat_125(__tmp_92.as_pointer(), format, args,) })
            );
            __copy_124(LvalueRef::bind(__tmp_92.as_pointer()), (out).clone())
        })
    };
}
pub fn format_to_48(
    mut out : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    format: std_basic_format_string_char__const_int_ref__const_int_ref_,
    args_2: LvalueRef<Const<i32>>,
    args_3: LvalueRef<Const<i32>>,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let args_2 = args_2.const_cast();
    let args_3 = args_3.const_cast();
    let format: Value<std_basic_format_string_char__const_int_ref__const_int_ref_> =
        Rc::new(RefCell::new(format));
    return {
        temporary!(__tmp_93: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_to_156(
                (out).clone(),
                ({
                    std_basic_format_string_char__const_int_ref__const_int_ref_::get(
                        LvalueRef::bind(format.as_pointer()),
                    )
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_93 = Rc::new(RefCell::new(( { make_format_args_86 ( LvalueRef ::bind ( (args_2 ).clone() ) , LvalueRef ::bind ( (args_3 ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
}
pub fn format_to_159(
    mut out : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    format: std_basic_format_string_char__int__int_,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let format: Value<std_basic_format_string_char__int__int_> = Rc::new(RefCell::new(format));
    return {
        temporary!(__tmp_94: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_to_156(
                (out).clone(),
                ({
                    std_basic_format_string_char__int__int_::get(LvalueRef::bind(
                        format.as_pointer(),
                    ))
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_94 = Rc::new(RefCell::new(( { make_format_args_88 ( LvalueRef ::bind ( (args_2 ).clone() ) , LvalueRef ::bind ( (args_3 ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
}
pub fn format_to_160(
    mut out: std_back_insert_iterator_std_vector_char__std_allocator_char___,
    format: std_basic_format_string_char__double_,
    args: RvalueRef<f64>,
) -> std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    let args = args.as_pointer();
    let format: Value<std_basic_format_string_char__double_> = Rc::new(RefCell::new(format));
    return {
        temporary!(__tmp_95: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_to_157(
                (out).clone(),
                ({
                    std_basic_format_string_char__double_::get(LvalueRef::bind(format.as_pointer()))
                }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_10(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_95 = Rc::new(RefCell::new(( { make_format_args_112 ( LvalueRef ::bind ( (args ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
}
pub fn format_to_161(
    mut out: Ptr<i8>,
    format: std_basic_format_string_char__int_,
    args: RvalueRef<i32>,
) -> Ptr<i8> {
    let args = args.as_pointer();
    let format: Value<std_basic_format_string_char__int_> = Rc::new(RefCell::new(format));
    return {
        temporary!(__tmp_96: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            vformat_to_158(
                (out).clone(),
                ({ std_basic_format_string_char__int_::get(LvalueRef::bind(format.as_pointer())) }),
                {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_10(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_96 = Rc::new(RefCell::new(( { make_format_args_111 ( LvalueRef ::bind ( (args ).clone() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct std_format_to_n_result_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    pub out: Ptr<i8>,
    #[offset(8)]
    pub size: isize,
}
pub fn __copy_n_162(
    text: LvalueRef<Const<Vec<i8>>>,
    mut out: Ptr<i8>,
    mut n: isize,
) -> std_format_to_n_result_char_ptr_ {
    let text = text.const_cast();
    let mut size: isize = (((*text.upgrade().deref()).len() - 1) as isize);
    {
        let mut i: isize = 0_isize;
        'loop_: while (i < n) && (i < size) {
            'for_body: {
                out.write((index!(text, (i as usize)).read()));
                out.prefix_inc();
            }
            i.prefix_inc();
        }
    }
    return std_format_to_n_result_char_ptr_ {
        out: (out).clone(),
        size: size,
    };
}
pub fn format_to_n_163(
    mut out: Ptr<i8>,
    mut n: isize,
    format: std_basic_format_string_char__int_,
    args: RvalueRef<i32>,
) -> std_format_to_n_result_char_ptr_ {
    let args = args.as_pointer();
    let format: Value<std_basic_format_string_char__int_> = Rc::new(RefCell::new(format));
    return {
        temporary!(__tmp_98: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_97: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_97,
                ({
                    vformat_125(
                        __tmp_97.as_pointer(),
                        ({
                            std_basic_format_string_char__int_::get(LvalueRef::bind(
                                format.as_pointer(),
                            ))
                        }),
                        {
                            let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_10(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_98 = Rc::new(RefCell::new(( { make_format_args_111 ( LvalueRef ::bind ( (args ).clone() ) , ) } ) ))) )) ;
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                    )
                })
            );
            __copy_n_162(LvalueRef::bind(__tmp_97.as_pointer()), (out).clone(), n)
        })
    };
}
pub fn formatted_size_164(
    format: std_basic_format_string_char__int_,
    args: RvalueRef<i32>,
) -> usize {
    let args = args.as_pointer();
    let format: Value<std_basic_format_string_char__int_> = Rc::new(RefCell::new(format));
    return {
        temporary!(__tmp_100: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_99: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (((*temporary!(__tmp_99, ( { vformat_125 ( __tmp_99.as_pointer() , ( { std_basic_format_string_char__int_::get ( LvalueRef::bind(format .as_pointer() ) , ) } ) , { let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_10(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_100 = Rc::new(RefCell::new(( { make_format_args_111 ( LvalueRef ::bind ( (args ).clone() ) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) } ) ) .upgrade().deref()) ).len() - 1)
    };
}
pub fn p_165(mut f: std_basic_format_string_char_) {
    object!(s, (Vec<i8>), |s| ({ format_128(s.clone(), (f).clone(),) }));
    printf!(b"%s\n", (s.decay()));
}
pub fn p_166(
    mut f: std_basic_format_string_char__int__int_,
    a_1: RvalueRef<i32>,
    a_2: RvalueRef<i32>,
) {
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    object!(s, (Vec<i8>), |s| ({
        format_129(
            s.clone(),
            (f).clone(),
            RvalueRef::bind((a_1).clone()),
            RvalueRef::bind((a_2).clone()),
        )
    }));
    printf!(b"%s\n", (s.decay()));
}
pub fn p_167(
    mut f: std_basic_format_string_char__const_char__ref_arr2arr__char_,
    a_1: Ptr<i8>,
    a_2: RvalueRef<i8>,
) {
    let a_2 = a_2.as_pointer();
    object!(s, (Vec<i8>), |s| ({
        format_130(
            s.clone(),
            (f).clone(),
            (a_1).clone(),
            RvalueRef::bind((a_2).clone()),
        )
    }));
    printf!(b"%s\n", (s.decay()));
}
pub fn p_168(
    mut f : std_basic_format_string_char__bool__char__const_char__ref_arr4arr__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    a_1: RvalueRef<bool>,
    a_2: RvalueRef<i8>,
    a_3: Ptr<i8>,
    a_4: RvalueRef<Vec<i8>>,
) {
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    let a_4 = a_4.as_pointer();
    object!(s, (Vec<i8>), |s| ({
        format_131(
            s.clone(),
            (f).clone(),
            RvalueRef::bind((a_1).clone()),
            RvalueRef::bind((a_2).clone()),
            (a_3).clone(),
            RvalueRef::bind((a_4).clone()),
        )
    }));
    printf!(b"%s\n", (s.decay()));
}
pub fn p_169(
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
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    let a_3 = a_3.as_pointer();
    let a_4 = a_4.as_pointer();
    let a_5 = a_5.as_pointer();
    let a_6 = a_6.as_pointer();
    let a_7 = a_7.as_pointer();
    let a_8 = a_8.as_pointer();
    let a_9 = a_9.as_pointer();
    object!(s, (Vec<i8>), |s| ({
        format_132(
            s.clone(),
            (f).clone(),
            RvalueRef::bind((a_1).clone()),
            RvalueRef::bind((a_2).clone()),
            RvalueRef::bind((a_3).clone()),
            RvalueRef::bind((a_4).clone()),
            RvalueRef::bind((a_5).clone()),
            RvalueRef::bind((a_6).clone()),
            RvalueRef::bind((a_7).clone()),
            RvalueRef::bind((a_8).clone()),
            RvalueRef::bind((a_9).clone()),
        )
    }));
    printf!(b"%s\n", (s.decay()));
}
pub fn p_170(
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
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    let a_3 = a_3.as_pointer();
    let a_4 = a_4.as_pointer();
    let a_5 = a_5.as_pointer();
    let a_6 = a_6.as_pointer();
    let a_7 = a_7.as_pointer();
    let a_8 = a_8.as_pointer();
    let a_9 = a_9.as_pointer();
    let a_10 = a_10.as_pointer();
    let a_11 = a_11.as_pointer();
    object!(s, (Vec<i8>), |s| ({
        format_133(
            s.clone(),
            (f).clone(),
            RvalueRef::bind((a_1).clone()),
            RvalueRef::bind((a_2).clone()),
            RvalueRef::bind((a_3).clone()),
            RvalueRef::bind((a_4).clone()),
            RvalueRef::bind((a_5).clone()),
            RvalueRef::bind((a_6).clone()),
            RvalueRef::bind((a_7).clone()),
            RvalueRef::bind((a_8).clone()),
            RvalueRef::bind((a_9).clone()),
            RvalueRef::bind((a_10).clone()),
            RvalueRef::bind((a_11).clone()),
        )
    }));
    printf!(b"%s\n", (s.decay()));
}
pub fn p_171(
    mut f: std_basic_format_string_char__char__char__char__char__char_,
    a_1: RvalueRef<i8>,
    a_2: RvalueRef<i8>,
    a_3: RvalueRef<i8>,
    a_4: RvalueRef<i8>,
    a_5: RvalueRef<i8>,
) {
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    let a_3 = a_3.as_pointer();
    let a_4 = a_4.as_pointer();
    let a_5 = a_5.as_pointer();
    object!(s, (Vec<i8>), |s| ({
        format_134(
            s.clone(),
            (f).clone(),
            RvalueRef::bind((a_1).clone()),
            RvalueRef::bind((a_2).clone()),
            RvalueRef::bind((a_3).clone()),
            RvalueRef::bind((a_4).clone()),
            RvalueRef::bind((a_5).clone()),
        )
    }));
    printf!(b"%s\n", (s.decay()));
}
pub fn p_172(
    mut f: std_basic_format_string_char__bool__bool__bool__bool__bool_,
    a_1: RvalueRef<bool>,
    a_2: RvalueRef<bool>,
    a_3: RvalueRef<bool>,
    a_4: RvalueRef<bool>,
    a_5: RvalueRef<bool>,
) {
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    let a_3 = a_3.as_pointer();
    let a_4 = a_4.as_pointer();
    let a_5 = a_5.as_pointer();
    object!(s, (Vec<i8>), |s| ({
        format_135(
            s.clone(),
            (f).clone(),
            RvalueRef::bind((a_1).clone()),
            RvalueRef::bind((a_2).clone()),
            RvalueRef::bind((a_3).clone()),
            RvalueRef::bind((a_4).clone()),
            RvalueRef::bind((a_5).clone()),
        )
    }));
    printf!(b"%s\n", (s.decay()));
}
pub fn p_173(
    mut f: std_basic_format_string_char__long_long__unsigned_long_long__int__short_,
    a_1: RvalueRef<i64>,
    a_2: RvalueRef<u64>,
    a_3: RvalueRef<i32>,
    a_4: RvalueRef<i16>,
) {
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    let a_3 = a_3.as_pointer();
    let a_4 = a_4.as_pointer();
    object!(s, (Vec<i8>), |s| ({
        format_136(
            s.clone(),
            (f).clone(),
            RvalueRef::bind((a_1).clone()),
            RvalueRef::bind((a_2).clone()),
            RvalueRef::bind((a_3).clone()),
            RvalueRef::bind((a_4).clone()),
        )
    }));
    printf!(b"%s\n", (s.decay()));
}
pub fn p_174(
    mut f: std_basic_format_string_char__unsigned_char__signed_char_,
    a_1: RvalueRef<u8>,
    a_2: RvalueRef<i8>,
) {
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    object!(s, (Vec<i8>), |s| ({
        format_137(
            s.clone(),
            (f).clone(),
            RvalueRef::bind((a_1).clone()),
            RvalueRef::bind((a_2).clone()),
        )
    }));
    printf!(b"%s\n", (s.decay()));
}
pub fn p_175(
    mut f: std_basic_format_string_char__double__float__double__double__double_,
    a_1: RvalueRef<f64>,
    a_2: RvalueRef<f32>,
    a_3: RvalueRef<f64>,
    a_4: RvalueRef<f64>,
    a_5: RvalueRef<f64>,
) {
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    let a_3 = a_3.as_pointer();
    let a_4 = a_4.as_pointer();
    let a_5 = a_5.as_pointer();
    object!(s, (Vec<i8>), |s| ({
        format_138(
            s.clone(),
            (f).clone(),
            RvalueRef::bind((a_1).clone()),
            RvalueRef::bind((a_2).clone()),
            RvalueRef::bind((a_3).clone()),
            RvalueRef::bind((a_4).clone()),
            RvalueRef::bind((a_5).clone()),
        )
    }));
    printf!(b"%s\n", (s.decay()));
}
pub fn p_176(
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
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    let a_3 = a_3.as_pointer();
    let a_4 = a_4.as_pointer();
    let a_5 = a_5.as_pointer();
    let a_6 = a_6.as_pointer();
    let a_7 = a_7.as_pointer();
    let a_8 = a_8.as_pointer();
    let a_9 = a_9.as_pointer();
    object!(s, (Vec<i8>), |s| ({
        format_139(
            s.clone(),
            (f).clone(),
            RvalueRef::bind((a_1).clone()),
            RvalueRef::bind((a_2).clone()),
            RvalueRef::bind((a_3).clone()),
            RvalueRef::bind((a_4).clone()),
            RvalueRef::bind((a_5).clone()),
            RvalueRef::bind((a_6).clone()),
            RvalueRef::bind((a_7).clone()),
            RvalueRef::bind((a_8).clone()),
            RvalueRef::bind((a_9).clone()),
        )
    }));
    printf!(b"%s\n", (s.decay()));
}
pub fn p_177(
    mut f: std_basic_format_string_char__double__double__int__double__double__double_,
    a_1: RvalueRef<f64>,
    a_2: RvalueRef<f64>,
    a_3: RvalueRef<i32>,
    a_4: RvalueRef<f64>,
    a_5: RvalueRef<f64>,
    a_6: RvalueRef<f64>,
) {
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    let a_3 = a_3.as_pointer();
    let a_4 = a_4.as_pointer();
    let a_5 = a_5.as_pointer();
    let a_6 = a_6.as_pointer();
    object!(s, (Vec<i8>), |s| ({
        format_140(
            s.clone(),
            (f).clone(),
            RvalueRef::bind((a_1).clone()),
            RvalueRef::bind((a_2).clone()),
            RvalueRef::bind((a_3).clone()),
            RvalueRef::bind((a_4).clone()),
            RvalueRef::bind((a_5).clone()),
            RvalueRef::bind((a_6).clone()),
        )
    }));
    printf!(b"%s\n", (s.decay()));
}
pub fn p_178(
    mut f: std_basic_format_string_char__double__double__double__double__double_,
    a_1: RvalueRef<f64>,
    a_2: RvalueRef<f64>,
    a_3: RvalueRef<f64>,
    a_4: RvalueRef<f64>,
    a_5: RvalueRef<f64>,
) {
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    let a_3 = a_3.as_pointer();
    let a_4 = a_4.as_pointer();
    let a_5 = a_5.as_pointer();
    object!(s, (Vec<i8>), |s| ({
        format_141(
            s.clone(),
            (f).clone(),
            RvalueRef::bind((a_1).clone()),
            RvalueRef::bind((a_2).clone()),
            RvalueRef::bind((a_3).clone()),
            RvalueRef::bind((a_4).clone()),
            RvalueRef::bind((a_5).clone()),
        )
    }));
    printf!(b"%s\n", (s.decay()));
}
pub fn p_179(
    mut f: std_basic_format_string_char__int__int__double__int__double__int__int_,
    a_1: RvalueRef<i32>,
    a_2: RvalueRef<i32>,
    a_3: RvalueRef<f64>,
    a_4: RvalueRef<i32>,
    a_5: RvalueRef<f64>,
    a_6: RvalueRef<i32>,
    a_7: RvalueRef<i32>,
) {
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    let a_3 = a_3.as_pointer();
    let a_4 = a_4.as_pointer();
    let a_5 = a_5.as_pointer();
    let a_6 = a_6.as_pointer();
    let a_7 = a_7.as_pointer();
    object!(s, (Vec<i8>), |s| ({
        format_142(
            s.clone(),
            (f).clone(),
            RvalueRef::bind((a_1).clone()),
            RvalueRef::bind((a_2).clone()),
            RvalueRef::bind((a_3).clone()),
            RvalueRef::bind((a_4).clone()),
            RvalueRef::bind((a_5).clone()),
            RvalueRef::bind((a_6).clone()),
            RvalueRef::bind((a_7).clone()),
        )
    }));
    printf!(b"%s\n", (s.decay()));
}
pub fn p_180(
    mut f: std_basic_format_string_char__int__int__double__int_,
    a_1: RvalueRef<i32>,
    a_2: RvalueRef<i32>,
    a_3: RvalueRef<f64>,
    a_4: RvalueRef<i32>,
) {
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    let a_3 = a_3.as_pointer();
    let a_4 = a_4.as_pointer();
    object!(s, (Vec<i8>), |s| ({
        format_143(
            s.clone(),
            (f).clone(),
            RvalueRef::bind((a_1).clone()),
            RvalueRef::bind((a_2).clone()),
            RvalueRef::bind((a_3).clone()),
            RvalueRef::bind((a_4).clone()),
        )
    }));
    printf!(b"%s\n", (s.decay()));
}
pub fn p_181(
    mut f : std_basic_format_string_char__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr7arr__const_char__ref_arr7arr__const_char__ref_arr2arr_,
    a_1: Ptr<i8>,
    a_2: Ptr<i8>,
    a_3: Ptr<i8>,
    a_4: Ptr<i8>,
    a_5: Ptr<i8>,
    a_6: Ptr<i8>,
    a_7: Ptr<i8>,
) {
    object!(s, (Vec<i8>), |s| ({
        format_144(
            s.clone(),
            (f).clone(),
            (a_1).clone(),
            (a_2).clone(),
            (a_3).clone(),
            (a_4).clone(),
            (a_5).clone(),
            (a_6).clone(),
            (a_7).clone(),
        )
    }));
    printf!(b"%s\n", (s.decay()));
}
pub fn p_182(
    mut f: std_basic_format_string_char__std_nullptr_t__void_ptr_,
    a_1: RvalueRef<AnyPtr>,
    a_2: RvalueRef<AnyPtr>,
) {
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    object!(s, (Vec<i8>), |s| ({
        format_145(
            s.clone(),
            (f).clone(),
            RvalueRef::bind((a_1).clone()),
            RvalueRef::bind((a_2).clone()),
        )
    }));
    printf!(b"%s\n", (s.decay()));
}
pub fn p_183(
    mut f: std_basic_format_string_char__Point__Point__Color__Color_,
    a_1: RvalueRef<Point>,
    a_2: RvalueRef<Point>,
    a_3: RvalueRef<Color>,
    a_4: RvalueRef<Color>,
) {
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    let a_3 = a_3.as_pointer();
    let a_4 = a_4.as_pointer();
    object!(s, (Vec<i8>), |s| ({
        format_146(
            s.clone(),
            (f).clone(),
            RvalueRef::bind((a_1).clone()),
            RvalueRef::bind((a_2).clone()),
            RvalueRef::bind((a_3).clone()),
            RvalueRef::bind((a_4).clone()),
        )
    }));
    printf!(b"%s\n", (s.decay()));
}
pub fn p_184(
    mut f: std_basic_format_string_char__Hex__Hex_,
    a_1: RvalueRef<Hex>,
    a_2: RvalueRef<Hex>,
) {
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    object!(s, (Vec<i8>), |s| ({
        format_147(
            s.clone(),
            (f).clone(),
            RvalueRef::bind((a_1).clone()),
            RvalueRef::bind((a_2).clone()),
        )
    }));
    printf!(b"%s\n", (s.decay()));
}
pub fn p_185(
    mut f : std_basic_format_string_char__const_char__ref_arr3arr__int__const_char__ref_arr7arr__const_char__ref_arr10arr_,
    a_1: Ptr<i8>,
    a_2: RvalueRef<i32>,
    a_3: Ptr<i8>,
    a_4: Ptr<i8>,
) {
    let a_2 = a_2.as_pointer();
    object!(s, (Vec<i8>), |s| ({
        format_148(
            s.clone(),
            (f).clone(),
            (a_1).clone(),
            RvalueRef::bind((a_2).clone()),
            (a_3).clone(),
            (a_4).clone(),
        )
    }));
    printf!(b"%s\n", (s.decay()));
}
pub fn p_186(
    mut f: std_basic_format_string_char____int128__unsigned___int128_,
    a_1: RvalueRef<i128>,
    a_2: RvalueRef<u128>,
) {
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    object!(s, (Vec<i8>), |s| ({
        format_149(
            s.clone(),
            (f).clone(),
            RvalueRef::bind((a_1).clone()),
            RvalueRef::bind((a_2).clone()),
        )
    }));
    printf!(b"%s\n", (s.decay()));
}
pub fn p_187(
    mut f: std_basic_format_string_char__int__bool__double_,
    a_1: RvalueRef<i32>,
    a_2: RvalueRef<bool>,
    a_3: RvalueRef<f64>,
) {
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    let a_3 = a_3.as_pointer();
    object!(s, (Vec<i8>), |s| ({
        format_150(
            s.clone(),
            (f).clone(),
            RvalueRef::bind((a_1).clone()),
            RvalueRef::bind((a_2).clone()),
            RvalueRef::bind((a_3).clone()),
        )
    }));
    printf!(b"%s\n", (s.decay()));
}
pub fn p_188(
    mut f: std_basic_format_string_char__std_basic_string_view_char__std_char_traits_char___,
    a: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
) {
    let a = a.as_pointer();
    object!(s, (Vec<i8>), |s| ({
        format_151(s.clone(), (f).clone(), RvalueRef::bind((a).clone()))
    }));
    printf!(b"%s\n", (s.decay()));
}
pub fn p_189(mut f: std_basic_format_string_char__double_, a: RvalueRef<f64>) {
    let a = a.as_pointer();
    object!(s, (Vec<i8>), |s| ({
        format_152(s.clone(), (f).clone(), RvalueRef::bind((a).clone()))
    }));
    printf!(b"%s\n", (s.decay()));
}
pub fn p_190(
    mut f: std_basic_format_string_char__double__double__double_,
    a_1: RvalueRef<f64>,
    a_2: RvalueRef<f64>,
    a_3: RvalueRef<f64>,
) {
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    let a_3 = a_3.as_pointer();
    object!(s, (Vec<i8>), |s| ({
        format_153(
            s.clone(),
            (f).clone(),
            RvalueRef::bind((a_1).clone()),
            RvalueRef::bind((a_2).clone()),
            RvalueRef::bind((a_3).clone()),
        )
    }));
    printf!(b"%s\n", (s.decay()));
}
pub fn p_191(
    mut f: std_basic_format_string_char__double__double_,
    a_1: RvalueRef<f64>,
    a_2: RvalueRef<f64>,
) {
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    object!(s, (Vec<i8>), |s| ({
        format_154(
            s.clone(),
            (f).clone(),
            RvalueRef::bind((a_1).clone()),
            RvalueRef::bind((a_2).clone()),
        )
    }));
    printf!(b"%s\n", (s.decay()));
}
pub fn bad_192(mut f: std_basic_string_view_char__std_char_traits_char__) {
    match ::libcc2rs::catch::<()>(&["St12format_error"], || {
        object!(s, (Vec<i8>), |s| {
            temporary!(__tmp_101: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                vformat_125(s.clone(), (f).clone(), {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_101 = Rc::new(RefCell::new(( { make_format_args_87 ( ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                })
            })
        });
        printf!(b"no error %s\n", (s.decay()));
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_format_error>>("St12format_error") {
                let e: Ptr<std_format_error> = (__thrown).clone();
                printf!(
                    b"[%s]\n",
                    ({ std_runtime_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)),) })
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn bad_193(mut f: std_basic_string_view_char__std_char_traits_char__, a_1: i32, a_2: i32) {
    let a_1: Value<i32> = Rc::new(RefCell::new(a_1));
    let a_2: Value<i32> = Rc::new(RefCell::new(a_2));
    match ::libcc2rs::catch::<()>(&["St12format_error"], || {
        object!(s, (Vec<i8>), |s| {
            temporary!(__tmp_102: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                vformat_125(s.clone(), (f).clone(), {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_102 = Rc::new(RefCell::new(( { make_format_args_88 ( LvalueRef ::bind ( a_1 .as_pointer() ) , LvalueRef ::bind ( a_2 .as_pointer() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                })
            })
        });
        printf!(b"no error %s\n", (s.decay()));
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_format_error>>("St12format_error") {
                let e: Ptr<std_format_error> = (__thrown).clone();
                printf!(
                    b"[%s]\n",
                    ({ std_runtime_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)),) })
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn bad_194(mut f: std_basic_string_view_char__std_char_traits_char__, a: i32) {
    let a: Value<i32> = Rc::new(RefCell::new(a));
    match ::libcc2rs::catch::<()>(&["St12format_error"], || {
        object!(s, (Vec<i8>), |s| {
            temporary!(__tmp_103: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                vformat_125(s.clone(), (f).clone(), {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_10(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_103 = Rc::new(RefCell::new(( { make_format_args_111 ( LvalueRef ::bind ( a .as_pointer() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                })
            })
        });
        printf!(b"no error %s\n", (s.decay()));
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_format_error>>("St12format_error") {
                let e: Ptr<std_format_error> = (__thrown).clone();
                printf!(
                    b"[%s]\n",
                    ({ std_runtime_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)),) })
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn bad_195(mut f: std_basic_string_view_char__std_char_traits_char__, a: f64) {
    let a: Value<f64> = Rc::new(RefCell::new(a));
    match ::libcc2rs::catch::<()>(&["St12format_error"], || {
        object!(s, (Vec<i8>), |s| {
            temporary!(__tmp_104: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                vformat_125(s.clone(), (f).clone(), {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_10(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_104 = Rc::new(RefCell::new(( { make_format_args_112 ( LvalueRef ::bind ( a .as_pointer() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                })
            })
        });
        printf!(b"no error %s\n", (s.decay()));
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_format_error>>("St12format_error") {
                let e: Ptr<std_format_error> = (__thrown).clone();
                printf!(
                    b"[%s]\n",
                    ({ std_runtime_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)),) })
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn bad_196(mut f: std_basic_string_view_char__std_char_traits_char__, a: Ptr<i8>) {
    let a: Value<Ptr<i8>> = Rc::new(RefCell::new(a));
    match ::libcc2rs::catch::<()>(&["St12format_error"], || {
        object!(s, (Vec<i8>), |s| {
            temporary!(__tmp_105: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                vformat_125(s.clone(), (f).clone(), {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_10(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_105 = Rc::new(RefCell::new(( { make_format_args_113 ( LvalueRef ::bind ( a .as_pointer() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                })
            })
        });
        printf!(b"no error %s\n", (s.decay()));
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_format_error>>("St12format_error") {
                let e: Ptr<std_format_error> = (__thrown).clone();
                printf!(
                    b"[%s]\n",
                    ({ std_runtime_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)),) })
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn bad_197(mut f: std_basic_string_view_char__std_char_traits_char__, a_1: i32, a_2: Ptr<i8>) {
    let a_1: Value<i32> = Rc::new(RefCell::new(a_1));
    let a_2: Value<Ptr<i8>> = Rc::new(RefCell::new(a_2));
    match ::libcc2rs::catch::<()>(&["St12format_error"], || {
        object!(s, (Vec<i8>), |s| {
            temporary!(__tmp_106: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                vformat_125(s.clone(), (f).clone(), {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_106 = Rc::new(RefCell::new(( { make_format_args_114 ( LvalueRef ::bind ( a_1 .as_pointer() ) , LvalueRef ::bind ( a_2 .as_pointer() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                })
            })
        });
        printf!(b"no error %s\n", (s.decay()));
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_format_error>>("St12format_error") {
                let e: Ptr<std_format_error> = (__thrown).clone();
                printf!(
                    b"[%s]\n",
                    ({ std_runtime_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)),) })
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn bad_198(mut f: std_basic_string_view_char__std_char_traits_char__, a: bool) {
    let a: Value<bool> = Rc::new(RefCell::new(a));
    match ::libcc2rs::catch::<()>(&["St12format_error"], || {
        object!(s, (Vec<i8>), |s| {
            temporary!(__tmp_107: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                vformat_125(s.clone(), (f).clone(), {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_10(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_107 = Rc::new(RefCell::new(( { make_format_args_115 ( LvalueRef ::bind ( a .as_pointer() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                })
            })
        });
        printf!(b"no error %s\n", (s.decay()));
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_format_error>>("St12format_error") {
                let e: Ptr<std_format_error> = (__thrown).clone();
                printf!(
                    b"[%s]\n",
                    ({ std_runtime_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)),) })
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn bad_199(mut f: std_basic_string_view_char__std_char_traits_char__, a: i8) {
    let a: Value<i8> = Rc::new(RefCell::new(a));
    match ::libcc2rs::catch::<()>(&["St12format_error"], || {
        object!(s, (Vec<i8>), |s| {
            temporary!(__tmp_108: Value<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                vformat_125(s.clone(), (f).clone(), {
                    let __v: Value<std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_10(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_108 = Rc::new(RefCell::new(( { make_format_args_116 ( LvalueRef ::bind ( a .as_pointer() ) , ) } ) ))) )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                })
            })
        });
        printf!(b"no error %s\n", (s.decay()));
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_format_error>>("St12format_error") {
                let e: Ptr<std_format_error> = (__thrown).clone();
                printf!(
                    b"[%s]\n",
                    ({ std_runtime_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)),) })
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
pub type Color = i32;
pub const Color_Red: Color = 0;
pub const Color_Green: Color = 1;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Hex {
    #[offset(0)]
    pub v: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({
        p_165({
            let __v: Value<std_basic_format_string_char_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_format_string_char_::constructor_1_1(
                __v.as_pointer(),
                Ptr::<i8>::from_string_literal(b"hello"),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })
    });
    {
        temporary!(__tmp_109: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_110: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_109 = Rc::new(RefCell::new(1)));
            temporary!(__tmp_110 = Rc::new(RefCell::new(2)));
            p_166(
                {
                    let __v: Value<std_basic_format_string_char__int__int_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__int__int_::constructor_1_1(
                        __v.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"{{}} {} {{{}}}"),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_109.as_pointer()),
                RvalueRef::bind(__tmp_110.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_111: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_111 = Rc::new(RefCell::new(('b' as i8))));
            p_167(
                {
                    let __v: Value<std_basic_format_string_char__const_char__ref_arr2arr__char_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__const_char__ref_arr2arr__char_::constructor_1_1(
                        __v.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"{1} {0} {1}"),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                Ptr::<i8>::from_string_literal(b"a"),
                RvalueRef::bind(__tmp_111.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_112: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_113: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_114: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_112 = Rc::new(RefCell::new(true)));
            temporary!(__tmp_113 = Rc::new(RefCell::new(('x' as i8))));
            temporary!(
                __tmp_114 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"str")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            p_168(
                {
                    let __v: Value<std_basic_format_string_char__bool__char__const_char__ref_arr4arr__std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__bool__char__const_char__ref_arr4arr__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__v.as_pointer(), Ptr::<i8 >::from_string_literal(b"{}|{}|{}|{}" ) ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_112.as_pointer()),
                RvalueRef::bind(__tmp_113.as_pointer()),
                Ptr::<i8>::from_string_literal(b"lit"),
                RvalueRef::bind(__tmp_114.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_115: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_116: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_117: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_118: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_119: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_120: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_121: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_122: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_123: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_115 = Rc::new(RefCell::new(42)));
            temporary!(__tmp_116 = Rc::new(RefCell::new(42)));
            temporary!(__tmp_117 = Rc::new(RefCell::new(42)));
            temporary!(__tmp_118 = Rc::new(RefCell::new(42)));
            temporary!(__tmp_119 = Rc::new(RefCell::new(42)));
            temporary!(__tmp_120 = Rc::new(RefCell::new(42)));
            temporary!(__tmp_121 = Rc::new(RefCell::new(42)));
            temporary!(__tmp_122 = Rc::new(RefCell::new(42)));
            temporary!(__tmp_123 = Rc::new(RefCell::new(-42_i32)));
            p_169(
                {
                    let __v: Value<
                        std_basic_format_string_char__int__int__int__int__int__int__int__int__int_,
                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__int__int__int__int__int__int__int__int__int_::constructor_1_1(__v.as_pointer(), Ptr::<i8 >::from_string_literal(b"{:5}|{:<5}|{:>5}|{:^5}|{:*^6}|{:05}|{:+}|{: }|{:-}" ) ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_115.as_pointer()),
                RvalueRef::bind(__tmp_116.as_pointer()),
                RvalueRef::bind(__tmp_117.as_pointer()),
                RvalueRef::bind(__tmp_118.as_pointer()),
                RvalueRef::bind(__tmp_119.as_pointer()),
                RvalueRef::bind(__tmp_120.as_pointer()),
                RvalueRef::bind(__tmp_121.as_pointer()),
                RvalueRef::bind(__tmp_122.as_pointer()),
                RvalueRef::bind(__tmp_123.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_124: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_125: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_126: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_127: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_128: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_129: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_130: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_131: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_132: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_133: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_134: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_124 = Rc::new(RefCell::new(10)));
            temporary!(__tmp_125 = Rc::new(RefCell::new(10)));
            temporary!(__tmp_126 = Rc::new(RefCell::new(10)));
            temporary!(__tmp_127 = Rc::new(RefCell::new(10)));
            temporary!(__tmp_128 = Rc::new(RefCell::new(10)));
            temporary!(__tmp_129 = Rc::new(RefCell::new(255)));
            temporary!(__tmp_130 = Rc::new(RefCell::new(255)));
            temporary!(__tmp_131 = Rc::new(RefCell::new(255)));
            temporary!(__tmp_132 = Rc::new(RefCell::new(255)));
            temporary!(__tmp_133 = Rc::new(RefCell::new(255)));
            temporary!(__tmp_134 = Rc::new(RefCell::new(65)));
            p_170(
                {
                    let __v: Value<std_basic_format_string_char__int__int__int__int__int__int__int__int__int__int__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__int__int__int__int__int__int__int__int__int__int__int_::constructor_1_1(__v.as_pointer(), Ptr::<i8 >::from_string_literal(b"{:b} {:#b} {:#B} {:o} {:#o} {:x} {:#x} {:X} {:#X} {:#010x} {:c}" ) ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_124.as_pointer()),
                RvalueRef::bind(__tmp_125.as_pointer()),
                RvalueRef::bind(__tmp_126.as_pointer()),
                RvalueRef::bind(__tmp_127.as_pointer()),
                RvalueRef::bind(__tmp_128.as_pointer()),
                RvalueRef::bind(__tmp_129.as_pointer()),
                RvalueRef::bind(__tmp_130.as_pointer()),
                RvalueRef::bind(__tmp_131.as_pointer()),
                RvalueRef::bind(__tmp_132.as_pointer()),
                RvalueRef::bind(__tmp_133.as_pointer()),
                RvalueRef::bind(__tmp_134.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_135: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_136: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_137: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_138: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_139: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_135 = Rc::new(RefCell::new(('a' as i8))));
            temporary!(__tmp_136 = Rc::new(RefCell::new(('a' as i8))));
            temporary!(__tmp_137 = Rc::new(RefCell::new(('a' as i8))));
            temporary!(__tmp_138 = Rc::new(RefCell::new(('a' as i8))));
            temporary!(__tmp_139 = Rc::new(RefCell::new(('a' as i8))));
            p_171(
                {
                    let __v: Value<std_basic_format_string_char__char__char__char__char__char_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__char__char__char__char__char_::constructor_1_1(
                        __v.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"{:d} {:x} {:5} {:>5} {:c}"),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_135.as_pointer()),
                RvalueRef::bind(__tmp_136.as_pointer()),
                RvalueRef::bind(__tmp_137.as_pointer()),
                RvalueRef::bind(__tmp_138.as_pointer()),
                RvalueRef::bind(__tmp_139.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_140: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_141: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_142: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_143: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_144: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_140 = Rc::new(RefCell::new(true)));
            temporary!(__tmp_141 = Rc::new(RefCell::new(false)));
            temporary!(__tmp_142 = Rc::new(RefCell::new(true)));
            temporary!(__tmp_143 = Rc::new(RefCell::new(true)));
            temporary!(__tmp_144 = Rc::new(RefCell::new(true)));
            p_172(
                {
                    let __v: Value<std_basic_format_string_char__bool__bool__bool__bool__bool_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__bool__bool__bool__bool__bool_::constructor_1_1(
                        __v.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"{:d} {:s} {:7} {:>7} {:#x}"),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_140.as_pointer()),
                RvalueRef::bind(__tmp_141.as_pointer()),
                RvalueRef::bind(__tmp_142.as_pointer()),
                RvalueRef::bind(__tmp_143.as_pointer()),
                RvalueRef::bind(__tmp_144.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_145: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_146: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_147: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_148: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_145 = Rc::new(RefCell::new((-9223372036854775807_i64 - 1_i64))));
            temporary!(
                __tmp_146 = Rc::new(RefCell::new(
                    (((9223372036854775807_u64).wrapping_mul((2_u64 as u64)) as u64)
                        .wrapping_add((1_u64 as u64)))
                ))
            );
            temporary!(__tmp_147 = Rc::new(RefCell::new((-2147483647_i32 - 1))));
            temporary!(__tmp_148 = Rc::new(RefCell::new((-3_i32 as i16))));
            p_173(
                {
                    let __v: Value<
                        std_basic_format_string_char__long_long__unsigned_long_long__int__short_,
                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__long_long__unsigned_long_long__int__short_::constructor_1_1(__v.as_pointer(), Ptr::<i8 >::from_string_literal(b"{} {} {} {}" ) ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_145.as_pointer()),
                RvalueRef::bind(__tmp_146.as_pointer()),
                RvalueRef::bind(__tmp_147.as_pointer()),
                RvalueRef::bind(__tmp_148.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_149: Value<u8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_150: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_149 = Rc::new(RefCell::new(200_u8)));
            temporary!(__tmp_150 = Rc::new(RefCell::new((-5_i32 as i8))));
            p_174(
                {
                    let __v: Value<std_basic_format_string_char__unsigned_char__signed_char_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__unsigned_char__signed_char_::constructor_1_1(
                        __v.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"{} {}"),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_149.as_pointer()),
                RvalueRef::bind(__tmp_150.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_151: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_152: Value<f32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_153: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_154: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_155: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_151 = Rc::new(RefCell::new(1.5_f64)));
            temporary!(__tmp_152 = Rc::new(RefCell::new(0.1_f32)));
            temporary!(__tmp_153 = Rc::new(RefCell::new(1e+100_f64)));
            temporary!(__tmp_154 = Rc::new(RefCell::new(1_f64)));
            temporary!(__tmp_155 = Rc::new(RefCell::new(1e+08_f64)));
            p_175(
                {
                    let __v: Value<
                        std_basic_format_string_char__double__float__double__double__double_,
                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__double__float__double__double__double_::constructor_1_1(__v.as_pointer(), Ptr::<i8 >::from_string_literal(b"{} {} {} {} {}" ) ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_151.as_pointer()),
                RvalueRef::bind(__tmp_152.as_pointer()),
                RvalueRef::bind(__tmp_153.as_pointer()),
                RvalueRef::bind(__tmp_154.as_pointer()),
                RvalueRef::bind(__tmp_155.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_156: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_157: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_158: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_159: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_160: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_161: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_162: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_163: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_164: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_156 = Rc::new(RefCell::new(3.14159_f64)));
            temporary!(__tmp_157 = Rc::new(RefCell::new(2.5_f64)));
            temporary!(__tmp_158 = Rc::new(RefCell::new(2.5_f64)));
            temporary!(__tmp_159 = Rc::new(RefCell::new(-3.14159_f64)));
            temporary!(__tmp_160 = Rc::new(RefCell::new(12345.678_f64)));
            temporary!(__tmp_161 = Rc::new(RefCell::new(1e-04_f64)));
            temporary!(__tmp_162 = Rc::new(RefCell::new(1e-10_f64)));
            temporary!(__tmp_163 = Rc::new(RefCell::new(1_f64)));
            temporary!(__tmp_164 = Rc::new(RefCell::new(255.5_f64)));
            p_176(
                {
                    let __v: Value<std_basic_format_string_char__double__double__double__double__double__double__double__double__double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__double__double__double__double__double__double__double__double__double_::constructor_1_1(__v.as_pointer(), Ptr::<i8 >::from_string_literal(b"{:.2f} {:8.3f} {:<8.3f}| {:08.2f} {:+.1e} {:g} {:G} {:a} {:A}" ) ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_156.as_pointer()),
                RvalueRef::bind(__tmp_157.as_pointer()),
                RvalueRef::bind(__tmp_158.as_pointer()),
                RvalueRef::bind(__tmp_159.as_pointer()),
                RvalueRef::bind(__tmp_160.as_pointer()),
                RvalueRef::bind(__tmp_161.as_pointer()),
                RvalueRef::bind(__tmp_162.as_pointer()),
                RvalueRef::bind(__tmp_163.as_pointer()),
                RvalueRef::bind(__tmp_164.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_165: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_166: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_167: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_168: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_169: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_170: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_165 = Rc::new(RefCell::new(3_f64)));
            temporary!(__tmp_166 = Rc::new(RefCell::new(1.5_f64)));
            temporary!(__tmp_167 = Rc::new(RefCell::new(0)));
            temporary!(__tmp_168 = Rc::new(RefCell::new(100_f64)));
            temporary!(__tmp_169 = Rc::new(RefCell::new(3.14159_f64)));
            temporary!(__tmp_170 = Rc::new(RefCell::new(2_f64)));
            p_177(
                {
                    let __v: Value<
                        std_basic_format_string_char__double__double__int__double__double__double_,
                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__double__double__int__double__double__double_::constructor_1_1(__v.as_pointer(), Ptr::<i8 >::from_string_literal(b"{:#.0f} {:#g} {:#x} {:#.3g} {:.3} {:#}" ) ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_165.as_pointer()),
                RvalueRef::bind(__tmp_166.as_pointer()),
                RvalueRef::bind(__tmp_167.as_pointer()),
                RvalueRef::bind(__tmp_168.as_pointer()),
                RvalueRef::bind(__tmp_169.as_pointer()),
                RvalueRef::bind(__tmp_170.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_171: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_172: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_173: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_174: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_175: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_171 = Rc::new(RefCell::new((1_f64 / 0_f64))));
            temporary!(__tmp_172 = Rc::new(RefCell::new((-1_f64 / 0_f64))));
            temporary!(__tmp_173 = Rc::new(RefCell::new((1_f64 / 0_f64))));
            temporary!(
                __tmp_174 = Rc::new(RefCell::new(
                    if (((0_f64 / 0_f64) * (-1_i32 as f64)) == 0_f64) {
                        1_f64
                    } else {
                        2_f64
                    }
                ))
            );
            temporary!(__tmp_175 = Rc::new(RefCell::new((1_f64 / 0_f64))));
            p_178(
                {
                    let __v: Value<
                        std_basic_format_string_char__double__double__double__double__double_,
                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__double__double__double__double__double_::constructor_1_1(__v.as_pointer(), Ptr::<i8 >::from_string_literal(b"{} {} {:05} {:+} {:F}" ) ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_171.as_pointer()),
                RvalueRef::bind(__tmp_172.as_pointer()),
                RvalueRef::bind(__tmp_173.as_pointer()),
                RvalueRef::bind(__tmp_174.as_pointer()),
                RvalueRef::bind(__tmp_175.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_176: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_177: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_178: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_179: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_180: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_181: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_182: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_176 = Rc::new(RefCell::new(7)));
            temporary!(__tmp_177 = Rc::new(RefCell::new(5)));
            temporary!(__tmp_178 = Rc::new(RefCell::new(3.14159_f64)));
            temporary!(__tmp_179 = Rc::new(RefCell::new(2)));
            temporary!(__tmp_180 = Rc::new(RefCell::new(2.71828_f64)));
            temporary!(__tmp_181 = Rc::new(RefCell::new(9)));
            temporary!(__tmp_182 = Rc::new(RefCell::new(3)));
            p_179(
                {
                    let __v: Value<
                        std_basic_format_string_char__int__int__double__int__double__int__int_,
                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__int__int__double__int__double__int__int_::constructor_1_1(__v.as_pointer(), Ptr::<i8 >::from_string_literal(b"{:>{}} {:.{}f} {:{}.{}f}|" ) ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_176.as_pointer()),
                RvalueRef::bind(__tmp_177.as_pointer()),
                RvalueRef::bind(__tmp_178.as_pointer()),
                RvalueRef::bind(__tmp_179.as_pointer()),
                RvalueRef::bind(__tmp_180.as_pointer()),
                RvalueRef::bind(__tmp_181.as_pointer()),
                RvalueRef::bind(__tmp_182.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_183: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_184: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_185: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_186: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_183 = Rc::new(RefCell::new(7)));
            temporary!(__tmp_184 = Rc::new(RefCell::new(5)));
            temporary!(__tmp_185 = Rc::new(RefCell::new(3.14159_f64)));
            temporary!(__tmp_186 = Rc::new(RefCell::new(2)));
            p_180(
                {
                    let __v: Value<std_basic_format_string_char__int__int__double__int_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__int__int__double__int_::constructor_1_1(
                        __v.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"{0:>{1}} {2:.{3}f}"),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_183.as_pointer()),
                RvalueRef::bind(__tmp_184.as_pointer()),
                RvalueRef::bind(__tmp_185.as_pointer()),
                RvalueRef::bind(__tmp_186.as_pointer()),
            )
        })
    };
    ({
        p_181(
            {
                let __v: Value<std_basic_format_string_char__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr7arr__const_char__ref_arr7arr__const_char__ref_arr2arr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_format_string_char__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr4arr__const_char__ref_arr7arr__const_char__ref_arr7arr__const_char__ref_arr2arr_::constructor_1_1(__v.as_pointer(), Ptr::<i8 >::from_string_literal(b"{:10}|{:<10}|{:>10}|{:^10}|{:.2}|{:-^10.3}|{:s}" ) ) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            Ptr::<i8>::from_string_literal(b"abc"),
            Ptr::<i8>::from_string_literal(b"abc"),
            Ptr::<i8>::from_string_literal(b"abc"),
            Ptr::<i8>::from_string_literal(b"abc"),
            Ptr::<i8>::from_string_literal(b"abcdef"),
            Ptr::<i8>::from_string_literal(b"abcdef"),
            Ptr::<i8>::from_string_literal(b"s"),
        )
    });
    {
        temporary!(__tmp_187: Value<AnyPtr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_188: Value<AnyPtr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_187 = Rc::new(RefCell::new(Ptr::<()>::null().to_any())));
            temporary!(__tmp_188 = Rc::new(RefCell::new(AnyPtr::default())));
            p_182(
                {
                    let __v: Value<std_basic_format_string_char__std_nullptr_t__void_ptr_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__std_nullptr_t__void_ptr_::constructor_1_1(
                        __v.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"{} {}"),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_187.as_pointer()),
                RvalueRef::bind(__tmp_188.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_189: Value<Point > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_190: Value<Point > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_191: Value<Color > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_192: Value<Color > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_189 = Rc::new(RefCell::new(Point { x: 1, y: 2 })));
            temporary!(__tmp_190 = Rc::new(RefCell::new(Point { x: 3, y: 4 })));
            temporary!(__tmp_191 = Rc::new(RefCell::new(Color_Green)));
            temporary!(__tmp_192 = Rc::new(RefCell::new(Color_Red)));
            p_183(
                {
                    let __v: Value<std_basic_format_string_char__Point__Point__Color__Color_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__Point__Point__Color__Color_::constructor_1_1(
                        __v.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"{} {:q} {:>8} {:^7}|"),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_189.as_pointer()),
                RvalueRef::bind(__tmp_190.as_pointer()),
                RvalueRef::bind(__tmp_191.as_pointer()),
                RvalueRef::bind(__tmp_192.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_193: Value<Hex > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_194: Value<Hex > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_193 = Rc::new(RefCell::new(Hex { v: 42 })));
            temporary!(__tmp_194 = Rc::new(RefCell::new(Hex { v: 255 })));
            p_184(
                {
                    let __v: Value<std_basic_format_string_char__Hex__Hex_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__Hex__Hex_::constructor_1_1(
                        __v.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"{:05} {:#x}"),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_193.as_pointer()),
                RvalueRef::bind(__tmp_194.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_195: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_195 = Rc::new(RefCell::new(7)));
            p_185(
                {
                    let __v: Value<std_basic_format_string_char__const_char__ref_arr3arr__int__const_char__ref_arr7arr__const_char__ref_arr10arr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__const_char__ref_arr3arr__int__const_char__ref_arr7arr__const_char__ref_arr10arr_::constructor_1_1(__v.as_pointer(), Ptr::<i8 >::from_string_literal(b"{:*^10}|{:\xc3\xa9>5}|{:5}|{:.3}" ) ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                Ptr::<i8>::from_string_literal(b"\xc3\xa9"),
                RvalueRef::bind(__tmp_195.as_pointer()),
                Ptr::<i8>::from_string_literal(b"\xe6\x97\xa5\xe6\x9c\xac"),
                Ptr::<i8>::from_string_literal(b"\xe6\x97\xa5\xe6\x9c\xac\xe8\xaa\x9e"),
            )
        })
    };
    {
        temporary!(__tmp_196: Value<i128 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_197: Value<u128 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_196 = Rc::new(RefCell::new((1_i128 << 100))));
            temporary!(__tmp_197 = Rc::new(RefCell::new((1_u128 << 127))));
            p_186(
                {
                    let __v: Value<std_basic_format_string_char____int128__unsigned___int128_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char____int128__unsigned___int128_::constructor_1_1(
                        __v.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"{} {:x}"),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_196.as_pointer()),
                RvalueRef::bind(__tmp_197.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_198: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_199: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_200: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_198 = Rc::new(RefCell::new(1234567)));
            temporary!(__tmp_199 = Rc::new(RefCell::new(true)));
            temporary!(__tmp_200 = Rc::new(RefCell::new(1.5_f64)));
            p_187(
                {
                    let __v: Value<std_basic_format_string_char__int__bool__double_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__int__bool__double_::constructor_1_1(
                        __v.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"{:L} {:L} {:.3Lf}"),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_198.as_pointer()),
                RvalueRef::bind(__tmp_199.as_pointer()),
                RvalueRef::bind(__tmp_200.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_201: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_201,
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __tmp_201.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"view")
                )
            );
            p_188(
                {
                    let __v: Value<std_basic_format_string_char__std_basic_string_view_char__std_char_traits_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__std_basic_string_view_char__std_char_traits_char___::constructor_1_1(__v.as_pointer(), Ptr::<i8 >::from_string_literal(b"{}" ) ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_201.as_pointer()),
            )
        })
    };
    let s: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_s = DestroyGuard::new(&s);
    {
        temporary!(__tmp_202: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_203: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_202 = Rc::new(RefCell::new(1)));
            temporary!(__tmp_203 = Rc::new(RefCell::new(2)));
            format_to_159(
                ({ back_inserter_0(LvalueRef::bind(s.as_pointer())) }),
                {
                    let __v: Value<std_basic_format_string_char__int__int_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__int__int_::constructor_1_2(
                        __v.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"{}-{}"),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_202.as_pointer()),
                RvalueRef::bind(__tmp_203.as_pointer()),
            )
        })
    };
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new((0..10).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut r: std_format_to_n_result_char_ptr_ = {
        temporary!(__tmp_204: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_204 = Rc::new(RefCell::new(1234567)));
            format_to_n_163(
                buf.decay(),
                4_isize,
                {
                    let __v: Value<std_basic_format_string_char__int_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__int_::constructor_1_1(
                        __v.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"{}"),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_204.as_pointer()),
            )
        })
    };
    r.out.write(0_i8);
    {
        temporary!(__tmp_205: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%s %s %ld %zu\n",
            (s.decay()),
            buf.decay(),
            (r.size as i64),
            ({
                temporary!(__tmp_205 = Rc::new(RefCell::new(1)));
                formatted_size_164(
                    {
                        let __v: Value<std_basic_format_string_char__int_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_basic_format_string_char__int_::constructor_1_2(
                            __v.as_pointer(),
                            Ptr::<i8>::from_string_literal(b"{:10}"),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    RvalueRef::bind(__tmp_205.as_pointer()),
                )
            })
        )
    };
    object!(v, (CxxVector<i8>), |v| CxxVector::construct(
        (v.clone()),
        ()
    ));
    {
        temporary!(__tmp_206: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_206 = Rc::new(RefCell::new(3.5_f64)));
            format_to_160(
                ({ back_inserter_1(LvalueRef::bind(v.as_pointer())) }),
                {
                    let __v: Value<std_basic_format_string_char__double_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__double_::constructor_1_1(
                        __v.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"{}"),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_206.as_pointer()),
            )
        })
    };
    printf!(b"%zu\n", (*v.borrow()).size());
    let mut e: Ptr<i8> = {
        temporary!(__tmp_207: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_207 = Rc::new(RefCell::new(7)));
            format_to_161(
                buf.decay(),
                {
                    let __v: Value<std_basic_format_string_char__int_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__int_::constructor_1_2(
                        __v.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"{:03}"),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_207.as_pointer()),
            )
        })
    };
    e.write(0_i8);
    printf!(b"%s\n", buf.decay());
    ({
        bad_192({
            let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                __v.as_pointer(),
                Ptr::<i8>::from_string_literal(b"{"),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })
    });
    ({
        bad_192({
            let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                __v.as_pointer(),
                Ptr::<i8>::from_string_literal(b"}"),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })
    });
    ({
        bad_192({
            let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                __v.as_pointer(),
                Ptr::<i8>::from_string_literal(b"{}"),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })
    });
    ({
        bad_193(
            {
                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __v.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"{0} {}"),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            1,
            2,
        )
    });
    ({
        bad_193(
            {
                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __v.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"{} {1}"),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            1,
            2,
        )
    });
    ({
        bad_194(
            {
                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __v.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"{:z}"),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            1,
        )
    });
    ({
        bad_195(
            {
                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __v.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"{:.}"),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            1_f64,
        )
    });
    ({
        bad_194(
            {
                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __v.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"{:s}"),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            1,
        )
    });
    ({
        bad_196(
            {
                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __v.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"{:d}"),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            Ptr::<i8>::from_string_literal(b"a"),
        )
    });
    ({
        bad_193(
            {
                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __v.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"{:{}}"),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            1,
            -1_i32,
        )
    });
    ({
        bad_197(
            {
                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __v.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"{:{}}"),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            1,
            Ptr::<i8>::from_string_literal(b"a"),
        )
    });
    ({
        bad_194(
            {
                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __v.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"{:c}"),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            1000,
        )
    });
    ({
        bad_198(
            {
                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __v.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"{:+}"),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            true,
        )
    });
    ({
        bad_199(
            {
                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __v.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"{:#}"),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            ('a' as i8),
        )
    });
    ({
        bad_195(
            {
                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __v.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"{:.99999f}"),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            1_f64,
        )
    });
    ({
        bad_194(
            {
                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __v.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"{x}"),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            1,
        )
    });
    ({
        bad_194(
            {
                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __v.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"{:"),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            1,
        )
    });
    ({
        bad_194(
            {
                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __v.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"{:5"),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            1,
        )
    });
    ({
        bad_194(
            {
                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __v.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"{0"),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            1,
        )
    });
    ({
        bad_194(
            {
                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __v.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"{:00}"),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            1,
        )
    });
    ({
        bad_194(
            {
                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __v.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"{:{"),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            1,
        )
    });
    object!(
        w,
        (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__),
        |w| {
            temporary!(__tmp_208: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_209: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_208 = Rc::new(RefCell::new(1)));
                temporary!(__tmp_209 = Rc::new(RefCell::new(2.5_f64)));
                format_155(
                    w.clone(),
                    {
                        let __v: Value<std_basic_format_string_wchar_t__int__const_wchar_t__ref_arr3arr__double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_basic_format_string_wchar_t__int__const_wchar_t__ref_arr3arr__double_::constructor_1_1(__v.as_pointer(), Ptr::<i32 >::from_string_literal(&[123 as i32 , 125 as i32 , 32 as i32 , 123 as i32 , 58 as i32 , 62 as i32 , 53 as i32 , 125 as i32 , 32 as i32 , 123 as i32 , 125 as i32 , 0 as i32 , ] ) ) ;
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    RvalueRef::bind(__tmp_208.as_pointer()),
                    Ptr::<i32>::from_string_literal(&[97 as i32, 98 as i32, 0 as i32]),
                    RvalueRef::bind(__tmp_209.as_pointer()),
                )
            })
        }
    );
    printf!(
        b"%ls\n",
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::c_str(
                LvalueRef::bind(w.as_pointer()),
            )
        })
    );
    let big: Value<f64> = Rc::new(RefCell::new(1e+300_f64));
    {
        temporary!(__tmp_210: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%zu\n",
            ((*temporary!(
                __tmp_210,
                ({
                    format_127(
                        __tmp_210.as_pointer(),
                        {
                            let __v: Value<std_basic_format_string_char__double_ref_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std_basic_format_string_char__double_ref_::constructor_1_1(
                                __v.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"{:f}"),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                        LvalueRef::bind(big.as_pointer()),
                    )
                })
            )
            .upgrade()
            .deref())
            .len()
                - 1)
        )
    };
    {
        temporary!(__tmp_211: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_211 = Rc::new(RefCell::new(0.1_f64)));
            p_189(
                {
                    let __v: Value<std_basic_format_string_char__double_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__double_::constructor_1_2(
                        __v.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"{:.50f}"),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_211.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_212: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_213: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_214: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_212 = Rc::new(RefCell::new(2.5_f64)));
            temporary!(__tmp_213 = Rc::new(RefCell::new(2.5_f64)));
            temporary!(__tmp_214 = Rc::new(RefCell::new(2.5_f64)));
            p_190(
                {
                    let __v: Value<std_basic_format_string_char__double__double__double_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__double__double__double_::constructor_1_1(
                        __v.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"{:.0f} {:.0e} {:.0g}"),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_212.as_pointer()),
                RvalueRef::bind(__tmp_213.as_pointer()),
                RvalueRef::bind(__tmp_214.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_215: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_216: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_215 = Rc::new(RefCell::new(0_f64)));
            temporary!(__tmp_216 = Rc::new(RefCell::new(1.5_f64)));
            p_191(
                {
                    let __v: Value<std_basic_format_string_char__double__double_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__double__double_::constructor_1_1(
                        __v.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"{:e} {:E}"),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_215.as_pointer()),
                RvalueRef::bind(__tmp_216.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_217: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_218: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_219: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_220: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_221: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_217 = Rc::new(RefCell::new(1e-04_f64)));
            temporary!(__tmp_218 = Rc::new(RefCell::new(0_f64)));
            temporary!(__tmp_219 = Rc::new(RefCell::new(1e+10_f64)));
            temporary!(__tmp_220 = Rc::new(RefCell::new(1_f64)));
            temporary!(__tmp_221 = Rc::new(RefCell::new(1_f64)));
            p_178(
                {
                    let __v: Value<
                        std_basic_format_string_char__double__double__double__double__double_,
                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_format_string_char__double__double__double__double__double_::constructor_1_2(__v.as_pointer(), Ptr::<i8 >::from_string_literal(b"{:#.4g} {:#g} {:#g} {:#e} {:#a}" ) ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                RvalueRef::bind(__tmp_217.as_pointer()),
                RvalueRef::bind(__tmp_218.as_pointer()),
                RvalueRef::bind(__tmp_219.as_pointer()),
                RvalueRef::bind(__tmp_220.as_pointer()),
                RvalueRef::bind(__tmp_221.as_pointer()),
            )
        })
    };
    let mut args : std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ( { make_format_args_85 ( LvalueRef ::bind ( s .as_pointer() ) , ) } ) ;
    {
        temporary!(__tmp_222: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_222 = Rc::new(RefCell::new(lambda! ( Generic , { } , | mut a : bool , | { { printf!( b"other\n" ) ;
} } , | mut a : i8 , | { { printf!( b"other\n" ) ;
} } , | mut a : i32 , | { { printf!( b"int %d\n" , a ) ;
} } , | mut a : u32 , | { { printf!( b"other\n" ) ;
} } , | mut a : i64 , | { { printf!( b"other\n" ) ;
} } , | mut a : u64 , | { { printf!( b"other\n" ) ;
} } , | mut a : i128 , | { { printf!( b"other\n" ) ;
} } , | mut a : u128 , | { { printf!( b"other\n" ) ;
} } , | mut a : f32 , | { { printf!( b"other\n" ) ;
} } , | mut a : f64 , | { { printf!( b"other\n" ) ;
} } , | mut a : f64 , | { { printf!( b"other\n" ) ;
} } , | mut a : Ptr< i8 > , | { { printf!( b"other\n" ) ;
} } , | mut a : std_basic_string_view_char__std_char_traits_char__ , | { { printf!( b"other\n" ) ;
} } , | mut a : AnyPtr , | { { printf!( b"other\n" ) ;
} } , | mut a : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle , | { { printf!( b"other\n" ) ;
} } , | mut a : std_monostate , | { { printf!( b"other\n" ) ;
} } ) )));
            visit_format_arg_84 ( RvalueRef ::bind ( __tmp_222.as_pointer() ) , <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() , )
        })
    };
    0
}
pub fn throwing___throw_length_error_46(mut what: Ptr<i8>) {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_length_error as ZeroInitialization>::zero_init());
            std_length_error::constructor_2(__p.clone(), (what).clone());
            __p
        },
        "std::length_error",
        [
            ("St12length_error", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
}
pub fn throwing___throw_out_of_range_37(mut what: Ptr<i8>) {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_out_of_range as ZeroInitialization>::zero_init());
            std_out_of_range::constructor_2(__p.clone(), (what).clone());
            __p
        },
        "std::out_of_range",
        [
            ("St12out_of_range", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
}
pub fn basic_string_construct_49(
    __return: Ptr<Vec<i8>>,
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    _a2: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let _a2 = _a2.const_cast();
    let string: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_string = DestroyGuard::new(&string);
    'loop_: while ({ (first).clone() } != { (last).clone() }) {
        'for_body: {
            {
                let mut __tmp_223 = { (first.read()) };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push((__tmp_223));
                    (*__b0).push(0)
                })
            };
        }
        first.prefix_inc();
    }
    __return.write((*string.borrow_mut()).take_chars());
    return;
}
pub fn basic_string_insert_200(
    self_: LvalueRef<Vec<i8>>,
    mut pos: usize,
    mut n: usize,
    mut c: i8,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    return LvalueRef::bind({
        temporary!(__tmp_224: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_224 = Rc::new(RefCell::new(
                    vec![(c); (n) as usize]
                        .iter()
                        .cloned()
                        .chain(std::iter::once(0))
                        .collect::<Vec<_>>()
                ))
            );
            throwing_basic_string_insert_82(
                LvalueRef::bind((self_).clone()),
                pos,
                LvalueRef::bind(__tmp_224.as_pointer()),
            )
        })
        .as_pointer()
    });
}
pub fn basic_string_insert_83(
    __return: Ptr<RandomAccessIterator<i8>>,
    self_: LvalueRef<Vec<i8>>,
    position: ParameterObject<RandomAccessIterator<i8>>,
    mut c: i8,
) {
    let position = position.as_pointer();
    let self_ = self_.as_pointer();
    let mut pos: usize = {
        temporary!(__tmp_226: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ((match (temporary!(
            __tmp_226 = Rc::new(RefCell::new(RandomAccessIterator::Vec((self_.decay()))))
        ),)
        {
            (__tmp_225,) => {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((position).clone()).bind_lvalue_const(),
                    ((__tmp_225).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }
        }) as usize)
    };
    {
        temporary!(__tmp_227: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_227 = Rc::new(RefCell::new(
                    vec![(c); (1_usize) as usize]
                        .iter()
                        .cloned()
                        .chain(std::iter::once(0))
                        .collect::<Vec<_>>()
                ))
            );
            throwing_basic_string_insert_82(
                LvalueRef::bind((self_).clone()),
                pos,
                LvalueRef::bind(__tmp_227.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_228: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __n: Value<isize> = Rc::new(RefCell::new((pos as isize)));
            Addition::addition(
                (__return.clone()),
                (temporary!(
                    __tmp_228 = Rc::new(RefCell::new(RandomAccessIterator::Vec((self_.decay()))))
                ))
                .bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
        }
    };
    return;
}
pub fn basic_string_convert_50(
    self_: LvalueRef<Const<Vec<i8>>>,
) -> std_basic_string_view_char__std_char_traits_char__ {
    let self_ = self_.const_cast();
    return {
        let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_basic_string_view_char__std_char_traits_char__::constructor_3(
            __v.as_pointer(),
            (self_.decay()),
            { ((*self_.upgrade().deref()).len() - 1) },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn basic_string_append_79(
    self_: LvalueRef<Vec<i8>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    let view = view.const_cast();
    return LvalueRef::bind({
        let mut __tmp_229 = {
            ({
                std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                    (view).clone(),
                ))
            })
        };
        let mut __tmp_230 = {
            ({
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    (view).clone(),
                ))
            })
        };
        let __s = (__tmp_229).with_slice((__tmp_230), |__s| __s.to_vec());
        self_.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
        (self_).clone()
    });
}
pub fn char_traits_eq_38(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ((a.read()) as i32) } == { ((b.read()) as i32) });
}
pub fn char_traits_eq_41(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ (a.read()) } == { (b.read()) });
}
pub fn char_traits_lt_40(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({ (a.read()) } < { (b.read()) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn check_position_201(self_: LvalueRef<Const<Vec<i8>>>, mut pos: usize, mut name: Ptr<i8>) {
    let self_ = self_.const_cast();
    if ({ pos } > { ((*self_.upgrade().deref()).len() - 1) }) {
        {
            temporary!(__tmp_232: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_233: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_231: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                throwing___throw_out_of_range_37(
                    (temporary!(
                        __tmp_231 = Rc::new(RefCell::new(
                            ({
                                let mut __tmp2 = ({
                                    let mut __s = ({
                                        let mut __tmp2 = ({
                                            let mut __s = ({
                                                let mut __tmp2 = ({
                                                    let mut __tmp2 = ({
                                                        let mut __bytes =
                                                            (Ptr::<i8>::from_string_literal(
                                                                b"basic_string::",
                                                            ))
                                                            .to_c_bytes();
                                                        __bytes.push(0);
                                                        __bytes
                                                    });
                                                    __tmp2.pop();
                                                    (name).with_c_str(|__s| {
                                                        __tmp2.extend_from_slice(__s)
                                                    });
                                                    __tmp2.push(0);
                                                    __tmp2
                                                });
                                                __tmp2.pop();
                                                (Ptr::<i8>::from_string_literal(
                                                    b": __pos (which is ",
                                                ))
                                                .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                                __tmp2.push(0);
                                                __tmp2
                                            });
                                            __s.append_chars(
                                                (*temporary!(
                                                    __tmp_232 = Rc::new(RefCell::new(
                                                        (pos as u64)
                                                            .format_into(
                                                                &mut std::fmt::NumBuffer::new()
                                                            )
                                                            .bytes()
                                                            .map(|__b| __b as i8)
                                                            .chain([0])
                                                            .collect::<Vec<_>>()
                                                    ))
                                                )
                                                .upgrade()
                                                .deref())
                                                .chars(),
                                            );
                                            __s
                                        });
                                        __tmp2.pop();
                                        (Ptr::<i8>::from_string_literal(
                                            b") > this->size() (which is ",
                                        ))
                                        .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                        __tmp2.push(0);
                                        __tmp2
                                    });
                                    __s.append_chars(
                                        (*temporary!(
                                            __tmp_233 = Rc::new(RefCell::new(
                                                ({
                                                    (((*self_.upgrade().deref()).len() - 1) as u64)
                                                })
                                                .format_into(&mut std::fmt::NumBuffer::new())
                                                .bytes()
                                                .map(|__b| __b as i8)
                                                .chain([0])
                                                .collect::<Vec<_>>()
                                            ))
                                        )
                                        .upgrade()
                                        .deref())
                                        .chars(),
                                    );
                                    __s
                                });
                                __tmp2.pop();
                                (Ptr::<i8>::from_string_literal(b")"))
                                    .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                __tmp2.push(0);
                                __tmp2
                            })
                        ))
                    )
                    .decay()),
                )
            })
        };
    }
}
pub fn throwing_basic_string_insert_82(
    self_: LvalueRef<Vec<i8>>,
    mut pos: usize,
    other: LvalueRef<Const<Vec<i8>>>,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    let other = other.const_cast();
    ({
        check_position_201(
            LvalueRef::bind((self_).clone()),
            pos,
            Ptr::<i8>::from_string_literal(b"insert"),
        )
    });
    return LvalueRef::bind({
        let mut __tmp_234 = { (*other.upgrade().deref()).clone() };
        self_.with_mut(|__v: &mut Vec<i8>| __v.insert_chars((pos), (__tmp_234).chars()));
        (self_).clone()
    });
}
pub fn throwing_basic_string_insert_81(
    self_: LvalueRef<Vec<i8>>,
    mut pos: usize,
    mut n: usize,
    mut c: i8,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    ({
        check_position_201(
            LvalueRef::bind((self_).clone()),
            pos,
            Ptr::<i8>::from_string_literal(b"insert"),
        )
    });
    return LvalueRef::bind(
        ({ basic_string_insert_200(LvalueRef::bind((self_).clone()), pos, n, c) }).as_pointer(),
    );
}
impl CopyAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = npos_36.with(|_| ());
    let _ = npos_39.with(|_| ());
    let _ = npos_43.with(|_| ());
    let _ = _S_is_string_55.with(|_| ());
    let _ = _S_is_string_56.with(|_| ());
    let _ = _S_is_string_57.with(|_| ());
    let _ = _S_is_string_58.with(|_| ());
    let _ = _S_is_string_59.with(|_| ());
    let _ = _S_is_string_60.with(|_| ());
    let _ = _S_is_string_61.with(|_| ());
}
