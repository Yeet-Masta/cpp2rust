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
pub struct std_in_place_t {}
thread_local!(
    pub static in_place_0: Value<std_in_place_t> =
        Rc::new(RefCell::new(<std_in_place_t>::default()));
);
thread_local!(
    pub static in_place_index_1: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_nullopt_t {}
impl std_nullopt_t {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: i32) {}
}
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
thread_local!(
    static trivial__3: Value<bool> = Rc::new(RefCell::new(true));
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
    pub fn operator_deref_25(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (anon_2::value_(field_ptr!(field_ptr!(this, __base), anon_2))).clone(),
        );
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(field!(this, __base), has_value_).read();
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
    pub static cpp2rust_is_trivial_optional_4: Value<bool> =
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
        field!(this, anon_2).write({
            let __u: Value<anon_2> =
                Rc::new(RefCell::new(<anon_2 as ZeroInitialization>::zero_init()));
            anon_2::value_(__u.as_pointer()).write(args.read());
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
pub struct anon_2 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl anon_2 {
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
    pub anon_2: anon_2,
    #[offset(4)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_int__true_ {}
impl std_optional_int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_int_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i32>,
}
impl std_reverse_iterator_const_int_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_int_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
thread_local!(
    pub static disable_sized_range_10: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static disable_sized_range_11: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static enable_borrowed_range_12: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static dynamic_extent_13: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
impl std_span_const_int__18446744073709551615_ {
    pub fn constructor_7_1(this: Ptr<Self>, range: LvalueRef<CxxVector<i32>>) {
        let range = range.as_pointer();
        field!(this, data_).write({ (*range.upgrade().deref()).data() });
        field!(this, size_).write((*range.upgrade().deref()).size());
        {
            std_span_const_int__18446744073709551615_::__check(field!(this, size_).read())
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_span_const_int__18446744073709551615_ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    size_: usize,
}
impl std_span_const_int__18446744073709551615_ {
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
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
    fn __check(mut count: usize) {
        {}
    }
}
impl std_span_const_int__18446744073709551615_ {}
pub fn add_15(mut a: i32, mut b: i32) -> i32 {
    return a + b;
}
pub fn add_16(mut a: f64, mut b: f64) -> f64 {
    return a + b;
}
pub fn lam_17(mut x: i32) -> i32 {
    return x + 1;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct V {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
impl V {
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<V>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(field!(this, a).read()), &(field!(_a0, a).read())),
                )));
            if !(libcc2rs::is_eq({ *cmp.borrow() })) {
                return *cmp.borrow();
            }
        }
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(field!(this, b).read()), &(field!(_a0, b).read())),
                )));
            if !(libcc2rs::is_eq({ *cmp.borrow() })) {
                return *cmp.borrow();
            }
        }
        return *libcc2rs::strong_ordering_equal().upgrade().deref();
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<V>>) -> bool {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return ({ field!(this, a).read() } == { field!(_a0, a).read() })
            && ({ field!(this, b).read() } == { field!(_a0, b).read() });
    }
}
pub fn total_18(s: std_span_const_int__18446744073709551615_) -> i32 {
    let s: Value<std_span_const_int__18446744073709551615_> = Rc::new(RefCell::new(s));
    return {
        accumulate_19(
            { std_span_const_int__18446744073709551615_::begin(LvalueRef::bind(s.as_pointer())) },
            { std_span_const_int__18446744073709551615_::end(LvalueRef::bind(s.as_pointer())) },
            0,
        )
    };
}
pub fn sq_20(mut x: i32) -> i32 {
    return x * x;
}
thread_local!(
    pub static gg_21: Value<i32> = Rc::new(RefCell::new({ sq_20(4) }));
);
pub type E = i32;
pub const E_A: E = 0;
pub const E_B: E = 1;
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(
        b"%d %g %d\n",
        { add_15(1, 2,) },
        { add_16(1.5_f64, 2_f64,) },
        { lam_17(3,) }
    );
    let x: Value<V> = Rc::new(RefCell::new(V { a: 1, b: 2 }));
    let y: Value<V> = Rc::new(RefCell::new(V { a: 1, b: 3 }));
    printf!(
        b"%d %d\n",
        libcc2rs::is_lt({
            V::operator_cmp(
                LvalueRef::bind(x.as_pointer()),
                LvalueRef::bind(y.as_pointer()),
            )
        }) as i32,
        ({
            V::operator_eq(
                LvalueRef::bind(x.as_pointer()),
                LvalueRef::bind(y.as_pointer()),
            )
        }) as i32
    );
    object!(v, CxxVector<i32>, |v| CxxVector::construct(
        v.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    printf!(
        b"%d %d\n",
        {
            total_18({
                let __v: Value<std_span_const_int__18446744073709551615_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_span_const_int__18446744073709551615_::constructor_7_1(
                    __v.as_pointer(),
                    LvalueRef::bind(v.as_pointer()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        },
        gg_21.with(|rc| *rc.borrow())
    );
    let mut e: E = E_B;
    printf!(b"%d\n", (e == E_A) as i32);
    {
        object!(o, std_optional_int_, |o| {
            temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_optional_int_::constructor_6_1(
                o.clone(),
                RvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(4)))),
            )
        });
        if ({ std_optional_int_::to_bool(LvalueRef::bind(o.as_pointer())) })
            && ((({ std_optional_int_::operator_deref_25(LvalueRef::bind(o.as_pointer())) })
                .as_pointer()
                .read())
                > 3)
        {
            printf!(b"o\n");
        }
    };
    let mut d: D_22 = D_22 { i: 1, j: 5 };
    printf!(b"%d%d\n", d.i, d.j);
    {
        let mut s: i32 = 0;
        let __begin1: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new((*v.borrow()).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((*v.borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut q: i32 =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read();
            s += q;
            printf!(b"%d ", s);
        }
    }
    printf!(b"\n");
    0
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct D_22 {
    #[offset(0)]
    pub i: i32,
    #[offset(4)]
    pub j: i32,
}
impl D_22 {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for D_22 {
    fn default() -> Self {
        { D_22 { i: 1, j: 2 } }
    }
}
pub fn accumulate_19(mut first: Ptr<i32>, mut last: Ptr<i32>, mut init: i32) -> i32 {
    'loop_: while { (first).clone() } != { (last).clone() } {
        'for_body: {
            init = { init } + { first.read() };
        }
        first.prefix_inc();
    }
    return init;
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
pub fn __cpp2rust_init_globals() {
    let _ = in_place_0.with(|_| ());
    let _ = in_place_index_1.with(|_| ());
    let _ = trivial__3.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_4.with(|_| ());
    let _ = disable_sized_range_10.with(|_| ());
    let _ = disable_sized_range_11.with(|_| ());
    let _ = enable_borrowed_range_12.with(|_| ());
    let _ = dynamic_extent_13.with(|_| ());
    let _ = gg_21.with(|_| ());
}
