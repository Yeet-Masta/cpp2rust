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
pub unsafe fn end_0(arr_: *const [std_text_encoding__Rep; 897]) -> *const std_text_encoding__Rep {
    return (*arr_).as_ptr().offset((897_u64) as isize);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __locale_struct {
    pub __locales: [*mut __locale_data; 13],
    pub __ctype_b: *const u16,
    pub __ctype_tolower: *const i32,
    pub __ctype_toupper: *const i32,
    pub __names: [*const libc::c_char; 13],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_0__int__long__unsigned_int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest_2: RvalueRef<i64>,
        rest_3: RvalueRef<u32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        let rest_2 = rest_2.as_ptr() as *mut i64;
        let rest_3 = rest_3.as_ptr() as *mut u32;
        std___cpp2rust_tuple_elements_1__long__unsigned_int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest_2),
            RvalueRef::bind(rest_3),
        );
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int__long__unsigned_int_ {
    pub __base: std___cpp2rust_tuple_elements_1__long__unsigned_int_,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int__long__unsigned_int_ {}
impl std___cpp2rust_tuple_elements_1__long__unsigned_int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i64>,
        rest: RvalueRef<u32>,
    ) {
        let first = first.as_ptr() as *mut i64;
        let rest = rest.as_ptr() as *mut u32;
        std___cpp2rust_tuple_elements_2__unsigned_int_::constructor_2_1(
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
pub struct std___cpp2rust_tuple_elements_1__long__unsigned_int_ {
    pub __base: std___cpp2rust_tuple_elements_2__unsigned_int_,
    pub element: i64,
}
impl std___cpp2rust_tuple_elements_1__long__unsigned_int_ {}
impl std___cpp2rust_tuple_elements_2__unsigned_int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<u32>,
    ) {
        let first = first.as_ptr() as *mut u32;
        _ = <std___cpp2rust_tuple_elements_3_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2__unsigned_int_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_3_>,
    pub element: u32,
}
impl std___cpp2rust_tuple_elements_2__unsigned_int_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_3_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_3_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_3_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_3_ {
                __empty: EmptyObject::new(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_element_1(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__long__unsigned_int_>,
) -> LvalueRef<i32> {
    let elements =
        elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int__long__unsigned_int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_2(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__long__unsigned_int_>,
) -> LvalueRef<i64> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__long__unsigned_int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_3(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__unsigned_int_>,
) -> LvalueRef<u32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_2__unsigned_int_;
    return LvalueRef::bind(&mut (*elements).element);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_convert_tag {
    __empty: EmptyObject,
}
impl std_tuple_int__long__unsigned_int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: RvalueRef<i64>,
        values_2: RvalueRef<u32>,
    ) {
        let values_0 = values_0.as_ptr() as *mut i32;
        let values_1 = values_1.as_ptr() as *mut i64;
        let values_2 = values_2.as_ptr() as *mut u32;
        std___cpp2rust_tuple_elements_0__int__long__unsigned_int_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
            RvalueRef::bind(values_2),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int__long__unsigned_int__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int__long__unsigned_int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int__long__unsigned_int_,
}
pub unsafe fn get_4(t: LvalueRef<std_tuple_int__long__unsigned_int_>) -> LvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_int__long__unsigned_int_;
    return LvalueRef::bind(
        (__cpp2rust_element_1(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32,
    );
}
pub unsafe fn get_5(t: LvalueRef<std_tuple_int__long__unsigned_int_>) -> LvalueRef<i64> {
    let t = t.as_ptr() as *mut std_tuple_int__long__unsigned_int_;
    return LvalueRef::bind(
        (__cpp2rust_element_2(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr() as *mut i64,
    );
}
pub unsafe fn get_6(t: LvalueRef<std_tuple_int__long__unsigned_int_>) -> LvalueRef<u32> {
    let t = t.as_ptr() as *mut std_tuple_int__long__unsigned_int_;
    return LvalueRef::bind(
        (__cpp2rust_element_3(LvalueRef::bind(&mut (*t).__elements.__base.__base))).as_ptr()
            as *mut u32,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Begin {
    __empty: EmptyObject,
}
impl std_ranges___access__Begin {
    unsafe fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<Vec<libc::c_char>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut Vec<libc::c_char>;
        {
            {
                __return.write(RandomAccessIterator::Vec((*t_).as_mut_ptr()));
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__End {
    __empty: EmptyObject,
}
impl std_ranges___access__End {
    unsafe fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<Vec<libc::c_char>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut Vec<libc::c_char>;
        {
            {
                __return.write(RandomAccessIterator::Vec(
                    (*t_).as_mut_ptr().add((*t_).len() - 1),
                ));
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Size {
    __empty: EmptyObject,
}
impl std_ranges___access__Size {
    unsafe fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<libc::c_char>>,
    ) -> usize {
        let this = this.as_ptr() as *const std_ranges___access__Size;
        let t_ = t_.as_ptr() as *mut Vec<libc::c_char>;
        {
            {
                return (*t_).len() - 1;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Empty {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Data {
    __empty: EmptyObject,
}
impl std_ranges___access__Data {
    unsafe fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<libc::c_char>>,
    ) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_ranges___access__Data;
        let t_ = t_.as_ptr() as *mut Vec<libc::c_char>;
        {
            return (*t_).as_mut_ptr();
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut begin_7: std::cell::LazyCell<std_ranges___access__Begin> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Begin>::default() });
pub static mut end_8: std::cell::LazyCell<std_ranges___access__End> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__End>::default() });
pub static mut size_9: std::cell::LazyCell<std_ranges___access__Size> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Size>::default() });
pub static mut empty_10: std::cell::LazyCell<std_ranges___access__Empty> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Empty>::default() });
pub static mut data_11: std::cell::LazyCell<std_ranges___access__Data> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Data>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_text_encoding_aliases_view_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__CBegin {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__CEnd {
    __empty: EmptyObject,
}
pub static mut cbegin_12: std::cell::LazyCell<std_ranges___access__CBegin> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__CBegin>::default() });
pub static mut cend_13: std::cell::LazyCell<std_ranges___access__CEnd> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__CEnd>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___advance_fn {
    __empty: EmptyObject,
}
pub static mut advance_14: std::cell::LazyCell<std_ranges___advance_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___advance_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___prev_fn {
    __empty: EmptyObject,
}
pub static mut prev_15: std::cell::LazyCell<std_ranges___prev_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___prev_fn>::default() });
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
pub static mut npos_16: std::cell::LazyCell<usize> =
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
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return ((*this).size_) == (0_usize);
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
    pub unsafe fn copy(
        this: LvalueRef<Const<Self>>,
        mut to: *mut libc::c_char,
        mut n: usize,
        mut pos: usize,
    ) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        let mut from: std_basic_string_view_char__std_char_traits_char__ =
            std_basic_string_view_char__std_char_traits_char__::substr(
                LvalueRef::bind(this),
                pos,
                n,
            );
        {
            let _from: *const libc::c_char = from.data_;
            let _n: usize = from.size_;
            char_traits_copy_17(to, _from, _n)
        };
        return from.size_;
    }
    pub unsafe fn substr(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        if (pos) > ((*this).size_) {
            std::process::abort();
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
    pub unsafe fn compare_31(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if {
                        let _a: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        char_traits_lt_18(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_18(LvalueRef::bind(_a), LvalueRef::bind(_b))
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
    pub unsafe fn find_47(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        mut pos: usize,
    ) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        'loop_: while (pos) < ((*this).size_) {
            'for_body: {
                if char_traits_eq_19(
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
            temporary!(__tmp_0: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_0 = 0 as libc::c_char);
                char_traits_eq_19(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_0),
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
pub unsafe fn operator_eq_20(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return ((std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const a,
    ))) == (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const b,
    )))) && ((std_basic_string_view_char__std_char_traits_char__::compare_31(
        LvalueRef::bind(&raw const a),
        b,
    )) == (0));
}
pub unsafe fn operator_eq_21(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return ((std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const a,
    ))) == (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const b,
    )))) && ((std_basic_string_view_char__std_char_traits_char__::compare_31(
        LvalueRef::bind(&raw const a),
        b,
    )) == (0));
}
pub unsafe fn __cpp2rust_next_of_encoding_22(
    mut name: std_basic_string_view_char__std_char_traits_char__,
    pos: LvalueRef<usize>,
    after_digit: LvalueRef<bool>,
) -> libc::c_char {
    let pos = pos.as_ptr() as *mut usize;
    let after_digit = after_digit.as_ptr() as *mut bool;
    'loop_: while (*pos)
        < (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
            &raw const name,
        )))
    {
        let mut c: libc::c_char =
            *((std_basic_string_view_char__std_char_traits_char__::operator_index(
                LvalueRef::bind(&raw const name),
                (*pos).postfix_inc(),
            ))
            .as_ptr() as *const libc::c_char);
        if ((c as i32) >= (('A' as libc::c_char) as i32))
            && ((c as i32) <= (('Z' as libc::c_char) as i32))
        {
            c = (((c as i32) - (('A' as libc::c_char) as i32)) + (('a' as libc::c_char) as i32))
                as libc::c_char;
        }
        let mut digit: bool = ((c as i32) >= (('0' as libc::c_char) as i32))
            && ((c as i32) <= (('9' as libc::c_char) as i32));
        if (!(digit))
            && (!(((c as i32) >= (('a' as libc::c_char) as i32))
                && ((c as i32) <= (('z' as libc::c_char) as i32))))
        {
            (*after_digit) = false;
            continue 'loop_;
        }
        if ((c as i32) == (('0' as libc::c_char) as i32)) && (!(*after_digit)) {
            continue 'loop_;
        }
        (*after_digit) = digit;
        return c;
    }
    return 0 as libc::c_char;
}
pub unsafe fn __cpp2rust_same_encoding_23(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let mut i: usize = 0_usize;
    let mut j: usize = 0_usize;
    let mut digit_a: bool = false;
    let mut digit_b: bool = false;
    'loop_: while true {
        let mut c: libc::c_char = __cpp2rust_next_of_encoding_22(
            a,
            LvalueRef::bind(&mut i),
            LvalueRef::bind(&mut digit_a),
        );
        if (c as i32)
            != (__cpp2rust_next_of_encoding_22(
                b,
                LvalueRef::bind(&mut j),
                LvalueRef::bind(&mut digit_b),
            ) as i32)
        {
            return false;
        }
        if (c as i32) == (0) {
            return true;
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_environment_encoding_24()
-> std_basic_string_view_char__std_char_traits_char__ {
    let mut name: std_basic_string_view_char__std_char_traits_char__ =
        <std_basic_string_view_char__std_char_traits_char__>::default();
    {
        let mut locale: *mut __locale_struct =
            newlocale_foreign((1) << (0), c"".as_ptr(), std::ptr::null_mut());
        if !(locale).is_null() {
            name = {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    &raw mut __v,
                    (nl_langinfo_l_foreign((14_u32) as i32, locale)).cast_const(),
                );
                __v
            };
            freelocale_foreign(locale);
        }
    }
    return name;
}
pub static mut max_name_length_25: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { 63_usize });
pub type std_text_encoding_id = i32;
pub const std_text_encoding_id_other: std_text_encoding_id = 1;
pub const std_text_encoding_id_unknown: std_text_encoding_id = 2;
pub const std_text_encoding_id_ASCII: std_text_encoding_id = 3;
pub const std_text_encoding_id_ISOLatin1: std_text_encoding_id = 4;
pub const std_text_encoding_id_ISOLatin2: std_text_encoding_id = 5;
pub const std_text_encoding_id_ISOLatin3: std_text_encoding_id = 6;
pub const std_text_encoding_id_ISOLatin4: std_text_encoding_id = 7;
pub const std_text_encoding_id_ISOLatinCyrillic: std_text_encoding_id = 8;
pub const std_text_encoding_id_ISOLatinArabic: std_text_encoding_id = 9;
pub const std_text_encoding_id_ISOLatinGreek: std_text_encoding_id = 10;
pub const std_text_encoding_id_ISOLatinHebrew: std_text_encoding_id = 11;
pub const std_text_encoding_id_ISOLatin5: std_text_encoding_id = 12;
pub const std_text_encoding_id_ISOLatin6: std_text_encoding_id = 13;
pub const std_text_encoding_id_ISOTextComm: std_text_encoding_id = 14;
pub const std_text_encoding_id_HalfWidthKatakana: std_text_encoding_id = 15;
pub const std_text_encoding_id_JISEncoding: std_text_encoding_id = 16;
pub const std_text_encoding_id_ShiftJIS: std_text_encoding_id = 17;
pub const std_text_encoding_id_EUCPkdFmtJapanese: std_text_encoding_id = 18;
pub const std_text_encoding_id_EUCFixWidJapanese: std_text_encoding_id = 19;
pub const std_text_encoding_id_ISO4UnitedKingdom: std_text_encoding_id = 20;
pub const std_text_encoding_id_ISO11SwedishForNames: std_text_encoding_id = 21;
pub const std_text_encoding_id_ISO15Italian: std_text_encoding_id = 22;
pub const std_text_encoding_id_ISO17Spanish: std_text_encoding_id = 23;
pub const std_text_encoding_id_ISO21German: std_text_encoding_id = 24;
pub const std_text_encoding_id_ISO60DanishNorwegian: std_text_encoding_id = 25;
pub const std_text_encoding_id_ISO69French: std_text_encoding_id = 26;
pub const std_text_encoding_id_ISO10646UTF1: std_text_encoding_id = 27;
pub const std_text_encoding_id_ISO646basic1983: std_text_encoding_id = 28;
pub const std_text_encoding_id_INVARIANT: std_text_encoding_id = 29;
pub const std_text_encoding_id_ISO2IntlRefVersion: std_text_encoding_id = 30;
pub const std_text_encoding_id_NATSSEFI: std_text_encoding_id = 31;
pub const std_text_encoding_id_NATSSEFIADD: std_text_encoding_id = 32;
pub const std_text_encoding_id_ISO10Swedish: std_text_encoding_id = 35;
pub const std_text_encoding_id_KSC56011987: std_text_encoding_id = 36;
pub const std_text_encoding_id_ISO2022KR: std_text_encoding_id = 37;
pub const std_text_encoding_id_EUCKR: std_text_encoding_id = 38;
pub const std_text_encoding_id_ISO2022JP: std_text_encoding_id = 39;
pub const std_text_encoding_id_ISO2022JP2: std_text_encoding_id = 40;
pub const std_text_encoding_id_ISO13JISC6220jp: std_text_encoding_id = 41;
pub const std_text_encoding_id_ISO14JISC6220ro: std_text_encoding_id = 42;
pub const std_text_encoding_id_ISO16Portuguese: std_text_encoding_id = 43;
pub const std_text_encoding_id_ISO18Greek7Old: std_text_encoding_id = 44;
pub const std_text_encoding_id_ISO19LatinGreek: std_text_encoding_id = 45;
pub const std_text_encoding_id_ISO25French: std_text_encoding_id = 46;
pub const std_text_encoding_id_ISO27LatinGreek1: std_text_encoding_id = 47;
pub const std_text_encoding_id_ISO5427Cyrillic: std_text_encoding_id = 48;
pub const std_text_encoding_id_ISO42JISC62261978: std_text_encoding_id = 49;
pub const std_text_encoding_id_ISO47BSViewdata: std_text_encoding_id = 50;
pub const std_text_encoding_id_ISO49INIS: std_text_encoding_id = 51;
pub const std_text_encoding_id_ISO50INIS8: std_text_encoding_id = 52;
pub const std_text_encoding_id_ISO51INISCyrillic: std_text_encoding_id = 53;
pub const std_text_encoding_id_ISO54271981: std_text_encoding_id = 54;
pub const std_text_encoding_id_ISO5428Greek: std_text_encoding_id = 55;
pub const std_text_encoding_id_ISO57GB1988: std_text_encoding_id = 56;
pub const std_text_encoding_id_ISO58GB231280: std_text_encoding_id = 57;
pub const std_text_encoding_id_ISO61Norwegian2: std_text_encoding_id = 58;
pub const std_text_encoding_id_ISO70VideotexSupp1: std_text_encoding_id = 59;
pub const std_text_encoding_id_ISO84Portuguese2: std_text_encoding_id = 60;
pub const std_text_encoding_id_ISO85Spanish2: std_text_encoding_id = 61;
pub const std_text_encoding_id_ISO86Hungarian: std_text_encoding_id = 62;
pub const std_text_encoding_id_ISO87JISX0208: std_text_encoding_id = 63;
pub const std_text_encoding_id_ISO88Greek7: std_text_encoding_id = 64;
pub const std_text_encoding_id_ISO89ASMO449: std_text_encoding_id = 65;
pub const std_text_encoding_id_ISO90: std_text_encoding_id = 66;
pub const std_text_encoding_id_ISO91JISC62291984a: std_text_encoding_id = 67;
pub const std_text_encoding_id_ISO92JISC62991984b: std_text_encoding_id = 68;
pub const std_text_encoding_id_ISO93JIS62291984badd: std_text_encoding_id = 69;
pub const std_text_encoding_id_ISO94JIS62291984hand: std_text_encoding_id = 70;
pub const std_text_encoding_id_ISO95JIS62291984handadd: std_text_encoding_id = 71;
pub const std_text_encoding_id_ISO96JISC62291984kana: std_text_encoding_id = 72;
pub const std_text_encoding_id_ISO2033: std_text_encoding_id = 73;
pub const std_text_encoding_id_ISO99NAPLPS: std_text_encoding_id = 74;
pub const std_text_encoding_id_ISO102T617bit: std_text_encoding_id = 75;
pub const std_text_encoding_id_ISO103T618bit: std_text_encoding_id = 76;
pub const std_text_encoding_id_ISO111ECMACyrillic: std_text_encoding_id = 77;
pub const std_text_encoding_id_ISO121Canadian1: std_text_encoding_id = 78;
pub const std_text_encoding_id_ISO122Canadian2: std_text_encoding_id = 79;
pub const std_text_encoding_id_ISO123CSAZ24341985gr: std_text_encoding_id = 80;
pub const std_text_encoding_id_ISO88596E: std_text_encoding_id = 81;
pub const std_text_encoding_id_ISO88596I: std_text_encoding_id = 82;
pub const std_text_encoding_id_ISO128T101G2: std_text_encoding_id = 83;
pub const std_text_encoding_id_ISO88598E: std_text_encoding_id = 84;
pub const std_text_encoding_id_ISO88598I: std_text_encoding_id = 85;
pub const std_text_encoding_id_ISO139CSN369103: std_text_encoding_id = 86;
pub const std_text_encoding_id_ISO141JUSIB1002: std_text_encoding_id = 87;
pub const std_text_encoding_id_ISO143IECP271: std_text_encoding_id = 88;
pub const std_text_encoding_id_ISO146Serbian: std_text_encoding_id = 89;
pub const std_text_encoding_id_ISO147Macedonian: std_text_encoding_id = 90;
pub const std_text_encoding_id_ISO150: std_text_encoding_id = 91;
pub const std_text_encoding_id_ISO151Cuba: std_text_encoding_id = 92;
pub const std_text_encoding_id_ISO6937Add: std_text_encoding_id = 93;
pub const std_text_encoding_id_ISO153GOST1976874: std_text_encoding_id = 94;
pub const std_text_encoding_id_ISO8859Supp: std_text_encoding_id = 95;
pub const std_text_encoding_id_ISO10367Box: std_text_encoding_id = 96;
pub const std_text_encoding_id_ISO158Lap: std_text_encoding_id = 97;
pub const std_text_encoding_id_ISO159JISX02121990: std_text_encoding_id = 98;
pub const std_text_encoding_id_ISO646Danish: std_text_encoding_id = 99;
pub const std_text_encoding_id_USDK: std_text_encoding_id = 100;
pub const std_text_encoding_id_DKUS: std_text_encoding_id = 101;
pub const std_text_encoding_id_KSC5636: std_text_encoding_id = 102;
pub const std_text_encoding_id_Unicode11UTF7: std_text_encoding_id = 103;
pub const std_text_encoding_id_ISO2022CN: std_text_encoding_id = 104;
pub const std_text_encoding_id_ISO2022CNEXT: std_text_encoding_id = 105;
pub const std_text_encoding_id_UTF8: std_text_encoding_id = 106;
pub const std_text_encoding_id_ISO885913: std_text_encoding_id = 109;
pub const std_text_encoding_id_ISO885914: std_text_encoding_id = 110;
pub const std_text_encoding_id_ISO885915: std_text_encoding_id = 111;
pub const std_text_encoding_id_ISO885916: std_text_encoding_id = 112;
pub const std_text_encoding_id_GBK: std_text_encoding_id = 113;
pub const std_text_encoding_id_GB18030: std_text_encoding_id = 114;
pub const std_text_encoding_id_OSDEBCDICDF0415: std_text_encoding_id = 115;
pub const std_text_encoding_id_OSDEBCDICDF03IRV: std_text_encoding_id = 116;
pub const std_text_encoding_id_OSDEBCDICDF041: std_text_encoding_id = 117;
pub const std_text_encoding_id_ISO115481: std_text_encoding_id = 118;
pub const std_text_encoding_id_KZ1048: std_text_encoding_id = 119;
pub const std_text_encoding_id_UCS2: std_text_encoding_id = 1000;
pub const std_text_encoding_id_UCS4: std_text_encoding_id = 1001;
pub const std_text_encoding_id_UnicodeASCII: std_text_encoding_id = 1002;
pub const std_text_encoding_id_UnicodeLatin1: std_text_encoding_id = 1003;
pub const std_text_encoding_id_UnicodeJapanese: std_text_encoding_id = 1004;
pub const std_text_encoding_id_UnicodeIBM1261: std_text_encoding_id = 1005;
pub const std_text_encoding_id_UnicodeIBM1268: std_text_encoding_id = 1006;
pub const std_text_encoding_id_UnicodeIBM1276: std_text_encoding_id = 1007;
pub const std_text_encoding_id_UnicodeIBM1264: std_text_encoding_id = 1008;
pub const std_text_encoding_id_UnicodeIBM1265: std_text_encoding_id = 1009;
pub const std_text_encoding_id_Unicode11: std_text_encoding_id = 1010;
pub const std_text_encoding_id_SCSU: std_text_encoding_id = 1011;
pub const std_text_encoding_id_UTF7: std_text_encoding_id = 1012;
pub const std_text_encoding_id_UTF16BE: std_text_encoding_id = 1013;
pub const std_text_encoding_id_UTF16LE: std_text_encoding_id = 1014;
pub const std_text_encoding_id_UTF16: std_text_encoding_id = 1015;
pub const std_text_encoding_id_CESU8: std_text_encoding_id = 1016;
pub const std_text_encoding_id_UTF32: std_text_encoding_id = 1017;
pub const std_text_encoding_id_UTF32BE: std_text_encoding_id = 1018;
pub const std_text_encoding_id_UTF32LE: std_text_encoding_id = 1019;
pub const std_text_encoding_id_BOCU1: std_text_encoding_id = 1020;
pub const std_text_encoding_id_UTF7IMAP: std_text_encoding_id = 1021;
pub const std_text_encoding_id_Windows30Latin1: std_text_encoding_id = 2000;
pub const std_text_encoding_id_Windows31Latin1: std_text_encoding_id = 2001;
pub const std_text_encoding_id_Windows31Latin2: std_text_encoding_id = 2002;
pub const std_text_encoding_id_Windows31Latin5: std_text_encoding_id = 2003;
pub const std_text_encoding_id_HPRoman8: std_text_encoding_id = 2004;
pub const std_text_encoding_id_AdobeStandardEncoding: std_text_encoding_id = 2005;
pub const std_text_encoding_id_VenturaUS: std_text_encoding_id = 2006;
pub const std_text_encoding_id_VenturaInternational: std_text_encoding_id = 2007;
pub const std_text_encoding_id_DECMCS: std_text_encoding_id = 2008;
pub const std_text_encoding_id_PC850Multilingual: std_text_encoding_id = 2009;
pub const std_text_encoding_id_PC8DanishNorwegian: std_text_encoding_id = 2012;
pub const std_text_encoding_id_PC862LatinHebrew: std_text_encoding_id = 2013;
pub const std_text_encoding_id_PC8Turkish: std_text_encoding_id = 2014;
pub const std_text_encoding_id_IBMSymbols: std_text_encoding_id = 2015;
pub const std_text_encoding_id_IBMThai: std_text_encoding_id = 2016;
pub const std_text_encoding_id_HPLegal: std_text_encoding_id = 2017;
pub const std_text_encoding_id_HPPiFont: std_text_encoding_id = 2018;
pub const std_text_encoding_id_HPMath8: std_text_encoding_id = 2019;
pub const std_text_encoding_id_HPPSMath: std_text_encoding_id = 2020;
pub const std_text_encoding_id_HPDesktop: std_text_encoding_id = 2021;
pub const std_text_encoding_id_VenturaMath: std_text_encoding_id = 2022;
pub const std_text_encoding_id_MicrosoftPublishing: std_text_encoding_id = 2023;
pub const std_text_encoding_id_Windows31J: std_text_encoding_id = 2024;
pub const std_text_encoding_id_GB2312: std_text_encoding_id = 2025;
pub const std_text_encoding_id_Big5: std_text_encoding_id = 2026;
pub const std_text_encoding_id_Macintosh: std_text_encoding_id = 2027;
pub const std_text_encoding_id_IBM037: std_text_encoding_id = 2028;
pub const std_text_encoding_id_IBM038: std_text_encoding_id = 2029;
pub const std_text_encoding_id_IBM273: std_text_encoding_id = 2030;
pub const std_text_encoding_id_IBM274: std_text_encoding_id = 2031;
pub const std_text_encoding_id_IBM275: std_text_encoding_id = 2032;
pub const std_text_encoding_id_IBM277: std_text_encoding_id = 2033;
pub const std_text_encoding_id_IBM278: std_text_encoding_id = 2034;
pub const std_text_encoding_id_IBM280: std_text_encoding_id = 2035;
pub const std_text_encoding_id_IBM281: std_text_encoding_id = 2036;
pub const std_text_encoding_id_IBM284: std_text_encoding_id = 2037;
pub const std_text_encoding_id_IBM285: std_text_encoding_id = 2038;
pub const std_text_encoding_id_IBM290: std_text_encoding_id = 2039;
pub const std_text_encoding_id_IBM297: std_text_encoding_id = 2040;
pub const std_text_encoding_id_IBM420: std_text_encoding_id = 2041;
pub const std_text_encoding_id_IBM423: std_text_encoding_id = 2042;
pub const std_text_encoding_id_IBM424: std_text_encoding_id = 2043;
pub const std_text_encoding_id_PC8CodePage437: std_text_encoding_id = 2011;
pub const std_text_encoding_id_IBM500: std_text_encoding_id = 2044;
pub const std_text_encoding_id_IBM851: std_text_encoding_id = 2045;
pub const std_text_encoding_id_PCp852: std_text_encoding_id = 2010;
pub const std_text_encoding_id_IBM855: std_text_encoding_id = 2046;
pub const std_text_encoding_id_IBM857: std_text_encoding_id = 2047;
pub const std_text_encoding_id_IBM860: std_text_encoding_id = 2048;
pub const std_text_encoding_id_IBM861: std_text_encoding_id = 2049;
pub const std_text_encoding_id_IBM863: std_text_encoding_id = 2050;
pub const std_text_encoding_id_IBM864: std_text_encoding_id = 2051;
pub const std_text_encoding_id_IBM865: std_text_encoding_id = 2052;
pub const std_text_encoding_id_IBM868: std_text_encoding_id = 2053;
pub const std_text_encoding_id_IBM869: std_text_encoding_id = 2054;
pub const std_text_encoding_id_IBM870: std_text_encoding_id = 2055;
pub const std_text_encoding_id_IBM871: std_text_encoding_id = 2056;
pub const std_text_encoding_id_IBM880: std_text_encoding_id = 2057;
pub const std_text_encoding_id_IBM891: std_text_encoding_id = 2058;
pub const std_text_encoding_id_IBM903: std_text_encoding_id = 2059;
pub const std_text_encoding_id_IBM904: std_text_encoding_id = 2060;
pub const std_text_encoding_id_IBM905: std_text_encoding_id = 2061;
pub const std_text_encoding_id_IBM918: std_text_encoding_id = 2062;
pub const std_text_encoding_id_IBM1026: std_text_encoding_id = 2063;
pub const std_text_encoding_id_IBMEBCDICATDE: std_text_encoding_id = 2064;
pub const std_text_encoding_id_EBCDICATDEA: std_text_encoding_id = 2065;
pub const std_text_encoding_id_EBCDICCAFR: std_text_encoding_id = 2066;
pub const std_text_encoding_id_EBCDICDKNO: std_text_encoding_id = 2067;
pub const std_text_encoding_id_EBCDICDKNOA: std_text_encoding_id = 2068;
pub const std_text_encoding_id_EBCDICFISE: std_text_encoding_id = 2069;
pub const std_text_encoding_id_EBCDICFISEA: std_text_encoding_id = 2070;
pub const std_text_encoding_id_EBCDICFR: std_text_encoding_id = 2071;
pub const std_text_encoding_id_EBCDICIT: std_text_encoding_id = 2072;
pub const std_text_encoding_id_EBCDICPT: std_text_encoding_id = 2073;
pub const std_text_encoding_id_EBCDICES: std_text_encoding_id = 2074;
pub const std_text_encoding_id_EBCDICESA: std_text_encoding_id = 2075;
pub const std_text_encoding_id_EBCDICESS: std_text_encoding_id = 2076;
pub const std_text_encoding_id_EBCDICUK: std_text_encoding_id = 2077;
pub const std_text_encoding_id_EBCDICUS: std_text_encoding_id = 2078;
pub const std_text_encoding_id_Unknown8BiT: std_text_encoding_id = 2079;
pub const std_text_encoding_id_Mnemonic: std_text_encoding_id = 2080;
pub const std_text_encoding_id_Mnem: std_text_encoding_id = 2081;
pub const std_text_encoding_id_VISCII: std_text_encoding_id = 2082;
pub const std_text_encoding_id_VIQR: std_text_encoding_id = 2083;
pub const std_text_encoding_id_KOI8R: std_text_encoding_id = 2084;
pub const std_text_encoding_id_HZGB2312: std_text_encoding_id = 2085;
pub const std_text_encoding_id_IBM866: std_text_encoding_id = 2086;
pub const std_text_encoding_id_PC775Baltic: std_text_encoding_id = 2087;
pub const std_text_encoding_id_KOI8U: std_text_encoding_id = 2088;
pub const std_text_encoding_id_IBM00858: std_text_encoding_id = 2089;
pub const std_text_encoding_id_IBM00924: std_text_encoding_id = 2090;
pub const std_text_encoding_id_IBM01140: std_text_encoding_id = 2091;
pub const std_text_encoding_id_IBM01141: std_text_encoding_id = 2092;
pub const std_text_encoding_id_IBM01142: std_text_encoding_id = 2093;
pub const std_text_encoding_id_IBM01143: std_text_encoding_id = 2094;
pub const std_text_encoding_id_IBM01144: std_text_encoding_id = 2095;
pub const std_text_encoding_id_IBM01145: std_text_encoding_id = 2096;
pub const std_text_encoding_id_IBM01146: std_text_encoding_id = 2097;
pub const std_text_encoding_id_IBM01147: std_text_encoding_id = 2098;
pub const std_text_encoding_id_IBM01148: std_text_encoding_id = 2099;
pub const std_text_encoding_id_IBM01149: std_text_encoding_id = 2100;
pub const std_text_encoding_id_Big5HKSCS: std_text_encoding_id = 2101;
pub const std_text_encoding_id_IBM1047: std_text_encoding_id = 2102;
pub const std_text_encoding_id_PTCP154: std_text_encoding_id = 2103;
pub const std_text_encoding_id_Amiga1251: std_text_encoding_id = 2104;
pub const std_text_encoding_id_KOI7switched: std_text_encoding_id = 2105;
pub const std_text_encoding_id_BRF: std_text_encoding_id = 2106;
pub const std_text_encoding_id_TSCII: std_text_encoding_id = 2107;
pub const std_text_encoding_id_CP51932: std_text_encoding_id = 2108;
pub const std_text_encoding_id_windows874: std_text_encoding_id = 2109;
pub const std_text_encoding_id_windows1250: std_text_encoding_id = 2250;
pub const std_text_encoding_id_windows1251: std_text_encoding_id = 2251;
pub const std_text_encoding_id_windows1252: std_text_encoding_id = 2252;
pub const std_text_encoding_id_windows1253: std_text_encoding_id = 2253;
pub const std_text_encoding_id_windows1254: std_text_encoding_id = 2254;
pub const std_text_encoding_id_windows1255: std_text_encoding_id = 2255;
pub const std_text_encoding_id_windows1256: std_text_encoding_id = 2256;
pub const std_text_encoding_id_windows1257: std_text_encoding_id = 2257;
pub const std_text_encoding_id_windows1258: std_text_encoding_id = 2258;
pub const std_text_encoding_id_TIS620: std_text_encoding_id = 2259;
pub const std_text_encoding_id_CP50220: std_text_encoding_id = 2260;
pub unsafe fn operator_eq_26(
    a_: LvalueRef<Const<std_text_encoding>>,
    b_: LvalueRef<Const<std_text_encoding>>,
) -> bool {
    let a_ = a_.as_ptr() as *const std_text_encoding;
    let b_ = b_.as_ptr() as *const std_text_encoding;
    if ((std_text_encoding::mib(LvalueRef::bind(&raw const (*a_)))) == (std_text_encoding_id_other))
        && ((std_text_encoding::mib(LvalueRef::bind(&raw const (*b_))))
            == (std_text_encoding_id_other))
    {
        std::hint::cold_path();
        return {
            let _a_: std_basic_string_view_char__std_char_traits_char__ = {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    &raw mut __v,
                    (*a_)._M_name.as_ptr(),
                );
                __v
            };
            let _b_: std_basic_string_view_char__std_char_traits_char__ = {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    &raw mut __v,
                    (*b_)._M_name.as_ptr(),
                );
                __v
            };
            std_text_encoding::_S_comp(_a_, _b_)
        };
    } else {
        return (std_text_encoding::mib(LvalueRef::bind(&raw const (*a_))))
            == (std_text_encoding::mib(LvalueRef::bind(&raw const (*b_))));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn operator_eq_27(
    encoding_: LvalueRef<Const<std_text_encoding>>,
    mut i_: std_text_encoding_id,
) -> bool {
    let encoding_ = encoding_.as_ptr() as *const std_text_encoding;
    return (std_text_encoding::mib(LvalueRef::bind(&raw const (*encoding_)))) == (i_);
}
static mut _S_reps_28: std::cell::LazyCell<[std_text_encoding__Rep; 897]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            std_text_encoding__Rep {
                _M_id: 1,
                _M_name: c"".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2,
                _M_name: c"".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: c"US-ASCII".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: c"iso-ir-6".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: c"ANSI_X3.4-1968".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: c"ANSI_X3.4-1986".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: c"ISO_646.irv:1991".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: c"ISO646-US".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: c"us".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: c"IBM367".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: c"cp367".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: c"csASCII".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: c"ASCII".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 4,
                _M_name: c"ISO_8859-1:1987".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 4,
                _M_name: c"iso-ir-100".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 4,
                _M_name: c"ISO_8859-1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 4,
                _M_name: c"ISO-8859-1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 4,
                _M_name: c"latin1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 4,
                _M_name: c"l1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 4,
                _M_name: c"IBM819".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 4,
                _M_name: c"CP819".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 4,
                _M_name: c"csISOLatin1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 5,
                _M_name: c"ISO_8859-2:1987".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 5,
                _M_name: c"iso-ir-101".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 5,
                _M_name: c"ISO_8859-2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 5,
                _M_name: c"ISO-8859-2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 5,
                _M_name: c"latin2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 5,
                _M_name: c"l2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 5,
                _M_name: c"csISOLatin2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 6,
                _M_name: c"ISO_8859-3:1988".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 6,
                _M_name: c"iso-ir-109".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 6,
                _M_name: c"ISO_8859-3".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 6,
                _M_name: c"ISO-8859-3".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 6,
                _M_name: c"latin3".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 6,
                _M_name: c"l3".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 6,
                _M_name: c"csISOLatin3".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 7,
                _M_name: c"ISO_8859-4:1988".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 7,
                _M_name: c"iso-ir-110".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 7,
                _M_name: c"ISO_8859-4".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 7,
                _M_name: c"ISO-8859-4".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 7,
                _M_name: c"latin4".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 7,
                _M_name: c"l4".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 7,
                _M_name: c"csISOLatin4".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 8,
                _M_name: c"ISO_8859-5:1988".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 8,
                _M_name: c"iso-ir-144".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 8,
                _M_name: c"ISO_8859-5".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 8,
                _M_name: c"ISO-8859-5".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 8,
                _M_name: c"cyrillic".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 8,
                _M_name: c"csISOLatinCyrillic".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 9,
                _M_name: c"ISO_8859-6:1987".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 9,
                _M_name: c"iso-ir-127".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 9,
                _M_name: c"ISO_8859-6".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 9,
                _M_name: c"ISO-8859-6".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 9,
                _M_name: c"ECMA-114".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 9,
                _M_name: c"ASMO-708".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 9,
                _M_name: c"arabic".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 9,
                _M_name: c"csISOLatinArabic".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 10,
                _M_name: c"ISO_8859-7:1987".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 10,
                _M_name: c"iso-ir-126".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 10,
                _M_name: c"ISO_8859-7".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 10,
                _M_name: c"ISO-8859-7".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 10,
                _M_name: c"ELOT_928".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 10,
                _M_name: c"ECMA-118".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 10,
                _M_name: c"greek".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 10,
                _M_name: c"greek8".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 10,
                _M_name: c"csISOLatinGreek".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 11,
                _M_name: c"ISO_8859-8:1988".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 11,
                _M_name: c"iso-ir-138".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 11,
                _M_name: c"ISO_8859-8".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 11,
                _M_name: c"ISO-8859-8".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 11,
                _M_name: c"hebrew".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 11,
                _M_name: c"csISOLatinHebrew".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 12,
                _M_name: c"ISO_8859-9:1989".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 12,
                _M_name: c"iso-ir-148".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 12,
                _M_name: c"ISO_8859-9".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 12,
                _M_name: c"ISO-8859-9".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 12,
                _M_name: c"latin5".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 12,
                _M_name: c"l5".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 12,
                _M_name: c"csISOLatin5".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 13,
                _M_name: c"ISO-8859-10".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 13,
                _M_name: c"iso-ir-157".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 13,
                _M_name: c"l6".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 13,
                _M_name: c"ISO_8859-10:1992".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 13,
                _M_name: c"csISOLatin6".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 13,
                _M_name: c"latin6".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 14,
                _M_name: c"ISO_6937-2-add".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 14,
                _M_name: c"iso-ir-142".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 14,
                _M_name: c"csISOTextComm".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 15,
                _M_name: c"JIS_X0201".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 15,
                _M_name: c"X0201".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 15,
                _M_name: c"csHalfWidthKatakana".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 16,
                _M_name: c"JIS_Encoding".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 16,
                _M_name: c"csJISEncoding".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 17,
                _M_name: c"Shift_JIS".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 17,
                _M_name: c"MS_Kanji".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 17,
                _M_name: c"csShiftJIS".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 18,
                _M_name: c"Extended_UNIX_Code_Packed_Format_for_Japanese".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 18,
                _M_name: c"csEUCPkdFmtJapanese".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 18,
                _M_name: c"EUC-JP".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 19,
                _M_name: c"Extended_UNIX_Code_Fixed_Width_for_Japanese".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 19,
                _M_name: c"csEUCFixWidJapanese".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 20,
                _M_name: c"BS_4730".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 20,
                _M_name: c"iso-ir-4".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 20,
                _M_name: c"ISO646-GB".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 20,
                _M_name: c"gb".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 20,
                _M_name: c"uk".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 20,
                _M_name: c"csISO4UnitedKingdom".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 21,
                _M_name: c"SEN_850200_C".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 21,
                _M_name: c"iso-ir-11".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 21,
                _M_name: c"ISO646-SE2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 21,
                _M_name: c"se2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 21,
                _M_name: c"csISO11SwedishForNames".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 22,
                _M_name: c"IT".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 22,
                _M_name: c"iso-ir-15".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 22,
                _M_name: c"ISO646-IT".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 22,
                _M_name: c"csISO15Italian".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 23,
                _M_name: c"ES".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 23,
                _M_name: c"iso-ir-17".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 23,
                _M_name: c"ISO646-ES".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 23,
                _M_name: c"csISO17Spanish".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 24,
                _M_name: c"DIN_66003".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 24,
                _M_name: c"iso-ir-21".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 24,
                _M_name: c"de".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 24,
                _M_name: c"ISO646-DE".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 24,
                _M_name: c"csISO21German".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 25,
                _M_name: c"NS_4551-1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 25,
                _M_name: c"iso-ir-60".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 25,
                _M_name: c"ISO646-NO".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 25,
                _M_name: c"no".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 25,
                _M_name: c"csISO60DanishNorwegian".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 25,
                _M_name: c"csISO60Norwegian1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 26,
                _M_name: c"NF_Z_62-010".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 26,
                _M_name: c"iso-ir-69".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 26,
                _M_name: c"ISO646-FR".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 26,
                _M_name: c"fr".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 26,
                _M_name: c"csISO69French".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 27,
                _M_name: c"ISO-10646-UTF-1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 27,
                _M_name: c"csISO10646UTF1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 28,
                _M_name: c"ISO_646.basic:1983".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 28,
                _M_name: c"ref".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 28,
                _M_name: c"csISO646basic1983".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 29,
                _M_name: c"INVARIANT".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 29,
                _M_name: c"csINVARIANT".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 30,
                _M_name: c"ISO_646.irv:1983".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 30,
                _M_name: c"iso-ir-2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 30,
                _M_name: c"irv".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 30,
                _M_name: c"csISO2IntlRefVersion".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 31,
                _M_name: c"NATS-SEFI".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 31,
                _M_name: c"iso-ir-8-1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 31,
                _M_name: c"csNATSSEFI".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 32,
                _M_name: c"NATS-SEFI-ADD".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 32,
                _M_name: c"iso-ir-8-2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 32,
                _M_name: c"csNATSSEFIADD".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 35,
                _M_name: c"SEN_850200_B".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 35,
                _M_name: c"iso-ir-10".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 35,
                _M_name: c"FI".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 35,
                _M_name: c"ISO646-FI".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 35,
                _M_name: c"ISO646-SE".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 35,
                _M_name: c"se".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 35,
                _M_name: c"csISO10Swedish".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 36,
                _M_name: c"KS_C_5601-1987".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 36,
                _M_name: c"iso-ir-149".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 36,
                _M_name: c"KS_C_5601-1989".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 36,
                _M_name: c"KSC_5601".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 36,
                _M_name: c"korean".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 36,
                _M_name: c"csKSC56011987".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 37,
                _M_name: c"ISO-2022-KR".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 37,
                _M_name: c"csISO2022KR".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 38,
                _M_name: c"EUC-KR".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 38,
                _M_name: c"csEUCKR".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 39,
                _M_name: c"ISO-2022-JP".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 39,
                _M_name: c"csISO2022JP".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 40,
                _M_name: c"ISO-2022-JP-2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 40,
                _M_name: c"csISO2022JP2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 41,
                _M_name: c"JIS_C6220-1969-jp".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 41,
                _M_name: c"JIS_C6220-1969".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 41,
                _M_name: c"iso-ir-13".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 41,
                _M_name: c"katakana".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 41,
                _M_name: c"x0201-7".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 41,
                _M_name: c"csISO13JISC6220jp".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 42,
                _M_name: c"JIS_C6220-1969-ro".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 42,
                _M_name: c"iso-ir-14".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 42,
                _M_name: c"jp".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 42,
                _M_name: c"ISO646-JP".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 42,
                _M_name: c"csISO14JISC6220ro".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 43,
                _M_name: c"PT".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 43,
                _M_name: c"iso-ir-16".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 43,
                _M_name: c"ISO646-PT".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 43,
                _M_name: c"csISO16Portuguese".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 44,
                _M_name: c"greek7-old".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 44,
                _M_name: c"iso-ir-18".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 44,
                _M_name: c"csISO18Greek7Old".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 45,
                _M_name: c"latin-greek".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 45,
                _M_name: c"iso-ir-19".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 45,
                _M_name: c"csISO19LatinGreek".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 46,
                _M_name: c"NF_Z_62-010_(1973)".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 46,
                _M_name: c"iso-ir-25".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 46,
                _M_name: c"ISO646-FR1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 46,
                _M_name: c"csISO25French".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 47,
                _M_name: c"Latin-greek-1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 47,
                _M_name: c"iso-ir-27".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 47,
                _M_name: c"csISO27LatinGreek1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 48,
                _M_name: c"ISO_5427".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 48,
                _M_name: c"iso-ir-37".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 48,
                _M_name: c"csISO5427Cyrillic".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 49,
                _M_name: c"JIS_C6226-1978".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 49,
                _M_name: c"iso-ir-42".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 49,
                _M_name: c"csISO42JISC62261978".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 50,
                _M_name: c"BS_viewdata".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 50,
                _M_name: c"iso-ir-47".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 50,
                _M_name: c"csISO47BSViewdata".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 51,
                _M_name: c"INIS".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 51,
                _M_name: c"iso-ir-49".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 51,
                _M_name: c"csISO49INIS".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 52,
                _M_name: c"INIS-8".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 52,
                _M_name: c"iso-ir-50".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 52,
                _M_name: c"csISO50INIS8".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 53,
                _M_name: c"INIS-cyrillic".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 53,
                _M_name: c"iso-ir-51".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 53,
                _M_name: c"csISO51INISCyrillic".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 54,
                _M_name: c"ISO_5427:1981".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 54,
                _M_name: c"iso-ir-54".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 54,
                _M_name: c"ISO5427Cyrillic1981".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 54,
                _M_name: c"csISO54271981".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 55,
                _M_name: c"ISO_5428:1980".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 55,
                _M_name: c"iso-ir-55".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 55,
                _M_name: c"csISO5428Greek".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 56,
                _M_name: c"GB_1988-80".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 56,
                _M_name: c"iso-ir-57".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 56,
                _M_name: c"cn".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 56,
                _M_name: c"ISO646-CN".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 56,
                _M_name: c"csISO57GB1988".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 57,
                _M_name: c"GB_2312-80".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 57,
                _M_name: c"iso-ir-58".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 57,
                _M_name: c"chinese".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 57,
                _M_name: c"csISO58GB231280".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 58,
                _M_name: c"NS_4551-2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 58,
                _M_name: c"ISO646-NO2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 58,
                _M_name: c"iso-ir-61".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 58,
                _M_name: c"no2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 58,
                _M_name: c"csISO61Norwegian2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 59,
                _M_name: c"videotex-suppl".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 59,
                _M_name: c"iso-ir-70".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 59,
                _M_name: c"csISO70VideotexSupp1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 60,
                _M_name: c"PT2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 60,
                _M_name: c"iso-ir-84".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 60,
                _M_name: c"ISO646-PT2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 60,
                _M_name: c"csISO84Portuguese2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 61,
                _M_name: c"ES2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 61,
                _M_name: c"iso-ir-85".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 61,
                _M_name: c"ISO646-ES2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 61,
                _M_name: c"csISO85Spanish2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 62,
                _M_name: c"MSZ_7795.3".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 62,
                _M_name: c"iso-ir-86".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 62,
                _M_name: c"ISO646-HU".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 62,
                _M_name: c"hu".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 62,
                _M_name: c"csISO86Hungarian".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 63,
                _M_name: c"JIS_C6226-1983".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 63,
                _M_name: c"iso-ir-87".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 63,
                _M_name: c"x0208".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 63,
                _M_name: c"JIS_X0208-1983".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 63,
                _M_name: c"csISO87JISX0208".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 64,
                _M_name: c"greek7".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 64,
                _M_name: c"iso-ir-88".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 64,
                _M_name: c"csISO88Greek7".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 65,
                _M_name: c"ASMO_449".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 65,
                _M_name: c"ISO_9036".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 65,
                _M_name: c"arabic7".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 65,
                _M_name: c"iso-ir-89".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 65,
                _M_name: c"csISO89ASMO449".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 66,
                _M_name: c"iso-ir-90".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 66,
                _M_name: c"csISO90".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 67,
                _M_name: c"JIS_C6229-1984-a".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 67,
                _M_name: c"iso-ir-91".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 67,
                _M_name: c"jp-ocr-a".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 67,
                _M_name: c"csISO91JISC62291984a".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 68,
                _M_name: c"JIS_C6229-1984-b".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 68,
                _M_name: c"iso-ir-92".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 68,
                _M_name: c"ISO646-JP-OCR-B".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 68,
                _M_name: c"jp-ocr-b".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 68,
                _M_name: c"csISO92JISC62991984b".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 69,
                _M_name: c"JIS_C6229-1984-b-add".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 69,
                _M_name: c"iso-ir-93".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 69,
                _M_name: c"jp-ocr-b-add".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 69,
                _M_name: c"csISO93JIS62291984badd".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 70,
                _M_name: c"JIS_C6229-1984-hand".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 70,
                _M_name: c"iso-ir-94".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 70,
                _M_name: c"jp-ocr-hand".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 70,
                _M_name: c"csISO94JIS62291984hand".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 71,
                _M_name: c"JIS_C6229-1984-hand-add".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 71,
                _M_name: c"iso-ir-95".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 71,
                _M_name: c"jp-ocr-hand-add".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 71,
                _M_name: c"csISO95JIS62291984handadd".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 72,
                _M_name: c"JIS_C6229-1984-kana".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 72,
                _M_name: c"iso-ir-96".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 72,
                _M_name: c"csISO96JISC62291984kana".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 73,
                _M_name: c"ISO_2033-1983".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 73,
                _M_name: c"iso-ir-98".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 73,
                _M_name: c"e13b".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 73,
                _M_name: c"csISO2033".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 74,
                _M_name: c"ANSI_X3.110-1983".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 74,
                _M_name: c"iso-ir-99".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 74,
                _M_name: c"CSA_T500-1983".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 74,
                _M_name: c"NAPLPS".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 74,
                _M_name: c"csISO99NAPLPS".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 75,
                _M_name: c"T.61-7bit".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 75,
                _M_name: c"iso-ir-102".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 75,
                _M_name: c"csISO102T617bit".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 76,
                _M_name: c"T.61-8bit".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 76,
                _M_name: c"T.61".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 76,
                _M_name: c"iso-ir-103".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 76,
                _M_name: c"csISO103T618bit".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 77,
                _M_name: c"ECMA-cyrillic".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 77,
                _M_name: c"iso-ir-111".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 77,
                _M_name: c"KOI8-E".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 77,
                _M_name: c"csISO111ECMACyrillic".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 78,
                _M_name: c"CSA_Z243.4-1985-1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 78,
                _M_name: c"iso-ir-121".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 78,
                _M_name: c"ISO646-CA".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 78,
                _M_name: c"csa7-1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 78,
                _M_name: c"csa71".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 78,
                _M_name: c"ca".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 78,
                _M_name: c"csISO121Canadian1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 79,
                _M_name: c"CSA_Z243.4-1985-2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 79,
                _M_name: c"iso-ir-122".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 79,
                _M_name: c"ISO646-CA2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 79,
                _M_name: c"csa7-2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 79,
                _M_name: c"csa72".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 79,
                _M_name: c"csISO122Canadian2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 80,
                _M_name: c"CSA_Z243.4-1985-gr".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 80,
                _M_name: c"iso-ir-123".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 80,
                _M_name: c"csISO123CSAZ24341985gr".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 81,
                _M_name: c"ISO_8859-6-E".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 81,
                _M_name: c"csISO88596E".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 81,
                _M_name: c"ISO-8859-6-E".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 82,
                _M_name: c"ISO_8859-6-I".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 82,
                _M_name: c"csISO88596I".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 82,
                _M_name: c"ISO-8859-6-I".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 83,
                _M_name: c"T.101-G2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 83,
                _M_name: c"iso-ir-128".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 83,
                _M_name: c"csISO128T101G2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 84,
                _M_name: c"ISO_8859-8-E".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 84,
                _M_name: c"csISO88598E".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 84,
                _M_name: c"ISO-8859-8-E".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 85,
                _M_name: c"ISO_8859-8-I".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 85,
                _M_name: c"csISO88598I".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 85,
                _M_name: c"ISO-8859-8-I".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 86,
                _M_name: c"CSN_369103".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 86,
                _M_name: c"iso-ir-139".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 86,
                _M_name: c"csISO139CSN369103".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 87,
                _M_name: c"JUS_I.B1.002".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 87,
                _M_name: c"iso-ir-141".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 87,
                _M_name: c"ISO646-YU".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 87,
                _M_name: c"js".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 87,
                _M_name: c"yu".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 87,
                _M_name: c"csISO141JUSIB1002".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 88,
                _M_name: c"IEC_P27-1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 88,
                _M_name: c"iso-ir-143".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 88,
                _M_name: c"csISO143IECP271".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 89,
                _M_name: c"JUS_I.B1.003-serb".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 89,
                _M_name: c"iso-ir-146".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 89,
                _M_name: c"serbian".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 89,
                _M_name: c"csISO146Serbian".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 90,
                _M_name: c"JUS_I.B1.003-mac".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 90,
                _M_name: c"macedonian".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 90,
                _M_name: c"iso-ir-147".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 90,
                _M_name: c"csISO147Macedonian".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 91,
                _M_name: c"greek-ccitt".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 91,
                _M_name: c"iso-ir-150".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 91,
                _M_name: c"csISO150".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 91,
                _M_name: c"csISO150GreekCCITT".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 92,
                _M_name: c"NC_NC00-10:81".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 92,
                _M_name: c"cuba".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 92,
                _M_name: c"iso-ir-151".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 92,
                _M_name: c"ISO646-CU".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 92,
                _M_name: c"csISO151Cuba".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 93,
                _M_name: c"ISO_6937-2-25".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 93,
                _M_name: c"iso-ir-152".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 93,
                _M_name: c"csISO6937Add".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 94,
                _M_name: c"GOST_19768-74".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 94,
                _M_name: c"ST_SEV_358-88".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 94,
                _M_name: c"iso-ir-153".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 94,
                _M_name: c"csISO153GOST1976874".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 95,
                _M_name: c"ISO_8859-supp".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 95,
                _M_name: c"iso-ir-154".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 95,
                _M_name: c"latin1-2-5".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 95,
                _M_name: c"csISO8859Supp".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 96,
                _M_name: c"ISO_10367-box".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 96,
                _M_name: c"iso-ir-155".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 96,
                _M_name: c"csISO10367Box".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 97,
                _M_name: c"latin-lap".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 97,
                _M_name: c"lap".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 97,
                _M_name: c"iso-ir-158".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 97,
                _M_name: c"csISO158Lap".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 98,
                _M_name: c"JIS_X0212-1990".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 98,
                _M_name: c"x0212".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 98,
                _M_name: c"iso-ir-159".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 98,
                _M_name: c"csISO159JISX02121990".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 99,
                _M_name: c"DS_2089".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 99,
                _M_name: c"DS2089".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 99,
                _M_name: c"ISO646-DK".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 99,
                _M_name: c"dk".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 99,
                _M_name: c"csISO646Danish".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 100,
                _M_name: c"us-dk".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 100,
                _M_name: c"csUSDK".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 101,
                _M_name: c"dk-us".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 101,
                _M_name: c"csDKUS".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 102,
                _M_name: c"KSC5636".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 102,
                _M_name: c"ISO646-KR".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 102,
                _M_name: c"csKSC5636".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 103,
                _M_name: c"UNICODE-1-1-UTF-7".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 103,
                _M_name: c"csUnicode11UTF7".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 104,
                _M_name: c"ISO-2022-CN".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 104,
                _M_name: c"csISO2022CN".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 105,
                _M_name: c"ISO-2022-CN-EXT".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 105,
                _M_name: c"csISO2022CNEXT".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 106,
                _M_name: c"UTF-8".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 106,
                _M_name: c"csUTF8".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 109,
                _M_name: c"ISO-8859-13".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 109,
                _M_name: c"csISO885913".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 110,
                _M_name: c"ISO-8859-14".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 110,
                _M_name: c"iso-ir-199".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 110,
                _M_name: c"ISO_8859-14:1998".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 110,
                _M_name: c"ISO_8859-14".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 110,
                _M_name: c"latin8".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 110,
                _M_name: c"iso-celtic".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 110,
                _M_name: c"l8".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 110,
                _M_name: c"csISO885914".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 111,
                _M_name: c"ISO-8859-15".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 111,
                _M_name: c"ISO_8859-15".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 111,
                _M_name: c"Latin-9".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 111,
                _M_name: c"csISO885915".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 112,
                _M_name: c"ISO-8859-16".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 112,
                _M_name: c"iso-ir-226".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 112,
                _M_name: c"ISO_8859-16:2001".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 112,
                _M_name: c"ISO_8859-16".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 112,
                _M_name: c"latin10".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 112,
                _M_name: c"l10".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 112,
                _M_name: c"csISO885916".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 113,
                _M_name: c"GBK".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 113,
                _M_name: c"CP936".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 113,
                _M_name: c"MS936".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 113,
                _M_name: c"windows-936".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 113,
                _M_name: c"csGBK".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 114,
                _M_name: c"GB18030".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 114,
                _M_name: c"csGB18030".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 115,
                _M_name: c"OSD_EBCDIC_DF04_15".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 115,
                _M_name: c"csOSDEBCDICDF0415".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 116,
                _M_name: c"OSD_EBCDIC_DF03_IRV".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 116,
                _M_name: c"csOSDEBCDICDF03IRV".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 117,
                _M_name: c"OSD_EBCDIC_DF04_1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 117,
                _M_name: c"csOSDEBCDICDF041".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 118,
                _M_name: c"ISO-11548-1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 118,
                _M_name: c"ISO_11548-1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 118,
                _M_name: c"ISO_TR_11548-1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 118,
                _M_name: c"csISO115481".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 119,
                _M_name: c"KZ-1048".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 119,
                _M_name: c"STRK1048-2002".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 119,
                _M_name: c"RK1048".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 119,
                _M_name: c"csKZ1048".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1000,
                _M_name: c"ISO-10646-UCS-2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1000,
                _M_name: c"csUnicode".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1001,
                _M_name: c"ISO-10646-UCS-4".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1001,
                _M_name: c"csUCS4".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1002,
                _M_name: c"ISO-10646-UCS-Basic".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1002,
                _M_name: c"csUnicodeASCII".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1003,
                _M_name: c"ISO-10646-Unicode-Latin1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1003,
                _M_name: c"csUnicodeLatin1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1003,
                _M_name: c"ISO-10646".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1004,
                _M_name: c"ISO-10646-J-1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1004,
                _M_name: c"csUnicodeJapanese".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1005,
                _M_name: c"ISO-Unicode-IBM-1261".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1005,
                _M_name: c"csUnicodeIBM1261".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1006,
                _M_name: c"ISO-Unicode-IBM-1268".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1006,
                _M_name: c"csUnicodeIBM1268".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1007,
                _M_name: c"ISO-Unicode-IBM-1276".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1007,
                _M_name: c"csUnicodeIBM1276".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1008,
                _M_name: c"ISO-Unicode-IBM-1264".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1008,
                _M_name: c"csUnicodeIBM1264".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1009,
                _M_name: c"ISO-Unicode-IBM-1265".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1009,
                _M_name: c"csUnicodeIBM1265".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1010,
                _M_name: c"UNICODE-1-1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1010,
                _M_name: c"csUnicode11".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1011,
                _M_name: c"SCSU".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1011,
                _M_name: c"csSCSU".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1012,
                _M_name: c"UTF-7".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1012,
                _M_name: c"csUTF7".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1013,
                _M_name: c"UTF-16BE".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1013,
                _M_name: c"csUTF16BE".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1014,
                _M_name: c"UTF-16LE".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1014,
                _M_name: c"csUTF16LE".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1015,
                _M_name: c"UTF-16".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1015,
                _M_name: c"csUTF16".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1016,
                _M_name: c"CESU-8".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1016,
                _M_name: c"csCESU8".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1016,
                _M_name: c"csCESU-8".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1017,
                _M_name: c"UTF-32".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1017,
                _M_name: c"csUTF32".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1018,
                _M_name: c"UTF-32BE".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1018,
                _M_name: c"csUTF32BE".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1019,
                _M_name: c"UTF-32LE".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1019,
                _M_name: c"csUTF32LE".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1020,
                _M_name: c"BOCU-1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1020,
                _M_name: c"csBOCU1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1020,
                _M_name: c"csBOCU-1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1021,
                _M_name: c"UTF-7-IMAP".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 1021,
                _M_name: c"csUTF7IMAP".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2000,
                _M_name: c"ISO-8859-1-Windows-3.0-Latin-1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2000,
                _M_name: c"csWindows30Latin1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2001,
                _M_name: c"ISO-8859-1-Windows-3.1-Latin-1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2001,
                _M_name: c"csWindows31Latin1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2002,
                _M_name: c"ISO-8859-2-Windows-Latin-2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2002,
                _M_name: c"csWindows31Latin2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2003,
                _M_name: c"ISO-8859-9-Windows-Latin-5".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2003,
                _M_name: c"csWindows31Latin5".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2004,
                _M_name: c"hp-roman8".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2004,
                _M_name: c"roman8".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2004,
                _M_name: c"r8".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2004,
                _M_name: c"csHPRoman8".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2005,
                _M_name: c"Adobe-Standard-Encoding".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2005,
                _M_name: c"csAdobeStandardEncoding".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2006,
                _M_name: c"Ventura-US".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2006,
                _M_name: c"csVenturaUS".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2007,
                _M_name: c"Ventura-International".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2007,
                _M_name: c"csVenturaInternational".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2008,
                _M_name: c"DEC-MCS".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2008,
                _M_name: c"dec".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2008,
                _M_name: c"csDECMCS".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2009,
                _M_name: c"IBM850".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2009,
                _M_name: c"cp850".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2009,
                _M_name: c"850".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2009,
                _M_name: c"csPC850Multilingual".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2010,
                _M_name: c"IBM852".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2010,
                _M_name: c"cp852".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2010,
                _M_name: c"852".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2010,
                _M_name: c"csPCp852".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2011,
                _M_name: c"IBM437".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2011,
                _M_name: c"cp437".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2011,
                _M_name: c"437".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2011,
                _M_name: c"csPC8CodePage437".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2012,
                _M_name: c"PC8-Danish-Norwegian".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2012,
                _M_name: c"csPC8DanishNorwegian".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2013,
                _M_name: c"IBM862".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2013,
                _M_name: c"cp862".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2013,
                _M_name: c"862".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2013,
                _M_name: c"csPC862LatinHebrew".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2014,
                _M_name: c"PC8-Turkish".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2014,
                _M_name: c"csPC8Turkish".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2015,
                _M_name: c"IBM-Symbols".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2015,
                _M_name: c"csIBMSymbols".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2016,
                _M_name: c"IBM-Thai".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2016,
                _M_name: c"csIBMThai".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2017,
                _M_name: c"HP-Legal".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2017,
                _M_name: c"csHPLegal".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2018,
                _M_name: c"HP-Pi-font".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2018,
                _M_name: c"csHPPiFont".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2019,
                _M_name: c"HP-Math8".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2019,
                _M_name: c"csHPMath8".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2020,
                _M_name: c"Adobe-Symbol-Encoding".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2020,
                _M_name: c"csHPPSMath".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2021,
                _M_name: c"HP-DeskTop".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2021,
                _M_name: c"csHPDesktop".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2022,
                _M_name: c"Ventura-Math".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2022,
                _M_name: c"csVenturaMath".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2023,
                _M_name: c"Microsoft-Publishing".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2023,
                _M_name: c"csMicrosoftPublishing".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2024,
                _M_name: c"Windows-31J".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2024,
                _M_name: c"csWindows31J".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2025,
                _M_name: c"GB2312".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2025,
                _M_name: c"csGB2312".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2026,
                _M_name: c"Big5".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2026,
                _M_name: c"csBig5".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2027,
                _M_name: c"macintosh".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2027,
                _M_name: c"mac".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2027,
                _M_name: c"csMacintosh".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2028,
                _M_name: c"IBM037".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2028,
                _M_name: c"cp037".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2028,
                _M_name: c"ebcdic-cp-us".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2028,
                _M_name: c"ebcdic-cp-ca".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2028,
                _M_name: c"ebcdic-cp-wt".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2028,
                _M_name: c"ebcdic-cp-nl".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2028,
                _M_name: c"csIBM037".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2029,
                _M_name: c"IBM038".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2029,
                _M_name: c"EBCDIC-INT".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2029,
                _M_name: c"cp038".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2029,
                _M_name: c"csIBM038".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2030,
                _M_name: c"IBM273".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2030,
                _M_name: c"CP273".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2030,
                _M_name: c"csIBM273".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2031,
                _M_name: c"IBM274".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2031,
                _M_name: c"EBCDIC-BE".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2031,
                _M_name: c"CP274".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2031,
                _M_name: c"csIBM274".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2032,
                _M_name: c"IBM275".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2032,
                _M_name: c"EBCDIC-BR".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2032,
                _M_name: c"cp275".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2032,
                _M_name: c"csIBM275".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2033,
                _M_name: c"IBM277".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2033,
                _M_name: c"EBCDIC-CP-DK".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2033,
                _M_name: c"EBCDIC-CP-NO".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2033,
                _M_name: c"csIBM277".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2034,
                _M_name: c"IBM278".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2034,
                _M_name: c"CP278".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2034,
                _M_name: c"ebcdic-cp-fi".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2034,
                _M_name: c"ebcdic-cp-se".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2034,
                _M_name: c"csIBM278".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2035,
                _M_name: c"IBM280".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2035,
                _M_name: c"CP280".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2035,
                _M_name: c"ebcdic-cp-it".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2035,
                _M_name: c"csIBM280".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2036,
                _M_name: c"IBM281".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2036,
                _M_name: c"EBCDIC-JP-E".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2036,
                _M_name: c"cp281".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2036,
                _M_name: c"csIBM281".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2037,
                _M_name: c"IBM284".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2037,
                _M_name: c"CP284".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2037,
                _M_name: c"ebcdic-cp-es".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2037,
                _M_name: c"csIBM284".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2038,
                _M_name: c"IBM285".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2038,
                _M_name: c"CP285".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2038,
                _M_name: c"ebcdic-cp-gb".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2038,
                _M_name: c"csIBM285".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2039,
                _M_name: c"IBM290".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2039,
                _M_name: c"cp290".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2039,
                _M_name: c"EBCDIC-JP-kana".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2039,
                _M_name: c"csIBM290".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2040,
                _M_name: c"IBM297".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2040,
                _M_name: c"cp297".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2040,
                _M_name: c"ebcdic-cp-fr".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2040,
                _M_name: c"csIBM297".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2041,
                _M_name: c"IBM420".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2041,
                _M_name: c"cp420".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2041,
                _M_name: c"ebcdic-cp-ar1".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2041,
                _M_name: c"csIBM420".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2042,
                _M_name: c"IBM423".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2042,
                _M_name: c"cp423".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2042,
                _M_name: c"ebcdic-cp-gr".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2042,
                _M_name: c"csIBM423".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2043,
                _M_name: c"IBM424".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2043,
                _M_name: c"cp424".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2043,
                _M_name: c"ebcdic-cp-he".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2043,
                _M_name: c"csIBM424".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2044,
                _M_name: c"IBM500".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2044,
                _M_name: c"CP500".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2044,
                _M_name: c"ebcdic-cp-be".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2044,
                _M_name: c"ebcdic-cp-ch".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2044,
                _M_name: c"csIBM500".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2045,
                _M_name: c"IBM851".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2045,
                _M_name: c"cp851".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2045,
                _M_name: c"851".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2045,
                _M_name: c"csIBM851".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2046,
                _M_name: c"IBM855".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2046,
                _M_name: c"cp855".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2046,
                _M_name: c"855".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2046,
                _M_name: c"csIBM855".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2047,
                _M_name: c"IBM857".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2047,
                _M_name: c"cp857".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2047,
                _M_name: c"857".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2047,
                _M_name: c"csIBM857".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2048,
                _M_name: c"IBM860".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2048,
                _M_name: c"cp860".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2048,
                _M_name: c"860".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2048,
                _M_name: c"csIBM860".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2049,
                _M_name: c"IBM861".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2049,
                _M_name: c"cp861".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2049,
                _M_name: c"861".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2049,
                _M_name: c"cp-is".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2049,
                _M_name: c"csIBM861".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2050,
                _M_name: c"IBM863".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2050,
                _M_name: c"cp863".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2050,
                _M_name: c"863".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2050,
                _M_name: c"csIBM863".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2051,
                _M_name: c"IBM864".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2051,
                _M_name: c"cp864".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2051,
                _M_name: c"csIBM864".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2052,
                _M_name: c"IBM865".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2052,
                _M_name: c"cp865".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2052,
                _M_name: c"865".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2052,
                _M_name: c"csIBM865".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2053,
                _M_name: c"IBM868".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2053,
                _M_name: c"CP868".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2053,
                _M_name: c"cp-ar".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2053,
                _M_name: c"csIBM868".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2054,
                _M_name: c"IBM869".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2054,
                _M_name: c"cp869".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2054,
                _M_name: c"869".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2054,
                _M_name: c"cp-gr".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2054,
                _M_name: c"csIBM869".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2055,
                _M_name: c"IBM870".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2055,
                _M_name: c"CP870".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2055,
                _M_name: c"ebcdic-cp-roece".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2055,
                _M_name: c"ebcdic-cp-yu".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2055,
                _M_name: c"csIBM870".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2056,
                _M_name: c"IBM871".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2056,
                _M_name: c"CP871".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2056,
                _M_name: c"ebcdic-cp-is".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2056,
                _M_name: c"csIBM871".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2057,
                _M_name: c"IBM880".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2057,
                _M_name: c"cp880".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2057,
                _M_name: c"EBCDIC-Cyrillic".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2057,
                _M_name: c"csIBM880".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2058,
                _M_name: c"IBM891".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2058,
                _M_name: c"cp891".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2058,
                _M_name: c"csIBM891".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2059,
                _M_name: c"IBM903".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2059,
                _M_name: c"cp903".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2059,
                _M_name: c"csIBM903".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2060,
                _M_name: c"IBM904".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2060,
                _M_name: c"cp904".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2060,
                _M_name: c"904".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2060,
                _M_name: c"csIBBM904".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2061,
                _M_name: c"IBM905".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2061,
                _M_name: c"CP905".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2061,
                _M_name: c"ebcdic-cp-tr".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2061,
                _M_name: c"csIBM905".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2062,
                _M_name: c"IBM918".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2062,
                _M_name: c"CP918".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2062,
                _M_name: c"ebcdic-cp-ar2".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2062,
                _M_name: c"csIBM918".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2063,
                _M_name: c"IBM1026".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2063,
                _M_name: c"CP1026".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2063,
                _M_name: c"csIBM1026".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2064,
                _M_name: c"EBCDIC-AT-DE".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2064,
                _M_name: c"csIBMEBCDICATDE".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2065,
                _M_name: c"EBCDIC-AT-DE-A".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2065,
                _M_name: c"csEBCDICATDEA".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2066,
                _M_name: c"EBCDIC-CA-FR".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2066,
                _M_name: c"csEBCDICCAFR".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2067,
                _M_name: c"EBCDIC-DK-NO".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2067,
                _M_name: c"csEBCDICDKNO".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2068,
                _M_name: c"EBCDIC-DK-NO-A".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2068,
                _M_name: c"csEBCDICDKNOA".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2069,
                _M_name: c"EBCDIC-FI-SE".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2069,
                _M_name: c"csEBCDICFISE".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2070,
                _M_name: c"EBCDIC-FI-SE-A".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2070,
                _M_name: c"csEBCDICFISEA".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2071,
                _M_name: c"EBCDIC-FR".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2071,
                _M_name: c"csEBCDICFR".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2072,
                _M_name: c"EBCDIC-IT".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2072,
                _M_name: c"csEBCDICIT".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2073,
                _M_name: c"EBCDIC-PT".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2073,
                _M_name: c"csEBCDICPT".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2074,
                _M_name: c"EBCDIC-ES".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2074,
                _M_name: c"csEBCDICES".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2075,
                _M_name: c"EBCDIC-ES-A".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2075,
                _M_name: c"csEBCDICESA".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2076,
                _M_name: c"EBCDIC-ES-S".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2076,
                _M_name: c"csEBCDICESS".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2077,
                _M_name: c"EBCDIC-UK".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2077,
                _M_name: c"csEBCDICUK".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2078,
                _M_name: c"EBCDIC-US".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2078,
                _M_name: c"csEBCDICUS".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2079,
                _M_name: c"UNKNOWN-8BIT".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2079,
                _M_name: c"csUnknown8BiT".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2080,
                _M_name: c"MNEMONIC".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2080,
                _M_name: c"csMnemonic".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2081,
                _M_name: c"MNEM".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2081,
                _M_name: c"csMnem".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2082,
                _M_name: c"VISCII".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2082,
                _M_name: c"csVISCII".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2083,
                _M_name: c"VIQR".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2083,
                _M_name: c"csVIQR".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2084,
                _M_name: c"KOI8-R".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2084,
                _M_name: c"csKOI8R".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2085,
                _M_name: c"HZ-GB-2312".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2086,
                _M_name: c"IBM866".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2086,
                _M_name: c"cp866".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2086,
                _M_name: c"866".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2086,
                _M_name: c"csIBM866".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2087,
                _M_name: c"IBM775".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2087,
                _M_name: c"cp775".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2087,
                _M_name: c"csPC775Baltic".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2088,
                _M_name: c"KOI8-U".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2088,
                _M_name: c"csKOI8U".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2089,
                _M_name: c"IBM00858".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2089,
                _M_name: c"CCSID00858".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2089,
                _M_name: c"CP00858".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2089,
                _M_name: c"PC-Multilingual-850+euro".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2089,
                _M_name: c"csIBM00858".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2090,
                _M_name: c"IBM00924".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2090,
                _M_name: c"CCSID00924".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2090,
                _M_name: c"CP00924".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2090,
                _M_name: c"ebcdic-Latin9--euro".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2090,
                _M_name: c"csIBM00924".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2091,
                _M_name: c"IBM01140".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2091,
                _M_name: c"CCSID01140".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2091,
                _M_name: c"CP01140".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2091,
                _M_name: c"ebcdic-us-37+euro".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2091,
                _M_name: c"csIBM01140".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2092,
                _M_name: c"IBM01141".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2092,
                _M_name: c"CCSID01141".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2092,
                _M_name: c"CP01141".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2092,
                _M_name: c"ebcdic-de-273+euro".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2092,
                _M_name: c"csIBM01141".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2093,
                _M_name: c"IBM01142".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2093,
                _M_name: c"CCSID01142".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2093,
                _M_name: c"CP01142".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2093,
                _M_name: c"ebcdic-dk-277+euro".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2093,
                _M_name: c"ebcdic-no-277+euro".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2093,
                _M_name: c"csIBM01142".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2094,
                _M_name: c"IBM01143".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2094,
                _M_name: c"CCSID01143".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2094,
                _M_name: c"CP01143".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2094,
                _M_name: c"ebcdic-fi-278+euro".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2094,
                _M_name: c"ebcdic-se-278+euro".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2094,
                _M_name: c"csIBM01143".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2095,
                _M_name: c"IBM01144".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2095,
                _M_name: c"CCSID01144".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2095,
                _M_name: c"CP01144".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2095,
                _M_name: c"ebcdic-it-280+euro".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2095,
                _M_name: c"csIBM01144".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2096,
                _M_name: c"IBM01145".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2096,
                _M_name: c"CCSID01145".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2096,
                _M_name: c"CP01145".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2096,
                _M_name: c"ebcdic-es-284+euro".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2096,
                _M_name: c"csIBM01145".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2097,
                _M_name: c"IBM01146".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2097,
                _M_name: c"CCSID01146".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2097,
                _M_name: c"CP01146".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2097,
                _M_name: c"ebcdic-gb-285+euro".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2097,
                _M_name: c"csIBM01146".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2098,
                _M_name: c"IBM01147".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2098,
                _M_name: c"CCSID01147".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2098,
                _M_name: c"CP01147".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2098,
                _M_name: c"ebcdic-fr-297+euro".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2098,
                _M_name: c"csIBM01147".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2099,
                _M_name: c"IBM01148".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2099,
                _M_name: c"CCSID01148".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2099,
                _M_name: c"CP01148".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2099,
                _M_name: c"ebcdic-international-500+euro".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2099,
                _M_name: c"csIBM01148".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2100,
                _M_name: c"IBM01149".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2100,
                _M_name: c"CCSID01149".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2100,
                _M_name: c"CP01149".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2100,
                _M_name: c"ebcdic-is-871+euro".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2100,
                _M_name: c"csIBM01149".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2101,
                _M_name: c"Big5-HKSCS".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2101,
                _M_name: c"csBig5HKSCS".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2102,
                _M_name: c"IBM1047".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2102,
                _M_name: c"IBM-1047".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2102,
                _M_name: c"csIBM1047".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2103,
                _M_name: c"PTCP154".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2103,
                _M_name: c"csPTCP154".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2103,
                _M_name: c"PT154".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2103,
                _M_name: c"CP154".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2103,
                _M_name: c"Cyrillic-Asian".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: c"Amiga-1251".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: c"Ami1251".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: c"Amiga1251".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: c"Ami-1251".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: c"csAmiga1251".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: c"(Aliases".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: c"are".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: c"provided".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: c"for".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: c"historical".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: c"reasons".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: c"and".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: c"should".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: c"not".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: c"be".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: c"used)".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: c"[Malyshev]".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2105,
                _M_name: c"KOI7-switched".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2105,
                _M_name: c"csKOI7switched".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2106,
                _M_name: c"BRF".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2106,
                _M_name: c"csBRF".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2107,
                _M_name: c"TSCII".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2107,
                _M_name: c"csTSCII".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2108,
                _M_name: c"CP51932".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2108,
                _M_name: c"csCP51932".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2109,
                _M_name: c"windows-874".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2109,
                _M_name: c"cswindows874".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2250,
                _M_name: c"windows-1250".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2250,
                _M_name: c"cswindows1250".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2251,
                _M_name: c"windows-1251".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2251,
                _M_name: c"cswindows1251".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2252,
                _M_name: c"windows-1252".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2252,
                _M_name: c"cswindows1252".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2253,
                _M_name: c"windows-1253".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2253,
                _M_name: c"cswindows1253".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2254,
                _M_name: c"windows-1254".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2254,
                _M_name: c"cswindows1254".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2255,
                _M_name: c"windows-1255".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2255,
                _M_name: c"cswindows1255".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2256,
                _M_name: c"windows-1256".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2256,
                _M_name: c"cswindows1256".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2257,
                _M_name: c"windows-1257".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2257,
                _M_name: c"cswindows1257".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2258,
                _M_name: c"windows-1258".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2258,
                _M_name: c"cswindows1258".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2259,
                _M_name: c"TIS-620".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2259,
                _M_name: c"csTIS620".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2259,
                _M_name: c"ISO-8859-11".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2260,
                _M_name: c"CP50220".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 2260,
                _M_name: c"csCP50220".as_ptr(),
            },
            std_text_encoding__Rep {
                _M_id: 9999,
                _M_name: std::ptr::null(),
            },
        ]
    });
pub unsafe fn operator_lt_29(r_: LvalueRef<Const<std_text_encoding__Rep>>, mut m_: i32) -> bool {
    let r_ = r_.as_ptr() as *const std_text_encoding__Rep;
    return ((*r_)._M_id) < (m_);
}
pub unsafe fn operator_eq_30(
    r_: LvalueRef<Const<std_text_encoding__Rep>>,
    mut name_: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let r_ = r_.as_ptr() as *const std_text_encoding__Rep;
    return {
        let _a: std_basic_string_view_char__std_char_traits_char__ = {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                &raw mut __v,
                (*r_)._M_name,
            );
            __v
        };
        operator_eq_21(_a, name_)
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_text_encoding__Rep {
    pub _M_id: i32,
    pub _M_name: *const libc::c_char,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_text_encoding_aliases_view__Sentinel {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_text_encoding_aliases_view {
    pub __base: EmptyBase<std_ranges_view_interface_std_text_encoding_aliases_view_>,
    _M_begin: *const std_text_encoding__Rep,
}
impl std_text_encoding_aliases_view {
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> std_text_encoding_aliases_view__Sentinel {
        let this = this.as_ptr() as *const std_text_encoding_aliases_view;
        return <std_text_encoding_aliases_view__Sentinel>::default();
    }
    unsafe fn constructor_1(this: *mut Self, mut r_: *const std_text_encoding__Rep) {
        (&raw mut (*this)._M_begin).write(r_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_text_encoding {
    _M_rep: *const std_text_encoding__Rep,
    _M_name: [libc::c_char; 64],
}
impl std_text_encoding {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut enc_: std_basic_string_view_char__std_char_traits_char__,
    ) {
        (&raw mut (*this)._M_rep).write(std_text_encoding::_S_find_name(enc_));
        (&raw mut (*this)._M_name).write([0 as libc::c_char; 64]);
        std_basic_string_view_char__std_char_traits_char__::copy(
            LvalueRef::bind(&raw const enc_),
            (*this)._M_name.as_mut_ptr(),
            63 as usize,
            0_usize,
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, mut i_: std_text_encoding_id) {
        (&raw mut (*this)._M_rep).write(std_text_encoding::_S_find_id(i_));
        (&raw mut (*this)._M_name).write([0 as libc::c_char; 64]);
        {
            object!(
                name_,
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    (*(*this)._M_rep)._M_name
                )
            );
            if !(std_basic_string_view_char__std_char_traits_char__::empty(LvalueRef::bind(
                &raw const name_,
            ))) {
                std_basic_string_view_char__std_char_traits_char__::copy(
                    LvalueRef::bind(&raw const name_),
                    (*this)._M_name.as_mut_ptr(),
                    63 as usize,
                    0_usize,
                );
            }
        }
    }
    pub unsafe fn mib(this: LvalueRef<Const<Self>>) -> std_text_encoding_id {
        let this = this.as_ptr() as *const std_text_encoding;
        return ((*(*this)._M_rep)._M_id) as std_text_encoding_id;
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_text_encoding;
        return (*this)._M_name.as_ptr();
    }
    pub unsafe fn aliases(this: LvalueRef<Const<Self>>) -> std_text_encoding_aliases_view {
        let this = this.as_ptr() as *const std_text_encoding;
        return if (*(*(*this)._M_rep)._M_name.offset((0) as isize)) != 0 {
            {
                let mut __v: std_text_encoding_aliases_view = ZeroInitialization::zero_init();
                std_text_encoding_aliases_view::constructor_1(&raw mut __v, (*this)._M_rep);
                __v
            }
        } else {
            {
                let mut __v: std_text_encoding_aliases_view = ZeroInitialization::zero_init();
                std_text_encoding_aliases_view::constructor_1(&raw mut __v, std::ptr::null());
                __v
            }
        };
    }
    pub unsafe fn literal() -> std_text_encoding {
        return {
            let mut __v: std_text_encoding = ZeroInitialization::zero_init();
            std_text_encoding::constructor_2(&raw mut __v, {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    &raw mut __v,
                    c"UTF-8".as_ptr(),
                );
                __v
            });
            __v
        };
    }
    pub unsafe fn environment() -> std_text_encoding {
        return {
            let mut __v: std_text_encoding = ZeroInitialization::zero_init();
            std_text_encoding::constructor_2(&raw mut __v, __cpp2rust_environment_encoding_24());
            __v
        };
    }
    unsafe fn _M_is_environment(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_text_encoding;
        return {
            temporary!(__tmp_1: std_text_encoding = ZeroInitialization::zero_init());
            {
                let _a_: *const std_text_encoding = &(*this);
                temporary!(__tmp_1 = std_text_encoding::environment());
                operator_eq_26(LvalueRef::bind(_a_), LvalueRef::bind(&mut __tmp_1))
            }
        };
    }
    unsafe fn _S_comp(
        mut a_: std_basic_string_view_char__std_char_traits_char__,
        mut b_: std_basic_string_view_char__std_char_traits_char__,
    ) -> bool {
        return __cpp2rust_same_encoding_23(a_, b_);
    }
    unsafe fn _S_find_name(
        mut name_: std_basic_string_view_char__std_char_traits_char__,
    ) -> *const std_text_encoding__Rep {
        if {
            let _a: std_basic_string_view_char__std_char_traits_char__ = name_;
            operator_eq_20(_a, {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    &raw mut __v,
                    c"UTF-8".as_ptr(),
                );
                __v
            })
        } {
            return (*std::cell::LazyCell::force_mut(&mut *&raw mut _S_reps_28))
                .as_ptr()
                .offset((2) as isize)
                .offset((414) as isize);
        }
        let first_: *const std_text_encoding__Rep =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _S_reps_28))
                .as_ptr()
                .offset((2) as isize);
        let end_: *const std_text_encoding__Rep =
            end_0(&(*std::cell::LazyCell::force_mut(&mut *&raw mut _S_reps_28)))
                .offset(-((1) as isize));
        {
            let mut r_: *const std_text_encoding__Rep = first_;
            'loop_: while (r_) != (end_) {
                'for_body: {
                    if std_text_encoding::_S_comp(
                        {
                            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                                ZeroInitialization::zero_init();
                            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                                &raw mut __v,
                                (*r_)._M_name,
                            );
                            __v
                        },
                        name_,
                    ) {
                        let id_: i32 = (*r_)._M_id;
                        'loop_: while ((*r_.offset((-1_i32) as isize))._M_id) == (id_) {
                            r_.prefix_dec();
                        }
                        return r_;
                    }
                }
                r_.prefix_inc();
            }
        }
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut _S_reps_28)).as_ptr();
    }
    unsafe fn _S_find_id(mut id_: std_text_encoding_id) -> *const std_text_encoding__Rep {
        let i_: i32 = id_ as i32;
        let r_: *const std_text_encoding__Rep = {
            let _first: *const std_text_encoding__Rep =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _S_reps_28)).as_ptr();
            let _last: *const std_text_encoding__Rep =
                end_0(&(*std::cell::LazyCell::force_mut(&mut *&raw mut _S_reps_28)))
                    .offset(-((1) as isize));
            lower_bound_31(_first, _last, LvalueRef::bind(&i_))
        };
        if ((*r_)._M_id) == (i_) {
            return r_;
        } else {
            std::hint::cold_path();
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                {}
            }
            return (*std::cell::LazyCell::force_mut(&mut *&raw mut _S_reps_28))
                .as_ptr()
                .offset((1) as isize);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl Default for std_text_encoding {
    fn default() -> Self {
        unsafe {
            std_text_encoding {
                _M_rep: (*std::cell::LazyCell::force_mut(&mut *&raw mut _S_reps_28))
                    .as_ptr()
                    .offset((1) as isize),
                _M_name: [0 as libc::c_char; 64],
            }
        }
    }
}
pub unsafe fn operator_add_32(
    mut i_: std_text_encoding_aliases_view__Iterator,
    mut n_: i32,
) -> std_text_encoding_aliases_view__Iterator {
    std_text_encoding_aliases_view__Iterator::operator_add_assign(LvalueRef::bind(&raw mut i_), n_);
    return i_;
}
pub unsafe fn operator_add_33(
    mut n_: i32,
    mut i_: std_text_encoding_aliases_view__Iterator,
) -> std_text_encoding_aliases_view__Iterator {
    std_text_encoding_aliases_view__Iterator::operator_add_assign(LvalueRef::bind(&raw mut i_), n_);
    return i_;
}
pub unsafe fn operator_sub_34(
    mut i_: std_text_encoding_aliases_view__Iterator,
    mut n_: i32,
) -> std_text_encoding_aliases_view__Iterator {
    std_text_encoding_aliases_view__Iterator::operator_sub_assign(LvalueRef::bind(&raw mut i_), n_);
    return i_;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_text_encoding_aliases_view__Iterator {
    _M_rep: *const std_text_encoding__Rep,
    _M_id: i32,
}
impl std_text_encoding_aliases_view__Iterator {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_text_encoding_aliases_view__Iterator;
        if std_text_encoding_aliases_view__Iterator::_M_dereferenceable(LvalueRef::bind(this)) {
            return (*(*this)._M_rep)._M_name;
        } else {
            std::hint::cold_path();
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                {}
            }
            return c"".as_ptr();
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_inc_3(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_text_encoding_aliases_view__Iterator> {
        let this = this.as_ptr() as *mut std_text_encoding_aliases_view__Iterator;
        if std_text_encoding_aliases_view__Iterator::_M_dereferenceable(LvalueRef::bind(
            (this).cast_const(),
        )) {
            (*this)._M_rep.prefix_inc();
        } else {
            std::hint::cold_path();
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                {}
            }
            MoveAssignable::move_assign(
                (this).bind_lvalue(),
                (&mut (<std_text_encoding_aliases_view__Iterator>::default())).bind_rvalue(),
            )
            .as_ptr();
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_dec_4(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_text_encoding_aliases_view__Iterator> {
        let this = this.as_ptr() as *mut std_text_encoding_aliases_view__Iterator;
        let decrementable_: bool = (!(((*this)._M_rep).is_null()))
            && (((*(*this)._M_rep.offset((-1_i32) as isize))._M_id) == ((*this)._M_id));
        if decrementable_ {
            (*this)._M_rep.prefix_dec();
        } else {
            std::hint::cold_path();
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                {}
            }
            MoveAssignable::move_assign(
                (this).bind_lvalue(),
                (&mut (<std_text_encoding_aliases_view__Iterator>::default())).bind_rvalue(),
            )
            .as_ptr();
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_5(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_text_encoding_aliases_view__Iterator {
        let this = this.as_ptr() as *mut std_text_encoding_aliases_view__Iterator;
        let mut it_: std_text_encoding_aliases_view__Iterator = *this;
        std_text_encoding_aliases_view__Iterator::operator_inc_3(LvalueRef::bind(&raw mut (*this)));
        return it_;
    }
    pub unsafe fn operator_post_dec_6(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_text_encoding_aliases_view__Iterator {
        let this = this.as_ptr() as *mut std_text_encoding_aliases_view__Iterator;
        let mut it_: std_text_encoding_aliases_view__Iterator = *this;
        std_text_encoding_aliases_view__Iterator::operator_dec_4(LvalueRef::bind(&raw mut (*this)));
        return it_;
    }
    pub unsafe fn operator_index(this: LvalueRef<Const<Self>>, mut n_: i32) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_text_encoding_aliases_view__Iterator;
        return {
            temporary!(__tmp_2: std_text_encoding_aliases_view__Iterator = ZeroInitialization::zero_init());
            std_text_encoding_aliases_view__Iterator::operator_deref(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_2 = {
                        let _i_: std_text_encoding_aliases_view__Iterator = *this;
                        operator_add_32(_i_, n_)
                    }
                ))),
            ))
        };
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        mut n_: i32,
    ) -> LvalueRef<std_text_encoding_aliases_view__Iterator> {
        let this = this.as_ptr() as *mut std_text_encoding_aliases_view__Iterator;
        if !(((*this)._M_rep).is_null()) {
            if (n_) > (0) {
                if ((n_ as i64)
                    < (((end_0(&(*std::cell::LazyCell::force_mut(&mut *&raw mut _S_reps_28)))
                        as usize)
                        .wrapping_sub((*this)._M_rep as usize)
                        .cast_signed()
                        / ::std::mem::size_of::<std_text_encoding__Rep>().cast_signed())
                        as i64))
                    && (((*(*this)._M_rep.offset(((n_) - (1)) as isize))._M_id) == ((*this)._M_id))
                {
                    (*this)._M_rep = ((*this)._M_rep).wrapping_add(n_ as usize);
                } else {
                    std::hint::cold_path();
                    {
                        temporary!(__tmp_3: std_text_encoding_aliases_view__Iterator = ZeroInitialization::zero_init());
                        {
                            let __object = &raw const (*this);
                            temporary!(
                                __tmp_3 = <std_text_encoding_aliases_view__Iterator>::default()
                            );
                            std_text_encoding_aliases_view__Iterator::operator_eq_11(
                                LvalueRef::bind(__object),
                                LvalueRef::bind(&mut __tmp_3),
                            )
                        }
                    };
                }
            } else if (n_) < (0) {
                if ((n_ as i64)
                    > ((((*std::cell::LazyCell::force_mut(&mut *&raw mut _S_reps_28)).as_ptr()
                        as usize)
                        .wrapping_sub((*this)._M_rep as usize)
                        .cast_signed()
                        / ::std::mem::size_of::<std_text_encoding__Rep>().cast_signed())
                        as i64))
                    && (((*(*this)._M_rep.offset((n_) as isize))._M_id) == ((*this)._M_id))
                {
                    (*this)._M_rep = ((*this)._M_rep).wrapping_add(n_ as usize);
                } else {
                    std::hint::cold_path();
                    {
                        temporary!(__tmp_4: std_text_encoding_aliases_view__Iterator = ZeroInitialization::zero_init());
                        {
                            let __object = &raw const (*this);
                            temporary!(
                                __tmp_4 = <std_text_encoding_aliases_view__Iterator>::default()
                            );
                            std_text_encoding_aliases_view__Iterator::operator_eq_11(
                                LvalueRef::bind(__object),
                                LvalueRef::bind(&mut __tmp_4),
                            )
                        }
                    };
                }
            }
        }
        if (n_) != (0) {
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                {}
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_sub_assign(
        this: LvalueRef<Self>,
        mut n_: i32,
    ) -> LvalueRef<std_text_encoding_aliases_view__Iterator> {
        let this = this.as_ptr() as *mut std_text_encoding_aliases_view__Iterator;
        if (n_) == (-2147483648 as i32) {
            std::hint::cold_path();
            return LvalueRef::bind(
                (std_text_encoding_aliases_view__Iterator::operator_add_assign(
                    LvalueRef::bind(this),
                    2147483647 as i32,
                ))
                .as_ptr() as *mut std_text_encoding_aliases_view__Iterator,
            );
        }
        return LvalueRef::bind(
            (std_text_encoding_aliases_view__Iterator::operator_add_assign(
                LvalueRef::bind(this),
                -n_,
            ))
            .as_ptr() as *mut std_text_encoding_aliases_view__Iterator,
        );
    }
    pub unsafe fn operator_sub(
        this: LvalueRef<Const<Self>>,
        i_: LvalueRef<Const<std_text_encoding_aliases_view__Iterator>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_text_encoding_aliases_view__Iterator;
        let i_ = i_.as_ptr() as *const std_text_encoding_aliases_view__Iterator;
        if ((*this)._M_id) == ((*i_)._M_id) {
            return ((((*this)._M_rep as usize)
                .wrapping_sub((*i_)._M_rep as usize)
                .cast_signed()
                / ::std::mem::size_of::<std_text_encoding__Rep>().cast_signed())
                as i64) as i32;
        }
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        return 2147483647 as i32;
    }
    pub unsafe fn operator_eq_11(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_text_encoding_aliases_view__Iterator>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_text_encoding_aliases_view__Iterator;
        let _a0 = _a0.as_ptr() as *const std_text_encoding_aliases_view__Iterator;
        return (((*this)._M_rep) == ((*_a0)._M_rep)) && (((*this)._M_id) == ((*_a0)._M_id));
    }
    pub unsafe fn operator_eq_12(
        this: LvalueRef<Const<Self>>,
        mut _a0: std_text_encoding_aliases_view__Sentinel,
    ) -> bool {
        let this = this.as_ptr() as *const std_text_encoding_aliases_view__Iterator;
        return !(std_text_encoding_aliases_view__Iterator::_M_dereferenceable(LvalueRef::bind(
            this,
        )));
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        i_: LvalueRef<Const<std_text_encoding_aliases_view__Iterator>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_ptr() as *const std_text_encoding_aliases_view__Iterator;
        let i_ = i_.as_ptr() as *const std_text_encoding_aliases_view__Iterator;
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this)._M_rep),
            &((*i_)._M_rep),
        ));
    }
    unsafe fn constructor_2(this: *mut Self, mut r_: *const std_text_encoding__Rep) {
        (&raw mut (*this)._M_rep).write(r_);
        (&raw mut (*this)._M_id).write(if !(r_).is_null() { (*r_)._M_id } else { 0 });
    }
    unsafe fn _M_dereferenceable(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_text_encoding_aliases_view__Iterator;
        return (!(((*this)._M_rep).is_null())) && (((*(*this)._M_rep)._M_id) == ((*this)._M_id));
    }
}
impl IteratorTraits for std_text_encoding_aliases_view__Iterator {
    type DifferenceType = i32;
    type ValueType = *const libc::c_char;
    type Pointer = ();
    type Reference = *const libc::c_char;
    type IteratorCategory = InputIteratorTag;
}
impl Default for std_text_encoding_aliases_view__Iterator {
    fn default() -> Self {
        unsafe {
            std_text_encoding_aliases_view__Iterator {
                _M_rep: std::ptr::null(),
                _M_id: 0,
            }
        }
    }
}
impl std_text_encoding_aliases_view {
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> std_text_encoding_aliases_view__Iterator {
        let this = this.as_ptr() as *const std_text_encoding_aliases_view;
        return {
            let mut __v: std_text_encoding_aliases_view__Iterator = ZeroInitialization::zero_init();
            std_text_encoding_aliases_view__Iterator::constructor_2(&raw mut __v, (*this)._M_begin);
            __v
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct P {
    pub a: i32,
    pub b: Vec<libc::c_char>,
    pub c: f64,
}
impl P {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<P>) {
        let _a0 = _a0.as_ptr() as *mut P;
        (&raw mut (*this).a).write((*_a0).a);
        (&raw mut (*this).b).write(std::mem::replace(&mut (*_a0).b, vec![0]));
        (&raw mut (*this).c).write((*_a0).c);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).a).write(0_i32);
        (&raw mut (*this).b).write(vec![0]);
        (&raw mut (*this).c).write(0_f64);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(t, std_tuple_int__long__unsigned_int_, |t| {
        temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_6: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_7: u32 = ZeroInitialization::zero_init());
        std_tuple_int__long__unsigned_int_::constructor_3_1(
            t,
            RvalueRef::bind(temporary!(__tmp_5 = 1)),
            RvalueRef::bind(temporary!(__tmp_6 = 2_i64)),
            RvalueRef::bind(temporary!(__tmp_7 = 3_u32)),
        )
    });
    let mut l: i64 = 0_i64;
    {
        let __decomp_36: *mut std_tuple_int__long__unsigned_int_ = &mut t;
        let __u0: *mut i32 = (get_4(LvalueRef::bind(__decomp_36))).as_ptr() as *mut i32;
        let __u1: *mut i64 = (get_5(LvalueRef::bind(__decomp_36))).as_ptr() as *mut i64;
        let __u2: *mut u32 = (get_6(LvalueRef::bind(__decomp_36))).as_ptr() as *mut u32;
        {
            let x: *mut i32 = &mut (*__u0);
            l += (*x) as i64;
        }
        {
            let x: *mut i64 = &mut (*__u1);
            l += *x;
        }
        {
            let x: *mut u32 = &mut (*__u2);
            l += (*x) as i64;
        }
    }
    {
        {
            (*libcc2rs::cout_unsafe()).put(l);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        let __decomp_37: *mut std_tuple_int__long__unsigned_int_ = &mut t;
        let __u0: *mut i32 = (get_4(LvalueRef::bind(__decomp_37))).as_ptr() as *mut i32;
        let __u1: *mut i64 = (get_5(LvalueRef::bind(__decomp_37))).as_ptr() as *mut i64;
        let __u2: *mut u32 = (get_6(LvalueRef::bind(__decomp_37))).as_ptr() as *mut u32;
        {
            let x: *mut i32 = &mut (*__u0);
            {
                (*x) *= 2;
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(*x);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                    }
                };
            }
        }
        {
            let x: *mut i64 = &mut (*__u1);
            {
                (*x) *= 2_i64;
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(*x);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                    }
                };
            }
        }
        {
            let x: *mut u32 = &mut (*__u2);
            {
                (*x) = (*x).wrapping_mul(2_u32);
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(*x);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                    }
                };
            }
        }
    }
    {
        {
            let mut __tmp_8 = { *((get_5(LvalueRef::bind(&mut t))).as_ptr() as *mut i64) };
            (*libcc2rs::cout_unsafe()).put(__tmp_8);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    let mut p: P = P {
        a: 4,
        b: std::slice::from_raw_parts(
            c"five".as_ptr(),
            (0..)
                .take_while(|&i| *(c"five".as_ptr()).add(i) != 0)
                .count()
                + 1,
        )
        .to_vec(),
        c: 6.5_f64,
    };
    let _dtor_p = DestroyGuard::new(&raw mut p);
    {
        let __decomp_38: *mut P = &mut p;
        {
            let m: *mut i32 = &mut (*__decomp_38).a;
            {
                {
                    (*libcc2rs::cout_unsafe()).put(*m);
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
        }
        {
            let m: *mut Vec<libc::c_char> = &mut (*__decomp_38).b;
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&(*m)));
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
        }
        {
            let m: *mut f64 = &mut (*__decomp_38).c;
            {
                {
                    (*libcc2rs::cout_unsafe()).put(*m);
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
        }
    }
    {
        {
            temporary!(__tmp_9: i32 = ZeroInitialization::zero_init());
            let m: *const i32 = temporary!(__tmp_9 = 1);
            {
                {
                    (*libcc2rs::cout_unsafe()).put(*m);
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
        }
        {
            temporary!(__tmp_10: f64 = ZeroInitialization::zero_init());
            let m: *const f64 = temporary!(__tmp_10 = 2.5_f64);
            {
                {
                    (*libcc2rs::cout_unsafe()).put(*m);
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
        }
        {
            let m: *const [libc::c_char; 2] = &std::mem::transmute(*b"x\0");
            {
                {
                    (*libcc2rs::cout_unsafe()).put_c_str(((*m).as_ptr()) as *const libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
        }
    }
    {
        let __decomp_39: *mut std_tuple_int__long__unsigned_int_ = &mut t;
        let __u0: *mut i32 = (get_4(LvalueRef::bind(__decomp_39))).as_ptr() as *mut i32;
        let __u1: *mut i64 = (get_5(LvalueRef::bind(__decomp_39))).as_ptr() as *mut i64;
        let __u2: *mut u32 = (get_6(LvalueRef::bind(__decomp_39))).as_ptr() as *mut u32;
        {
            let mut __instance: i32 = 0;
            'loop_: while (__instance) < (3) {
                'for_body: {
                    if (__instance) == (0) {
                        let mut x: i32 = *__u0;
                        {
                            if (x) == (4) {
                                break 'loop_;
                            }
                            {
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put(::std::mem::size_of::<i32>() as u64);
                                };
                                {
                                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                                }
                            };
                        }
                    } else if (__instance) == (1) {
                        let mut x: i64 = *__u1;
                        {
                            if (x) == (4_i64) {
                                break 'loop_;
                            }
                            {
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put(::std::mem::size_of::<i64>() as u64);
                                };
                                {
                                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                                }
                            };
                        }
                    } else if (__instance) == (2) {
                        let mut x: u32 = *__u2;
                        {
                            if (x) == (4_u32) {
                                break 'loop_;
                            }
                            {
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put(::std::mem::size_of::<u32>() as u64);
                                };
                                {
                                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                                }
                            };
                        }
                    }
                }
                __instance.prefix_inc();
            }
        }
    }
    {
        {
            let mut __instance: i32 = 0;
            'loop_: while (__instance) < (4) {
                'for_body: {
                    if (__instance) == (0) {
                        let mut x: i32 = 1;
                        {
                            if (x) == (2) {
                                break 'for_body;
                            }
                            switch!(match x {
                                __v if __v == 3 => {
                                    break;
                                }
                                _ => {
                                    {
                                        (*libcc2rs::cout_unsafe()).put('d' as libc::c_char);
                                    };
                                }
                            });
                            {
                                {
                                    let mut __instance: i32 = 0;
                                    'loop_: while (__instance) < (3) {
                                        'for_body: {
                                            if (__instance) == (0) {
                                                let mut y: i32 = 10;
                                                {
                                                    if ((y) == (20)) && ((x) == (3)) {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_11 = {
                                                                lambda!(
                                                                    {
                                                                        let x: *mut i32 = &mut x;
                                                                        let y: *mut i32 = &mut y;
                                                                    },
                                                                    || -> i32 {
                                                                        return (*x) + (*y);
                                                                    }
                                                                )
                                                                .call()
                                                            };
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(__tmp_11);
                                                        };
                                                        {
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(' ' as libc::c_char);
                                                        }
                                                    };
                                                }
                                            } else if (__instance) == (1) {
                                                let mut y: i32 = 20;
                                                {
                                                    if ((y) == (20)) && ((x) == (3)) {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_12 = {
                                                                lambda!(
                                                                    {
                                                                        let x: *mut i32 = &mut x;
                                                                        let y: *mut i32 = &mut y;
                                                                    },
                                                                    || -> i32 {
                                                                        return (*x) + (*y);
                                                                    }
                                                                )
                                                                .call()
                                                            };
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(__tmp_12);
                                                        };
                                                        {
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(' ' as libc::c_char);
                                                        }
                                                    };
                                                }
                                            } else if (__instance) == (2) {
                                                let mut y: i32 = 30;
                                                {
                                                    if ((y) == (20)) && ((x) == (3)) {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_13 = {
                                                                lambda!(
                                                                    {
                                                                        let x: *mut i32 = &mut x;
                                                                        let y: *mut i32 = &mut y;
                                                                    },
                                                                    || -> i32 {
                                                                        return (*x) + (*y);
                                                                    }
                                                                )
                                                                .call()
                                                            };
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(__tmp_13);
                                                        };
                                                        {
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(' ' as libc::c_char);
                                                        }
                                                    };
                                                }
                                            }
                                        }
                                        __instance.prefix_inc();
                                    }
                                }
                            }
                        }
                    } else if (__instance) == (1) {
                        let mut x: i32 = 2;
                        {
                            if (x) == (2) {
                                break 'for_body;
                            }
                            switch!(match x {
                                __v if __v == 3 => {
                                    break;
                                }
                                _ => {
                                    {
                                        (*libcc2rs::cout_unsafe()).put('d' as libc::c_char);
                                    };
                                }
                            });
                            {
                                {
                                    let mut __instance: i32 = 0;
                                    'loop_: while (__instance) < (3) {
                                        'for_body: {
                                            if (__instance) == (0) {
                                                let mut y: i32 = 10;
                                                {
                                                    if ((y) == (20)) && ((x) == (3)) {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_14 = {
                                                                lambda!(
                                                                    {
                                                                        let x: *mut i32 = &mut x;
                                                                        let y: *mut i32 = &mut y;
                                                                    },
                                                                    || -> i32 {
                                                                        return (*x) + (*y);
                                                                    }
                                                                )
                                                                .call()
                                                            };
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(__tmp_14);
                                                        };
                                                        {
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(' ' as libc::c_char);
                                                        }
                                                    };
                                                }
                                            } else if (__instance) == (1) {
                                                let mut y: i32 = 20;
                                                {
                                                    if ((y) == (20)) && ((x) == (3)) {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_15 = {
                                                                lambda!(
                                                                    {
                                                                        let x: *mut i32 = &mut x;
                                                                        let y: *mut i32 = &mut y;
                                                                    },
                                                                    || -> i32 {
                                                                        return (*x) + (*y);
                                                                    }
                                                                )
                                                                .call()
                                                            };
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(__tmp_15);
                                                        };
                                                        {
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(' ' as libc::c_char);
                                                        }
                                                    };
                                                }
                                            } else if (__instance) == (2) {
                                                let mut y: i32 = 30;
                                                {
                                                    if ((y) == (20)) && ((x) == (3)) {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_16 = {
                                                                lambda!(
                                                                    {
                                                                        let x: *mut i32 = &mut x;
                                                                        let y: *mut i32 = &mut y;
                                                                    },
                                                                    || -> i32 {
                                                                        return (*x) + (*y);
                                                                    }
                                                                )
                                                                .call()
                                                            };
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(__tmp_16);
                                                        };
                                                        {
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(' ' as libc::c_char);
                                                        }
                                                    };
                                                }
                                            }
                                        }
                                        __instance.prefix_inc();
                                    }
                                }
                            }
                        }
                    } else if (__instance) == (2) {
                        let mut x: i32 = 3;
                        {
                            if (x) == (2) {
                                break 'for_body;
                            }
                            switch!(match x {
                                __v if __v == 3 => {
                                    break;
                                }
                                _ => {
                                    {
                                        (*libcc2rs::cout_unsafe()).put('d' as libc::c_char);
                                    };
                                }
                            });
                            {
                                {
                                    let mut __instance: i32 = 0;
                                    'loop_: while (__instance) < (3) {
                                        'for_body: {
                                            if (__instance) == (0) {
                                                let mut y: i32 = 10;
                                                {
                                                    if ((y) == (20)) && ((x) == (3)) {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_17 = {
                                                                lambda!(
                                                                    {
                                                                        let x: *mut i32 = &mut x;
                                                                        let y: *mut i32 = &mut y;
                                                                    },
                                                                    || -> i32 {
                                                                        return (*x) + (*y);
                                                                    }
                                                                )
                                                                .call()
                                                            };
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(__tmp_17);
                                                        };
                                                        {
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(' ' as libc::c_char);
                                                        }
                                                    };
                                                }
                                            } else if (__instance) == (1) {
                                                let mut y: i32 = 20;
                                                {
                                                    if ((y) == (20)) && ((x) == (3)) {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_18 = {
                                                                lambda!(
                                                                    {
                                                                        let x: *mut i32 = &mut x;
                                                                        let y: *mut i32 = &mut y;
                                                                    },
                                                                    || -> i32 {
                                                                        return (*x) + (*y);
                                                                    }
                                                                )
                                                                .call()
                                                            };
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(__tmp_18);
                                                        };
                                                        {
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(' ' as libc::c_char);
                                                        }
                                                    };
                                                }
                                            } else if (__instance) == (2) {
                                                let mut y: i32 = 30;
                                                {
                                                    if ((y) == (20)) && ((x) == (3)) {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_19 = {
                                                                lambda!(
                                                                    {
                                                                        let x: *mut i32 = &mut x;
                                                                        let y: *mut i32 = &mut y;
                                                                    },
                                                                    || -> i32 {
                                                                        return (*x) + (*y);
                                                                    }
                                                                )
                                                                .call()
                                                            };
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(__tmp_19);
                                                        };
                                                        {
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(' ' as libc::c_char);
                                                        }
                                                    };
                                                }
                                            }
                                        }
                                        __instance.prefix_inc();
                                    }
                                }
                            }
                        }
                    } else if (__instance) == (3) {
                        let mut x: i32 = 4;
                        {
                            if (x) == (2) {
                                break 'for_body;
                            }
                            switch!(match x {
                                __v if __v == 3 => {
                                    break;
                                }
                                _ => {
                                    {
                                        (*libcc2rs::cout_unsafe()).put('d' as libc::c_char);
                                    };
                                }
                            });
                            {
                                {
                                    let mut __instance: i32 = 0;
                                    'loop_: while (__instance) < (3) {
                                        'for_body: {
                                            if (__instance) == (0) {
                                                let mut y: i32 = 10;
                                                {
                                                    if ((y) == (20)) && ((x) == (3)) {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_20 = {
                                                                lambda!(
                                                                    {
                                                                        let x: *mut i32 = &mut x;
                                                                        let y: *mut i32 = &mut y;
                                                                    },
                                                                    || -> i32 {
                                                                        return (*x) + (*y);
                                                                    }
                                                                )
                                                                .call()
                                                            };
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(__tmp_20);
                                                        };
                                                        {
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(' ' as libc::c_char);
                                                        }
                                                    };
                                                }
                                            } else if (__instance) == (1) {
                                                let mut y: i32 = 20;
                                                {
                                                    if ((y) == (20)) && ((x) == (3)) {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_21 = {
                                                                lambda!(
                                                                    {
                                                                        let x: *mut i32 = &mut x;
                                                                        let y: *mut i32 = &mut y;
                                                                    },
                                                                    || -> i32 {
                                                                        return (*x) + (*y);
                                                                    }
                                                                )
                                                                .call()
                                                            };
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(__tmp_21);
                                                        };
                                                        {
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(' ' as libc::c_char);
                                                        }
                                                    };
                                                }
                                            } else if (__instance) == (2) {
                                                let mut y: i32 = 30;
                                                {
                                                    if ((y) == (20)) && ((x) == (3)) {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_22 = {
                                                                lambda!(
                                                                    {
                                                                        let x: *mut i32 = &mut x;
                                                                        let y: *mut i32 = &mut y;
                                                                    },
                                                                    || -> i32 {
                                                                        return (*x) + (*y);
                                                                    }
                                                                )
                                                                .call()
                                                            };
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(__tmp_22);
                                                        };
                                                        {
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(' ' as libc::c_char);
                                                        }
                                                    };
                                                }
                                            }
                                        }
                                        __instance.prefix_inc();
                                    }
                                }
                            }
                        }
                    }
                }
                __instance.prefix_inc();
            }
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
    };
    0
}
pub unsafe fn advance_by_40(
    it: LvalueRef<*const std_text_encoding__Rep>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = it.as_ptr() as *mut *const std_text_encoding__Rep;
    (*it) = (*it).wrapping_add(n as usize);
}
pub unsafe fn advance_41(it: LvalueRef<*const std_text_encoding__Rep>, mut n: i64) {
    let it = it.as_ptr() as *mut *const std_text_encoding__Rep;
    advance_by_40(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn distance_between_42(
    mut first: *const std_text_encoding__Rep,
    mut last: *const std_text_encoding__Rep,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    return ((last as usize).wrapping_sub(first as usize).cast_signed()
        / ::std::mem::size_of::<std_text_encoding__Rep>().cast_signed()) as i64
        as isize;
}
pub unsafe fn distance_43(
    mut first: *const std_text_encoding__Rep,
    mut last: *const std_text_encoding__Rep,
) -> isize {
    return distance_between_42(first, last, RandomAccessIteratorTag);
}
pub unsafe fn lower_bound_31(
    mut first: *const std_text_encoding__Rep,
    mut last: *const std_text_encoding__Rep,
    value: LvalueRef<Const<i32>>,
) -> *const std_text_encoding__Rep {
    let value = value.as_ptr() as *const i32;
    let mut n: isize = distance_43(first, last);
    'loop_: while (n) > (0_isize) {
        let mut half: isize = (n) / (2_isize);
        let mut middle: *const std_text_encoding__Rep = first;
        advance_41(LvalueRef::bind(&mut middle), half as i64);
        if {
            let _r_: *const std_text_encoding__Rep = &(*middle);
            operator_lt_29(LvalueRef::bind(_r_), *value)
        } {
            middle.prefix_inc();
            first = middle;
            n -= (half) + (1_isize);
        } else {
            n = half;
        }
    }
    return first;
}
pub unsafe fn char_traits_eq_19(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn char_traits_lt_18(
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
pub unsafe fn char_traits_copy_17(
    mut to: *mut libc::c_char,
    mut from: *const libc::c_char,
    mut n: usize,
) -> *mut libc::c_char {
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < (n) {
            'for_body: {
                (*to.offset((i) as isize)) = *from.offset((i) as isize);
            }
            i.prefix_inc();
        }
    }
    return to;
}
impl Swappable for std_text_encoding_aliases_view__Iterator {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std_text_encoding_aliases_view__Iterator {
    type IndirectionResult = *const libc::c_char;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let a = a.as_ptr() as *const Self;
        Self::operator_deref(LvalueRef::bind(&raw const (*a)))
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std_text_encoding_aliases_view__Iterator {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_3(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std_text_encoding_aliases_view__Iterator {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_5(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_text_encoding_aliases_view__Iterator {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_text_encoding_aliases_view__Iterator {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct __locale_data;
impl CopyAssignable for std_tuple_int__long__unsigned_int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__long__unsigned_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__long__unsigned_int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__long__unsigned_int_::move_assign is never defined")
    }
}
::libcc2rs::foreign_function_unsafe!(newlocale_foreign = newlocale(a0: i32 , a1: *const libc::c_char , a2: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(nl_langinfo_l_foreign = nl_langinfo_l(a0: i32 , a1: *mut __locale_struct , ) -> *mut libc::c_char );
::libcc2rs::foreign_function_unsafe!(freelocale_foreign = freelocale(a0: *mut __locale_struct , ) -> ());
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const begin_7);
    std::cell::LazyCell::force(&*&raw const end_8);
    std::cell::LazyCell::force(&*&raw const size_9);
    std::cell::LazyCell::force(&*&raw const empty_10);
    std::cell::LazyCell::force(&*&raw const data_11);
    std::cell::LazyCell::force(&*&raw const cbegin_12);
    std::cell::LazyCell::force(&*&raw const cend_13);
    std::cell::LazyCell::force(&*&raw const advance_14);
    std::cell::LazyCell::force(&*&raw const prev_15);
    std::cell::LazyCell::force(&*&raw const npos_16);
    std::cell::LazyCell::force(&*&raw const max_name_length_25);
    std::cell::LazyCell::force(&*&raw const _S_reps_28);
}
