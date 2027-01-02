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
pub struct std_in_place_t {
    __empty: EmptyObject,
}
pub static mut in_place_0: std::cell::LazyCell<std_in_place_t> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_t>::default() });
pub static mut in_place_index_1: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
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
static mut trivial__3: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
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
    pub unsafe fn operator_deref_25(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_optional_int_;
        return LvalueRef::bind(&mut (*this).__base.anon_2.value_);
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_optional_int_;
        return (*this).__base.has_value_;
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
pub static mut cpp2rust_is_trivial_optional_4: std::cell::LazyCell<bool> =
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
        (&raw mut (*this).anon_2).write(anon_2 { value_: (*args) });
        (&raw mut (*this).has_value_).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_2 {
    pub none_: libc::c_char,
    pub value_: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_storage_int__true_ {
    pub anon_2: anon_2,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_int__true_ {}
impl std_optional_int_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_const_int_ptr_ {
    base_: *const i32,
}
impl std_reverse_iterator_const_int_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_int_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub static mut disable_sized_range_10: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut disable_sized_range_11: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut enable_borrowed_range_12: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut dynamic_extent_13: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
impl std_span_const_int__18446744073709551615_ {
    pub unsafe fn constructor_7_1(this: *mut Self, range: LvalueRef<CxxVector<i32>>) {
        let range = range.as_ptr() as *mut CxxVector<i32>;
        (&raw mut (*this).data_).write(((*range).data()).cast_const());
        (&raw mut (*this).size_).write((*range).size());
        std_span_const_int__18446744073709551615_::__check((*this).size_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_span_const_int__18446744073709551615_ {
    data_: *const i32,
    size_: usize,
}
impl std_span_const_int__18446744073709551615_ {
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_span_const_int__18446744073709551615_;
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr() as *const std_span_const_int__18446744073709551615_;
        return (*this).data_;
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr() as *const std_span_const_int__18446744073709551615_;
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr() as *const std_span_const_int__18446744073709551615_;
        return (*this).data_.offset(((*this).size_) as isize);
    }
    unsafe fn __check(mut count: usize) {
        {}
    }
}
impl std_span_const_int__18446744073709551615_ {}
pub unsafe fn add_15(mut a: i32, mut b: i32) -> i32 {
    return (a) + (b);
}
pub unsafe fn add_16(mut a: f64, mut b: f64) -> f64 {
    return (a) + (b);
}
pub unsafe fn lam_17(mut x: i32) -> i32 {
    return (x) + (1);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct V {
    pub a: i32,
    pub b: i32,
}
impl V {
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<V>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_ptr() as *const V;
        let _a0 = _a0.as_ptr() as *const V;
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).a), &((*_a0).a)));
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).b), &((*_a0).b)));
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<V>>) -> bool {
        let this = this.as_ptr() as *const V;
        let _a0 = _a0.as_ptr() as *const V;
        return (((*this).a) == ((*_a0).a)) && (((*this).b) == ((*_a0).b));
    }
}
pub unsafe fn total_18(mut s: std_span_const_int__18446744073709551615_) -> i32 {
    return {
        let _first: *const i32 =
            std_span_const_int__18446744073709551615_::begin(LvalueRef::bind(&raw const s));
        let _last: *const i32 =
            std_span_const_int__18446744073709551615_::end(LvalueRef::bind(&raw const s));
        accumulate_19(_first, _last, 0)
    };
}
pub unsafe fn sq_20(mut x: i32) -> i32 {
    return (x) * (x);
}
pub static mut gg_21: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { sq_20(4) });
pub type E = i32;
pub const E_A: E = 0;
pub const E_B: E = 1;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(
        c"%d %g %d\n".as_ptr() as *const libc::c_char,
        add_15(1, 2),
        add_16(1.5_f64, 2_f64),
        lam_17(3),
    );
    let mut x: V = V { a: 1, b: 2 };
    let mut y: V = V { a: 1, b: 3 };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        libcc2rs::is_lt(V::operator_cmp(
            LvalueRef::bind(&raw const x),
            LvalueRef::bind(&y),
        )) as i32,
        V::operator_eq(LvalueRef::bind(&raw const x), LvalueRef::bind(&y)) as i32,
    );
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([1, 2, 3,]) as *const i32, 3)))
                .bind_parameter_object(),
        )
    ));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        total_18({
            let mut __v: std_span_const_int__18446744073709551615_ =
                ZeroInitialization::zero_init();
            std_span_const_int__18446744073709551615_::constructor_7_1(
                &raw mut __v,
                LvalueRef::bind(&mut v),
            );
            __v
        }),
        *std::cell::LazyCell::force_mut(&mut *&raw mut gg_21),
    );
    let mut e: E = E_B;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((e) == (E_A)) as i32,
    );
    {
        object!(o, std_optional_int_, |o| {
            temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
            std_optional_int_::constructor_6_1(o, RvalueRef::bind(temporary!(__tmp_0 = 4)))
        });
        if (std_optional_int_::to_bool(LvalueRef::bind(&raw const o)))
            && ((*((std_optional_int_::operator_deref_25(LvalueRef::bind(&raw mut o))).as_ptr()
                as *mut i32))
                > (3))
        {
            libc::printf(c"o\n".as_ptr() as *const libc::c_char);
        }
    };
    let mut d: D_22 = D_22 { i: 1, j: 5 };
    libc::printf(c"%d%d\n".as_ptr() as *const libc::c_char, d.i, d.j);
    {
        let mut s: i32 = 0;
        let mut __begin1: RandomAccessIterator<i32> = (v).begin();
        let mut __end1: RandomAccessIterator<i32> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut q: i32 = *((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut i32);
            s += q;
            libc::printf(c"%d ".as_ptr() as *const libc::c_char, s);
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    0
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct D_22 {
    pub i: i32,
    pub j: i32,
}
impl D_22 {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for D_22 {
    fn default() -> Self {
        unsafe { D_22 { i: 1, j: 2 } }
    }
}
pub unsafe fn accumulate_19(mut first: *const i32, mut last: *const i32, mut init: i32) -> i32 {
    'loop_: while (first) != (last) {
        'for_body: {
            init = (init) + (*first);
        }
        first.prefix_inc();
    }
    return init;
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_0);
    std::cell::LazyCell::force(&*&raw const in_place_index_1);
    std::cell::LazyCell::force(&*&raw const trivial__3);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_4);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_10);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_11);
    std::cell::LazyCell::force(&*&raw const enable_borrowed_range_12);
    std::cell::LazyCell::force(&*&raw const dynamic_extent_13);
    std::cell::LazyCell::force(&*&raw const gg_21);
}
