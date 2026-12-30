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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct SafePointer {
    pub ptr: UniquePtr<i32>,
}
impl SafePointer {
    pub unsafe fn inc(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut SafePointer);
        (*((*this).ptr).get()).prefix_inc();
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<SafePointer>) {
        let _a0 = (_a0.as_ptr() as *mut SafePointer);
        (&raw mut (*this).ptr).write(((*_a0).ptr).take());
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).ptr).write(UniquePtr::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pair {
    pub x: i32,
    pub y: i32,
}
impl Pair {
    pub unsafe fn inc(this: LvalueRef<Self>, mut k: i32) {
        let this = (this.as_ptr() as *mut Pair);
        (*this).x += k;
        (*this).y += k;
    }
}
pub unsafe fn DoStuffWithSafePointer_0(safe_ptr: LvalueRef<UniquePtr<SafePointer>>) {
    let safe_ptr = (safe_ptr.as_ptr() as *mut UniquePtr<SafePointer>);
    let mut x1: UniquePtr<i32> = UniquePtr::<i32>::make(0);
    let _dtor_x1 = DestroyGuard::new(&raw mut x1);
    let mut x2: UniquePtr<i32> = UniquePtr::<i32>::make(0);
    let _dtor_x2 = DestroyGuard::new(&raw mut x2);
    (*(x2).get()) = 1;
    {
        let __p = (x2).release();
        UniquePtr::reset((&mut x1).bind_lvalue(), __p);
    };
    let mut raw_ptr1: *mut i32 = (&mut (*(x1).get()) as *mut i32);
    (*raw_ptr1).prefix_inc();
    match ((&mut (*(*safe_ptr).get()).ptr as *mut UniquePtr<i32>),) {
        (__tmp_0,) => {
            let __p = (x1).release();
            UniquePtr::reset((__tmp_0).bind_lvalue(), __p);
        }
    };
    SafePointer::inc(LvalueRef::bind(&raw mut (*(*safe_ptr).get())));
    SafePointer::inc(LvalueRef::bind(&raw mut (*(*safe_ptr).get())));
    let mut x3: UniquePtr<i32> = UniquePtr::<i32>::make(10);
    let _dtor_x3 = DestroyGuard::new(&raw mut x3);
    let mut x4: UniquePtr<i32> = UniquePtr::<i32>::make(20);
    let _dtor_x4 = DestroyGuard::new(&raw mut x4);
    (*(x3).get()) = ((*(x3).get()) + (*(x4).get()));
    {
        let __p = (x3).release();
        UniquePtr::reset((&mut x4).bind_lvalue(), __p);
    };
    let mut raw_ptr2: *mut i32 = (&mut (*(x4).get()) as *mut i32);
    (*raw_ptr2) += 1;
    let mut pair: UniquePtr<Pair> = UniquePtr::<Pair>::make(Pair {
        x: (*raw_ptr2),
        y: 5,
    });
    let _dtor_pair = DestroyGuard::new(&raw mut pair);
    Pair::inc(LvalueRef::bind(&raw mut (*(pair).get())), 10);
    (*((*(*safe_ptr).get()).ptr).get()) =
        (((*((*(*safe_ptr).get()).ptr).get()) + ((*(pair).get()).x)) + ((*(pair).get()).y));
}
pub unsafe fn Consume_1(safe_ptr: ParameterObject<UniquePtr<SafePointer>>) -> i32 {
    let safe_ptr = (safe_ptr.as_ptr() as *mut UniquePtr<SafePointer>);
    let mut x: UniquePtr<SafePointer> = (*safe_ptr).take();
    let _dtor_x = DestroyGuard::new(&raw mut x);
    let mut p: UniquePtr<Pair> =
        UniquePtr::new((Box::leak(Box::<Pair>::new(<Pair>::default())) as *mut Pair));
    let _dtor_p = DestroyGuard::new(&raw mut p);
    return ((*((*(x).get()).ptr).get()) + ((*(p).get()).x));
}
pub unsafe fn RndStuff_2() {
    let mut x1: Option<Box<[i32]>> = None;
    let _dtor_x1 = DestroyGuard::new(&raw mut x1);
    let mut x2: Option<Box<[i32]>> = owned_array(
        (Box::leak((0..100_usize).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr()),
    );
    let _dtor_x2 = DestroyGuard::new(&raw mut x2);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (100)) {
            'for_body: {
                (*(x2)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                    .add((i as usize))) = 1;
            }
            i.prefix_inc();
        }
    }
    reset_array(
        (&mut x2).bind_lvalue(),
        owned_array(
            (Box::leak((0..200_usize).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr()),
        ),
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (200)) {
            'for_body: {
                (*(x2)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                    .add((i as usize))) = 2;
            }
            i.prefix_inc();
        }
    }
    let mut p2: *mut i32 = (x2)
        .as_deref_mut()
        .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (200)) {
            'for_body: {
                assert!(((*p2.offset((i) as isize)) == (2)));
            }
            i.prefix_inc();
        }
    }
    let mut x3: Option<Box<[Pair]>> = Some(
        (0..(10_usize))
            .map(|_| <Pair>::default())
            .collect::<Box<[_]>>(),
    );
    let _dtor_x3 = DestroyGuard::new(&raw mut x3);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (10)) {
            'for_body: {
                (*(x3)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Pair)
                    .add((i as usize))) = Pair { x: 1, y: 2 };
            }
            i.prefix_inc();
        }
    }
    let mut p3_0: *mut Pair = (x3)
        .as_deref_mut()
        .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (10)) {
            'for_body: {
                assert!((((*p3_0.offset((i) as isize)).x) == (1)));
                assert!((((*p3_0.offset((i) as isize)).y) == (2)));
                Pair::inc(
                    LvalueRef::bind(
                        &raw mut (*(x3)
                            .as_deref()
                            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Pair)
                            .add((i as usize))),
                    ),
                    10,
                );
                assert!((((*p3_0.offset((i) as isize)).x) == (11)));
                assert!((((*p3_0.offset((i) as isize)).y) == (12)));
            }
            i.prefix_inc();
        }
    }
    reset_array(
        (&mut x3).bind_lvalue(),
        owned_array(
            (Box::leak(
                (0..50_usize)
                    .map(|_| <Pair>::default())
                    .collect::<Box<[Pair]>>(),
            )
            .as_mut_ptr()),
        ),
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (50)) {
            'for_body: {
                (*(x3)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Pair)
                    .add((i as usize))) = Pair {
                    x: -1_i32,
                    y: -2_i32,
                };
            }
            i.prefix_inc();
        }
    }
    let mut p3_1: *mut Pair = (x3)
        .as_deref_mut()
        .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr());
    assert!(((p3_0) != (p3_1)));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (50)) {
            'for_body: {
                assert!((((*p3_1.offset((i) as isize)).x) == (-1_i32)));
                assert!((((*p3_1.offset((i) as isize)).y) == (-2_i32)));
                Pair::inc(
                    LvalueRef::bind(
                        &raw mut (*(x3)
                            .as_deref()
                            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Pair)
                            .add((i as usize))),
                    ),
                    -10_i32,
                );
                assert!((((*p3_1.offset((i) as isize)).x) == (-11_i32)));
                assert!((((*p3_1.offset((i) as isize)).y) == (-12_i32)));
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn unique_ptr_that_wraps_container_3() {
    let mut v: Option<Box<[Vec<libc::c_char>]>> =
        Some((0..(2_usize)).map(|_| vec![0]).collect::<Box<[_]>>());
    let _dtor_v = DestroyGuard::new(&raw mut v);
    assert!(
        (((*(v)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr()
                as *mut Vec<libc::c_char>)
            .add((0_usize)))
        .len()
            - 1)
            == (0_usize))
    );
    assert!(
        (((*(v)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr()
                as *mut Vec<libc::c_char>)
            .add((1_usize)))
        .len()
            - 1)
            == (0_usize))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Point {
    pub x: i32,
    pub y: i64,
}
impl Point {
    pub unsafe fn constructor_1(this: *mut Self, mut a: i32, mut b: i32) {
        (&raw mut (*this).x).write(a);
        (&raw mut (*this).y).write((b as i64));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct SelfPointer {
    pub self_: *mut SelfPointer,
}
impl SelfPointer {
    pub unsafe fn constructor_1(this: *mut Self, mut _a0: i32) {
        (&raw mut (*this).self_).write(this);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Incremented {
    pub n: i32,
}
impl Incremented {
    pub unsafe fn constructor_1(this: *mut Self, mut a: i32) {
        (&raw mut (*this).n).write(a);
        (*this).n.prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct MoveCounter {
    pub moves: i32,
}
impl MoveCounter {
    pub unsafe fn constructor_1(this: *mut Self, mut a: i32) {
        (&raw mut (*this).moves).write(a);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: RvalueRef<MoveCounter>) {
        let o = (o.as_ptr() as *mut MoveCounter);
        (&raw mut (*this).moves).write((((*o).moves) + (1)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct DestroyCounter {
    pub target: *mut i32,
}
impl DestroyCounter {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).target).write(p);
    }
}
impl Destructible for DestroyCounter {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut DestroyCounter);
        (*(*this).target).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Text {
    pub constant: bool,
}
impl Text {
    pub unsafe fn constructor_1(this: *mut Self, mut s: *mut libc::c_char) {
        (&raw mut (*this).constant).write(false);
        (*this).constant = (s).is_null();
    }
    pub unsafe fn constructor_2(this: *mut Self, mut s: *const libc::c_char) {
        (&raw mut (*this).constant).write(false);
        (*this).constant = !((s).is_null());
    }
}
pub unsafe fn make_unique_constructors_4() {
    let mut k: i32 = 5;
    let mut simple: UniquePtr<Point> = UniquePtr::<Point>::make({
        let mut __v: Point = ZeroInitialization::zero_init();
        Point::constructor_1(&raw mut __v, 3, 4);
        __v
    });
    let _dtor_simple = DestroyGuard::new(&raw mut simple);
    let mut lvalues: UniquePtr<Point> = UniquePtr::<Point>::make({
        let mut __v: Point = ZeroInitialization::zero_init();
        Point::constructor_1(&raw mut __v, k, k);
        __v
    });
    let _dtor_lvalues = DestroyGuard::new(&raw mut lvalues);
    let mut copy: UniquePtr<Point> = UniquePtr::<Point>::make((*(simple).get()));
    let _dtor_copy = DestroyGuard::new(&raw mut copy);
    assert!(((((*(simple).get()).x) == (3)) && (((*(simple).get()).y) == (4_i64))));
    assert!(((((*(lvalues).get()).x) == (5)) && (((*(lvalues).get()).y) == (5_i64))));
    assert!(((((*(copy).get()).x) == (3)) && (((*(copy).get()).y) == (4_i64))));
    let mut reads_last: UniquePtr<Point> = UniquePtr::<Point>::make((
        <LvalueRef<i32>>::bind(&mut k),
        <RvalueRef<i32>>::bind(&mut (k.postfix_inc())),
    ));
    let _dtor_reads_last = DestroyGuard::new(&raw mut reads_last);
    assert!(((((*(reads_last).get()).x) == (6)) && (((*(reads_last).get()).y) == (5_i64))));
    let mut self_: UniquePtr<SelfPointer> =
        UniquePtr::<SelfPointer>::make((<RvalueRef<i32>>::bind(&mut (1)),));
    let _dtor_self_ = DestroyGuard::new(&raw mut self_);
    assert!((((*(self_).get()).self_) == ((self_).get())));
    let mut body: UniquePtr<Incremented> =
        UniquePtr::<Incremented>::make((<RvalueRef<i32>>::bind(&mut (1)),));
    let _dtor_body = DestroyGuard::new(&raw mut body);
    assert!((((*(body).get()).n) == (2)));
    let mut in_place: UniquePtr<MoveCounter> =
        UniquePtr::<MoveCounter>::make((<RvalueRef<i32>>::bind(&mut (0)),));
    let _dtor_in_place = DestroyGuard::new(&raw mut in_place);
    let mut moved: UniquePtr<MoveCounter> = {
        temporary!(__tmp_1: MoveCounter = ZeroInitialization::zero_init());
        UniquePtr::<MoveCounter>::make((<RvalueRef<MoveCounter>>::bind(temporary!(
            __tmp_1,
            MoveCounter::constructor_1(&raw mut __tmp_1, 0)
        )),))
    };
    let _dtor_moved = DestroyGuard::new(&raw mut moved);
    assert!(((((*(in_place).get()).moves) == (0)) && (((*(moved).get()).moves) == (1))));
    let mut buffer: [libc::c_char; 2] = std::mem::transmute(*b"a\0");
    let mut text: *mut libc::c_char = buffer.as_mut_ptr();
    let mut constant_text: *const libc::c_char = (buffer.as_mut_ptr()).cast_const();
    {
        temporary!(__tmp_2: UniquePtr<Text> = ZeroInitialization::zero_init());
        assert!(
            (!((*(*temporary!(
                __tmp_2 =
                    UniquePtr::<Text>::make((<LvalueRef<*mut libc::c_char>>::bind(&mut text),))
            ))
            .get())
            .constant))
        )
    };
    {
        temporary!(__tmp_3: UniquePtr<Text> = ZeroInitialization::zero_init());
        assert!(
            ((*(*temporary!(
                __tmp_3 = UniquePtr::<Text>::make((<LvalueRef<*const libc::c_char>>::bind(
                    &mut constant_text
                ),))
            ))
            .get())
            .constant)
        )
    };
    let mut size: usize = 6_usize;
    let mut from_size: UniquePtr<Point> = UniquePtr::<Point>::make({
        let mut __v: Point = ZeroInitialization::zero_init();
        Point::constructor_1(&raw mut __v, (size as i32), (size as i32));
        __v
    });
    let _dtor_from_size = DestroyGuard::new(&raw mut from_size);
    let mut moves: UniquePtr<MoveCounter> = UniquePtr::<MoveCounter>::make((
        <LvalueRef<u64>>::bind(&mut *(&raw mut size).cast::<u64>()),
    ));
    let _dtor_moves = DestroyGuard::new(&raw mut moves);
    let mut scalar: UniquePtr<u64> = UniquePtr::<u64>::make((size as u64));
    let _dtor_scalar = DestroyGuard::new(&raw mut scalar);
    let mut array: Option<Box<[i32]>> = Some((0..(size)).map(|_| 0_i32).collect::<Box<[_]>>());
    let _dtor_array = DestroyGuard::new(&raw mut array);
    assert!(
        (((((*(from_size).get()).y) == (6_i64)) && (((*(moves).get()).moves) == (6)))
            && ((*(scalar).get()) == (6_u64)))
    );
    assert!(
        ((*(array)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(((size).wrapping_sub(1_usize))))
            == (0))
    );
    let mut destroyed: i32 = 0;
    let mut counter: UniquePtr<DestroyCounter> =
        UniquePtr::<DestroyCounter>::make((<RvalueRef<*mut i32>>::bind(
            &mut (&mut destroyed as *mut i32),
        ),));
    let _dtor_counter = DestroyGuard::new(&raw mut counter);
    assert!(
        (((destroyed) == (0)) && (((*(counter).get()).target) == (&mut destroyed as *mut i32)))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: UniquePtr<i32> = UniquePtr::<i32>::make(0);
    let _dtor_x = DestroyGuard::new(&raw mut x);
    let mut safe_ptr: UniquePtr<SafePointer> = {
        temporary!(__tmp_4: SafePointer = ZeroInitialization::zero_init());
        UniquePtr::<SafePointer>::make((<RvalueRef<SafePointer>>::bind(temporary!(
            __tmp_4 = SafePointer { ptr: (x).take() }
        )),))
    };
    let _dtor_safe_ptr = DestroyGuard::new(&raw mut safe_ptr);
    DoStuffWithSafePointer_0(LvalueRef::bind(&mut safe_ptr));
    {
        temporary!(__tmp_5: UniquePtr<SafePointer> = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_5 = (safe_ptr).take());
                Consume_1(ParameterObject::bind(&mut __tmp_5))
            }) == (60))
        )
    };
    let mut p: UniquePtr<i32> = UniquePtr::new((Box::leak(Box::new(1)) as *mut i32));
    let _dtor_p = DestroyGuard::new(&raw mut p);
    UniquePtr::reset((&mut p).bind_lvalue(), (Box::leak(Box::new(2)) as *mut i32));
    assert!(((*(p).get()) == (2)));
    UniquePtr::reset((&mut p).bind_lvalue(), ::std::ptr::null_mut());
    assert!(((p).is_null()));
    unique_ptr_that_wraps_container_3();
    make_unique_constructors_4();
    return 0;
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(LvalueRef<i32>, RvalueRef<i32>), OrphanRuleMarker> for Point {
    unsafe fn construct_from(p: *mut Self, __args: (LvalueRef<i32>, RvalueRef<i32>)) {
        let (args_1, args_2) = __args;
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Point::constructor_1(__p, (*args_1), (*args_2));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<i32>,), OrphanRuleMarker> for SelfPointer {
    unsafe fn construct_from(p: *mut Self, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            SelfPointer::constructor_1(__p, (*args));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<i32>,), OrphanRuleMarker> for Incremented {
    unsafe fn construct_from(p: *mut Self, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Incremented::constructor_1(__p, (*args));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<i32>,), OrphanRuleMarker> for MoveCounter {
    unsafe fn construct_from(p: *mut Self, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            MoveCounter::constructor_1(__p, (*args));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<Self>,), OrphanRuleMarker> for MoveCounter {
    unsafe fn construct_from(p: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            MoveCounter::constructor_2(__p, RvalueRef::bind(args));
            __p
        });
    }
}
impl ConstructibleFrom<(LvalueRef<*mut libc::c_char>,), OrphanRuleMarker> for Text {
    unsafe fn construct_from(p: *mut Self, __args: (LvalueRef<*mut libc::c_char>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut *mut libc::c_char);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Text::constructor_1(__p, (*args));
            __p
        });
    }
}
impl ConstructibleFrom<(LvalueRef<*const libc::c_char>,), OrphanRuleMarker> for Text {
    unsafe fn construct_from(p: *mut Self, __args: (LvalueRef<*const libc::c_char>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut *const libc::c_char);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Text::constructor_2(__p, (*args));
            __p
        });
    }
}
impl ConstructibleFrom<(LvalueRef<u64>,), OrphanRuleMarker> for MoveCounter {
    unsafe fn construct_from(p: *mut Self, __args: (LvalueRef<u64>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut u64);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            MoveCounter::constructor_1(__p, ((*args) as i32));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<*mut i32>,), OrphanRuleMarker> for DestroyCounter {
    unsafe fn construct_from(p: *mut Self, __args: (RvalueRef<*mut i32>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            DestroyCounter::constructor_1(__p, (*args));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<Self>,), OrphanRuleMarker> for SafePointer {
    unsafe fn construct_from(p: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            SafePointer::constructor_3(__p, RvalueRef::bind(args));
            __p
        });
    }
}
impl Constructor<()> for Pair {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
