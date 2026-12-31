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
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_nullopt_t {}
impl std_nullopt_t {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: i32) {}
}
impl std_optional_int_ {
    pub fn constructor_6_1(this: Ptr<Self>, value: RvalueRef<i32>) {
        let value = value.as_pointer();
        field!(this, value_).write(Ptr::alloc((value.read())));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_optional_int_ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<i32>,
}
impl std_optional_int_ {
    pub fn operator_deref_26(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(this.with(|__s| __s.value_.clone()));
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.value_.clone())).is_null());
    }
}
impl Destructible for std_optional_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.value_.clone()).delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_unusable {}
impl std_cpp2rust_optional_unusable {}
impl std_optional_int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
libcc2rs::shared_static!(
    pub static disable_sized_range_0: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
libcc2rs::shared_static!(
    pub static dynamic_extent_1: Value<usize> = Rc::new(RefCell::new((-1_i32 as usize)));
);
impl std_span_const_int__18446744073709551615_ {
    pub fn constructor_7_1(this: Ptr<Self>, range: LvalueRef<CxxVector<i32>>) {
        let range = range.as_pointer();
        field!(this, data_).write(({ (*range.upgrade().deref()).data() }));
        field!(this, size_).write((*range.upgrade().deref()).size());
        ({ std_span_const_int__18446744073709551615_::__check(this.with(|__s| __s.size_)) });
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
        return this.with(|__s| __s.size_);
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.clone());
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.clone());
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return this
            .with(|__s| __s.data_.clone())
            .offset((this.with(|__s| __s.size_)) as isize);
    }
    fn __check(mut count: usize) {
        {}
    }
}
impl std_span_const_int__18446744073709551615_ {}
pub fn add_3(mut a: i32, mut b: i32) -> i32 {
    return (a + b);
}
pub fn add_4(mut a: f64, mut b: f64) -> f64 {
    return (a + b);
}
pub fn lam_5(mut x: i32) -> i32 {
    return (x + 1);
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
                    std::cmp::Ord::cmp(&(this.with(|__s| __s.a)), &(_a0.with(|__s| __s.a))),
                )));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow());
            }
        }
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(this.with(|__s| __s.b)), &(_a0.with(|__s| __s.b))),
                )));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<V>>) -> bool {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return ({ this.with(|__s| __s.a) } == { _a0.with(|__s| __s.a) })
            && ({ this.with(|__s| __s.b) } == { _a0.with(|__s| __s.b) });
    }
}
pub fn total_6(s: std_span_const_int__18446744073709551615_) -> i32 {
    let s: Value<std_span_const_int__18446744073709551615_> = Rc::new(RefCell::new(s));
    return ({
        accumulate_7(
            ({ std_span_const_int__18446744073709551615_::begin(LvalueRef::bind(s.as_pointer())) }),
            ({ std_span_const_int__18446744073709551615_::end(LvalueRef::bind(s.as_pointer())) }),
            0,
        )
    });
}
pub fn sq_8(mut x: i32) -> i32 {
    return (x * x);
}
libcc2rs::shared_static!(
    pub static gg_9: Value<i32> = Rc::new(RefCell::new(({ sq_8(4) })));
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
        ({ add_3(1, 2,) }),
        ({ add_4(1.5_f64, 2_f64,) }),
        ({ lam_5(3,) })
    );
    let x: Value<V> = Rc::new(RefCell::new(V { a: 1, b: 2 }));
    let y: Value<V> = Rc::new(RefCell::new(V { a: 1, b: 3 }));
    printf!(
        b"%d %d\n",
        (libcc2rs::is_lt(
            ({
                V::operator_cmp(
                    LvalueRef::bind(x.as_pointer()),
                    LvalueRef::bind(y.as_pointer()),
                )
            })
        ) as i32),
        (({
            V::operator_eq(
                LvalueRef::bind(x.as_pointer()),
                LvalueRef::bind(y.as_pointer()),
            )
        }) as i32)
    );
    object!(v, (CxxVector<i32>), |v| CxxVector::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    printf!(
        b"%d %d\n",
        ({
            total_6({
                let __v: Value<std_span_const_int__18446744073709551615_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_span_const_int__18446744073709551615_::constructor_7_1(
                    __v.as_pointer(),
                    LvalueRef::bind(v.as_pointer()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        }),
        gg_9.with(|rc| *rc.borrow())
    );
    let mut e: E = E_B;
    printf!(b"%d\n", ((e == E_A) as i32));
    {
        object!(o, (std_optional_int_), |o| {
            temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_optional_int_::constructor_6_1(
                o.clone(),
                RvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(4)))),
            )
        });
        if ({ std_optional_int_::to_bool(LvalueRef::bind(o.as_pointer())) })
            && ((({ std_optional_int_::operator_deref_26(LvalueRef::bind(o.as_pointer())) })
                .as_pointer()
                .read())
                > 3)
        {
            printf!(b"o\n");
        }
    };
    let mut d: D_10 = D_10 { i: 1, j: 5 };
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
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read());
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
pub struct D_10 {
    #[offset(0)]
    pub i: i32,
    #[offset(4)]
    pub j: i32,
}
impl D_10 {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for D_10 {
    fn default() -> Self {
        { D_10 { i: 1, j: 2 } }
    }
}
pub fn accumulate_7(mut first: Ptr<i32>, mut last: Ptr<i32>, mut init: i32) -> i32 {
    'loop_: while ({ (first).clone() } != { (last).clone() }) {
        'for_body: {
            init = ({ init } + { (first.read()) });
        }
        first.prefix_inc();
    }
    return init;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_optional_int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_int_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = disable_sized_range_0.with(|_| ());
    let _ = dynamic_extent_1.with(|_| ());
    let _ = gg_9.with(|_| ());
}
