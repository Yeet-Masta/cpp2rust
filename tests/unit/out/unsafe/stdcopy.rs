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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Degrees {
    pub value: i32,
}
impl Degrees {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Counter {
    pub hits: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Tally {
    pub seen: i32,
    pub mutated: bool,
}
impl Tally {
    pub unsafe fn operator_assign_1(
        this: LvalueRef<Self>,
        c: LvalueRef<Counter>,
    ) -> LvalueRef<Tally> {
        let this = this.as_ptr() as *mut Tally;
        let c = c.as_ptr() as *mut Counter;
        (*this).seen = (*c).hits.postfix_inc();
        (*this).mutated = true;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_2(
        this: LvalueRef<Self>,
        c: LvalueRef<Const<Counter>>,
    ) -> LvalueRef<Tally> {
        let this = this.as_ptr() as *mut Tally;
        let c = c.as_ptr() as *const Counter;
        (*this).seen = (*c).hits;
        (*this).mutated = false;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Tally {
    fn default() -> Self {
        unsafe {
            Tally {
                seen: 0,
                mutated: false,
            }
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut input: [i32; 3] = [1, 2, 3];
    let mut output: [i32; 3] = [0_i32; 3];
    {
        temporary!(__tmp_0: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_1: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_2: *mut i32 = ZeroInitialization::zero_init());
        {
            let mut __v: *mut i32 = ZeroInitialization::zero_init();
            {
                let __first = (temporary!(__tmp_0 = input.as_mut_ptr()))
                    .bind_parameter_object()
                    .as_ptr();
                let __last = (temporary!(__tmp_1 = input.as_mut_ptr().offset((3) as isize)))
                    .bind_parameter_object()
                    .as_ptr();
                let __out = (temporary!(__tmp_2 = output.as_mut_ptr()))
                    .bind_parameter_object()
                    .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __first.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    <i32 as AssignableFrom<_>>::assign_from(
                        Indirection::indirection(__out.bind_lvalue_const()),
                        Indirection::indirection(__first.bind_lvalue_const()),
                    );
                    PrefixIncrement::prefix_increment(__first.bind_lvalue());
                    PrefixIncrement::prefix_increment(__out.bind_lvalue());
                }
                Constructor::construct(&raw mut __v, (__out.bind_rvalue(),));
            };
        }
    };
    object!(widened, CxxVector<i64>, |widened| Constructor::construct(
        widened,
        (3_usize, (&mut (0_i64)).bind_lvalue_const())
    ));
    {
        temporary!(__tmp_3: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i64> = ZeroInitialization::zero_init();
            {
                let _first: *mut i32 = input.as_mut_ptr();
                let _last: *mut i32 = input.as_mut_ptr().offset((3) as isize);
                temporary!(__tmp_3 = (widened).begin());
                copy_0(
                    &raw mut __v,
                    _first,
                    _last,
                    ParameterObject::bind(&mut __tmp_3),
                )
            };
        }
    };
    assert!(
        ((*(widened).element(0_usize)) == (1_i64)) && ((*(widened).element(2_usize)) == (3_i64))
    );
    object!(constructed, CxxVector<Degrees>, |constructed| {
        temporary!(__tmp_4: Degrees = ZeroInitialization::zero_init());
        Constructor::construct(
            constructed,
            (
                3_usize,
                (temporary!(__tmp_4, Degrees::constructor_1(&raw mut __tmp_4, 0)))
                    .bind_lvalue_const(),
            ),
        )
    });
    {
        temporary!(__tmp_5: RandomAccessIterator<Degrees> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<Degrees> = ZeroInitialization::zero_init();
            {
                let _first: *mut i32 = input.as_mut_ptr();
                let _last: *mut i32 = input.as_mut_ptr().offset((3) as isize);
                temporary!(__tmp_5 = (constructed).begin());
                copy_1(
                    &raw mut __v,
                    _first,
                    _last,
                    ParameterObject::bind(&mut __tmp_5),
                )
            };
        }
    };
    assert!(
        (((*(constructed).element(0_usize)).value) == (1))
            && (((*(constructed).element(2_usize)).value) == (3))
    );
    let mut wide: [i64; 2] = [7_i64, 8_i64];
    object!(floating, CxxVector<f64>, |floating| Constructor::construct(
        floating,
        (2_usize, (&mut (0_f64)).bind_lvalue_const())
    ));
    {
        temporary!(__tmp_6: RandomAccessIterator<f64> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<f64> = ZeroInitialization::zero_init();
            {
                let _first: *mut i64 = wide.as_mut_ptr();
                let _last: *mut i64 = wide.as_mut_ptr().offset((2) as isize);
                temporary!(__tmp_6 = (floating).begin());
                copy_2(
                    &raw mut __v,
                    _first,
                    _last,
                    ParameterObject::bind(&mut __tmp_6),
                )
            };
        }
    };
    assert!((*(floating).element(1_usize)) == (8_f64));
    let mut counters: [Counter; 2] = [Counter { hits: 1 }, Counter { hits: 2 }];
    object!(tallies, CxxVector<Tally>, |tallies| Constructor::construct(
        tallies,
        (2_usize,)
    ));
    {
        temporary!(__tmp_7: RandomAccessIterator<Tally> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<Tally> = ZeroInitialization::zero_init();
            {
                let _first: *mut Counter = counters.as_mut_ptr();
                let _last: *mut Counter = counters.as_mut_ptr().offset((2) as isize);
                temporary!(__tmp_7 = (tallies).begin());
                copy_3(
                    &raw mut __v,
                    _first,
                    _last,
                    ParameterObject::bind(&mut __tmp_7),
                )
            };
        }
    };
    assert!(
        ((*(tallies).element(0_usize)).mutated)
            && (((*(tallies).element(1_usize)).seen) == (2))
            && ((counters[(1) as usize].hits) == (3))
    );
    let mut const_counters: *const Counter = (counters.as_mut_ptr()).cast_const();
    {
        temporary!(__tmp_8: RandomAccessIterator<Tally> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<Tally> = ZeroInitialization::zero_init();
            {
                let _first: *const Counter = const_counters;
                let _last: *const Counter = const_counters.offset((2) as isize);
                temporary!(__tmp_8 = (tallies).begin());
                copy_4(
                    &raw mut __v,
                    _first,
                    _last,
                    ParameterObject::bind(&mut __tmp_8),
                )
            };
        }
    };
    assert!(
        (!((*(tallies).element(0_usize)).mutated))
            && (((*(tallies).element(1_usize)).seen) == (3))
            && ((counters[(1) as usize].hits) == (3))
    );
    return 0;
}
pub unsafe fn copy_0(
    __return: *mut RandomAccessIterator<i64>,
    mut first: *mut i32,
    mut last: *mut i32,
    out: ParameterObject<RandomAccessIterator<i64>>,
) {
    let out = out.as_ptr() as *mut RandomAccessIterator<i64>;
    'loop_: while (first) != (last) {
        'for_body: {
            (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i64)) =
                (*first) as i64;
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        first.prefix_inc();
    }
    Constructor::construct(__return, ((out).bind_rvalue(),));
    return;
}
pub unsafe fn copy_1(
    __return: *mut RandomAccessIterator<Degrees>,
    mut first: *mut i32,
    mut last: *mut i32,
    out: ParameterObject<RandomAccessIterator<Degrees>>,
) {
    let out = out.as_ptr() as *mut RandomAccessIterator<Degrees>;
    'loop_: while (first) != (last) {
        'for_body: {
            (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut Degrees)) = {
                let mut __v: Degrees = ZeroInitialization::zero_init();
                Degrees::constructor_1(&raw mut __v, *first);
                __v
            };
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        first.prefix_inc();
    }
    Constructor::construct(__return, ((out).bind_rvalue(),));
    return;
}
pub unsafe fn copy_2(
    __return: *mut RandomAccessIterator<f64>,
    mut first: *mut i64,
    mut last: *mut i64,
    out: ParameterObject<RandomAccessIterator<f64>>,
) {
    let out = out.as_ptr() as *mut RandomAccessIterator<f64>;
    'loop_: while (first) != (last) {
        'for_body: {
            (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut f64)) =
                (*first) as f64;
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        first.prefix_inc();
    }
    Constructor::construct(__return, ((out).bind_rvalue(),));
    return;
}
pub unsafe fn copy_3(
    __return: *mut RandomAccessIterator<Tally>,
    mut first: *mut Counter,
    mut last: *mut Counter,
    out: ParameterObject<RandomAccessIterator<Tally>>,
) {
    let out = out.as_ptr() as *mut RandomAccessIterator<Tally>;
    'loop_: while (first) != (last) {
        'for_body: {
            Tally::operator_assign_1(
                LvalueRef::bind(
                    &raw mut (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr()
                        as *mut Tally)),
                ),
                LvalueRef::bind(&mut (*first)),
            );
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        first.prefix_inc();
    }
    Constructor::construct(__return, ((out).bind_rvalue(),));
    return;
}
pub unsafe fn copy_4(
    __return: *mut RandomAccessIterator<Tally>,
    mut first: *const Counter,
    mut last: *const Counter,
    out: ParameterObject<RandomAccessIterator<Tally>>,
) {
    let out = out.as_ptr() as *mut RandomAccessIterator<Tally>;
    'loop_: while (first) != (last) {
        'for_body: {
            Tally::operator_assign_2(
                LvalueRef::bind(
                    &raw mut (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr()
                        as *mut Tally)),
                ),
                LvalueRef::bind(&(*first)),
            );
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        first.prefix_inc();
    }
    Constructor::construct(__return, ((out).bind_rvalue(),));
    return;
}
pub unsafe fn allocator_allocate_5(
    self_: LvalueRef<CxxAllocator<i64>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i64 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i64>;
    return <CxxAllocator<i64> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_6(
    self_: LvalueRef<CxxAllocator<Degrees>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Degrees {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Degrees>;
    return <CxxAllocator<Degrees> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_7(
    self_: LvalueRef<CxxAllocator<f64>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut f64 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<f64>;
    return <CxxAllocator<f64> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_8(
    self_: LvalueRef<CxxAllocator<Tally>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Tally {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Tally>;
    return <CxxAllocator<Tally> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_9(_a0: LvalueRef<Const<CxxAllocator<i64>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i64>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i64>() as u64) as usize;
}
pub unsafe fn allocator_max_size_10(_a0: LvalueRef<Const<CxxAllocator<Degrees>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Degrees>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Degrees>() as u64) as usize;
}
pub unsafe fn allocator_max_size_11(_a0: LvalueRef<Const<CxxAllocator<f64>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<f64>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<f64>() as u64) as usize;
}
pub unsafe fn allocator_max_size_12(_a0: LvalueRef<Const<CxxAllocator<Tally>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Tally>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Tally>() as u64) as usize;
}
pub unsafe fn allocator_construct_13(
    _a0: LvalueRef<CxxAllocator<i64>>,
    mut object: *mut i64,
    args: LvalueRef<Const<i64>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i64>;
    let args = args.as_ptr() as *const i64;
    {
        let __p: *mut i64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_14(
    _a0: LvalueRef<CxxAllocator<Degrees>>,
    mut object: *mut Degrees,
    args: LvalueRef<Const<Degrees>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Degrees>;
    let args = args.as_ptr() as *const Degrees;
    {
        let __p: *mut Degrees = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_15(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: *mut f64,
    args: LvalueRef<Const<f64>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
    let args = args.as_ptr() as *const f64;
    {
        let __p: *mut f64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_16(_a0: LvalueRef<CxxAllocator<Tally>>, mut object: *mut Tally) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Tally>;
    {
        let __p: *mut Tally = (object as *mut ::libc::c_void).cast();
        (__p).write(<Tally>::default());
        __p
    };
}
pub unsafe fn allocator_construct_17(
    _a0: LvalueRef<CxxAllocator<i64>>,
    mut object: *mut i64,
    args: RvalueRef<i64>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i64>;
    let args = args.as_ptr() as *mut i64;
    {
        let __p: *mut i64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_18(
    _a0: LvalueRef<CxxAllocator<Degrees>>,
    mut object: *mut Degrees,
    args: RvalueRef<Degrees>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Degrees>;
    let args = args.as_ptr() as *mut Degrees;
    {
        let __p: *mut Degrees = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_19(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: *mut f64,
    args: RvalueRef<f64>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
    let args = args.as_ptr() as *mut f64;
    {
        let __p: *mut f64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_20(_a0: LvalueRef<CxxAllocator<i64>>, mut object: *mut i64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i64>;
}
pub unsafe fn allocator_destroy_21(
    _a0: LvalueRef<CxxAllocator<Degrees>>,
    mut object: *mut Degrees,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Degrees>;
}
pub unsafe fn allocator_destroy_22(_a0: LvalueRef<CxxAllocator<f64>>, mut object: *mut f64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
}
pub unsafe fn allocator_destroy_23(_a0: LvalueRef<CxxAllocator<Tally>>, mut object: *mut Tally) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Tally>;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Degrees {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<()> for Tally {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Degrees {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
