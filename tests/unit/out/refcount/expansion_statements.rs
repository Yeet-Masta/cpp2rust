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
#[is_three_way_comparable]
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
pub fn end_0(arr_: Ptr<std_text_encoding__Rep>) -> Ptr<std_text_encoding__Rep> {
    return arr_.offset((897_u64) as isize);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
impl std___cpp2rust_tuple_elements_0__int__long__unsigned_int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest_2: RvalueRef<i64>,
        rest_3: RvalueRef<u32>,
    ) {
        let first = first.as_pointer();
        let rest_2 = rest_2.as_pointer();
        let rest_3 = rest_3.as_pointer();
        std___cpp2rust_tuple_elements_1__long__unsigned_int_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest_2).clone()),
            RvalueRef::bind((rest_3).clone()),
        );
        field!(this, element).write(first.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_tuple_elements_0__int__long__unsigned_int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_tuple_elements_1__long__unsigned_int_,
    #[offset(16)]
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int__long__unsigned_int_ {}
impl std___cpp2rust_tuple_elements_1__long__unsigned_int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i64>,
        rest: RvalueRef<u32>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_2__unsigned_int_::constructor_2_1(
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
pub struct std___cpp2rust_tuple_elements_1__long__unsigned_int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_tuple_elements_2__unsigned_int_,
    #[offset(8)]
    pub element: i64,
}
impl std___cpp2rust_tuple_elements_1__long__unsigned_int_ {}
impl std___cpp2rust_tuple_elements_2__unsigned_int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<u32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_3_>::default());
        field!(this, element).write(first.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_tuple_elements_2__unsigned_int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_3_,
    #[offset(0)]
    pub element: u32,
}
impl std___cpp2rust_tuple_elements_2__unsigned_int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_3_ {}
impl std___cpp2rust_tuple_elements_3_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_3_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_3_ {} }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
pub fn __cpp2rust_element_1(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__long__unsigned_int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_2(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__long__unsigned_int_>,
) -> LvalueRef<i64> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_3(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__unsigned_int_>,
) -> LvalueRef<u32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_convert_tag {}
impl std_tuple_int__long__unsigned_int_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        values_0: RvalueRef<i32>,
        values_1: RvalueRef<i64>,
        values_2: RvalueRef<u32>,
    ) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        let values_2 = values_2.as_pointer();
        std___cpp2rust_tuple_elements_0__int__long__unsigned_int_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
            RvalueRef::bind((values_2).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_int__long__unsigned_int__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(24)]
pub struct std_tuple_int__long__unsigned_int_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __elements: std___cpp2rust_tuple_elements_0__int__long__unsigned_int_,
}
pub fn get_4(t: LvalueRef<std_tuple_int__long__unsigned_int_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_1(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_5(t: LvalueRef<std_tuple_int__long__unsigned_int_>) -> LvalueRef<i64> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_2(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_6(t: LvalueRef<std_tuple_int__long__unsigned_int_>) -> LvalueRef<u32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_3(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(t, __elements), __base),
                __base
            )))
        })
        .as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Begin {}
impl std_ranges___access__Begin {
    fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<Vec<i8>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write(RandomAccessIterator::Vec(t_.decay()));
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__End {}
impl std_ranges___access__End {
    fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<Vec<i8>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write(RandomAccessIterator::Vec((t_.decay()).to_last()));
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Size {}
impl std_ranges___access__Size {
    fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<i8>>,
    ) -> usize {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return (*t_.upgrade().deref()).len() - 1;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Empty {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Data {}
impl std_ranges___access__Data {
    fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<i8>>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            return t_.decay();
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static begin_7: Value<std_ranges___access__Begin> =
        Rc::new(RefCell::new(<std_ranges___access__Begin>::default()));
);
thread_local!(
    pub static end_8: Value<std_ranges___access__End> =
        Rc::new(RefCell::new(<std_ranges___access__End>::default()));
);
thread_local!(
    pub static size_9: Value<std_ranges___access__Size> =
        Rc::new(RefCell::new(<std_ranges___access__Size>::default()));
);
thread_local!(
    pub static empty_10: Value<std_ranges___access__Empty> =
        Rc::new(RefCell::new(<std_ranges___access__Empty>::default()));
);
thread_local!(
    pub static data_11: Value<std_ranges___access__Data> =
        Rc::new(RefCell::new(<std_ranges___access__Data>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_text_encoding_aliases_view_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__CBegin {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__CEnd {}
thread_local!(
    pub static cbegin_12: Value<std_ranges___access__CBegin> =
        Rc::new(RefCell::new(<std_ranges___access__CBegin>::default()));
);
thread_local!(
    pub static cend_13: Value<std_ranges___access__CEnd> =
        Rc::new(RefCell::new(<std_ranges___access__CEnd>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___advance_fn {}
thread_local!(
    pub static advance_14: Value<std_ranges___advance_fn> =
        Rc::new(RefCell::new(<std_ranges___advance_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___prev_fn {}
thread_local!(
    pub static prev_15: Value<std_ranges___prev_fn> =
        Rc::new(RefCell::new(<std_ranges___prev_fn>::default()));
);
impl std_basic_string_view_char__std_char_traits_char__ {
    pub fn constructor_5_1(this: Ptr<Self>, mut first: Ptr<i8>, mut last: Ptr<i8>) {
        field!(this, data_).write(if { (first).clone() } == { (last).clone() } {
            Ptr::<i8>::null()
        } else {
            (first).clone()
        });
        field!(this, size_).write((((last).clone() - (first).clone()) as i64) as usize);
    }
}
thread_local!(
    pub static npos_16: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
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
        field!(this, size_).write({
            std_basic_string_view_char__std_char_traits_char__::__length((chars).clone())
        });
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
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, size_).read() == 0_usize;
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut pos: usize) -> LvalueRef<Const<i8>> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, data_).cloned().offset((pos) as isize));
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn copy(
        this: LvalueRef<Const<Self>>,
        mut to: Ptr<i8>,
        mut n: usize,
        mut pos: usize,
    ) -> usize {
        let this = this.const_cast();
        let mut from: std_basic_string_view_char__std_char_traits_char__ = {
            std_basic_string_view_char__std_char_traits_char__::substr(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        };
        {
            char_traits_copy_17((to).clone(), (from.data_).clone(), from.size_)
        };
        return from.size_;
    }
    pub fn substr(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        if pos > field!(this, size_).read() {
            std::process::abort();
        }
        return {
            let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                __v.as_pointer(),
                field!(this, data_).cloned().offset((pos) as isize),
                if n < (field!(this, size_).read()).wrapping_sub(pos) {
                    n
                } else {
                    (field!(this, size_).read()).wrapping_sub(pos)
                },
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn compare_31(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < field!(this, size_).read()) && (i < other.size_) {
                'for_body: {
                    if {
                        char_traits_lt_18(
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                        )
                    } {
                        return -1_i32;
                    }
                    if {
                        char_traits_lt_18(
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                        )
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if field!(this, size_).read() < other.size_ {
            -1_i32
        } else {
            if field!(this, size_).read() > other.size_ {
                1
            } else {
                0
            }
        };
    }
    pub fn find_47(this: LvalueRef<Const<Self>>, c: i8, mut pos: usize) -> usize {
        let this = this.const_cast();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        'loop_: while pos < field!(this, size_).read() {
            'for_body: {
                if {
                    char_traits_eq_19(
                        LvalueRef::bind(field!(this, data_).cloned().offset((pos) as isize)),
                        LvalueRef::bind(c.as_pointer()),
                    )
                } {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return 18446744073709551615 as usize;
    }
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_0: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_0 = Rc::new(RefCell::new(0_i8)));
                char_traits_eq_19(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_0.as_pointer()),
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
pub fn operator_eq_20(
    a: std_basic_string_view_char__std_char_traits_char__,
    b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    let b: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(b));
    return (({
        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(a.as_pointer()))
    }) == ({
        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(b.as_pointer()))
    })) && (({
        std_basic_string_view_char__std_char_traits_char__::compare_31(
            LvalueRef::bind(a.as_pointer()),
            { (*b.borrow()).clone() },
        )
    }) == 0);
}
pub fn operator_eq_21(
    a: std_basic_string_view_char__std_char_traits_char__,
    b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    let b: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(b));
    return (({
        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(a.as_pointer()))
    }) == ({
        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(b.as_pointer()))
    })) && (({
        std_basic_string_view_char__std_char_traits_char__::compare_31(
            LvalueRef::bind(a.as_pointer()),
            { (*b.borrow()).clone() },
        )
    }) == 0);
}
pub fn __cpp2rust_next_of_encoding_22(
    name: std_basic_string_view_char__std_char_traits_char__,
    pos: LvalueRef<usize>,
    after_digit: LvalueRef<bool>,
) -> i8 {
    let pos = pos.as_pointer();
    let after_digit = after_digit.as_pointer();
    let name: Value<std_basic_string_view_char__std_char_traits_char__> =
        Rc::new(RefCell::new(name));
    'loop_: while { pos.read() } < {
        {
            std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                name.as_pointer(),
            ))
        }
    } {
        let mut c: i8 = ({
            std_basic_string_view_char__std_char_traits_char__::operator_index(
                LvalueRef::bind(name.as_pointer()),
                pos.with_mut(|__v| __v.postfix_inc()),
            )
        })
        .const_cast()
        .read();
        if ((c as i32) >= (('A' as i8) as i32)) && ((c as i32) <= (('Z' as i8) as i32)) {
            c = (((c as i32) - (('A' as i8) as i32)) + (('a' as i8) as i32)) as i8;
        }
        let mut digit: bool =
            ((c as i32) >= (('0' as i8) as i32)) && ((c as i32) <= (('9' as i8) as i32));
        if (!(digit))
            && (!(((c as i32) >= (('a' as i8) as i32)) && ((c as i32) <= (('z' as i8) as i32))))
        {
            after_digit.write(false);
            continue 'loop_;
        }
        if ((c as i32) == (('0' as i8) as i32)) && (!(after_digit.read())) {
            continue 'loop_;
        }
        after_digit.write(digit);
        return c;
    }
    return 0_i8;
}
pub fn __cpp2rust_same_encoding_23(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let i: Value<usize> = Rc::new(RefCell::new(0_usize));
    let j: Value<usize> = Rc::new(RefCell::new(0_usize));
    let digit_a: Value<bool> = Rc::new(RefCell::new(false));
    let digit_b: Value<bool> = Rc::new(RefCell::new(false));
    'loop_: while true {
        let mut c: i8 = {
            __cpp2rust_next_of_encoding_22(
                (a).clone(),
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(digit_a.as_pointer()),
            )
        };
        if (c as i32)
            != (({
                __cpp2rust_next_of_encoding_22(
                    (b).clone(),
                    LvalueRef::bind(j.as_pointer()),
                    LvalueRef::bind(digit_b.as_pointer()),
                )
            }) as i32)
        {
            return false;
        }
        if (c as i32) == 0 {
            return true;
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_environment_encoding_24() -> std_basic_string_view_char__std_char_traits_char__ {
    let mut name: std_basic_string_view_char__std_char_traits_char__ =
        <std_basic_string_view_char__std_char_traits_char__>::default();
    {
        let mut locale: Ptr<CLocale> = libcc2rs::c_newlocale(
            1 << 0,
            Ptr::<i8>::from_string_literal(b""),
            Ptr::<CLocale>::null(),
        );
        if !(locale).is_null() {
            name = {
                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __v.as_pointer(),
                    { nl_langinfo_l_foreign((14_u32) as i32, (locale).clone()) },
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            libcc2rs::c_freelocale((locale).clone());
        }
    }
    return name;
}
thread_local!(
    pub static max_name_length_25: Value<usize> = Rc::new(RefCell::new(63_usize));
);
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
pub fn operator_eq_26(
    a_: LvalueRef<Const<std_text_encoding>>,
    b_: LvalueRef<Const<std_text_encoding>>,
) -> bool {
    let a_ = a_.const_cast();
    let b_ = b_.const_cast();
    if (({ std_text_encoding::mib(LvalueRef::bind((a_).clone())) }) == std_text_encoding_id_other)
        && (({ std_text_encoding::mib(LvalueRef::bind((b_).clone())) })
            == std_text_encoding_id_other)
    {
        std::hint::cold_path();
        return {
            std_text_encoding::_S_comp(
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_4(
                        __v.as_pointer(),
                        array_field_ptr!(a_, _M_name),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_4(
                        __v.as_pointer(),
                        array_field_ptr!(b_, _M_name),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        };
    } else {
        return { { std_text_encoding::mib(LvalueRef::bind((a_).clone())) } } == {
            { std_text_encoding::mib(LvalueRef::bind((b_).clone())) }
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn operator_eq_27(
    encoding_: LvalueRef<Const<std_text_encoding>>,
    mut i_: std_text_encoding_id,
) -> bool {
    let encoding_ = encoding_.const_cast();
    return { { std_text_encoding::mib(LvalueRef::bind((encoding_).clone())) } } == { i_ };
}
thread_local!(
    static _S_reps_28: Value<Box<[std_text_encoding__Rep]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            std_text_encoding__Rep {
                _M_id: 1,
                _M_name: Ptr::<i8>::from_string_literal(b""),
            },
            std_text_encoding__Rep {
                _M_id: 2,
                _M_name: Ptr::<i8>::from_string_literal(b""),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: Ptr::<i8>::from_string_literal(b"US-ASCII"),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-6"),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: Ptr::<i8>::from_string_literal(b"ANSI_X3.4-1968"),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: Ptr::<i8>::from_string_literal(b"ANSI_X3.4-1986"),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_646.irv:1991"),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-US"),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: Ptr::<i8>::from_string_literal(b"us"),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM367"),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: Ptr::<i8>::from_string_literal(b"cp367"),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: Ptr::<i8>::from_string_literal(b"csASCII"),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: Ptr::<i8>::from_string_literal(b"ASCII"),
            },
            std_text_encoding__Rep {
                _M_id: 4,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-1:1987"),
            },
            std_text_encoding__Rep {
                _M_id: 4,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-100"),
            },
            std_text_encoding__Rep {
                _M_id: 4,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-1"),
            },
            std_text_encoding__Rep {
                _M_id: 4,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-1"),
            },
            std_text_encoding__Rep {
                _M_id: 4,
                _M_name: Ptr::<i8>::from_string_literal(b"latin1"),
            },
            std_text_encoding__Rep {
                _M_id: 4,
                _M_name: Ptr::<i8>::from_string_literal(b"l1"),
            },
            std_text_encoding__Rep {
                _M_id: 4,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM819"),
            },
            std_text_encoding__Rep {
                _M_id: 4,
                _M_name: Ptr::<i8>::from_string_literal(b"CP819"),
            },
            std_text_encoding__Rep {
                _M_id: 4,
                _M_name: Ptr::<i8>::from_string_literal(b"csISOLatin1"),
            },
            std_text_encoding__Rep {
                _M_id: 5,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-2:1987"),
            },
            std_text_encoding__Rep {
                _M_id: 5,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-101"),
            },
            std_text_encoding__Rep {
                _M_id: 5,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-2"),
            },
            std_text_encoding__Rep {
                _M_id: 5,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-2"),
            },
            std_text_encoding__Rep {
                _M_id: 5,
                _M_name: Ptr::<i8>::from_string_literal(b"latin2"),
            },
            std_text_encoding__Rep {
                _M_id: 5,
                _M_name: Ptr::<i8>::from_string_literal(b"l2"),
            },
            std_text_encoding__Rep {
                _M_id: 5,
                _M_name: Ptr::<i8>::from_string_literal(b"csISOLatin2"),
            },
            std_text_encoding__Rep {
                _M_id: 6,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-3:1988"),
            },
            std_text_encoding__Rep {
                _M_id: 6,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-109"),
            },
            std_text_encoding__Rep {
                _M_id: 6,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-3"),
            },
            std_text_encoding__Rep {
                _M_id: 6,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-3"),
            },
            std_text_encoding__Rep {
                _M_id: 6,
                _M_name: Ptr::<i8>::from_string_literal(b"latin3"),
            },
            std_text_encoding__Rep {
                _M_id: 6,
                _M_name: Ptr::<i8>::from_string_literal(b"l3"),
            },
            std_text_encoding__Rep {
                _M_id: 6,
                _M_name: Ptr::<i8>::from_string_literal(b"csISOLatin3"),
            },
            std_text_encoding__Rep {
                _M_id: 7,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-4:1988"),
            },
            std_text_encoding__Rep {
                _M_id: 7,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-110"),
            },
            std_text_encoding__Rep {
                _M_id: 7,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-4"),
            },
            std_text_encoding__Rep {
                _M_id: 7,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-4"),
            },
            std_text_encoding__Rep {
                _M_id: 7,
                _M_name: Ptr::<i8>::from_string_literal(b"latin4"),
            },
            std_text_encoding__Rep {
                _M_id: 7,
                _M_name: Ptr::<i8>::from_string_literal(b"l4"),
            },
            std_text_encoding__Rep {
                _M_id: 7,
                _M_name: Ptr::<i8>::from_string_literal(b"csISOLatin4"),
            },
            std_text_encoding__Rep {
                _M_id: 8,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-5:1988"),
            },
            std_text_encoding__Rep {
                _M_id: 8,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-144"),
            },
            std_text_encoding__Rep {
                _M_id: 8,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-5"),
            },
            std_text_encoding__Rep {
                _M_id: 8,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-5"),
            },
            std_text_encoding__Rep {
                _M_id: 8,
                _M_name: Ptr::<i8>::from_string_literal(b"cyrillic"),
            },
            std_text_encoding__Rep {
                _M_id: 8,
                _M_name: Ptr::<i8>::from_string_literal(b"csISOLatinCyrillic"),
            },
            std_text_encoding__Rep {
                _M_id: 9,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-6:1987"),
            },
            std_text_encoding__Rep {
                _M_id: 9,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-127"),
            },
            std_text_encoding__Rep {
                _M_id: 9,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-6"),
            },
            std_text_encoding__Rep {
                _M_id: 9,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-6"),
            },
            std_text_encoding__Rep {
                _M_id: 9,
                _M_name: Ptr::<i8>::from_string_literal(b"ECMA-114"),
            },
            std_text_encoding__Rep {
                _M_id: 9,
                _M_name: Ptr::<i8>::from_string_literal(b"ASMO-708"),
            },
            std_text_encoding__Rep {
                _M_id: 9,
                _M_name: Ptr::<i8>::from_string_literal(b"arabic"),
            },
            std_text_encoding__Rep {
                _M_id: 9,
                _M_name: Ptr::<i8>::from_string_literal(b"csISOLatinArabic"),
            },
            std_text_encoding__Rep {
                _M_id: 10,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-7:1987"),
            },
            std_text_encoding__Rep {
                _M_id: 10,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-126"),
            },
            std_text_encoding__Rep {
                _M_id: 10,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-7"),
            },
            std_text_encoding__Rep {
                _M_id: 10,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-7"),
            },
            std_text_encoding__Rep {
                _M_id: 10,
                _M_name: Ptr::<i8>::from_string_literal(b"ELOT_928"),
            },
            std_text_encoding__Rep {
                _M_id: 10,
                _M_name: Ptr::<i8>::from_string_literal(b"ECMA-118"),
            },
            std_text_encoding__Rep {
                _M_id: 10,
                _M_name: Ptr::<i8>::from_string_literal(b"greek"),
            },
            std_text_encoding__Rep {
                _M_id: 10,
                _M_name: Ptr::<i8>::from_string_literal(b"greek8"),
            },
            std_text_encoding__Rep {
                _M_id: 10,
                _M_name: Ptr::<i8>::from_string_literal(b"csISOLatinGreek"),
            },
            std_text_encoding__Rep {
                _M_id: 11,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-8:1988"),
            },
            std_text_encoding__Rep {
                _M_id: 11,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-138"),
            },
            std_text_encoding__Rep {
                _M_id: 11,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-8"),
            },
            std_text_encoding__Rep {
                _M_id: 11,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-8"),
            },
            std_text_encoding__Rep {
                _M_id: 11,
                _M_name: Ptr::<i8>::from_string_literal(b"hebrew"),
            },
            std_text_encoding__Rep {
                _M_id: 11,
                _M_name: Ptr::<i8>::from_string_literal(b"csISOLatinHebrew"),
            },
            std_text_encoding__Rep {
                _M_id: 12,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-9:1989"),
            },
            std_text_encoding__Rep {
                _M_id: 12,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-148"),
            },
            std_text_encoding__Rep {
                _M_id: 12,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-9"),
            },
            std_text_encoding__Rep {
                _M_id: 12,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-9"),
            },
            std_text_encoding__Rep {
                _M_id: 12,
                _M_name: Ptr::<i8>::from_string_literal(b"latin5"),
            },
            std_text_encoding__Rep {
                _M_id: 12,
                _M_name: Ptr::<i8>::from_string_literal(b"l5"),
            },
            std_text_encoding__Rep {
                _M_id: 12,
                _M_name: Ptr::<i8>::from_string_literal(b"csISOLatin5"),
            },
            std_text_encoding__Rep {
                _M_id: 13,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-10"),
            },
            std_text_encoding__Rep {
                _M_id: 13,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-157"),
            },
            std_text_encoding__Rep {
                _M_id: 13,
                _M_name: Ptr::<i8>::from_string_literal(b"l6"),
            },
            std_text_encoding__Rep {
                _M_id: 13,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-10:1992"),
            },
            std_text_encoding__Rep {
                _M_id: 13,
                _M_name: Ptr::<i8>::from_string_literal(b"csISOLatin6"),
            },
            std_text_encoding__Rep {
                _M_id: 13,
                _M_name: Ptr::<i8>::from_string_literal(b"latin6"),
            },
            std_text_encoding__Rep {
                _M_id: 14,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_6937-2-add"),
            },
            std_text_encoding__Rep {
                _M_id: 14,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-142"),
            },
            std_text_encoding__Rep {
                _M_id: 14,
                _M_name: Ptr::<i8>::from_string_literal(b"csISOTextComm"),
            },
            std_text_encoding__Rep {
                _M_id: 15,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_X0201"),
            },
            std_text_encoding__Rep {
                _M_id: 15,
                _M_name: Ptr::<i8>::from_string_literal(b"X0201"),
            },
            std_text_encoding__Rep {
                _M_id: 15,
                _M_name: Ptr::<i8>::from_string_literal(b"csHalfWidthKatakana"),
            },
            std_text_encoding__Rep {
                _M_id: 16,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_Encoding"),
            },
            std_text_encoding__Rep {
                _M_id: 16,
                _M_name: Ptr::<i8>::from_string_literal(b"csJISEncoding"),
            },
            std_text_encoding__Rep {
                _M_id: 17,
                _M_name: Ptr::<i8>::from_string_literal(b"Shift_JIS"),
            },
            std_text_encoding__Rep {
                _M_id: 17,
                _M_name: Ptr::<i8>::from_string_literal(b"MS_Kanji"),
            },
            std_text_encoding__Rep {
                _M_id: 17,
                _M_name: Ptr::<i8>::from_string_literal(b"csShiftJIS"),
            },
            std_text_encoding__Rep {
                _M_id: 18,
                _M_name: Ptr::<i8>::from_string_literal(
                    b"Extended_UNIX_Code_Packed_Format_for_Japanese",
                ),
            },
            std_text_encoding__Rep {
                _M_id: 18,
                _M_name: Ptr::<i8>::from_string_literal(b"csEUCPkdFmtJapanese"),
            },
            std_text_encoding__Rep {
                _M_id: 18,
                _M_name: Ptr::<i8>::from_string_literal(b"EUC-JP"),
            },
            std_text_encoding__Rep {
                _M_id: 19,
                _M_name: Ptr::<i8>::from_string_literal(
                    b"Extended_UNIX_Code_Fixed_Width_for_Japanese",
                ),
            },
            std_text_encoding__Rep {
                _M_id: 19,
                _M_name: Ptr::<i8>::from_string_literal(b"csEUCFixWidJapanese"),
            },
            std_text_encoding__Rep {
                _M_id: 20,
                _M_name: Ptr::<i8>::from_string_literal(b"BS_4730"),
            },
            std_text_encoding__Rep {
                _M_id: 20,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-4"),
            },
            std_text_encoding__Rep {
                _M_id: 20,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-GB"),
            },
            std_text_encoding__Rep {
                _M_id: 20,
                _M_name: Ptr::<i8>::from_string_literal(b"gb"),
            },
            std_text_encoding__Rep {
                _M_id: 20,
                _M_name: Ptr::<i8>::from_string_literal(b"uk"),
            },
            std_text_encoding__Rep {
                _M_id: 20,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO4UnitedKingdom"),
            },
            std_text_encoding__Rep {
                _M_id: 21,
                _M_name: Ptr::<i8>::from_string_literal(b"SEN_850200_C"),
            },
            std_text_encoding__Rep {
                _M_id: 21,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-11"),
            },
            std_text_encoding__Rep {
                _M_id: 21,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-SE2"),
            },
            std_text_encoding__Rep {
                _M_id: 21,
                _M_name: Ptr::<i8>::from_string_literal(b"se2"),
            },
            std_text_encoding__Rep {
                _M_id: 21,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO11SwedishForNames"),
            },
            std_text_encoding__Rep {
                _M_id: 22,
                _M_name: Ptr::<i8>::from_string_literal(b"IT"),
            },
            std_text_encoding__Rep {
                _M_id: 22,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-15"),
            },
            std_text_encoding__Rep {
                _M_id: 22,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-IT"),
            },
            std_text_encoding__Rep {
                _M_id: 22,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO15Italian"),
            },
            std_text_encoding__Rep {
                _M_id: 23,
                _M_name: Ptr::<i8>::from_string_literal(b"ES"),
            },
            std_text_encoding__Rep {
                _M_id: 23,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-17"),
            },
            std_text_encoding__Rep {
                _M_id: 23,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-ES"),
            },
            std_text_encoding__Rep {
                _M_id: 23,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO17Spanish"),
            },
            std_text_encoding__Rep {
                _M_id: 24,
                _M_name: Ptr::<i8>::from_string_literal(b"DIN_66003"),
            },
            std_text_encoding__Rep {
                _M_id: 24,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-21"),
            },
            std_text_encoding__Rep {
                _M_id: 24,
                _M_name: Ptr::<i8>::from_string_literal(b"de"),
            },
            std_text_encoding__Rep {
                _M_id: 24,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-DE"),
            },
            std_text_encoding__Rep {
                _M_id: 24,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO21German"),
            },
            std_text_encoding__Rep {
                _M_id: 25,
                _M_name: Ptr::<i8>::from_string_literal(b"NS_4551-1"),
            },
            std_text_encoding__Rep {
                _M_id: 25,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-60"),
            },
            std_text_encoding__Rep {
                _M_id: 25,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-NO"),
            },
            std_text_encoding__Rep {
                _M_id: 25,
                _M_name: Ptr::<i8>::from_string_literal(b"no"),
            },
            std_text_encoding__Rep {
                _M_id: 25,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO60DanishNorwegian"),
            },
            std_text_encoding__Rep {
                _M_id: 25,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO60Norwegian1"),
            },
            std_text_encoding__Rep {
                _M_id: 26,
                _M_name: Ptr::<i8>::from_string_literal(b"NF_Z_62-010"),
            },
            std_text_encoding__Rep {
                _M_id: 26,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-69"),
            },
            std_text_encoding__Rep {
                _M_id: 26,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-FR"),
            },
            std_text_encoding__Rep {
                _M_id: 26,
                _M_name: Ptr::<i8>::from_string_literal(b"fr"),
            },
            std_text_encoding__Rep {
                _M_id: 26,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO69French"),
            },
            std_text_encoding__Rep {
                _M_id: 27,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-10646-UTF-1"),
            },
            std_text_encoding__Rep {
                _M_id: 27,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO10646UTF1"),
            },
            std_text_encoding__Rep {
                _M_id: 28,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_646.basic:1983"),
            },
            std_text_encoding__Rep {
                _M_id: 28,
                _M_name: Ptr::<i8>::from_string_literal(b"ref"),
            },
            std_text_encoding__Rep {
                _M_id: 28,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO646basic1983"),
            },
            std_text_encoding__Rep {
                _M_id: 29,
                _M_name: Ptr::<i8>::from_string_literal(b"INVARIANT"),
            },
            std_text_encoding__Rep {
                _M_id: 29,
                _M_name: Ptr::<i8>::from_string_literal(b"csINVARIANT"),
            },
            std_text_encoding__Rep {
                _M_id: 30,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_646.irv:1983"),
            },
            std_text_encoding__Rep {
                _M_id: 30,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-2"),
            },
            std_text_encoding__Rep {
                _M_id: 30,
                _M_name: Ptr::<i8>::from_string_literal(b"irv"),
            },
            std_text_encoding__Rep {
                _M_id: 30,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO2IntlRefVersion"),
            },
            std_text_encoding__Rep {
                _M_id: 31,
                _M_name: Ptr::<i8>::from_string_literal(b"NATS-SEFI"),
            },
            std_text_encoding__Rep {
                _M_id: 31,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-8-1"),
            },
            std_text_encoding__Rep {
                _M_id: 31,
                _M_name: Ptr::<i8>::from_string_literal(b"csNATSSEFI"),
            },
            std_text_encoding__Rep {
                _M_id: 32,
                _M_name: Ptr::<i8>::from_string_literal(b"NATS-SEFI-ADD"),
            },
            std_text_encoding__Rep {
                _M_id: 32,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-8-2"),
            },
            std_text_encoding__Rep {
                _M_id: 32,
                _M_name: Ptr::<i8>::from_string_literal(b"csNATSSEFIADD"),
            },
            std_text_encoding__Rep {
                _M_id: 35,
                _M_name: Ptr::<i8>::from_string_literal(b"SEN_850200_B"),
            },
            std_text_encoding__Rep {
                _M_id: 35,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-10"),
            },
            std_text_encoding__Rep {
                _M_id: 35,
                _M_name: Ptr::<i8>::from_string_literal(b"FI"),
            },
            std_text_encoding__Rep {
                _M_id: 35,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-FI"),
            },
            std_text_encoding__Rep {
                _M_id: 35,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-SE"),
            },
            std_text_encoding__Rep {
                _M_id: 35,
                _M_name: Ptr::<i8>::from_string_literal(b"se"),
            },
            std_text_encoding__Rep {
                _M_id: 35,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO10Swedish"),
            },
            std_text_encoding__Rep {
                _M_id: 36,
                _M_name: Ptr::<i8>::from_string_literal(b"KS_C_5601-1987"),
            },
            std_text_encoding__Rep {
                _M_id: 36,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-149"),
            },
            std_text_encoding__Rep {
                _M_id: 36,
                _M_name: Ptr::<i8>::from_string_literal(b"KS_C_5601-1989"),
            },
            std_text_encoding__Rep {
                _M_id: 36,
                _M_name: Ptr::<i8>::from_string_literal(b"KSC_5601"),
            },
            std_text_encoding__Rep {
                _M_id: 36,
                _M_name: Ptr::<i8>::from_string_literal(b"korean"),
            },
            std_text_encoding__Rep {
                _M_id: 36,
                _M_name: Ptr::<i8>::from_string_literal(b"csKSC56011987"),
            },
            std_text_encoding__Rep {
                _M_id: 37,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-2022-KR"),
            },
            std_text_encoding__Rep {
                _M_id: 37,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO2022KR"),
            },
            std_text_encoding__Rep {
                _M_id: 38,
                _M_name: Ptr::<i8>::from_string_literal(b"EUC-KR"),
            },
            std_text_encoding__Rep {
                _M_id: 38,
                _M_name: Ptr::<i8>::from_string_literal(b"csEUCKR"),
            },
            std_text_encoding__Rep {
                _M_id: 39,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-2022-JP"),
            },
            std_text_encoding__Rep {
                _M_id: 39,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO2022JP"),
            },
            std_text_encoding__Rep {
                _M_id: 40,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-2022-JP-2"),
            },
            std_text_encoding__Rep {
                _M_id: 40,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO2022JP2"),
            },
            std_text_encoding__Rep {
                _M_id: 41,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_C6220-1969-jp"),
            },
            std_text_encoding__Rep {
                _M_id: 41,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_C6220-1969"),
            },
            std_text_encoding__Rep {
                _M_id: 41,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-13"),
            },
            std_text_encoding__Rep {
                _M_id: 41,
                _M_name: Ptr::<i8>::from_string_literal(b"katakana"),
            },
            std_text_encoding__Rep {
                _M_id: 41,
                _M_name: Ptr::<i8>::from_string_literal(b"x0201-7"),
            },
            std_text_encoding__Rep {
                _M_id: 41,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO13JISC6220jp"),
            },
            std_text_encoding__Rep {
                _M_id: 42,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_C6220-1969-ro"),
            },
            std_text_encoding__Rep {
                _M_id: 42,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-14"),
            },
            std_text_encoding__Rep {
                _M_id: 42,
                _M_name: Ptr::<i8>::from_string_literal(b"jp"),
            },
            std_text_encoding__Rep {
                _M_id: 42,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-JP"),
            },
            std_text_encoding__Rep {
                _M_id: 42,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO14JISC6220ro"),
            },
            std_text_encoding__Rep {
                _M_id: 43,
                _M_name: Ptr::<i8>::from_string_literal(b"PT"),
            },
            std_text_encoding__Rep {
                _M_id: 43,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-16"),
            },
            std_text_encoding__Rep {
                _M_id: 43,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-PT"),
            },
            std_text_encoding__Rep {
                _M_id: 43,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO16Portuguese"),
            },
            std_text_encoding__Rep {
                _M_id: 44,
                _M_name: Ptr::<i8>::from_string_literal(b"greek7-old"),
            },
            std_text_encoding__Rep {
                _M_id: 44,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-18"),
            },
            std_text_encoding__Rep {
                _M_id: 44,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO18Greek7Old"),
            },
            std_text_encoding__Rep {
                _M_id: 45,
                _M_name: Ptr::<i8>::from_string_literal(b"latin-greek"),
            },
            std_text_encoding__Rep {
                _M_id: 45,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-19"),
            },
            std_text_encoding__Rep {
                _M_id: 45,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO19LatinGreek"),
            },
            std_text_encoding__Rep {
                _M_id: 46,
                _M_name: Ptr::<i8>::from_string_literal(b"NF_Z_62-010_(1973)"),
            },
            std_text_encoding__Rep {
                _M_id: 46,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-25"),
            },
            std_text_encoding__Rep {
                _M_id: 46,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-FR1"),
            },
            std_text_encoding__Rep {
                _M_id: 46,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO25French"),
            },
            std_text_encoding__Rep {
                _M_id: 47,
                _M_name: Ptr::<i8>::from_string_literal(b"Latin-greek-1"),
            },
            std_text_encoding__Rep {
                _M_id: 47,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-27"),
            },
            std_text_encoding__Rep {
                _M_id: 47,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO27LatinGreek1"),
            },
            std_text_encoding__Rep {
                _M_id: 48,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_5427"),
            },
            std_text_encoding__Rep {
                _M_id: 48,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-37"),
            },
            std_text_encoding__Rep {
                _M_id: 48,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO5427Cyrillic"),
            },
            std_text_encoding__Rep {
                _M_id: 49,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_C6226-1978"),
            },
            std_text_encoding__Rep {
                _M_id: 49,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-42"),
            },
            std_text_encoding__Rep {
                _M_id: 49,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO42JISC62261978"),
            },
            std_text_encoding__Rep {
                _M_id: 50,
                _M_name: Ptr::<i8>::from_string_literal(b"BS_viewdata"),
            },
            std_text_encoding__Rep {
                _M_id: 50,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-47"),
            },
            std_text_encoding__Rep {
                _M_id: 50,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO47BSViewdata"),
            },
            std_text_encoding__Rep {
                _M_id: 51,
                _M_name: Ptr::<i8>::from_string_literal(b"INIS"),
            },
            std_text_encoding__Rep {
                _M_id: 51,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-49"),
            },
            std_text_encoding__Rep {
                _M_id: 51,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO49INIS"),
            },
            std_text_encoding__Rep {
                _M_id: 52,
                _M_name: Ptr::<i8>::from_string_literal(b"INIS-8"),
            },
            std_text_encoding__Rep {
                _M_id: 52,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-50"),
            },
            std_text_encoding__Rep {
                _M_id: 52,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO50INIS8"),
            },
            std_text_encoding__Rep {
                _M_id: 53,
                _M_name: Ptr::<i8>::from_string_literal(b"INIS-cyrillic"),
            },
            std_text_encoding__Rep {
                _M_id: 53,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-51"),
            },
            std_text_encoding__Rep {
                _M_id: 53,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO51INISCyrillic"),
            },
            std_text_encoding__Rep {
                _M_id: 54,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_5427:1981"),
            },
            std_text_encoding__Rep {
                _M_id: 54,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-54"),
            },
            std_text_encoding__Rep {
                _M_id: 54,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO5427Cyrillic1981"),
            },
            std_text_encoding__Rep {
                _M_id: 54,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO54271981"),
            },
            std_text_encoding__Rep {
                _M_id: 55,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_5428:1980"),
            },
            std_text_encoding__Rep {
                _M_id: 55,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-55"),
            },
            std_text_encoding__Rep {
                _M_id: 55,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO5428Greek"),
            },
            std_text_encoding__Rep {
                _M_id: 56,
                _M_name: Ptr::<i8>::from_string_literal(b"GB_1988-80"),
            },
            std_text_encoding__Rep {
                _M_id: 56,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-57"),
            },
            std_text_encoding__Rep {
                _M_id: 56,
                _M_name: Ptr::<i8>::from_string_literal(b"cn"),
            },
            std_text_encoding__Rep {
                _M_id: 56,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-CN"),
            },
            std_text_encoding__Rep {
                _M_id: 56,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO57GB1988"),
            },
            std_text_encoding__Rep {
                _M_id: 57,
                _M_name: Ptr::<i8>::from_string_literal(b"GB_2312-80"),
            },
            std_text_encoding__Rep {
                _M_id: 57,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-58"),
            },
            std_text_encoding__Rep {
                _M_id: 57,
                _M_name: Ptr::<i8>::from_string_literal(b"chinese"),
            },
            std_text_encoding__Rep {
                _M_id: 57,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO58GB231280"),
            },
            std_text_encoding__Rep {
                _M_id: 58,
                _M_name: Ptr::<i8>::from_string_literal(b"NS_4551-2"),
            },
            std_text_encoding__Rep {
                _M_id: 58,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-NO2"),
            },
            std_text_encoding__Rep {
                _M_id: 58,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-61"),
            },
            std_text_encoding__Rep {
                _M_id: 58,
                _M_name: Ptr::<i8>::from_string_literal(b"no2"),
            },
            std_text_encoding__Rep {
                _M_id: 58,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO61Norwegian2"),
            },
            std_text_encoding__Rep {
                _M_id: 59,
                _M_name: Ptr::<i8>::from_string_literal(b"videotex-suppl"),
            },
            std_text_encoding__Rep {
                _M_id: 59,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-70"),
            },
            std_text_encoding__Rep {
                _M_id: 59,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO70VideotexSupp1"),
            },
            std_text_encoding__Rep {
                _M_id: 60,
                _M_name: Ptr::<i8>::from_string_literal(b"PT2"),
            },
            std_text_encoding__Rep {
                _M_id: 60,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-84"),
            },
            std_text_encoding__Rep {
                _M_id: 60,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-PT2"),
            },
            std_text_encoding__Rep {
                _M_id: 60,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO84Portuguese2"),
            },
            std_text_encoding__Rep {
                _M_id: 61,
                _M_name: Ptr::<i8>::from_string_literal(b"ES2"),
            },
            std_text_encoding__Rep {
                _M_id: 61,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-85"),
            },
            std_text_encoding__Rep {
                _M_id: 61,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-ES2"),
            },
            std_text_encoding__Rep {
                _M_id: 61,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO85Spanish2"),
            },
            std_text_encoding__Rep {
                _M_id: 62,
                _M_name: Ptr::<i8>::from_string_literal(b"MSZ_7795.3"),
            },
            std_text_encoding__Rep {
                _M_id: 62,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-86"),
            },
            std_text_encoding__Rep {
                _M_id: 62,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-HU"),
            },
            std_text_encoding__Rep {
                _M_id: 62,
                _M_name: Ptr::<i8>::from_string_literal(b"hu"),
            },
            std_text_encoding__Rep {
                _M_id: 62,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO86Hungarian"),
            },
            std_text_encoding__Rep {
                _M_id: 63,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_C6226-1983"),
            },
            std_text_encoding__Rep {
                _M_id: 63,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-87"),
            },
            std_text_encoding__Rep {
                _M_id: 63,
                _M_name: Ptr::<i8>::from_string_literal(b"x0208"),
            },
            std_text_encoding__Rep {
                _M_id: 63,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_X0208-1983"),
            },
            std_text_encoding__Rep {
                _M_id: 63,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO87JISX0208"),
            },
            std_text_encoding__Rep {
                _M_id: 64,
                _M_name: Ptr::<i8>::from_string_literal(b"greek7"),
            },
            std_text_encoding__Rep {
                _M_id: 64,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-88"),
            },
            std_text_encoding__Rep {
                _M_id: 64,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO88Greek7"),
            },
            std_text_encoding__Rep {
                _M_id: 65,
                _M_name: Ptr::<i8>::from_string_literal(b"ASMO_449"),
            },
            std_text_encoding__Rep {
                _M_id: 65,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_9036"),
            },
            std_text_encoding__Rep {
                _M_id: 65,
                _M_name: Ptr::<i8>::from_string_literal(b"arabic7"),
            },
            std_text_encoding__Rep {
                _M_id: 65,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-89"),
            },
            std_text_encoding__Rep {
                _M_id: 65,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO89ASMO449"),
            },
            std_text_encoding__Rep {
                _M_id: 66,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-90"),
            },
            std_text_encoding__Rep {
                _M_id: 66,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO90"),
            },
            std_text_encoding__Rep {
                _M_id: 67,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_C6229-1984-a"),
            },
            std_text_encoding__Rep {
                _M_id: 67,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-91"),
            },
            std_text_encoding__Rep {
                _M_id: 67,
                _M_name: Ptr::<i8>::from_string_literal(b"jp-ocr-a"),
            },
            std_text_encoding__Rep {
                _M_id: 67,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO91JISC62291984a"),
            },
            std_text_encoding__Rep {
                _M_id: 68,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_C6229-1984-b"),
            },
            std_text_encoding__Rep {
                _M_id: 68,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-92"),
            },
            std_text_encoding__Rep {
                _M_id: 68,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-JP-OCR-B"),
            },
            std_text_encoding__Rep {
                _M_id: 68,
                _M_name: Ptr::<i8>::from_string_literal(b"jp-ocr-b"),
            },
            std_text_encoding__Rep {
                _M_id: 68,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO92JISC62991984b"),
            },
            std_text_encoding__Rep {
                _M_id: 69,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_C6229-1984-b-add"),
            },
            std_text_encoding__Rep {
                _M_id: 69,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-93"),
            },
            std_text_encoding__Rep {
                _M_id: 69,
                _M_name: Ptr::<i8>::from_string_literal(b"jp-ocr-b-add"),
            },
            std_text_encoding__Rep {
                _M_id: 69,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO93JIS62291984badd"),
            },
            std_text_encoding__Rep {
                _M_id: 70,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_C6229-1984-hand"),
            },
            std_text_encoding__Rep {
                _M_id: 70,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-94"),
            },
            std_text_encoding__Rep {
                _M_id: 70,
                _M_name: Ptr::<i8>::from_string_literal(b"jp-ocr-hand"),
            },
            std_text_encoding__Rep {
                _M_id: 70,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO94JIS62291984hand"),
            },
            std_text_encoding__Rep {
                _M_id: 71,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_C6229-1984-hand-add"),
            },
            std_text_encoding__Rep {
                _M_id: 71,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-95"),
            },
            std_text_encoding__Rep {
                _M_id: 71,
                _M_name: Ptr::<i8>::from_string_literal(b"jp-ocr-hand-add"),
            },
            std_text_encoding__Rep {
                _M_id: 71,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO95JIS62291984handadd"),
            },
            std_text_encoding__Rep {
                _M_id: 72,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_C6229-1984-kana"),
            },
            std_text_encoding__Rep {
                _M_id: 72,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-96"),
            },
            std_text_encoding__Rep {
                _M_id: 72,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO96JISC62291984kana"),
            },
            std_text_encoding__Rep {
                _M_id: 73,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_2033-1983"),
            },
            std_text_encoding__Rep {
                _M_id: 73,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-98"),
            },
            std_text_encoding__Rep {
                _M_id: 73,
                _M_name: Ptr::<i8>::from_string_literal(b"e13b"),
            },
            std_text_encoding__Rep {
                _M_id: 73,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO2033"),
            },
            std_text_encoding__Rep {
                _M_id: 74,
                _M_name: Ptr::<i8>::from_string_literal(b"ANSI_X3.110-1983"),
            },
            std_text_encoding__Rep {
                _M_id: 74,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-99"),
            },
            std_text_encoding__Rep {
                _M_id: 74,
                _M_name: Ptr::<i8>::from_string_literal(b"CSA_T500-1983"),
            },
            std_text_encoding__Rep {
                _M_id: 74,
                _M_name: Ptr::<i8>::from_string_literal(b"NAPLPS"),
            },
            std_text_encoding__Rep {
                _M_id: 74,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO99NAPLPS"),
            },
            std_text_encoding__Rep {
                _M_id: 75,
                _M_name: Ptr::<i8>::from_string_literal(b"T.61-7bit"),
            },
            std_text_encoding__Rep {
                _M_id: 75,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-102"),
            },
            std_text_encoding__Rep {
                _M_id: 75,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO102T617bit"),
            },
            std_text_encoding__Rep {
                _M_id: 76,
                _M_name: Ptr::<i8>::from_string_literal(b"T.61-8bit"),
            },
            std_text_encoding__Rep {
                _M_id: 76,
                _M_name: Ptr::<i8>::from_string_literal(b"T.61"),
            },
            std_text_encoding__Rep {
                _M_id: 76,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-103"),
            },
            std_text_encoding__Rep {
                _M_id: 76,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO103T618bit"),
            },
            std_text_encoding__Rep {
                _M_id: 77,
                _M_name: Ptr::<i8>::from_string_literal(b"ECMA-cyrillic"),
            },
            std_text_encoding__Rep {
                _M_id: 77,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-111"),
            },
            std_text_encoding__Rep {
                _M_id: 77,
                _M_name: Ptr::<i8>::from_string_literal(b"KOI8-E"),
            },
            std_text_encoding__Rep {
                _M_id: 77,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO111ECMACyrillic"),
            },
            std_text_encoding__Rep {
                _M_id: 78,
                _M_name: Ptr::<i8>::from_string_literal(b"CSA_Z243.4-1985-1"),
            },
            std_text_encoding__Rep {
                _M_id: 78,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-121"),
            },
            std_text_encoding__Rep {
                _M_id: 78,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-CA"),
            },
            std_text_encoding__Rep {
                _M_id: 78,
                _M_name: Ptr::<i8>::from_string_literal(b"csa7-1"),
            },
            std_text_encoding__Rep {
                _M_id: 78,
                _M_name: Ptr::<i8>::from_string_literal(b"csa71"),
            },
            std_text_encoding__Rep {
                _M_id: 78,
                _M_name: Ptr::<i8>::from_string_literal(b"ca"),
            },
            std_text_encoding__Rep {
                _M_id: 78,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO121Canadian1"),
            },
            std_text_encoding__Rep {
                _M_id: 79,
                _M_name: Ptr::<i8>::from_string_literal(b"CSA_Z243.4-1985-2"),
            },
            std_text_encoding__Rep {
                _M_id: 79,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-122"),
            },
            std_text_encoding__Rep {
                _M_id: 79,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-CA2"),
            },
            std_text_encoding__Rep {
                _M_id: 79,
                _M_name: Ptr::<i8>::from_string_literal(b"csa7-2"),
            },
            std_text_encoding__Rep {
                _M_id: 79,
                _M_name: Ptr::<i8>::from_string_literal(b"csa72"),
            },
            std_text_encoding__Rep {
                _M_id: 79,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO122Canadian2"),
            },
            std_text_encoding__Rep {
                _M_id: 80,
                _M_name: Ptr::<i8>::from_string_literal(b"CSA_Z243.4-1985-gr"),
            },
            std_text_encoding__Rep {
                _M_id: 80,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-123"),
            },
            std_text_encoding__Rep {
                _M_id: 80,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO123CSAZ24341985gr"),
            },
            std_text_encoding__Rep {
                _M_id: 81,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-6-E"),
            },
            std_text_encoding__Rep {
                _M_id: 81,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO88596E"),
            },
            std_text_encoding__Rep {
                _M_id: 81,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-6-E"),
            },
            std_text_encoding__Rep {
                _M_id: 82,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-6-I"),
            },
            std_text_encoding__Rep {
                _M_id: 82,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO88596I"),
            },
            std_text_encoding__Rep {
                _M_id: 82,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-6-I"),
            },
            std_text_encoding__Rep {
                _M_id: 83,
                _M_name: Ptr::<i8>::from_string_literal(b"T.101-G2"),
            },
            std_text_encoding__Rep {
                _M_id: 83,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-128"),
            },
            std_text_encoding__Rep {
                _M_id: 83,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO128T101G2"),
            },
            std_text_encoding__Rep {
                _M_id: 84,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-8-E"),
            },
            std_text_encoding__Rep {
                _M_id: 84,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO88598E"),
            },
            std_text_encoding__Rep {
                _M_id: 84,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-8-E"),
            },
            std_text_encoding__Rep {
                _M_id: 85,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-8-I"),
            },
            std_text_encoding__Rep {
                _M_id: 85,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO88598I"),
            },
            std_text_encoding__Rep {
                _M_id: 85,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-8-I"),
            },
            std_text_encoding__Rep {
                _M_id: 86,
                _M_name: Ptr::<i8>::from_string_literal(b"CSN_369103"),
            },
            std_text_encoding__Rep {
                _M_id: 86,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-139"),
            },
            std_text_encoding__Rep {
                _M_id: 86,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO139CSN369103"),
            },
            std_text_encoding__Rep {
                _M_id: 87,
                _M_name: Ptr::<i8>::from_string_literal(b"JUS_I.B1.002"),
            },
            std_text_encoding__Rep {
                _M_id: 87,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-141"),
            },
            std_text_encoding__Rep {
                _M_id: 87,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-YU"),
            },
            std_text_encoding__Rep {
                _M_id: 87,
                _M_name: Ptr::<i8>::from_string_literal(b"js"),
            },
            std_text_encoding__Rep {
                _M_id: 87,
                _M_name: Ptr::<i8>::from_string_literal(b"yu"),
            },
            std_text_encoding__Rep {
                _M_id: 87,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO141JUSIB1002"),
            },
            std_text_encoding__Rep {
                _M_id: 88,
                _M_name: Ptr::<i8>::from_string_literal(b"IEC_P27-1"),
            },
            std_text_encoding__Rep {
                _M_id: 88,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-143"),
            },
            std_text_encoding__Rep {
                _M_id: 88,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO143IECP271"),
            },
            std_text_encoding__Rep {
                _M_id: 89,
                _M_name: Ptr::<i8>::from_string_literal(b"JUS_I.B1.003-serb"),
            },
            std_text_encoding__Rep {
                _M_id: 89,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-146"),
            },
            std_text_encoding__Rep {
                _M_id: 89,
                _M_name: Ptr::<i8>::from_string_literal(b"serbian"),
            },
            std_text_encoding__Rep {
                _M_id: 89,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO146Serbian"),
            },
            std_text_encoding__Rep {
                _M_id: 90,
                _M_name: Ptr::<i8>::from_string_literal(b"JUS_I.B1.003-mac"),
            },
            std_text_encoding__Rep {
                _M_id: 90,
                _M_name: Ptr::<i8>::from_string_literal(b"macedonian"),
            },
            std_text_encoding__Rep {
                _M_id: 90,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-147"),
            },
            std_text_encoding__Rep {
                _M_id: 90,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO147Macedonian"),
            },
            std_text_encoding__Rep {
                _M_id: 91,
                _M_name: Ptr::<i8>::from_string_literal(b"greek-ccitt"),
            },
            std_text_encoding__Rep {
                _M_id: 91,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-150"),
            },
            std_text_encoding__Rep {
                _M_id: 91,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO150"),
            },
            std_text_encoding__Rep {
                _M_id: 91,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO150GreekCCITT"),
            },
            std_text_encoding__Rep {
                _M_id: 92,
                _M_name: Ptr::<i8>::from_string_literal(b"NC_NC00-10:81"),
            },
            std_text_encoding__Rep {
                _M_id: 92,
                _M_name: Ptr::<i8>::from_string_literal(b"cuba"),
            },
            std_text_encoding__Rep {
                _M_id: 92,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-151"),
            },
            std_text_encoding__Rep {
                _M_id: 92,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-CU"),
            },
            std_text_encoding__Rep {
                _M_id: 92,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO151Cuba"),
            },
            std_text_encoding__Rep {
                _M_id: 93,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_6937-2-25"),
            },
            std_text_encoding__Rep {
                _M_id: 93,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-152"),
            },
            std_text_encoding__Rep {
                _M_id: 93,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO6937Add"),
            },
            std_text_encoding__Rep {
                _M_id: 94,
                _M_name: Ptr::<i8>::from_string_literal(b"GOST_19768-74"),
            },
            std_text_encoding__Rep {
                _M_id: 94,
                _M_name: Ptr::<i8>::from_string_literal(b"ST_SEV_358-88"),
            },
            std_text_encoding__Rep {
                _M_id: 94,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-153"),
            },
            std_text_encoding__Rep {
                _M_id: 94,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO153GOST1976874"),
            },
            std_text_encoding__Rep {
                _M_id: 95,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-supp"),
            },
            std_text_encoding__Rep {
                _M_id: 95,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-154"),
            },
            std_text_encoding__Rep {
                _M_id: 95,
                _M_name: Ptr::<i8>::from_string_literal(b"latin1-2-5"),
            },
            std_text_encoding__Rep {
                _M_id: 95,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO8859Supp"),
            },
            std_text_encoding__Rep {
                _M_id: 96,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_10367-box"),
            },
            std_text_encoding__Rep {
                _M_id: 96,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-155"),
            },
            std_text_encoding__Rep {
                _M_id: 96,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO10367Box"),
            },
            std_text_encoding__Rep {
                _M_id: 97,
                _M_name: Ptr::<i8>::from_string_literal(b"latin-lap"),
            },
            std_text_encoding__Rep {
                _M_id: 97,
                _M_name: Ptr::<i8>::from_string_literal(b"lap"),
            },
            std_text_encoding__Rep {
                _M_id: 97,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-158"),
            },
            std_text_encoding__Rep {
                _M_id: 97,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO158Lap"),
            },
            std_text_encoding__Rep {
                _M_id: 98,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_X0212-1990"),
            },
            std_text_encoding__Rep {
                _M_id: 98,
                _M_name: Ptr::<i8>::from_string_literal(b"x0212"),
            },
            std_text_encoding__Rep {
                _M_id: 98,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-159"),
            },
            std_text_encoding__Rep {
                _M_id: 98,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO159JISX02121990"),
            },
            std_text_encoding__Rep {
                _M_id: 99,
                _M_name: Ptr::<i8>::from_string_literal(b"DS_2089"),
            },
            std_text_encoding__Rep {
                _M_id: 99,
                _M_name: Ptr::<i8>::from_string_literal(b"DS2089"),
            },
            std_text_encoding__Rep {
                _M_id: 99,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-DK"),
            },
            std_text_encoding__Rep {
                _M_id: 99,
                _M_name: Ptr::<i8>::from_string_literal(b"dk"),
            },
            std_text_encoding__Rep {
                _M_id: 99,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO646Danish"),
            },
            std_text_encoding__Rep {
                _M_id: 100,
                _M_name: Ptr::<i8>::from_string_literal(b"us-dk"),
            },
            std_text_encoding__Rep {
                _M_id: 100,
                _M_name: Ptr::<i8>::from_string_literal(b"csUSDK"),
            },
            std_text_encoding__Rep {
                _M_id: 101,
                _M_name: Ptr::<i8>::from_string_literal(b"dk-us"),
            },
            std_text_encoding__Rep {
                _M_id: 101,
                _M_name: Ptr::<i8>::from_string_literal(b"csDKUS"),
            },
            std_text_encoding__Rep {
                _M_id: 102,
                _M_name: Ptr::<i8>::from_string_literal(b"KSC5636"),
            },
            std_text_encoding__Rep {
                _M_id: 102,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-KR"),
            },
            std_text_encoding__Rep {
                _M_id: 102,
                _M_name: Ptr::<i8>::from_string_literal(b"csKSC5636"),
            },
            std_text_encoding__Rep {
                _M_id: 103,
                _M_name: Ptr::<i8>::from_string_literal(b"UNICODE-1-1-UTF-7"),
            },
            std_text_encoding__Rep {
                _M_id: 103,
                _M_name: Ptr::<i8>::from_string_literal(b"csUnicode11UTF7"),
            },
            std_text_encoding__Rep {
                _M_id: 104,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-2022-CN"),
            },
            std_text_encoding__Rep {
                _M_id: 104,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO2022CN"),
            },
            std_text_encoding__Rep {
                _M_id: 105,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-2022-CN-EXT"),
            },
            std_text_encoding__Rep {
                _M_id: 105,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO2022CNEXT"),
            },
            std_text_encoding__Rep {
                _M_id: 106,
                _M_name: Ptr::<i8>::from_string_literal(b"UTF-8"),
            },
            std_text_encoding__Rep {
                _M_id: 106,
                _M_name: Ptr::<i8>::from_string_literal(b"csUTF8"),
            },
            std_text_encoding__Rep {
                _M_id: 109,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-13"),
            },
            std_text_encoding__Rep {
                _M_id: 109,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO885913"),
            },
            std_text_encoding__Rep {
                _M_id: 110,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-14"),
            },
            std_text_encoding__Rep {
                _M_id: 110,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-199"),
            },
            std_text_encoding__Rep {
                _M_id: 110,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-14:1998"),
            },
            std_text_encoding__Rep {
                _M_id: 110,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-14"),
            },
            std_text_encoding__Rep {
                _M_id: 110,
                _M_name: Ptr::<i8>::from_string_literal(b"latin8"),
            },
            std_text_encoding__Rep {
                _M_id: 110,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-celtic"),
            },
            std_text_encoding__Rep {
                _M_id: 110,
                _M_name: Ptr::<i8>::from_string_literal(b"l8"),
            },
            std_text_encoding__Rep {
                _M_id: 110,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO885914"),
            },
            std_text_encoding__Rep {
                _M_id: 111,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-15"),
            },
            std_text_encoding__Rep {
                _M_id: 111,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-15"),
            },
            std_text_encoding__Rep {
                _M_id: 111,
                _M_name: Ptr::<i8>::from_string_literal(b"Latin-9"),
            },
            std_text_encoding__Rep {
                _M_id: 111,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO885915"),
            },
            std_text_encoding__Rep {
                _M_id: 112,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-16"),
            },
            std_text_encoding__Rep {
                _M_id: 112,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-226"),
            },
            std_text_encoding__Rep {
                _M_id: 112,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-16:2001"),
            },
            std_text_encoding__Rep {
                _M_id: 112,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-16"),
            },
            std_text_encoding__Rep {
                _M_id: 112,
                _M_name: Ptr::<i8>::from_string_literal(b"latin10"),
            },
            std_text_encoding__Rep {
                _M_id: 112,
                _M_name: Ptr::<i8>::from_string_literal(b"l10"),
            },
            std_text_encoding__Rep {
                _M_id: 112,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO885916"),
            },
            std_text_encoding__Rep {
                _M_id: 113,
                _M_name: Ptr::<i8>::from_string_literal(b"GBK"),
            },
            std_text_encoding__Rep {
                _M_id: 113,
                _M_name: Ptr::<i8>::from_string_literal(b"CP936"),
            },
            std_text_encoding__Rep {
                _M_id: 113,
                _M_name: Ptr::<i8>::from_string_literal(b"MS936"),
            },
            std_text_encoding__Rep {
                _M_id: 113,
                _M_name: Ptr::<i8>::from_string_literal(b"windows-936"),
            },
            std_text_encoding__Rep {
                _M_id: 113,
                _M_name: Ptr::<i8>::from_string_literal(b"csGBK"),
            },
            std_text_encoding__Rep {
                _M_id: 114,
                _M_name: Ptr::<i8>::from_string_literal(b"GB18030"),
            },
            std_text_encoding__Rep {
                _M_id: 114,
                _M_name: Ptr::<i8>::from_string_literal(b"csGB18030"),
            },
            std_text_encoding__Rep {
                _M_id: 115,
                _M_name: Ptr::<i8>::from_string_literal(b"OSD_EBCDIC_DF04_15"),
            },
            std_text_encoding__Rep {
                _M_id: 115,
                _M_name: Ptr::<i8>::from_string_literal(b"csOSDEBCDICDF0415"),
            },
            std_text_encoding__Rep {
                _M_id: 116,
                _M_name: Ptr::<i8>::from_string_literal(b"OSD_EBCDIC_DF03_IRV"),
            },
            std_text_encoding__Rep {
                _M_id: 116,
                _M_name: Ptr::<i8>::from_string_literal(b"csOSDEBCDICDF03IRV"),
            },
            std_text_encoding__Rep {
                _M_id: 117,
                _M_name: Ptr::<i8>::from_string_literal(b"OSD_EBCDIC_DF04_1"),
            },
            std_text_encoding__Rep {
                _M_id: 117,
                _M_name: Ptr::<i8>::from_string_literal(b"csOSDEBCDICDF041"),
            },
            std_text_encoding__Rep {
                _M_id: 118,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-11548-1"),
            },
            std_text_encoding__Rep {
                _M_id: 118,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_11548-1"),
            },
            std_text_encoding__Rep {
                _M_id: 118,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_TR_11548-1"),
            },
            std_text_encoding__Rep {
                _M_id: 118,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO115481"),
            },
            std_text_encoding__Rep {
                _M_id: 119,
                _M_name: Ptr::<i8>::from_string_literal(b"KZ-1048"),
            },
            std_text_encoding__Rep {
                _M_id: 119,
                _M_name: Ptr::<i8>::from_string_literal(b"STRK1048-2002"),
            },
            std_text_encoding__Rep {
                _M_id: 119,
                _M_name: Ptr::<i8>::from_string_literal(b"RK1048"),
            },
            std_text_encoding__Rep {
                _M_id: 119,
                _M_name: Ptr::<i8>::from_string_literal(b"csKZ1048"),
            },
            std_text_encoding__Rep {
                _M_id: 1000,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-10646-UCS-2"),
            },
            std_text_encoding__Rep {
                _M_id: 1000,
                _M_name: Ptr::<i8>::from_string_literal(b"csUnicode"),
            },
            std_text_encoding__Rep {
                _M_id: 1001,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-10646-UCS-4"),
            },
            std_text_encoding__Rep {
                _M_id: 1001,
                _M_name: Ptr::<i8>::from_string_literal(b"csUCS4"),
            },
            std_text_encoding__Rep {
                _M_id: 1002,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-10646-UCS-Basic"),
            },
            std_text_encoding__Rep {
                _M_id: 1002,
                _M_name: Ptr::<i8>::from_string_literal(b"csUnicodeASCII"),
            },
            std_text_encoding__Rep {
                _M_id: 1003,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-10646-Unicode-Latin1"),
            },
            std_text_encoding__Rep {
                _M_id: 1003,
                _M_name: Ptr::<i8>::from_string_literal(b"csUnicodeLatin1"),
            },
            std_text_encoding__Rep {
                _M_id: 1003,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-10646"),
            },
            std_text_encoding__Rep {
                _M_id: 1004,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-10646-J-1"),
            },
            std_text_encoding__Rep {
                _M_id: 1004,
                _M_name: Ptr::<i8>::from_string_literal(b"csUnicodeJapanese"),
            },
            std_text_encoding__Rep {
                _M_id: 1005,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-Unicode-IBM-1261"),
            },
            std_text_encoding__Rep {
                _M_id: 1005,
                _M_name: Ptr::<i8>::from_string_literal(b"csUnicodeIBM1261"),
            },
            std_text_encoding__Rep {
                _M_id: 1006,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-Unicode-IBM-1268"),
            },
            std_text_encoding__Rep {
                _M_id: 1006,
                _M_name: Ptr::<i8>::from_string_literal(b"csUnicodeIBM1268"),
            },
            std_text_encoding__Rep {
                _M_id: 1007,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-Unicode-IBM-1276"),
            },
            std_text_encoding__Rep {
                _M_id: 1007,
                _M_name: Ptr::<i8>::from_string_literal(b"csUnicodeIBM1276"),
            },
            std_text_encoding__Rep {
                _M_id: 1008,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-Unicode-IBM-1264"),
            },
            std_text_encoding__Rep {
                _M_id: 1008,
                _M_name: Ptr::<i8>::from_string_literal(b"csUnicodeIBM1264"),
            },
            std_text_encoding__Rep {
                _M_id: 1009,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-Unicode-IBM-1265"),
            },
            std_text_encoding__Rep {
                _M_id: 1009,
                _M_name: Ptr::<i8>::from_string_literal(b"csUnicodeIBM1265"),
            },
            std_text_encoding__Rep {
                _M_id: 1010,
                _M_name: Ptr::<i8>::from_string_literal(b"UNICODE-1-1"),
            },
            std_text_encoding__Rep {
                _M_id: 1010,
                _M_name: Ptr::<i8>::from_string_literal(b"csUnicode11"),
            },
            std_text_encoding__Rep {
                _M_id: 1011,
                _M_name: Ptr::<i8>::from_string_literal(b"SCSU"),
            },
            std_text_encoding__Rep {
                _M_id: 1011,
                _M_name: Ptr::<i8>::from_string_literal(b"csSCSU"),
            },
            std_text_encoding__Rep {
                _M_id: 1012,
                _M_name: Ptr::<i8>::from_string_literal(b"UTF-7"),
            },
            std_text_encoding__Rep {
                _M_id: 1012,
                _M_name: Ptr::<i8>::from_string_literal(b"csUTF7"),
            },
            std_text_encoding__Rep {
                _M_id: 1013,
                _M_name: Ptr::<i8>::from_string_literal(b"UTF-16BE"),
            },
            std_text_encoding__Rep {
                _M_id: 1013,
                _M_name: Ptr::<i8>::from_string_literal(b"csUTF16BE"),
            },
            std_text_encoding__Rep {
                _M_id: 1014,
                _M_name: Ptr::<i8>::from_string_literal(b"UTF-16LE"),
            },
            std_text_encoding__Rep {
                _M_id: 1014,
                _M_name: Ptr::<i8>::from_string_literal(b"csUTF16LE"),
            },
            std_text_encoding__Rep {
                _M_id: 1015,
                _M_name: Ptr::<i8>::from_string_literal(b"UTF-16"),
            },
            std_text_encoding__Rep {
                _M_id: 1015,
                _M_name: Ptr::<i8>::from_string_literal(b"csUTF16"),
            },
            std_text_encoding__Rep {
                _M_id: 1016,
                _M_name: Ptr::<i8>::from_string_literal(b"CESU-8"),
            },
            std_text_encoding__Rep {
                _M_id: 1016,
                _M_name: Ptr::<i8>::from_string_literal(b"csCESU8"),
            },
            std_text_encoding__Rep {
                _M_id: 1016,
                _M_name: Ptr::<i8>::from_string_literal(b"csCESU-8"),
            },
            std_text_encoding__Rep {
                _M_id: 1017,
                _M_name: Ptr::<i8>::from_string_literal(b"UTF-32"),
            },
            std_text_encoding__Rep {
                _M_id: 1017,
                _M_name: Ptr::<i8>::from_string_literal(b"csUTF32"),
            },
            std_text_encoding__Rep {
                _M_id: 1018,
                _M_name: Ptr::<i8>::from_string_literal(b"UTF-32BE"),
            },
            std_text_encoding__Rep {
                _M_id: 1018,
                _M_name: Ptr::<i8>::from_string_literal(b"csUTF32BE"),
            },
            std_text_encoding__Rep {
                _M_id: 1019,
                _M_name: Ptr::<i8>::from_string_literal(b"UTF-32LE"),
            },
            std_text_encoding__Rep {
                _M_id: 1019,
                _M_name: Ptr::<i8>::from_string_literal(b"csUTF32LE"),
            },
            std_text_encoding__Rep {
                _M_id: 1020,
                _M_name: Ptr::<i8>::from_string_literal(b"BOCU-1"),
            },
            std_text_encoding__Rep {
                _M_id: 1020,
                _M_name: Ptr::<i8>::from_string_literal(b"csBOCU1"),
            },
            std_text_encoding__Rep {
                _M_id: 1020,
                _M_name: Ptr::<i8>::from_string_literal(b"csBOCU-1"),
            },
            std_text_encoding__Rep {
                _M_id: 1021,
                _M_name: Ptr::<i8>::from_string_literal(b"UTF-7-IMAP"),
            },
            std_text_encoding__Rep {
                _M_id: 1021,
                _M_name: Ptr::<i8>::from_string_literal(b"csUTF7IMAP"),
            },
            std_text_encoding__Rep {
                _M_id: 2000,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-1-Windows-3.0-Latin-1"),
            },
            std_text_encoding__Rep {
                _M_id: 2000,
                _M_name: Ptr::<i8>::from_string_literal(b"csWindows30Latin1"),
            },
            std_text_encoding__Rep {
                _M_id: 2001,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-1-Windows-3.1-Latin-1"),
            },
            std_text_encoding__Rep {
                _M_id: 2001,
                _M_name: Ptr::<i8>::from_string_literal(b"csWindows31Latin1"),
            },
            std_text_encoding__Rep {
                _M_id: 2002,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-2-Windows-Latin-2"),
            },
            std_text_encoding__Rep {
                _M_id: 2002,
                _M_name: Ptr::<i8>::from_string_literal(b"csWindows31Latin2"),
            },
            std_text_encoding__Rep {
                _M_id: 2003,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-9-Windows-Latin-5"),
            },
            std_text_encoding__Rep {
                _M_id: 2003,
                _M_name: Ptr::<i8>::from_string_literal(b"csWindows31Latin5"),
            },
            std_text_encoding__Rep {
                _M_id: 2004,
                _M_name: Ptr::<i8>::from_string_literal(b"hp-roman8"),
            },
            std_text_encoding__Rep {
                _M_id: 2004,
                _M_name: Ptr::<i8>::from_string_literal(b"roman8"),
            },
            std_text_encoding__Rep {
                _M_id: 2004,
                _M_name: Ptr::<i8>::from_string_literal(b"r8"),
            },
            std_text_encoding__Rep {
                _M_id: 2004,
                _M_name: Ptr::<i8>::from_string_literal(b"csHPRoman8"),
            },
            std_text_encoding__Rep {
                _M_id: 2005,
                _M_name: Ptr::<i8>::from_string_literal(b"Adobe-Standard-Encoding"),
            },
            std_text_encoding__Rep {
                _M_id: 2005,
                _M_name: Ptr::<i8>::from_string_literal(b"csAdobeStandardEncoding"),
            },
            std_text_encoding__Rep {
                _M_id: 2006,
                _M_name: Ptr::<i8>::from_string_literal(b"Ventura-US"),
            },
            std_text_encoding__Rep {
                _M_id: 2006,
                _M_name: Ptr::<i8>::from_string_literal(b"csVenturaUS"),
            },
            std_text_encoding__Rep {
                _M_id: 2007,
                _M_name: Ptr::<i8>::from_string_literal(b"Ventura-International"),
            },
            std_text_encoding__Rep {
                _M_id: 2007,
                _M_name: Ptr::<i8>::from_string_literal(b"csVenturaInternational"),
            },
            std_text_encoding__Rep {
                _M_id: 2008,
                _M_name: Ptr::<i8>::from_string_literal(b"DEC-MCS"),
            },
            std_text_encoding__Rep {
                _M_id: 2008,
                _M_name: Ptr::<i8>::from_string_literal(b"dec"),
            },
            std_text_encoding__Rep {
                _M_id: 2008,
                _M_name: Ptr::<i8>::from_string_literal(b"csDECMCS"),
            },
            std_text_encoding__Rep {
                _M_id: 2009,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM850"),
            },
            std_text_encoding__Rep {
                _M_id: 2009,
                _M_name: Ptr::<i8>::from_string_literal(b"cp850"),
            },
            std_text_encoding__Rep {
                _M_id: 2009,
                _M_name: Ptr::<i8>::from_string_literal(b"850"),
            },
            std_text_encoding__Rep {
                _M_id: 2009,
                _M_name: Ptr::<i8>::from_string_literal(b"csPC850Multilingual"),
            },
            std_text_encoding__Rep {
                _M_id: 2010,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM852"),
            },
            std_text_encoding__Rep {
                _M_id: 2010,
                _M_name: Ptr::<i8>::from_string_literal(b"cp852"),
            },
            std_text_encoding__Rep {
                _M_id: 2010,
                _M_name: Ptr::<i8>::from_string_literal(b"852"),
            },
            std_text_encoding__Rep {
                _M_id: 2010,
                _M_name: Ptr::<i8>::from_string_literal(b"csPCp852"),
            },
            std_text_encoding__Rep {
                _M_id: 2011,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM437"),
            },
            std_text_encoding__Rep {
                _M_id: 2011,
                _M_name: Ptr::<i8>::from_string_literal(b"cp437"),
            },
            std_text_encoding__Rep {
                _M_id: 2011,
                _M_name: Ptr::<i8>::from_string_literal(b"437"),
            },
            std_text_encoding__Rep {
                _M_id: 2011,
                _M_name: Ptr::<i8>::from_string_literal(b"csPC8CodePage437"),
            },
            std_text_encoding__Rep {
                _M_id: 2012,
                _M_name: Ptr::<i8>::from_string_literal(b"PC8-Danish-Norwegian"),
            },
            std_text_encoding__Rep {
                _M_id: 2012,
                _M_name: Ptr::<i8>::from_string_literal(b"csPC8DanishNorwegian"),
            },
            std_text_encoding__Rep {
                _M_id: 2013,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM862"),
            },
            std_text_encoding__Rep {
                _M_id: 2013,
                _M_name: Ptr::<i8>::from_string_literal(b"cp862"),
            },
            std_text_encoding__Rep {
                _M_id: 2013,
                _M_name: Ptr::<i8>::from_string_literal(b"862"),
            },
            std_text_encoding__Rep {
                _M_id: 2013,
                _M_name: Ptr::<i8>::from_string_literal(b"csPC862LatinHebrew"),
            },
            std_text_encoding__Rep {
                _M_id: 2014,
                _M_name: Ptr::<i8>::from_string_literal(b"PC8-Turkish"),
            },
            std_text_encoding__Rep {
                _M_id: 2014,
                _M_name: Ptr::<i8>::from_string_literal(b"csPC8Turkish"),
            },
            std_text_encoding__Rep {
                _M_id: 2015,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM-Symbols"),
            },
            std_text_encoding__Rep {
                _M_id: 2015,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBMSymbols"),
            },
            std_text_encoding__Rep {
                _M_id: 2016,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM-Thai"),
            },
            std_text_encoding__Rep {
                _M_id: 2016,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBMThai"),
            },
            std_text_encoding__Rep {
                _M_id: 2017,
                _M_name: Ptr::<i8>::from_string_literal(b"HP-Legal"),
            },
            std_text_encoding__Rep {
                _M_id: 2017,
                _M_name: Ptr::<i8>::from_string_literal(b"csHPLegal"),
            },
            std_text_encoding__Rep {
                _M_id: 2018,
                _M_name: Ptr::<i8>::from_string_literal(b"HP-Pi-font"),
            },
            std_text_encoding__Rep {
                _M_id: 2018,
                _M_name: Ptr::<i8>::from_string_literal(b"csHPPiFont"),
            },
            std_text_encoding__Rep {
                _M_id: 2019,
                _M_name: Ptr::<i8>::from_string_literal(b"HP-Math8"),
            },
            std_text_encoding__Rep {
                _M_id: 2019,
                _M_name: Ptr::<i8>::from_string_literal(b"csHPMath8"),
            },
            std_text_encoding__Rep {
                _M_id: 2020,
                _M_name: Ptr::<i8>::from_string_literal(b"Adobe-Symbol-Encoding"),
            },
            std_text_encoding__Rep {
                _M_id: 2020,
                _M_name: Ptr::<i8>::from_string_literal(b"csHPPSMath"),
            },
            std_text_encoding__Rep {
                _M_id: 2021,
                _M_name: Ptr::<i8>::from_string_literal(b"HP-DeskTop"),
            },
            std_text_encoding__Rep {
                _M_id: 2021,
                _M_name: Ptr::<i8>::from_string_literal(b"csHPDesktop"),
            },
            std_text_encoding__Rep {
                _M_id: 2022,
                _M_name: Ptr::<i8>::from_string_literal(b"Ventura-Math"),
            },
            std_text_encoding__Rep {
                _M_id: 2022,
                _M_name: Ptr::<i8>::from_string_literal(b"csVenturaMath"),
            },
            std_text_encoding__Rep {
                _M_id: 2023,
                _M_name: Ptr::<i8>::from_string_literal(b"Microsoft-Publishing"),
            },
            std_text_encoding__Rep {
                _M_id: 2023,
                _M_name: Ptr::<i8>::from_string_literal(b"csMicrosoftPublishing"),
            },
            std_text_encoding__Rep {
                _M_id: 2024,
                _M_name: Ptr::<i8>::from_string_literal(b"Windows-31J"),
            },
            std_text_encoding__Rep {
                _M_id: 2024,
                _M_name: Ptr::<i8>::from_string_literal(b"csWindows31J"),
            },
            std_text_encoding__Rep {
                _M_id: 2025,
                _M_name: Ptr::<i8>::from_string_literal(b"GB2312"),
            },
            std_text_encoding__Rep {
                _M_id: 2025,
                _M_name: Ptr::<i8>::from_string_literal(b"csGB2312"),
            },
            std_text_encoding__Rep {
                _M_id: 2026,
                _M_name: Ptr::<i8>::from_string_literal(b"Big5"),
            },
            std_text_encoding__Rep {
                _M_id: 2026,
                _M_name: Ptr::<i8>::from_string_literal(b"csBig5"),
            },
            std_text_encoding__Rep {
                _M_id: 2027,
                _M_name: Ptr::<i8>::from_string_literal(b"macintosh"),
            },
            std_text_encoding__Rep {
                _M_id: 2027,
                _M_name: Ptr::<i8>::from_string_literal(b"mac"),
            },
            std_text_encoding__Rep {
                _M_id: 2027,
                _M_name: Ptr::<i8>::from_string_literal(b"csMacintosh"),
            },
            std_text_encoding__Rep {
                _M_id: 2028,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM037"),
            },
            std_text_encoding__Rep {
                _M_id: 2028,
                _M_name: Ptr::<i8>::from_string_literal(b"cp037"),
            },
            std_text_encoding__Rep {
                _M_id: 2028,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-us"),
            },
            std_text_encoding__Rep {
                _M_id: 2028,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-ca"),
            },
            std_text_encoding__Rep {
                _M_id: 2028,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-wt"),
            },
            std_text_encoding__Rep {
                _M_id: 2028,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-nl"),
            },
            std_text_encoding__Rep {
                _M_id: 2028,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM037"),
            },
            std_text_encoding__Rep {
                _M_id: 2029,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM038"),
            },
            std_text_encoding__Rep {
                _M_id: 2029,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-INT"),
            },
            std_text_encoding__Rep {
                _M_id: 2029,
                _M_name: Ptr::<i8>::from_string_literal(b"cp038"),
            },
            std_text_encoding__Rep {
                _M_id: 2029,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM038"),
            },
            std_text_encoding__Rep {
                _M_id: 2030,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM273"),
            },
            std_text_encoding__Rep {
                _M_id: 2030,
                _M_name: Ptr::<i8>::from_string_literal(b"CP273"),
            },
            std_text_encoding__Rep {
                _M_id: 2030,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM273"),
            },
            std_text_encoding__Rep {
                _M_id: 2031,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM274"),
            },
            std_text_encoding__Rep {
                _M_id: 2031,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-BE"),
            },
            std_text_encoding__Rep {
                _M_id: 2031,
                _M_name: Ptr::<i8>::from_string_literal(b"CP274"),
            },
            std_text_encoding__Rep {
                _M_id: 2031,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM274"),
            },
            std_text_encoding__Rep {
                _M_id: 2032,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM275"),
            },
            std_text_encoding__Rep {
                _M_id: 2032,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-BR"),
            },
            std_text_encoding__Rep {
                _M_id: 2032,
                _M_name: Ptr::<i8>::from_string_literal(b"cp275"),
            },
            std_text_encoding__Rep {
                _M_id: 2032,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM275"),
            },
            std_text_encoding__Rep {
                _M_id: 2033,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM277"),
            },
            std_text_encoding__Rep {
                _M_id: 2033,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-CP-DK"),
            },
            std_text_encoding__Rep {
                _M_id: 2033,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-CP-NO"),
            },
            std_text_encoding__Rep {
                _M_id: 2033,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM277"),
            },
            std_text_encoding__Rep {
                _M_id: 2034,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM278"),
            },
            std_text_encoding__Rep {
                _M_id: 2034,
                _M_name: Ptr::<i8>::from_string_literal(b"CP278"),
            },
            std_text_encoding__Rep {
                _M_id: 2034,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-fi"),
            },
            std_text_encoding__Rep {
                _M_id: 2034,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-se"),
            },
            std_text_encoding__Rep {
                _M_id: 2034,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM278"),
            },
            std_text_encoding__Rep {
                _M_id: 2035,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM280"),
            },
            std_text_encoding__Rep {
                _M_id: 2035,
                _M_name: Ptr::<i8>::from_string_literal(b"CP280"),
            },
            std_text_encoding__Rep {
                _M_id: 2035,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-it"),
            },
            std_text_encoding__Rep {
                _M_id: 2035,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM280"),
            },
            std_text_encoding__Rep {
                _M_id: 2036,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM281"),
            },
            std_text_encoding__Rep {
                _M_id: 2036,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-JP-E"),
            },
            std_text_encoding__Rep {
                _M_id: 2036,
                _M_name: Ptr::<i8>::from_string_literal(b"cp281"),
            },
            std_text_encoding__Rep {
                _M_id: 2036,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM281"),
            },
            std_text_encoding__Rep {
                _M_id: 2037,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM284"),
            },
            std_text_encoding__Rep {
                _M_id: 2037,
                _M_name: Ptr::<i8>::from_string_literal(b"CP284"),
            },
            std_text_encoding__Rep {
                _M_id: 2037,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-es"),
            },
            std_text_encoding__Rep {
                _M_id: 2037,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM284"),
            },
            std_text_encoding__Rep {
                _M_id: 2038,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM285"),
            },
            std_text_encoding__Rep {
                _M_id: 2038,
                _M_name: Ptr::<i8>::from_string_literal(b"CP285"),
            },
            std_text_encoding__Rep {
                _M_id: 2038,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-gb"),
            },
            std_text_encoding__Rep {
                _M_id: 2038,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM285"),
            },
            std_text_encoding__Rep {
                _M_id: 2039,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM290"),
            },
            std_text_encoding__Rep {
                _M_id: 2039,
                _M_name: Ptr::<i8>::from_string_literal(b"cp290"),
            },
            std_text_encoding__Rep {
                _M_id: 2039,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-JP-kana"),
            },
            std_text_encoding__Rep {
                _M_id: 2039,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM290"),
            },
            std_text_encoding__Rep {
                _M_id: 2040,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM297"),
            },
            std_text_encoding__Rep {
                _M_id: 2040,
                _M_name: Ptr::<i8>::from_string_literal(b"cp297"),
            },
            std_text_encoding__Rep {
                _M_id: 2040,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-fr"),
            },
            std_text_encoding__Rep {
                _M_id: 2040,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM297"),
            },
            std_text_encoding__Rep {
                _M_id: 2041,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM420"),
            },
            std_text_encoding__Rep {
                _M_id: 2041,
                _M_name: Ptr::<i8>::from_string_literal(b"cp420"),
            },
            std_text_encoding__Rep {
                _M_id: 2041,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-ar1"),
            },
            std_text_encoding__Rep {
                _M_id: 2041,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM420"),
            },
            std_text_encoding__Rep {
                _M_id: 2042,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM423"),
            },
            std_text_encoding__Rep {
                _M_id: 2042,
                _M_name: Ptr::<i8>::from_string_literal(b"cp423"),
            },
            std_text_encoding__Rep {
                _M_id: 2042,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-gr"),
            },
            std_text_encoding__Rep {
                _M_id: 2042,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM423"),
            },
            std_text_encoding__Rep {
                _M_id: 2043,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM424"),
            },
            std_text_encoding__Rep {
                _M_id: 2043,
                _M_name: Ptr::<i8>::from_string_literal(b"cp424"),
            },
            std_text_encoding__Rep {
                _M_id: 2043,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-he"),
            },
            std_text_encoding__Rep {
                _M_id: 2043,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM424"),
            },
            std_text_encoding__Rep {
                _M_id: 2044,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM500"),
            },
            std_text_encoding__Rep {
                _M_id: 2044,
                _M_name: Ptr::<i8>::from_string_literal(b"CP500"),
            },
            std_text_encoding__Rep {
                _M_id: 2044,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-be"),
            },
            std_text_encoding__Rep {
                _M_id: 2044,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-ch"),
            },
            std_text_encoding__Rep {
                _M_id: 2044,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM500"),
            },
            std_text_encoding__Rep {
                _M_id: 2045,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM851"),
            },
            std_text_encoding__Rep {
                _M_id: 2045,
                _M_name: Ptr::<i8>::from_string_literal(b"cp851"),
            },
            std_text_encoding__Rep {
                _M_id: 2045,
                _M_name: Ptr::<i8>::from_string_literal(b"851"),
            },
            std_text_encoding__Rep {
                _M_id: 2045,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM851"),
            },
            std_text_encoding__Rep {
                _M_id: 2046,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM855"),
            },
            std_text_encoding__Rep {
                _M_id: 2046,
                _M_name: Ptr::<i8>::from_string_literal(b"cp855"),
            },
            std_text_encoding__Rep {
                _M_id: 2046,
                _M_name: Ptr::<i8>::from_string_literal(b"855"),
            },
            std_text_encoding__Rep {
                _M_id: 2046,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM855"),
            },
            std_text_encoding__Rep {
                _M_id: 2047,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM857"),
            },
            std_text_encoding__Rep {
                _M_id: 2047,
                _M_name: Ptr::<i8>::from_string_literal(b"cp857"),
            },
            std_text_encoding__Rep {
                _M_id: 2047,
                _M_name: Ptr::<i8>::from_string_literal(b"857"),
            },
            std_text_encoding__Rep {
                _M_id: 2047,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM857"),
            },
            std_text_encoding__Rep {
                _M_id: 2048,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM860"),
            },
            std_text_encoding__Rep {
                _M_id: 2048,
                _M_name: Ptr::<i8>::from_string_literal(b"cp860"),
            },
            std_text_encoding__Rep {
                _M_id: 2048,
                _M_name: Ptr::<i8>::from_string_literal(b"860"),
            },
            std_text_encoding__Rep {
                _M_id: 2048,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM860"),
            },
            std_text_encoding__Rep {
                _M_id: 2049,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM861"),
            },
            std_text_encoding__Rep {
                _M_id: 2049,
                _M_name: Ptr::<i8>::from_string_literal(b"cp861"),
            },
            std_text_encoding__Rep {
                _M_id: 2049,
                _M_name: Ptr::<i8>::from_string_literal(b"861"),
            },
            std_text_encoding__Rep {
                _M_id: 2049,
                _M_name: Ptr::<i8>::from_string_literal(b"cp-is"),
            },
            std_text_encoding__Rep {
                _M_id: 2049,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM861"),
            },
            std_text_encoding__Rep {
                _M_id: 2050,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM863"),
            },
            std_text_encoding__Rep {
                _M_id: 2050,
                _M_name: Ptr::<i8>::from_string_literal(b"cp863"),
            },
            std_text_encoding__Rep {
                _M_id: 2050,
                _M_name: Ptr::<i8>::from_string_literal(b"863"),
            },
            std_text_encoding__Rep {
                _M_id: 2050,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM863"),
            },
            std_text_encoding__Rep {
                _M_id: 2051,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM864"),
            },
            std_text_encoding__Rep {
                _M_id: 2051,
                _M_name: Ptr::<i8>::from_string_literal(b"cp864"),
            },
            std_text_encoding__Rep {
                _M_id: 2051,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM864"),
            },
            std_text_encoding__Rep {
                _M_id: 2052,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM865"),
            },
            std_text_encoding__Rep {
                _M_id: 2052,
                _M_name: Ptr::<i8>::from_string_literal(b"cp865"),
            },
            std_text_encoding__Rep {
                _M_id: 2052,
                _M_name: Ptr::<i8>::from_string_literal(b"865"),
            },
            std_text_encoding__Rep {
                _M_id: 2052,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM865"),
            },
            std_text_encoding__Rep {
                _M_id: 2053,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM868"),
            },
            std_text_encoding__Rep {
                _M_id: 2053,
                _M_name: Ptr::<i8>::from_string_literal(b"CP868"),
            },
            std_text_encoding__Rep {
                _M_id: 2053,
                _M_name: Ptr::<i8>::from_string_literal(b"cp-ar"),
            },
            std_text_encoding__Rep {
                _M_id: 2053,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM868"),
            },
            std_text_encoding__Rep {
                _M_id: 2054,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM869"),
            },
            std_text_encoding__Rep {
                _M_id: 2054,
                _M_name: Ptr::<i8>::from_string_literal(b"cp869"),
            },
            std_text_encoding__Rep {
                _M_id: 2054,
                _M_name: Ptr::<i8>::from_string_literal(b"869"),
            },
            std_text_encoding__Rep {
                _M_id: 2054,
                _M_name: Ptr::<i8>::from_string_literal(b"cp-gr"),
            },
            std_text_encoding__Rep {
                _M_id: 2054,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM869"),
            },
            std_text_encoding__Rep {
                _M_id: 2055,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM870"),
            },
            std_text_encoding__Rep {
                _M_id: 2055,
                _M_name: Ptr::<i8>::from_string_literal(b"CP870"),
            },
            std_text_encoding__Rep {
                _M_id: 2055,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-roece"),
            },
            std_text_encoding__Rep {
                _M_id: 2055,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-yu"),
            },
            std_text_encoding__Rep {
                _M_id: 2055,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM870"),
            },
            std_text_encoding__Rep {
                _M_id: 2056,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM871"),
            },
            std_text_encoding__Rep {
                _M_id: 2056,
                _M_name: Ptr::<i8>::from_string_literal(b"CP871"),
            },
            std_text_encoding__Rep {
                _M_id: 2056,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-is"),
            },
            std_text_encoding__Rep {
                _M_id: 2056,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM871"),
            },
            std_text_encoding__Rep {
                _M_id: 2057,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM880"),
            },
            std_text_encoding__Rep {
                _M_id: 2057,
                _M_name: Ptr::<i8>::from_string_literal(b"cp880"),
            },
            std_text_encoding__Rep {
                _M_id: 2057,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-Cyrillic"),
            },
            std_text_encoding__Rep {
                _M_id: 2057,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM880"),
            },
            std_text_encoding__Rep {
                _M_id: 2058,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM891"),
            },
            std_text_encoding__Rep {
                _M_id: 2058,
                _M_name: Ptr::<i8>::from_string_literal(b"cp891"),
            },
            std_text_encoding__Rep {
                _M_id: 2058,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM891"),
            },
            std_text_encoding__Rep {
                _M_id: 2059,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM903"),
            },
            std_text_encoding__Rep {
                _M_id: 2059,
                _M_name: Ptr::<i8>::from_string_literal(b"cp903"),
            },
            std_text_encoding__Rep {
                _M_id: 2059,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM903"),
            },
            std_text_encoding__Rep {
                _M_id: 2060,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM904"),
            },
            std_text_encoding__Rep {
                _M_id: 2060,
                _M_name: Ptr::<i8>::from_string_literal(b"cp904"),
            },
            std_text_encoding__Rep {
                _M_id: 2060,
                _M_name: Ptr::<i8>::from_string_literal(b"904"),
            },
            std_text_encoding__Rep {
                _M_id: 2060,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBBM904"),
            },
            std_text_encoding__Rep {
                _M_id: 2061,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM905"),
            },
            std_text_encoding__Rep {
                _M_id: 2061,
                _M_name: Ptr::<i8>::from_string_literal(b"CP905"),
            },
            std_text_encoding__Rep {
                _M_id: 2061,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-tr"),
            },
            std_text_encoding__Rep {
                _M_id: 2061,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM905"),
            },
            std_text_encoding__Rep {
                _M_id: 2062,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM918"),
            },
            std_text_encoding__Rep {
                _M_id: 2062,
                _M_name: Ptr::<i8>::from_string_literal(b"CP918"),
            },
            std_text_encoding__Rep {
                _M_id: 2062,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-ar2"),
            },
            std_text_encoding__Rep {
                _M_id: 2062,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM918"),
            },
            std_text_encoding__Rep {
                _M_id: 2063,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM1026"),
            },
            std_text_encoding__Rep {
                _M_id: 2063,
                _M_name: Ptr::<i8>::from_string_literal(b"CP1026"),
            },
            std_text_encoding__Rep {
                _M_id: 2063,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM1026"),
            },
            std_text_encoding__Rep {
                _M_id: 2064,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-AT-DE"),
            },
            std_text_encoding__Rep {
                _M_id: 2064,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBMEBCDICATDE"),
            },
            std_text_encoding__Rep {
                _M_id: 2065,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-AT-DE-A"),
            },
            std_text_encoding__Rep {
                _M_id: 2065,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICATDEA"),
            },
            std_text_encoding__Rep {
                _M_id: 2066,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-CA-FR"),
            },
            std_text_encoding__Rep {
                _M_id: 2066,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICCAFR"),
            },
            std_text_encoding__Rep {
                _M_id: 2067,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-DK-NO"),
            },
            std_text_encoding__Rep {
                _M_id: 2067,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICDKNO"),
            },
            std_text_encoding__Rep {
                _M_id: 2068,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-DK-NO-A"),
            },
            std_text_encoding__Rep {
                _M_id: 2068,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICDKNOA"),
            },
            std_text_encoding__Rep {
                _M_id: 2069,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-FI-SE"),
            },
            std_text_encoding__Rep {
                _M_id: 2069,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICFISE"),
            },
            std_text_encoding__Rep {
                _M_id: 2070,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-FI-SE-A"),
            },
            std_text_encoding__Rep {
                _M_id: 2070,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICFISEA"),
            },
            std_text_encoding__Rep {
                _M_id: 2071,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-FR"),
            },
            std_text_encoding__Rep {
                _M_id: 2071,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICFR"),
            },
            std_text_encoding__Rep {
                _M_id: 2072,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-IT"),
            },
            std_text_encoding__Rep {
                _M_id: 2072,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICIT"),
            },
            std_text_encoding__Rep {
                _M_id: 2073,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-PT"),
            },
            std_text_encoding__Rep {
                _M_id: 2073,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICPT"),
            },
            std_text_encoding__Rep {
                _M_id: 2074,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-ES"),
            },
            std_text_encoding__Rep {
                _M_id: 2074,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICES"),
            },
            std_text_encoding__Rep {
                _M_id: 2075,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-ES-A"),
            },
            std_text_encoding__Rep {
                _M_id: 2075,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICESA"),
            },
            std_text_encoding__Rep {
                _M_id: 2076,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-ES-S"),
            },
            std_text_encoding__Rep {
                _M_id: 2076,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICESS"),
            },
            std_text_encoding__Rep {
                _M_id: 2077,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-UK"),
            },
            std_text_encoding__Rep {
                _M_id: 2077,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICUK"),
            },
            std_text_encoding__Rep {
                _M_id: 2078,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-US"),
            },
            std_text_encoding__Rep {
                _M_id: 2078,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICUS"),
            },
            std_text_encoding__Rep {
                _M_id: 2079,
                _M_name: Ptr::<i8>::from_string_literal(b"UNKNOWN-8BIT"),
            },
            std_text_encoding__Rep {
                _M_id: 2079,
                _M_name: Ptr::<i8>::from_string_literal(b"csUnknown8BiT"),
            },
            std_text_encoding__Rep {
                _M_id: 2080,
                _M_name: Ptr::<i8>::from_string_literal(b"MNEMONIC"),
            },
            std_text_encoding__Rep {
                _M_id: 2080,
                _M_name: Ptr::<i8>::from_string_literal(b"csMnemonic"),
            },
            std_text_encoding__Rep {
                _M_id: 2081,
                _M_name: Ptr::<i8>::from_string_literal(b"MNEM"),
            },
            std_text_encoding__Rep {
                _M_id: 2081,
                _M_name: Ptr::<i8>::from_string_literal(b"csMnem"),
            },
            std_text_encoding__Rep {
                _M_id: 2082,
                _M_name: Ptr::<i8>::from_string_literal(b"VISCII"),
            },
            std_text_encoding__Rep {
                _M_id: 2082,
                _M_name: Ptr::<i8>::from_string_literal(b"csVISCII"),
            },
            std_text_encoding__Rep {
                _M_id: 2083,
                _M_name: Ptr::<i8>::from_string_literal(b"VIQR"),
            },
            std_text_encoding__Rep {
                _M_id: 2083,
                _M_name: Ptr::<i8>::from_string_literal(b"csVIQR"),
            },
            std_text_encoding__Rep {
                _M_id: 2084,
                _M_name: Ptr::<i8>::from_string_literal(b"KOI8-R"),
            },
            std_text_encoding__Rep {
                _M_id: 2084,
                _M_name: Ptr::<i8>::from_string_literal(b"csKOI8R"),
            },
            std_text_encoding__Rep {
                _M_id: 2085,
                _M_name: Ptr::<i8>::from_string_literal(b"HZ-GB-2312"),
            },
            std_text_encoding__Rep {
                _M_id: 2086,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM866"),
            },
            std_text_encoding__Rep {
                _M_id: 2086,
                _M_name: Ptr::<i8>::from_string_literal(b"cp866"),
            },
            std_text_encoding__Rep {
                _M_id: 2086,
                _M_name: Ptr::<i8>::from_string_literal(b"866"),
            },
            std_text_encoding__Rep {
                _M_id: 2086,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM866"),
            },
            std_text_encoding__Rep {
                _M_id: 2087,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM775"),
            },
            std_text_encoding__Rep {
                _M_id: 2087,
                _M_name: Ptr::<i8>::from_string_literal(b"cp775"),
            },
            std_text_encoding__Rep {
                _M_id: 2087,
                _M_name: Ptr::<i8>::from_string_literal(b"csPC775Baltic"),
            },
            std_text_encoding__Rep {
                _M_id: 2088,
                _M_name: Ptr::<i8>::from_string_literal(b"KOI8-U"),
            },
            std_text_encoding__Rep {
                _M_id: 2088,
                _M_name: Ptr::<i8>::from_string_literal(b"csKOI8U"),
            },
            std_text_encoding__Rep {
                _M_id: 2089,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM00858"),
            },
            std_text_encoding__Rep {
                _M_id: 2089,
                _M_name: Ptr::<i8>::from_string_literal(b"CCSID00858"),
            },
            std_text_encoding__Rep {
                _M_id: 2089,
                _M_name: Ptr::<i8>::from_string_literal(b"CP00858"),
            },
            std_text_encoding__Rep {
                _M_id: 2089,
                _M_name: Ptr::<i8>::from_string_literal(b"PC-Multilingual-850+euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2089,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM00858"),
            },
            std_text_encoding__Rep {
                _M_id: 2090,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM00924"),
            },
            std_text_encoding__Rep {
                _M_id: 2090,
                _M_name: Ptr::<i8>::from_string_literal(b"CCSID00924"),
            },
            std_text_encoding__Rep {
                _M_id: 2090,
                _M_name: Ptr::<i8>::from_string_literal(b"CP00924"),
            },
            std_text_encoding__Rep {
                _M_id: 2090,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-Latin9--euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2090,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM00924"),
            },
            std_text_encoding__Rep {
                _M_id: 2091,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM01140"),
            },
            std_text_encoding__Rep {
                _M_id: 2091,
                _M_name: Ptr::<i8>::from_string_literal(b"CCSID01140"),
            },
            std_text_encoding__Rep {
                _M_id: 2091,
                _M_name: Ptr::<i8>::from_string_literal(b"CP01140"),
            },
            std_text_encoding__Rep {
                _M_id: 2091,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-us-37+euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2091,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM01140"),
            },
            std_text_encoding__Rep {
                _M_id: 2092,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM01141"),
            },
            std_text_encoding__Rep {
                _M_id: 2092,
                _M_name: Ptr::<i8>::from_string_literal(b"CCSID01141"),
            },
            std_text_encoding__Rep {
                _M_id: 2092,
                _M_name: Ptr::<i8>::from_string_literal(b"CP01141"),
            },
            std_text_encoding__Rep {
                _M_id: 2092,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-de-273+euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2092,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM01141"),
            },
            std_text_encoding__Rep {
                _M_id: 2093,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM01142"),
            },
            std_text_encoding__Rep {
                _M_id: 2093,
                _M_name: Ptr::<i8>::from_string_literal(b"CCSID01142"),
            },
            std_text_encoding__Rep {
                _M_id: 2093,
                _M_name: Ptr::<i8>::from_string_literal(b"CP01142"),
            },
            std_text_encoding__Rep {
                _M_id: 2093,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-dk-277+euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2093,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-no-277+euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2093,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM01142"),
            },
            std_text_encoding__Rep {
                _M_id: 2094,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM01143"),
            },
            std_text_encoding__Rep {
                _M_id: 2094,
                _M_name: Ptr::<i8>::from_string_literal(b"CCSID01143"),
            },
            std_text_encoding__Rep {
                _M_id: 2094,
                _M_name: Ptr::<i8>::from_string_literal(b"CP01143"),
            },
            std_text_encoding__Rep {
                _M_id: 2094,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-fi-278+euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2094,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-se-278+euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2094,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM01143"),
            },
            std_text_encoding__Rep {
                _M_id: 2095,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM01144"),
            },
            std_text_encoding__Rep {
                _M_id: 2095,
                _M_name: Ptr::<i8>::from_string_literal(b"CCSID01144"),
            },
            std_text_encoding__Rep {
                _M_id: 2095,
                _M_name: Ptr::<i8>::from_string_literal(b"CP01144"),
            },
            std_text_encoding__Rep {
                _M_id: 2095,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-it-280+euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2095,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM01144"),
            },
            std_text_encoding__Rep {
                _M_id: 2096,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM01145"),
            },
            std_text_encoding__Rep {
                _M_id: 2096,
                _M_name: Ptr::<i8>::from_string_literal(b"CCSID01145"),
            },
            std_text_encoding__Rep {
                _M_id: 2096,
                _M_name: Ptr::<i8>::from_string_literal(b"CP01145"),
            },
            std_text_encoding__Rep {
                _M_id: 2096,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-es-284+euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2096,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM01145"),
            },
            std_text_encoding__Rep {
                _M_id: 2097,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM01146"),
            },
            std_text_encoding__Rep {
                _M_id: 2097,
                _M_name: Ptr::<i8>::from_string_literal(b"CCSID01146"),
            },
            std_text_encoding__Rep {
                _M_id: 2097,
                _M_name: Ptr::<i8>::from_string_literal(b"CP01146"),
            },
            std_text_encoding__Rep {
                _M_id: 2097,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-gb-285+euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2097,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM01146"),
            },
            std_text_encoding__Rep {
                _M_id: 2098,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM01147"),
            },
            std_text_encoding__Rep {
                _M_id: 2098,
                _M_name: Ptr::<i8>::from_string_literal(b"CCSID01147"),
            },
            std_text_encoding__Rep {
                _M_id: 2098,
                _M_name: Ptr::<i8>::from_string_literal(b"CP01147"),
            },
            std_text_encoding__Rep {
                _M_id: 2098,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-fr-297+euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2098,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM01147"),
            },
            std_text_encoding__Rep {
                _M_id: 2099,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM01148"),
            },
            std_text_encoding__Rep {
                _M_id: 2099,
                _M_name: Ptr::<i8>::from_string_literal(b"CCSID01148"),
            },
            std_text_encoding__Rep {
                _M_id: 2099,
                _M_name: Ptr::<i8>::from_string_literal(b"CP01148"),
            },
            std_text_encoding__Rep {
                _M_id: 2099,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-international-500+euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2099,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM01148"),
            },
            std_text_encoding__Rep {
                _M_id: 2100,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM01149"),
            },
            std_text_encoding__Rep {
                _M_id: 2100,
                _M_name: Ptr::<i8>::from_string_literal(b"CCSID01149"),
            },
            std_text_encoding__Rep {
                _M_id: 2100,
                _M_name: Ptr::<i8>::from_string_literal(b"CP01149"),
            },
            std_text_encoding__Rep {
                _M_id: 2100,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-is-871+euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2100,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM01149"),
            },
            std_text_encoding__Rep {
                _M_id: 2101,
                _M_name: Ptr::<i8>::from_string_literal(b"Big5-HKSCS"),
            },
            std_text_encoding__Rep {
                _M_id: 2101,
                _M_name: Ptr::<i8>::from_string_literal(b"csBig5HKSCS"),
            },
            std_text_encoding__Rep {
                _M_id: 2102,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM1047"),
            },
            std_text_encoding__Rep {
                _M_id: 2102,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM-1047"),
            },
            std_text_encoding__Rep {
                _M_id: 2102,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM1047"),
            },
            std_text_encoding__Rep {
                _M_id: 2103,
                _M_name: Ptr::<i8>::from_string_literal(b"PTCP154"),
            },
            std_text_encoding__Rep {
                _M_id: 2103,
                _M_name: Ptr::<i8>::from_string_literal(b"csPTCP154"),
            },
            std_text_encoding__Rep {
                _M_id: 2103,
                _M_name: Ptr::<i8>::from_string_literal(b"PT154"),
            },
            std_text_encoding__Rep {
                _M_id: 2103,
                _M_name: Ptr::<i8>::from_string_literal(b"CP154"),
            },
            std_text_encoding__Rep {
                _M_id: 2103,
                _M_name: Ptr::<i8>::from_string_literal(b"Cyrillic-Asian"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"Amiga-1251"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"Ami1251"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"Amiga1251"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"Ami-1251"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"csAmiga1251"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"(Aliases"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"are"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"provided"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"for"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"historical"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"reasons"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"and"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"should"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"not"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"be"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"used)"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"[Malyshev]"),
            },
            std_text_encoding__Rep {
                _M_id: 2105,
                _M_name: Ptr::<i8>::from_string_literal(b"KOI7-switched"),
            },
            std_text_encoding__Rep {
                _M_id: 2105,
                _M_name: Ptr::<i8>::from_string_literal(b"csKOI7switched"),
            },
            std_text_encoding__Rep {
                _M_id: 2106,
                _M_name: Ptr::<i8>::from_string_literal(b"BRF"),
            },
            std_text_encoding__Rep {
                _M_id: 2106,
                _M_name: Ptr::<i8>::from_string_literal(b"csBRF"),
            },
            std_text_encoding__Rep {
                _M_id: 2107,
                _M_name: Ptr::<i8>::from_string_literal(b"TSCII"),
            },
            std_text_encoding__Rep {
                _M_id: 2107,
                _M_name: Ptr::<i8>::from_string_literal(b"csTSCII"),
            },
            std_text_encoding__Rep {
                _M_id: 2108,
                _M_name: Ptr::<i8>::from_string_literal(b"CP51932"),
            },
            std_text_encoding__Rep {
                _M_id: 2108,
                _M_name: Ptr::<i8>::from_string_literal(b"csCP51932"),
            },
            std_text_encoding__Rep {
                _M_id: 2109,
                _M_name: Ptr::<i8>::from_string_literal(b"windows-874"),
            },
            std_text_encoding__Rep {
                _M_id: 2109,
                _M_name: Ptr::<i8>::from_string_literal(b"cswindows874"),
            },
            std_text_encoding__Rep {
                _M_id: 2250,
                _M_name: Ptr::<i8>::from_string_literal(b"windows-1250"),
            },
            std_text_encoding__Rep {
                _M_id: 2250,
                _M_name: Ptr::<i8>::from_string_literal(b"cswindows1250"),
            },
            std_text_encoding__Rep {
                _M_id: 2251,
                _M_name: Ptr::<i8>::from_string_literal(b"windows-1251"),
            },
            std_text_encoding__Rep {
                _M_id: 2251,
                _M_name: Ptr::<i8>::from_string_literal(b"cswindows1251"),
            },
            std_text_encoding__Rep {
                _M_id: 2252,
                _M_name: Ptr::<i8>::from_string_literal(b"windows-1252"),
            },
            std_text_encoding__Rep {
                _M_id: 2252,
                _M_name: Ptr::<i8>::from_string_literal(b"cswindows1252"),
            },
            std_text_encoding__Rep {
                _M_id: 2253,
                _M_name: Ptr::<i8>::from_string_literal(b"windows-1253"),
            },
            std_text_encoding__Rep {
                _M_id: 2253,
                _M_name: Ptr::<i8>::from_string_literal(b"cswindows1253"),
            },
            std_text_encoding__Rep {
                _M_id: 2254,
                _M_name: Ptr::<i8>::from_string_literal(b"windows-1254"),
            },
            std_text_encoding__Rep {
                _M_id: 2254,
                _M_name: Ptr::<i8>::from_string_literal(b"cswindows1254"),
            },
            std_text_encoding__Rep {
                _M_id: 2255,
                _M_name: Ptr::<i8>::from_string_literal(b"windows-1255"),
            },
            std_text_encoding__Rep {
                _M_id: 2255,
                _M_name: Ptr::<i8>::from_string_literal(b"cswindows1255"),
            },
            std_text_encoding__Rep {
                _M_id: 2256,
                _M_name: Ptr::<i8>::from_string_literal(b"windows-1256"),
            },
            std_text_encoding__Rep {
                _M_id: 2256,
                _M_name: Ptr::<i8>::from_string_literal(b"cswindows1256"),
            },
            std_text_encoding__Rep {
                _M_id: 2257,
                _M_name: Ptr::<i8>::from_string_literal(b"windows-1257"),
            },
            std_text_encoding__Rep {
                _M_id: 2257,
                _M_name: Ptr::<i8>::from_string_literal(b"cswindows1257"),
            },
            std_text_encoding__Rep {
                _M_id: 2258,
                _M_name: Ptr::<i8>::from_string_literal(b"windows-1258"),
            },
            std_text_encoding__Rep {
                _M_id: 2258,
                _M_name: Ptr::<i8>::from_string_literal(b"cswindows1258"),
            },
            std_text_encoding__Rep {
                _M_id: 2259,
                _M_name: Ptr::<i8>::from_string_literal(b"TIS-620"),
            },
            std_text_encoding__Rep {
                _M_id: 2259,
                _M_name: Ptr::<i8>::from_string_literal(b"csTIS620"),
            },
            std_text_encoding__Rep {
                _M_id: 2259,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-11"),
            },
            std_text_encoding__Rep {
                _M_id: 2260,
                _M_name: Ptr::<i8>::from_string_literal(b"CP50220"),
            },
            std_text_encoding__Rep {
                _M_id: 2260,
                _M_name: Ptr::<i8>::from_string_literal(b"csCP50220"),
            },
            std_text_encoding__Rep {
                _M_id: 9999,
                _M_name: Ptr::<i8>::null(),
            },
        ])));
);
pub fn operator_lt_29(r_: LvalueRef<Const<std_text_encoding__Rep>>, mut m_: i32) -> bool {
    let r_ = r_.const_cast();
    return { field!(r_, _M_id).read() } < { m_ };
}
pub fn operator_eq_30(
    r_: LvalueRef<Const<std_text_encoding__Rep>>,
    mut name_: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let r_ = r_.const_cast();
    return {
        operator_eq_21(
            {
                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __v.as_pointer(),
                    field!(r_, _M_name).cloned(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            name_,
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct std_text_encoding__Rep {
    #[offset(0)]
    pub _M_id: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub _M_name: Ptr<i8>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_text_encoding_aliases_view__Sentinel {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_text_encoding_aliases_view {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_text_encoding_aliases_view_,
    #[offset(0)]
    #[byte_size(8)]
    _M_begin: Ptr<std_text_encoding__Rep>,
}
impl std_text_encoding_aliases_view {
    pub fn end(this: LvalueRef<Const<Self>>) -> std_text_encoding_aliases_view__Sentinel {
        let this = this.const_cast();
        return <std_text_encoding_aliases_view__Sentinel>::default();
    }
    fn constructor_1(this: Ptr<Self>, mut r_: Ptr<std_text_encoding__Rep>) {
        field!(this, __base)
            .write(<std_ranges_view_interface_std_text_encoding_aliases_view_>::default());
        field!(this, _M_begin).write((r_).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(72)]
pub struct std_text_encoding {
    #[offset(0)]
    #[byte_size(8)]
    _M_rep: Ptr<std_text_encoding__Rep>,
    #[offset(8)]
    #[byte_size(64)]
    #[array_len(64)]
    _M_name: Box<[i8]>,
}
impl std_text_encoding {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        enc_: std_basic_string_view_char__std_char_traits_char__,
    ) {
        let enc_: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(enc_));
        field!(this, _M_rep)
            .write({ std_text_encoding::_S_find_name({ (*enc_.borrow()).clone() }) });
        field!(this, _M_name).write(Box::<[_]>::from([0_i8; 64]));
        {
            std_basic_string_view_char__std_char_traits_char__::copy(
                LvalueRef::bind(enc_.as_pointer()),
                array_field_ptr!(this, _M_name),
                63 as usize,
                0_usize,
            )
        };
    }
    pub fn constructor_3(this: Ptr<Self>, mut i_: std_text_encoding_id) {
        field!(this, _M_rep).write({ std_text_encoding::_S_find_id(i_) });
        field!(this, _M_name).write(Box::<[_]>::from([0_i8; 64]));
        {
            object!(
                name_,
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    field!(field!(this, _M_rep).cloned(), _M_name).cloned()
                )
            );
            if !({
                std_basic_string_view_char__std_char_traits_char__::empty(LvalueRef::bind(
                    name_.as_pointer(),
                ))
            }) {
                {
                    std_basic_string_view_char__std_char_traits_char__::copy(
                        LvalueRef::bind(name_.as_pointer()),
                        array_field_ptr!(this, _M_name),
                        63 as usize,
                        0_usize,
                    )
                };
            }
        }
    }
    pub fn mib(this: LvalueRef<Const<Self>>) -> std_text_encoding_id {
        let this = this.const_cast();
        return (field!(field!(this, _M_rep).cloned(), _M_id).read()) as std_text_encoding_id;
    }
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return array_field_ptr!(this, _M_name);
    }
    pub fn aliases(this: LvalueRef<Const<Self>>) -> std_text_encoding_aliases_view {
        let this = this.const_cast();
        return if (elem!(field!(field!(this, _M_rep).cloned(), _M_name).cloned(), 0).read()) != 0 {
            {
                let __v: Value<std_text_encoding_aliases_view> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_text_encoding_aliases_view::constructor_1(
                    __v.as_pointer(),
                    field!(this, _M_rep).cloned(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        } else {
            {
                let __v: Value<std_text_encoding_aliases_view> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_text_encoding_aliases_view::constructor_1(
                    __v.as_pointer(),
                    Ptr::<std_text_encoding__Rep>::null(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn literal() -> std_text_encoding {
        return {
            let __v: Value<std_text_encoding> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_text_encoding::constructor_2(__v.as_pointer(), {
                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __v.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"UTF-8"),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn environment() -> std_text_encoding {
        return {
            let __v: Value<std_text_encoding> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_text_encoding::constructor_2(__v.as_pointer(), {
                __cpp2rust_environment_encoding_24()
            });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn _M_is_environment(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return {
            temporary!(__tmp_1: Value<std_text_encoding > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_1 = Rc::new(RefCell::new({ std_text_encoding::environment() })));
                operator_eq_26(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_1.as_pointer()),
                )
            }
        };
    }
    fn _S_comp(
        mut a_: std_basic_string_view_char__std_char_traits_char__,
        mut b_: std_basic_string_view_char__std_char_traits_char__,
    ) -> bool {
        return { __cpp2rust_same_encoding_23(a_, b_) };
    }
    fn _S_find_name(
        mut name_: std_basic_string_view_char__std_char_traits_char__,
    ) -> Ptr<std_text_encoding__Rep> {
        if {
            operator_eq_20((name_).clone(), {
                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __v.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"UTF-8"),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        } {
            return _S_reps_28
                .with(|v| v.decay())
                .offset((2) as isize)
                .offset((414) as isize);
        }
        let mut first_: Ptr<std_text_encoding__Rep> =
            _S_reps_28.with(|v| v.decay()).offset((2) as isize);
        let mut end_: Ptr<std_text_encoding__Rep> =
            ({ end_0(_S_reps_28.with(|v| v.decay())) }).offset(-((1) as isize));
        {
            let mut r_: Ptr<std_text_encoding__Rep> = (first_).clone();
            'loop_: while { (r_).clone() } != { (end_).clone() } {
                'for_body: {
                    if {
                        std_text_encoding::_S_comp(
                            {
                                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                                    __v.as_pointer(),
                                    field!(r_, _M_name).cloned(),
                                );
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            },
                            (name_).clone(),
                        )
                    } {
                        let mut id_: i32 = field!(r_, _M_id).read();
                        'loop_: while { field!(elem!(r_, -1_i32), _M_id).read() } == { id_ } {
                            r_.prefix_dec();
                        }
                        return (r_).clone();
                    }
                }
                r_.prefix_inc();
            }
        }
        return _S_reps_28.with(|v| v.decay());
    }
    fn _S_find_id(mut id_: std_text_encoding_id) -> Ptr<std_text_encoding__Rep> {
        let i_: Value<i32> = Rc::new(RefCell::new(id_ as i32));
        let mut r_: Ptr<std_text_encoding__Rep> = {
            lower_bound_31(
                _S_reps_28.with(|v| v.decay()),
                ({ end_0(_S_reps_28.with(|v| v.decay())) }).offset(-((1) as isize)),
                LvalueRef::bind(i_.as_pointer()),
            )
        };
        if { field!(r_, _M_id).read() } == { *i_.borrow() } {
            return (r_).clone();
        } else {
            std::hint::cold_path();
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                {}
            }
            return _S_reps_28.with(|v| v.decay()).offset((1) as isize);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl Default for std_text_encoding {
    fn default() -> Self {
        {
            std_text_encoding {
                _M_rep: _S_reps_28.with(|v| v.decay()).offset((1) as isize),
                _M_name: Box::<[_]>::from([0_i8; 64]),
            }
        }
    }
}
pub fn operator_add_32(
    i_: std_text_encoding_aliases_view__Iterator,
    mut n_: i32,
) -> std_text_encoding_aliases_view__Iterator {
    let i_: Value<std_text_encoding_aliases_view__Iterator> = Rc::new(RefCell::new(i_));
    std_text_encoding_aliases_view__Iterator::operator_add_assign(
        LvalueRef::bind(i_.as_pointer()),
        n_,
    );
    return (*i_.borrow()).clone();
}
pub fn operator_add_33(
    mut n_: i32,
    i_: std_text_encoding_aliases_view__Iterator,
) -> std_text_encoding_aliases_view__Iterator {
    let i_: Value<std_text_encoding_aliases_view__Iterator> = Rc::new(RefCell::new(i_));
    std_text_encoding_aliases_view__Iterator::operator_add_assign(
        LvalueRef::bind(i_.as_pointer()),
        n_,
    );
    return (*i_.borrow()).clone();
}
pub fn operator_sub_34(
    i_: std_text_encoding_aliases_view__Iterator,
    mut n_: i32,
) -> std_text_encoding_aliases_view__Iterator {
    let i_: Value<std_text_encoding_aliases_view__Iterator> = Rc::new(RefCell::new(i_));
    std_text_encoding_aliases_view__Iterator::operator_sub_assign(
        LvalueRef::bind(i_.as_pointer()),
        n_,
    );
    return (*i_.borrow()).clone();
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_text_encoding_aliases_view__Iterator {
    #[offset(0)]
    #[byte_size(8)]
    _M_rep: Ptr<std_text_encoding__Rep>,
    #[offset(8)]
    _M_id: i32,
}
impl std_text_encoding_aliases_view__Iterator {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        if {
            std_text_encoding_aliases_view__Iterator::_M_dereferenceable(LvalueRef::bind(
                this.clone(),
            ))
        } {
            return field!(field!(this, _M_rep).cloned(), _M_name).cloned();
        } else {
            std::hint::cold_path();
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                {}
            }
            return Ptr::<i8>::from_string_literal(b"");
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_inc_3(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_text_encoding_aliases_view__Iterator> {
        let this = this.as_pointer();
        if {
            std_text_encoding_aliases_view__Iterator::_M_dereferenceable(LvalueRef::bind(
                this.clone(),
            ))
        } {
            field!(this, _M_rep).with_mut(|__v| {
                __v.prefix_inc();
            });
        } else {
            std::hint::cold_path();
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                {}
            }
            MoveAssignable::move_assign(
                ((this).clone()).bind_lvalue(),
                ((Rc::new(RefCell::new(
                    <std_text_encoding_aliases_view__Iterator>::default(),
                )))
                .as_pointer())
                .bind_rvalue(),
            )
            .as_pointer();
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_dec_4(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_text_encoding_aliases_view__Iterator> {
        let this = this.as_pointer();
        let mut decrementable_: bool = (!((field!(this, _M_rep).cloned()).is_null()))
            && ({ field!(elem!(field!(this, _M_rep).cloned(), -1_i32), _M_id).read() } == {
                field!(this, _M_id).read()
            });
        if decrementable_ {
            field!(this, _M_rep).with_mut(|__v| {
                __v.prefix_dec();
            });
        } else {
            std::hint::cold_path();
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                {}
            }
            MoveAssignable::move_assign(
                ((this).clone()).bind_lvalue(),
                ((Rc::new(RefCell::new(
                    <std_text_encoding_aliases_view__Iterator>::default(),
                )))
                .as_pointer())
                .bind_rvalue(),
            )
            .as_pointer();
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_5(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_text_encoding_aliases_view__Iterator {
        let this = this.as_pointer();
        let mut it_: std_text_encoding_aliases_view__Iterator = (*this.upgrade().deref()).clone();
        std_text_encoding_aliases_view__Iterator::operator_inc_3(LvalueRef::bind((this).clone()));
        return it_;
    }
    pub fn operator_post_dec_6(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_text_encoding_aliases_view__Iterator {
        let this = this.as_pointer();
        let mut it_: std_text_encoding_aliases_view__Iterator = (*this.upgrade().deref()).clone();
        std_text_encoding_aliases_view__Iterator::operator_dec_4(LvalueRef::bind((this).clone()));
        return it_;
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut n_: i32) -> Ptr<i8> {
        let this = this.const_cast();
        return {
            temporary!(__tmp_2: Value<std_text_encoding_aliases_view__Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_text_encoding_aliases_view__Iterator::operator_deref(LvalueRef::bind(
                    temporary!(
                        __tmp_2 = Rc::new(RefCell::new({
                            operator_add_32({ (*this.upgrade().deref()).clone() }, n_)
                        }))
                    ),
                ))
            }
        };
    }
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        mut n_: i32,
    ) -> LvalueRef<std_text_encoding_aliases_view__Iterator> {
        let this = this.as_pointer();
        if !((field!(this, _M_rep).cloned()).is_null()) {
            if n_ > 0 {
                if ({ n_ as i64 } < {
                    (({ end_0(_S_reps_28.with(|v| v.decay())) }) - field!(this, _M_rep).cloned())
                        as i64
                }) && ({ field!(elem!(field!(this, _M_rep).cloned(), n_ - 1), _M_id).read() }
                    == { field!(this, _M_id).read() })
                {
                    {
                        let _ptr = field!(this, _M_rep);
                        _ptr.write(_ptr.read() + n_)
                    };
                } else {
                    std::hint::cold_path();
                    {
                        temporary!(__tmp_3: Value<std_text_encoding_aliases_view__Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __object = (this).clone();
                            temporary!(
                                __tmp_3 = Rc::new(RefCell::new(
                                    <std_text_encoding_aliases_view__Iterator>::default()
                                ))
                            );
                            std_text_encoding_aliases_view__Iterator::operator_eq_11(
                                LvalueRef::bind(__object),
                                LvalueRef::bind(__tmp_3.as_pointer()),
                            )
                        }
                    };
                }
            } else if n_ < 0 {
                if ({ n_ as i64 } > {
                    (_S_reps_28.with(|v| v.decay()) - field!(this, _M_rep).cloned()) as i64
                }) && ({ field!(elem!(field!(this, _M_rep).cloned(), n_), _M_id).read() } == {
                    field!(this, _M_id).read()
                }) {
                    {
                        let _ptr = field!(this, _M_rep);
                        _ptr.write(_ptr.read() + n_)
                    };
                } else {
                    std::hint::cold_path();
                    {
                        temporary!(__tmp_4: Value<std_text_encoding_aliases_view__Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __object = (this).clone();
                            temporary!(
                                __tmp_4 = Rc::new(RefCell::new(
                                    <std_text_encoding_aliases_view__Iterator>::default()
                                ))
                            );
                            std_text_encoding_aliases_view__Iterator::operator_eq_11(
                                LvalueRef::bind(__object),
                                LvalueRef::bind(__tmp_4.as_pointer()),
                            )
                        }
                    };
                }
            }
        }
        if n_ != 0 {
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                {}
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_sub_assign(
        this: LvalueRef<Self>,
        mut n_: i32,
    ) -> LvalueRef<std_text_encoding_aliases_view__Iterator> {
        let this = this.as_pointer();
        if n_ == (-2147483648 as i32) {
            std::hint::cold_path();
            return LvalueRef::bind(
                ({
                    std_text_encoding_aliases_view__Iterator::operator_add_assign(
                        LvalueRef::bind(this.clone()),
                        2147483647 as i32,
                    )
                })
                .as_pointer(),
            );
        }
        return LvalueRef::bind(
            ({
                std_text_encoding_aliases_view__Iterator::operator_add_assign(
                    LvalueRef::bind(this.clone()),
                    -n_,
                )
            })
            .as_pointer(),
        );
    }
    pub fn operator_sub(
        this: LvalueRef<Const<Self>>,
        i_: LvalueRef<Const<std_text_encoding_aliases_view__Iterator>>,
    ) -> i32 {
        let this = this.const_cast();
        let i_ = i_.const_cast();
        if { field!(this, _M_id).read() } == { field!(i_, _M_id).read() } {
            return ((field!(this, _M_rep).cloned() - field!(i_, _M_rep).cloned()) as i64) as i32;
        }
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        return 2147483647 as i32;
    }
    pub fn operator_eq_11(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_text_encoding_aliases_view__Iterator>>,
    ) -> bool {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return ({ field!(this, _M_rep).cloned() } == { field!(_a0, _M_rep).cloned() })
            && ({ field!(this, _M_id).read() } == { field!(_a0, _M_id).read() });
    }
    pub fn operator_eq_12(
        this: LvalueRef<Const<Self>>,
        mut _a0: std_text_encoding_aliases_view__Sentinel,
    ) -> bool {
        let this = this.const_cast();
        return !({
            std_text_encoding_aliases_view__Iterator::_M_dereferenceable(LvalueRef::bind(
                this.clone(),
            ))
        });
    }
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        i_: LvalueRef<Const<std_text_encoding_aliases_view__Iterator>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let i_ = i_.const_cast();
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(field!(this, _M_rep).cloned()),
            &(field!(i_, _M_rep).cloned()),
        ));
    }
    fn constructor_2(this: Ptr<Self>, mut r_: Ptr<std_text_encoding__Rep>) {
        field!(this, _M_rep).write((r_).clone());
        field!(this, _M_id).write(if !(r_).is_null() {
            field!(r_, _M_id).read()
        } else {
            0
        });
    }
    fn _M_dereferenceable(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (!((field!(this, _M_rep).cloned()).is_null()))
            && ({ field!(field!(this, _M_rep).cloned(), _M_id).read() } == {
                field!(this, _M_id).read()
            });
    }
}
impl IteratorTraits for std_text_encoding_aliases_view__Iterator {
    type DifferenceType = i32;
    type ValueType = Ptr<i8>;
    type Pointer = ();
    type Reference = Ptr<i8>;
    type IteratorCategory = InputIteratorTag;
}
impl Default for std_text_encoding_aliases_view__Iterator {
    fn default() -> Self {
        {
            std_text_encoding_aliases_view__Iterator {
                _M_rep: Ptr::<std_text_encoding__Rep>::null(),
                _M_id: 0,
            }
        }
    }
}
impl std_text_encoding_aliases_view {
    pub fn begin(this: LvalueRef<Const<Self>>) -> std_text_encoding_aliases_view__Iterator {
        let this = this.const_cast();
        return {
            let __v: Value<std_text_encoding_aliases_view__Iterator> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_text_encoding_aliases_view__Iterator::constructor_2(
                __v.as_pointer(),
                field!(this, _M_begin).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct P {
    #[offset(0)]
    pub a: i32,
    #[offset(8)]
    #[byte_size(32)]
    pub b: Vec<i8>,
    #[offset(40)]
    pub c: f64,
}
impl P {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<P>) {
        let _a0 = _a0.as_pointer();
        field!(this, a).write({ (*_a0.upgrade().deref()).a });
        field!(this, b).write(field!(_a0, b).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, c).write({ (*_a0.upgrade().deref()).c });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, a).write(0_i32);
        field!(this, b).write(vec![0]);
        field!(this, c).write(0_f64);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(t, std_tuple_int__long__unsigned_int_, |t| {
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_tuple_int__long__unsigned_int_::constructor_3_1(
            t.clone(),
            RvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(1)))),
            RvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(2_i64)))),
            RvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(3_u32)))),
        )
    });
    let mut l: i64 = 0_i64;
    {
        let __decomp_36: Ptr<std_tuple_int__long__unsigned_int_> = t.as_pointer();
        let __u0: Ptr<i32> = ({ get_4(LvalueRef::bind((__decomp_36).clone())) }).as_pointer();
        let __u1: Ptr<i64> = ({ get_5(LvalueRef::bind((__decomp_36).clone())) }).as_pointer();
        let __u2: Ptr<u32> = ({ get_6(LvalueRef::bind((__decomp_36).clone())) }).as_pointer();
        {
            let x: Ptr<i32> = (__u0).clone();
            l += (x.read()) as i64;
        }
        {
            let x: Ptr<i64> = (__u1).clone();
            l += x.read();
        }
        {
            let x: Ptr<u32> = (__u2).clone();
            l += (x.read()) as i64;
        }
    }
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(l));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        let __decomp_37: Ptr<std_tuple_int__long__unsigned_int_> = t.as_pointer();
        let __u0: Ptr<i32> = ({ get_4(LvalueRef::bind((__decomp_37).clone())) }).as_pointer();
        let __u1: Ptr<i64> = ({ get_5(LvalueRef::bind((__decomp_37).clone())) }).as_pointer();
        let __u2: Ptr<u32> = ({ get_6(LvalueRef::bind((__decomp_37).clone())) }).as_pointer();
        {
            let x: Ptr<i32> = (__u0).clone();
            {
                {
                    x.with_mut(|__v| *__v = *__v * 2)
                };
                {
                    {
                        let mut __tmp_8 = { x.read() };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_8));
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                    }
                };
            }
        }
        {
            let x: Ptr<i64> = (__u1).clone();
            {
                {
                    x.with_mut(|__v| *__v = *__v * 2_i64)
                };
                {
                    {
                        let mut __tmp_9 = { x.read() };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_9));
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                    }
                };
            }
        }
        {
            let x: Ptr<u32> = (__u2).clone();
            {
                x.write({ (x.read()).wrapping_mul(2_u32) });
                {
                    {
                        let mut __tmp_10 = { x.read() };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_10));
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                    }
                };
            }
        }
    }
    {
        {
            let mut __tmp_11 = {
                ({ get_5(LvalueRef::bind(t.as_pointer())) })
                    .as_pointer()
                    .read()
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_11));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    let p: Value<P> = Rc::new(RefCell::new(P {
        a: 4,
        b: {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"five")).to_c_bytes();
            __bytes.push(0);
            __bytes
        },
        c: 6.5_f64,
    }));
    let _dtor_p = DestroyGuard::new(&p);
    {
        let __decomp_38: Ptr<P> = p.as_pointer();
        {
            let m: Ptr<i32> = field_ptr!(__decomp_38, a);
            {
                {
                    let mut __tmp_12 = { m.read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_12));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
        }
        {
            let m: Ptr<Vec<i8>> = field_ref!(__decomp_38, b).as_pointer();
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes(&(*m.upgrade().deref())))
                    });
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
        }
        {
            let m: Ptr<f64> = field_ptr!(__decomp_38, c);
            {
                {
                    let mut __tmp_13 = { m.read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_13));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
        }
    }
    {
        {
            temporary!(__tmp_14: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let m: Ptr<i32> = temporary!(__tmp_14 = Rc::new(RefCell::new(1)));
            {
                {
                    let mut __tmp_15 = { m.read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_15));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
        }
        {
            temporary!(__tmp_16: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let m: Ptr<f64> = temporary!(__tmp_16 = Rc::new(RefCell::new(2.5_f64)));
            {
                {
                    let mut __tmp_17 = { m.read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_17));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
        }
        {
            let m: Ptr<i8> = Ptr::<i8>::from_string_literal(b"x");
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(m)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
        }
    }
    {
        let __decomp_39: Ptr<std_tuple_int__long__unsigned_int_> = t.as_pointer();
        let __u0: Ptr<i32> = ({ get_4(LvalueRef::bind((__decomp_39).clone())) }).as_pointer();
        let __u1: Ptr<i64> = ({ get_5(LvalueRef::bind((__decomp_39).clone())) }).as_pointer();
        let __u2: Ptr<u32> = ({ get_6(LvalueRef::bind((__decomp_39).clone())) }).as_pointer();
        {
            let mut __instance: i32 = 0;
            'loop_: while __instance < 3 {
                'for_body: {
                    if __instance == 0 {
                        let mut x: i32 = __u0.read();
                        {
                            if x == 4 {
                                break 'loop_;
                            }
                            {
                                {
                                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                        __v.put(::std::mem::size_of::<i32>() as u64)
                                    });
                                };
                                {
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                                }
                            };
                        }
                    } else if __instance == 1 {
                        let mut x: i64 = __u1.read();
                        {
                            if x == 4_i64 {
                                break 'loop_;
                            }
                            {
                                {
                                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                        __v.put(::std::mem::size_of::<i64>() as u64)
                                    });
                                };
                                {
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                                }
                            };
                        }
                    } else if __instance == 2 {
                        let mut x: u32 = __u2.read();
                        {
                            if x == 4_u32 {
                                break 'loop_;
                            }
                            {
                                {
                                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                        __v.put(::std::mem::size_of::<u32>() as u64)
                                    });
                                };
                                {
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put(' ' as i8));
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
            'loop_: while __instance < 4 {
                'for_body: {
                    if __instance == 0 {
                        let x: Value<i32> = Rc::new(RefCell::new(1));
                        {
                            if (*x.borrow()) == 2 {
                                break 'for_body;
                            }
                            switch!(match *x.borrow() {
                                __v if __v == 3 => {
                                    break;
                                }
                                _ => {
                                    {
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put('d' as i8));
                                    };
                                }
                            });
                            {
                                {
                                    let mut __instance: i32 = 0;
                                    'loop_: while __instance < 3 {
                                        'for_body: {
                                            if __instance == 0 {
                                                let y: Value<i32> = Rc::new(RefCell::new(10));
                                                {
                                                    if ((*y.borrow()) == 20) && ((*x.borrow()) == 3)
                                                    {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_18 = {
                                                                {
                                                                    lambda!(
                                                                        {
                                                                            let x: Ptr<i32> =
                                                                                x.as_pointer();
                                                                            let y: Ptr<i32> =
                                                                                y.as_pointer();
                                                                        },
                                                                        || -> i32 {
                                                                            return (x.read())
                                                                                + (y.read());
                                                                        }
                                                                    )
                                                                    .call()
                                                                }
                                                            };
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(__tmp_18)
                                                                },
                                                            );
                                                        };
                                                        {
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(' ' as i8)
                                                                },
                                                            );
                                                        }
                                                    };
                                                }
                                            } else if __instance == 1 {
                                                let y: Value<i32> = Rc::new(RefCell::new(20));
                                                {
                                                    if ((*y.borrow()) == 20) && ((*x.borrow()) == 3)
                                                    {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_19 = {
                                                                {
                                                                    lambda!(
                                                                        {
                                                                            let x: Ptr<i32> =
                                                                                x.as_pointer();
                                                                            let y: Ptr<i32> =
                                                                                y.as_pointer();
                                                                        },
                                                                        || -> i32 {
                                                                            return (x.read())
                                                                                + (y.read());
                                                                        }
                                                                    )
                                                                    .call()
                                                                }
                                                            };
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(__tmp_19)
                                                                },
                                                            );
                                                        };
                                                        {
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(' ' as i8)
                                                                },
                                                            );
                                                        }
                                                    };
                                                }
                                            } else if __instance == 2 {
                                                let y: Value<i32> = Rc::new(RefCell::new(30));
                                                {
                                                    if ((*y.borrow()) == 20) && ((*x.borrow()) == 3)
                                                    {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_20 = {
                                                                {
                                                                    lambda!(
                                                                        {
                                                                            let x: Ptr<i32> =
                                                                                x.as_pointer();
                                                                            let y: Ptr<i32> =
                                                                                y.as_pointer();
                                                                        },
                                                                        || -> i32 {
                                                                            return (x.read())
                                                                                + (y.read());
                                                                        }
                                                                    )
                                                                    .call()
                                                                }
                                                            };
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(__tmp_20)
                                                                },
                                                            );
                                                        };
                                                        {
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(' ' as i8)
                                                                },
                                                            );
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
                    } else if __instance == 1 {
                        let x: Value<i32> = Rc::new(RefCell::new(2));
                        {
                            if (*x.borrow()) == 2 {
                                break 'for_body;
                            }
                            switch!(match *x.borrow() {
                                __v if __v == 3 => {
                                    break;
                                }
                                _ => {
                                    {
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put('d' as i8));
                                    };
                                }
                            });
                            {
                                {
                                    let mut __instance: i32 = 0;
                                    'loop_: while __instance < 3 {
                                        'for_body: {
                                            if __instance == 0 {
                                                let y: Value<i32> = Rc::new(RefCell::new(10));
                                                {
                                                    if ((*y.borrow()) == 20) && ((*x.borrow()) == 3)
                                                    {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_21 = {
                                                                {
                                                                    lambda!(
                                                                        {
                                                                            let x: Ptr<i32> =
                                                                                x.as_pointer();
                                                                            let y: Ptr<i32> =
                                                                                y.as_pointer();
                                                                        },
                                                                        || -> i32 {
                                                                            return (x.read())
                                                                                + (y.read());
                                                                        }
                                                                    )
                                                                    .call()
                                                                }
                                                            };
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(__tmp_21)
                                                                },
                                                            );
                                                        };
                                                        {
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(' ' as i8)
                                                                },
                                                            );
                                                        }
                                                    };
                                                }
                                            } else if __instance == 1 {
                                                let y: Value<i32> = Rc::new(RefCell::new(20));
                                                {
                                                    if ((*y.borrow()) == 20) && ((*x.borrow()) == 3)
                                                    {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_22 = {
                                                                {
                                                                    lambda!(
                                                                        {
                                                                            let x: Ptr<i32> =
                                                                                x.as_pointer();
                                                                            let y: Ptr<i32> =
                                                                                y.as_pointer();
                                                                        },
                                                                        || -> i32 {
                                                                            return (x.read())
                                                                                + (y.read());
                                                                        }
                                                                    )
                                                                    .call()
                                                                }
                                                            };
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(__tmp_22)
                                                                },
                                                            );
                                                        };
                                                        {
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(' ' as i8)
                                                                },
                                                            );
                                                        }
                                                    };
                                                }
                                            } else if __instance == 2 {
                                                let y: Value<i32> = Rc::new(RefCell::new(30));
                                                {
                                                    if ((*y.borrow()) == 20) && ((*x.borrow()) == 3)
                                                    {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_23 = {
                                                                {
                                                                    lambda!(
                                                                        {
                                                                            let x: Ptr<i32> =
                                                                                x.as_pointer();
                                                                            let y: Ptr<i32> =
                                                                                y.as_pointer();
                                                                        },
                                                                        || -> i32 {
                                                                            return (x.read())
                                                                                + (y.read());
                                                                        }
                                                                    )
                                                                    .call()
                                                                }
                                                            };
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(__tmp_23)
                                                                },
                                                            );
                                                        };
                                                        {
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(' ' as i8)
                                                                },
                                                            );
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
                    } else if __instance == 2 {
                        let x: Value<i32> = Rc::new(RefCell::new(3));
                        {
                            if (*x.borrow()) == 2 {
                                break 'for_body;
                            }
                            switch!(match *x.borrow() {
                                __v if __v == 3 => {
                                    break;
                                }
                                _ => {
                                    {
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put('d' as i8));
                                    };
                                }
                            });
                            {
                                {
                                    let mut __instance: i32 = 0;
                                    'loop_: while __instance < 3 {
                                        'for_body: {
                                            if __instance == 0 {
                                                let y: Value<i32> = Rc::new(RefCell::new(10));
                                                {
                                                    if ((*y.borrow()) == 20) && ((*x.borrow()) == 3)
                                                    {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_24 = {
                                                                {
                                                                    lambda!(
                                                                        {
                                                                            let x: Ptr<i32> =
                                                                                x.as_pointer();
                                                                            let y: Ptr<i32> =
                                                                                y.as_pointer();
                                                                        },
                                                                        || -> i32 {
                                                                            return (x.read())
                                                                                + (y.read());
                                                                        }
                                                                    )
                                                                    .call()
                                                                }
                                                            };
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(__tmp_24)
                                                                },
                                                            );
                                                        };
                                                        {
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(' ' as i8)
                                                                },
                                                            );
                                                        }
                                                    };
                                                }
                                            } else if __instance == 1 {
                                                let y: Value<i32> = Rc::new(RefCell::new(20));
                                                {
                                                    if ((*y.borrow()) == 20) && ((*x.borrow()) == 3)
                                                    {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_25 = {
                                                                {
                                                                    lambda!(
                                                                        {
                                                                            let x: Ptr<i32> =
                                                                                x.as_pointer();
                                                                            let y: Ptr<i32> =
                                                                                y.as_pointer();
                                                                        },
                                                                        || -> i32 {
                                                                            return (x.read())
                                                                                + (y.read());
                                                                        }
                                                                    )
                                                                    .call()
                                                                }
                                                            };
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(__tmp_25)
                                                                },
                                                            );
                                                        };
                                                        {
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(' ' as i8)
                                                                },
                                                            );
                                                        }
                                                    };
                                                }
                                            } else if __instance == 2 {
                                                let y: Value<i32> = Rc::new(RefCell::new(30));
                                                {
                                                    if ((*y.borrow()) == 20) && ((*x.borrow()) == 3)
                                                    {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_26 = {
                                                                {
                                                                    lambda!(
                                                                        {
                                                                            let x: Ptr<i32> =
                                                                                x.as_pointer();
                                                                            let y: Ptr<i32> =
                                                                                y.as_pointer();
                                                                        },
                                                                        || -> i32 {
                                                                            return (x.read())
                                                                                + (y.read());
                                                                        }
                                                                    )
                                                                    .call()
                                                                }
                                                            };
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(__tmp_26)
                                                                },
                                                            );
                                                        };
                                                        {
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(' ' as i8)
                                                                },
                                                            );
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
                    } else if __instance == 3 {
                        let x: Value<i32> = Rc::new(RefCell::new(4));
                        {
                            if (*x.borrow()) == 2 {
                                break 'for_body;
                            }
                            switch!(match *x.borrow() {
                                __v if __v == 3 => {
                                    break;
                                }
                                _ => {
                                    {
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put('d' as i8));
                                    };
                                }
                            });
                            {
                                {
                                    let mut __instance: i32 = 0;
                                    'loop_: while __instance < 3 {
                                        'for_body: {
                                            if __instance == 0 {
                                                let y: Value<i32> = Rc::new(RefCell::new(10));
                                                {
                                                    if ((*y.borrow()) == 20) && ((*x.borrow()) == 3)
                                                    {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_27 = {
                                                                {
                                                                    lambda!(
                                                                        {
                                                                            let x: Ptr<i32> =
                                                                                x.as_pointer();
                                                                            let y: Ptr<i32> =
                                                                                y.as_pointer();
                                                                        },
                                                                        || -> i32 {
                                                                            return (x.read())
                                                                                + (y.read());
                                                                        }
                                                                    )
                                                                    .call()
                                                                }
                                                            };
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(__tmp_27)
                                                                },
                                                            );
                                                        };
                                                        {
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(' ' as i8)
                                                                },
                                                            );
                                                        }
                                                    };
                                                }
                                            } else if __instance == 1 {
                                                let y: Value<i32> = Rc::new(RefCell::new(20));
                                                {
                                                    if ((*y.borrow()) == 20) && ((*x.borrow()) == 3)
                                                    {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_28 = {
                                                                {
                                                                    lambda!(
                                                                        {
                                                                            let x: Ptr<i32> =
                                                                                x.as_pointer();
                                                                            let y: Ptr<i32> =
                                                                                y.as_pointer();
                                                                        },
                                                                        || -> i32 {
                                                                            return (x.read())
                                                                                + (y.read());
                                                                        }
                                                                    )
                                                                    .call()
                                                                }
                                                            };
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(__tmp_28)
                                                                },
                                                            );
                                                        };
                                                        {
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(' ' as i8)
                                                                },
                                                            );
                                                        }
                                                    };
                                                }
                                            } else if __instance == 2 {
                                                let y: Value<i32> = Rc::new(RefCell::new(30));
                                                {
                                                    if ((*y.borrow()) == 20) && ((*x.borrow()) == 3)
                                                    {
                                                        break 'loop_;
                                                    }
                                                    {
                                                        {
                                                            let mut __tmp_29 = {
                                                                {
                                                                    lambda!(
                                                                        {
                                                                            let x: Ptr<i32> =
                                                                                x.as_pointer();
                                                                            let y: Ptr<i32> =
                                                                                y.as_pointer();
                                                                        },
                                                                        || -> i32 {
                                                                            return (x.read())
                                                                                + (y.read());
                                                                        }
                                                                    )
                                                                    .call()
                                                                }
                                                            };
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(__tmp_29)
                                                                },
                                                            );
                                                        };
                                                        {
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(' ' as i8)
                                                                },
                                                            );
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
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
    };
    0
}
pub fn advance_by_40(
    it: LvalueRef<Ptr<std_text_encoding__Rep>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let _ptr = it.clone();
        _ptr.write(_ptr.read() + n)
    };
}
pub fn advance_41(it: LvalueRef<Ptr<std_text_encoding__Rep>>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_40(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag)
    };
}
pub fn distance_between_42(
    mut first: Ptr<std_text_encoding__Rep>,
    mut last: Ptr<std_text_encoding__Rep>,
    _a2: RandomAccessIteratorTag,
) -> isize {
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    return (last - first) as i64 as isize;
}
pub fn distance_43(
    mut first: Ptr<std_text_encoding__Rep>,
    mut last: Ptr<std_text_encoding__Rep>,
) -> isize {
    return { distance_between_42(first, last, RandomAccessIteratorTag) };
}
pub fn lower_bound_31(
    mut first: Ptr<std_text_encoding__Rep>,
    mut last: Ptr<std_text_encoding__Rep>,
    value: LvalueRef<Const<i32>>,
) -> Ptr<std_text_encoding__Rep> {
    let value = value.const_cast();
    let mut n: isize = { distance_43((first).clone(), (last).clone()) };
    'loop_: while n > 0_isize {
        let mut half: isize = n / 2_isize;
        let middle: Value<Ptr<std_text_encoding__Rep>> = Rc::new(RefCell::new((first).clone()));
        {
            advance_41(LvalueRef::bind(middle.as_pointer()), half as i64)
        };
        if {
            operator_lt_29(
                LvalueRef::bind({ (*middle.borrow()).clone() }),
                value.read(),
            )
        } {
            (*middle.borrow_mut()).prefix_inc();
            first = (*middle.borrow()).clone();
            n -= half + 1_isize;
        } else {
            n = half;
        }
    }
    return (first).clone();
}
pub fn char_traits_eq_19(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { (a.read()) as i32 } == { (b.read()) as i32 };
}
pub fn char_traits_lt_18(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return { ((a.read()) as u8) as i32 } < { ((b.read()) as u8) as i32 };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn char_traits_copy_17(mut to: Ptr<i8>, mut from: Ptr<i8>, mut n: usize) -> Ptr<i8> {
    {
        let mut i: usize = 0_usize;
        'loop_: while i < n {
            'for_body: {
                elem!(to, i).write(elem!(from, i).read());
            }
            i.prefix_inc();
        }
    }
    return (to).clone();
}
impl Swappable for std_text_encoding_aliases_view__Iterator {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std_text_encoding_aliases_view__Iterator {
    type IndirectionResult = Ptr<i8>;
    fn indirection(a: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let a = a.const_cast();
        { Self::operator_deref(LvalueRef::bind((a).clone())) }
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std_text_encoding_aliases_view__Iterator {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_3(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std_text_encoding_aliases_view__Iterator {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_5(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_text_encoding_aliases_view__Iterator {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_text_encoding_aliases_view__Iterator {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl CopyAssignable for std_tuple_int__long__unsigned_int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__long__unsigned_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__long__unsigned_int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__long__unsigned_int_::move_assign is never defined")
    }
}
::libcc2rs::foreign_function!(nl_langinfo_l_foreign = nl_langinfo_l(a0: i32 , a1: Ptr< CLocale > , ) -> Ptr< i8 > );
pub fn __cpp2rust_init_globals() {
    let _ = begin_7.with(|_| ());
    let _ = end_8.with(|_| ());
    let _ = size_9.with(|_| ());
    let _ = empty_10.with(|_| ());
    let _ = data_11.with(|_| ());
    let _ = cbegin_12.with(|_| ());
    let _ = cend_13.with(|_| ());
    let _ = advance_14.with(|_| ());
    let _ = prev_15.with(|_| ());
    let _ = npos_16.with(|_| ());
    let _ = max_name_length_25.with(|_| ());
    let _ = _S_reps_28.with(|_| ());
}
