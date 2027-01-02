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
#[byte_size(4)]
pub struct Degrees {
    #[offset(0)]
    pub value: i32,
}
impl Degrees {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, value).write(v);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Counter {
    #[offset(0)]
    pub hits: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Tally {
    #[offset(0)]
    pub seen: i32,
    #[offset(4)]
    pub mutated: bool,
}
impl Tally {
    pub fn operator_assign_1(this: LvalueRef<Self>, c: LvalueRef<Counter>) -> LvalueRef<Tally> {
        let this = this.as_pointer();
        let c = c.as_pointer();
        let __rhs = field!(c, hits).with_mut(|__v| __v.postfix_inc());
        field!(this, seen).write(__rhs);
        field!(this, mutated).write(true);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_2(
        this: LvalueRef<Self>,
        c: LvalueRef<Const<Counter>>,
    ) -> LvalueRef<Tally> {
        let this = this.as_pointer();
        let c = c.const_cast();
        field!(this, seen).write(field!(c, hits).read());
        field!(this, mutated).write(false);
        return LvalueRef::bind((this).clone());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Tally {
    fn default() -> Self {
        {
            Tally {
                seen: 0,
                mutated: false,
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let input: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    let output: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..3).map(|_| 0_i32).collect::<Box<[i32]>>()));
    {
        temporary!(__tmp_0: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<Ptr<i32>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __first = (temporary!(__tmp_0 = Rc::new(RefCell::new(input.decay()))))
                    .bind_parameter_object();
                let __last = (temporary!(
                    __tmp_1 = Rc::new(RefCell::new(input.decay().offset((3) as isize)))
                ))
                .bind_parameter_object();
                let __out = (temporary!(__tmp_2 = Rc::new(RefCell::new(output.decay()))))
                    .bind_parameter_object();
                while NotEqualComparable::is_not_equal(
                    __first.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) {
                    <i32 as AssignableFrom<_>>::assign_from(
                        Indirection::indirection(__out.as_pointer().bind_lvalue_const()),
                        Indirection::indirection(__first.as_pointer().bind_lvalue_const()),
                    );
                    PrefixIncrement::prefix_increment(__first.as_pointer().bind_lvalue());
                    PrefixIncrement::prefix_increment(__out.as_pointer().bind_lvalue());
                }
                Constructor::construct(__v.as_pointer(), (__out.as_pointer().bind_rvalue(),));
            };
        }
    };
    object!(mut widened, CxxVector<i64>, |widened| CxxVector::construct(
        widened,
        (3_usize, 0_i64)
    ));
    {
        temporary!(__tmp_3: Value<RandomAccessIterator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i64>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_3 = Rc::new(RefCell::new((widened).begin())));
                copy_0(
                    __v.as_pointer(),
                    input.decay(),
                    input.decay().offset((3) as isize),
                    ParameterObject::bind(__tmp_3.as_pointer()),
                )
            };
        }
    };
    assert!(
        (((widened).element(0_usize).read()) == 1_i64)
            && (((widened).element(2_usize).read()) == 3_i64)
    );
    object!(mut constructed, CxxVector<Degrees>, |constructed| {
        CxxVector::construct(
            constructed,
            (3_usize, {
                let __v: Value<Degrees> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Degrees::constructor_1(__v.as_pointer(), 0);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }),
        )
    });
    {
        temporary!(__tmp_4: Value<RandomAccessIterator<Degrees> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<Degrees>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_4 = Rc::new(RefCell::new((constructed).begin())));
                copy_1(
                    __v.as_pointer(),
                    input.decay(),
                    input.decay().offset((3) as isize),
                    ParameterObject::bind(__tmp_4.as_pointer()),
                )
            };
        }
    };
    assert!(
        (field!((constructed).element(0_usize), value).read() == 1)
            && (field!((constructed).element(2_usize), value).read() == 3)
    );
    let wide: Value<Box<[i64]>> = Rc::new(RefCell::new(Box::<[_]>::from([7_i64, 8_i64])));
    object!(mut floating, CxxVector<f64>, |floating| {
        CxxVector::construct(floating, (2_usize, 0_f64))
    });
    {
        temporary!(__tmp_5: Value<RandomAccessIterator<f64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<f64>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_5 = Rc::new(RefCell::new((floating).begin())));
                copy_2(
                    __v.as_pointer(),
                    wide.decay(),
                    wide.decay().offset((2) as isize),
                    ParameterObject::bind(__tmp_5.as_pointer()),
                )
            };
        }
    };
    assert!(((floating).element(1_usize).read()) == 8_f64);
    let counters: Value<Box<[Counter]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Counter { hits: 1 },
        Counter { hits: 2 },
    ])));
    object!(mut tallies, CxxVector<Tally>, |tallies| {
        CxxVector::construct(tallies, (2_usize,))
    });
    {
        temporary!(__tmp_6: Value<RandomAccessIterator<Tally> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<Tally>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_6 = Rc::new(RefCell::new((tallies).begin())));
                copy_3(
                    __v.as_pointer(),
                    counters.decay(),
                    counters.decay().offset((2) as isize),
                    ParameterObject::bind(__tmp_6.as_pointer()),
                )
            };
        }
    };
    assert!(
        (field!((tallies).element(0_usize), mutated).read())
            && (field!((tallies).element(1_usize), seen).read() == 2)
            && ({ (*counters.borrow())[(1) as usize].hits } == 3)
    );
    let mut const_counters: Ptr<Counter> = counters.decay();
    {
        temporary!(__tmp_7: Value<RandomAccessIterator<Tally> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<Tally>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_7 = Rc::new(RefCell::new((tallies).begin())));
                copy_4(
                    __v.as_pointer(),
                    (const_counters).clone(),
                    const_counters.offset((2) as isize),
                    ParameterObject::bind(__tmp_7.as_pointer()),
                )
            };
        }
    };
    assert!(
        (!(field!((tallies).element(0_usize), mutated).read()))
            && (field!((tallies).element(1_usize), seen).read() == 3)
            && ({ (*counters.borrow())[(1) as usize].hits } == 3)
    );
    return 0;
}
pub fn copy_0(
    __return: Ptr<RandomAccessIterator<i64>>,
    mut first: Ptr<i32>,
    mut last: Ptr<i32>,
    out: ParameterObject<RandomAccessIterator<i64>>,
) {
    let out = out.as_pointer();
    'loop_: while { (first).clone() } != { (last).clone() } {
        'for_body: {
            (Indirection::indirection(((out).clone()).bind_lvalue_const()))
                .as_pointer()
                .write((first.read()) as i64);
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        first.prefix_inc();
    }
    Constructor::construct(__return.clone(), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn copy_1(
    __return: Ptr<RandomAccessIterator<Degrees>>,
    mut first: Ptr<i32>,
    mut last: Ptr<i32>,
    out: ParameterObject<RandomAccessIterator<Degrees>>,
) {
    let out = out.as_pointer();
    'loop_: while { (first).clone() } != { (last).clone() } {
        'for_body: {
            let __rhs = {
                let __v: Value<Degrees> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Degrees::constructor_1(__v.as_pointer(), first.read());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            (Indirection::indirection(((out).clone()).bind_lvalue_const()))
                .as_pointer()
                .write(__rhs);
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        first.prefix_inc();
    }
    Constructor::construct(__return.clone(), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn copy_2(
    __return: Ptr<RandomAccessIterator<f64>>,
    mut first: Ptr<i64>,
    mut last: Ptr<i64>,
    out: ParameterObject<RandomAccessIterator<f64>>,
) {
    let out = out.as_pointer();
    'loop_: while { (first).clone() } != { (last).clone() } {
        'for_body: {
            (Indirection::indirection(((out).clone()).bind_lvalue_const()))
                .as_pointer()
                .write((first.read()) as f64);
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        first.prefix_inc();
    }
    Constructor::construct(__return.clone(), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn copy_3(
    __return: Ptr<RandomAccessIterator<Tally>>,
    mut first: Ptr<Counter>,
    mut last: Ptr<Counter>,
    out: ParameterObject<RandomAccessIterator<Tally>>,
) {
    let out = out.as_pointer();
    'loop_: while { (first).clone() } != { (last).clone() } {
        'for_body: {
            Tally::operator_assign_1(
                LvalueRef::bind(
                    (Indirection::indirection(((out).clone()).bind_lvalue_const())).as_pointer(),
                ),
                LvalueRef::bind((first).clone()),
            );
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        first.prefix_inc();
    }
    Constructor::construct(__return.clone(), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn copy_4(
    __return: Ptr<RandomAccessIterator<Tally>>,
    mut first: Ptr<Counter>,
    mut last: Ptr<Counter>,
    out: ParameterObject<RandomAccessIterator<Tally>>,
) {
    let out = out.as_pointer();
    'loop_: while { (first).clone() } != { (last).clone() } {
        'for_body: {
            Tally::operator_assign_2(
                LvalueRef::bind(
                    (Indirection::indirection(((out).clone()).bind_lvalue_const())).as_pointer(),
                ),
                LvalueRef::bind((first).clone()),
            );
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        first.prefix_inc();
    }
    Constructor::construct(__return.clone(), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn allocator_allocate_5(
    self_: LvalueRef<CxxAllocator<i64>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i64> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i64> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_6(
    self_: LvalueRef<CxxAllocator<Degrees>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Degrees> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Degrees> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_7(
    self_: LvalueRef<CxxAllocator<f64>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<f64> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<f64> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_8(
    self_: LvalueRef<CxxAllocator<Tally>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Tally> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Tally> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_9(_a0: LvalueRef<Const<CxxAllocator<i64>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i64>() as u64) as usize;
}
pub fn allocator_max_size_10(_a0: LvalueRef<Const<CxxAllocator<Degrees>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(4usize as u64)
        as usize;
}
pub fn allocator_max_size_11(_a0: LvalueRef<Const<CxxAllocator<f64>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<f64>() as u64) as usize;
}
pub fn allocator_max_size_12(_a0: LvalueRef<Const<CxxAllocator<Tally>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_construct_13(
    _a0: LvalueRef<CxxAllocator<i64>>,
    mut object: Ptr<i64>,
    args: LvalueRef<Const<i64>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_14(
    _a0: LvalueRef<CxxAllocator<Degrees>>,
    mut object: Ptr<Degrees>,
    args: LvalueRef<Const<Degrees>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Degrees>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_15(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: Ptr<f64>,
    args: LvalueRef<Const<f64>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<f64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_16(_a0: LvalueRef<CxxAllocator<Tally>>, mut object: Ptr<Tally>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Tally>();
        (__p.clone()).write(<Tally>::default());
        __p
    };
}
pub fn allocator_construct_17(
    _a0: LvalueRef<CxxAllocator<i64>>,
    mut object: Ptr<i64>,
    args: RvalueRef<i64>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_18(
    _a0: LvalueRef<CxxAllocator<Degrees>>,
    mut object: Ptr<Degrees>,
    args: RvalueRef<Degrees>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Degrees>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_19(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: Ptr<f64>,
    args: RvalueRef<f64>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<f64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_destroy_20(_a0: LvalueRef<CxxAllocator<i64>>, mut object: Ptr<i64>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_21(_a0: LvalueRef<CxxAllocator<Degrees>>, mut object: Ptr<Degrees>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_22(_a0: LvalueRef<CxxAllocator<f64>>, mut object: Ptr<f64>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_23(_a0: LvalueRef<CxxAllocator<Tally>>, mut object: Ptr<Tally>) {
    let _a0 = _a0.as_pointer();
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Degrees {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<()> for Tally {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Degrees {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
