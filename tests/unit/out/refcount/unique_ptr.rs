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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct SafePointer {
    #[offset(0)]
    #[byte_size(8)]
    pub ptr: UniquePtr<i32>,
}
impl SafePointer {
    pub fn inc(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ ((*this.upgrade().deref()).ptr).get() }).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<SafePointer>) {
        let _a0 = _a0.as_pointer();
        field!(this, ptr).write(field!(_a0, ptr).with_mut(|__v: &mut UniquePtr<i32>| __v.take()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, ptr).write(UniquePtr::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Pair {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Pair {
    pub fn inc(this: LvalueRef<Self>, mut k: i32) {
        let this = this.as_pointer();
        {
            field!(this, x).with_mut(|__v| *__v = *__v + k)
        };
        {
            field!(this, y).with_mut(|__v| *__v = *__v + k)
        };
    }
}
pub fn DoStuffWithSafePointer_0(safe_ptr: LvalueRef<UniquePtr<SafePointer>>) {
    let safe_ptr = safe_ptr.as_pointer();
    let x1: Value<UniquePtr<i32>> = Rc::new(RefCell::new(UniquePtr::<i32>::make(0)));
    let _dtor_x1 = DestroyGuard::new(&x1);
    let x2: Value<UniquePtr<i32>> = Rc::new(RefCell::new(UniquePtr::<i32>::make(0)));
    let _dtor_x2 = DestroyGuard::new(&x2);
    ({ (*x2.borrow()).get() }).write(1);
    {
        let __p = (*x2.borrow_mut()).release();
        UniquePtr::reset((x1.as_pointer()).bind_lvalue(), __p);
    };
    let mut raw_ptr1: Ptr<i32> = ({ (*x1.borrow()).get() });
    raw_ptr1.with_mut(|__v| {
        __v.prefix_inc();
    });
    match (field_ptr!(({ (*safe_ptr.upgrade().deref()).get() }), ptr),) {
        (__tmp_0,) => {
            let __p = (*x1.borrow_mut()).release();
            UniquePtr::reset(((__tmp_0).clone()).bind_lvalue(), __p);
        }
    };
    ({ SafePointer::inc(LvalueRef::bind(({ (*safe_ptr.upgrade().deref()).get() }))) });
    ({ SafePointer::inc(LvalueRef::bind(({ (*safe_ptr.upgrade().deref()).get() }))) });
    let x3: Value<UniquePtr<i32>> = Rc::new(RefCell::new(UniquePtr::<i32>::make(10)));
    let _dtor_x3 = DestroyGuard::new(&x3);
    let x4: Value<UniquePtr<i32>> = Rc::new(RefCell::new(UniquePtr::<i32>::make(20)));
    let _dtor_x4 = DestroyGuard::new(&x4);
    ({ (*x3.borrow()).get() })
        .write(((({ (*x3.borrow()).get() }).read()) + (({ (*x4.borrow()).get() }).read())));
    {
        let __p = (*x3.borrow_mut()).release();
        UniquePtr::reset((x4.as_pointer()).bind_lvalue(), __p);
    };
    let mut raw_ptr2: Ptr<i32> = ({ (*x4.borrow()).get() });
    {
        raw_ptr2.with_mut(|__v| *__v = *__v + 1)
    };
    let pair: Value<UniquePtr<Pair>> = Rc::new(RefCell::new(UniquePtr::<Pair>::make(Pair {
        x: (raw_ptr2.read()),
        y: 5,
    })));
    let _dtor_pair = DestroyGuard::new(&pair);
    ({ Pair::inc(LvalueRef::bind(({ (*pair.borrow()).get() })), 10) });
    ({ ((*({ (*safe_ptr.upgrade().deref()).get() }).upgrade().deref()).ptr).get() }).write(
        ({
            ({
                (({ ((*({ (*safe_ptr.upgrade().deref()).get() }).upgrade().deref()).ptr).get() })
                    .read())
            } + { ({ (*pair.borrow()).get() }).with(|__s| (__s).x) })
        } + { ({ (*pair.borrow()).get() }).with(|__s| (__s).y) }),
    );
}
pub fn Consume_1(safe_ptr: ParameterObject<UniquePtr<SafePointer>>) -> i32 {
    let safe_ptr = safe_ptr.as_pointer();
    let x: Value<UniquePtr<SafePointer>> = Rc::new(RefCell::new(
        safe_ptr.with_mut(|__v: &mut UniquePtr<SafePointer>| __v.take()),
    ));
    let _dtor_x = DestroyGuard::new(&x);
    let p: Value<UniquePtr<Pair>> = Rc::new(RefCell::new(UniquePtr::new(
        (Ptr::alloc(<Pair>::default())),
    )));
    let _dtor_p = DestroyGuard::new(&p);
    return ((({ ((*({ (*x.borrow()).get() }).upgrade().deref()).ptr).get() }).read())
        + ({ (*p.borrow()).get() }).with(|__s| __s.x));
}
pub fn RndStuff_2() {
    let x1: Value<Option<Value<Box<[i32]>>>> = Rc::new(RefCell::new(None));
    let _dtor_x1 = DestroyGuard::new(&x1);
    let x2: Value<Option<Value<Box<[i32]>>>> = Rc::new(RefCell::new(
        (Ptr::alloc_array((0..100_usize).map(|_| 0_i32).collect::<Box<[i32]>>())).to_owned_opt(),
    ));
    let _dtor_x2 = DestroyGuard::new(&x2);
    {
        let mut i: i32 = 0;
        'loop_: while (i < 100) {
            'for_body: {
                ({ (*x2.borrow()).decay().offset((i as usize)) }).write(1);
            }
            i.prefix_inc();
        }
    }
    reset_array(
        (x2.as_pointer()).bind_lvalue(),
        (Ptr::alloc_array((0..200_usize).map(|_| 0_i32).collect::<Box<[i32]>>())).to_owned_opt(),
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < 200) {
            'for_body: {
                ({ (*x2.borrow()).decay().offset((i as usize)) }).write(2);
            }
            i.prefix_inc();
        }
    }
    let mut p2: Ptr<i32> = ({ (*x2.borrow()).decay() });
    {
        let mut i: i32 = 0;
        'loop_: while (i < 200) {
            'for_body: {
                assert!(((elem!(p2, i).read()) == 2));
            }
            i.prefix_inc();
        }
    }
    let x3: Value<Option<Value<Box<[Pair]>>>> = Rc::new(RefCell::new(Some(Rc::new(RefCell::new(
        (0..(10_usize))
            .map(|_| <Pair>::default())
            .collect::<Box<[_]>>(),
    )))));
    let _dtor_x3 = DestroyGuard::new(&x3);
    {
        let mut i: i32 = 0;
        'loop_: while (i < 10) {
            'for_body: {
                ({ (*x3.borrow()).decay().offset((i as usize)) }).write(Pair { x: 1, y: 2 });
            }
            i.prefix_inc();
        }
    }
    let mut p3_0: Ptr<Pair> = ({ (*x3.borrow()).decay() });
    {
        let mut i: i32 = 0;
        'loop_: while (i < 10) {
            'for_body: {
                assert!((elem!(p3_0, i).with(|__s| __s.x) == 1));
                assert!((elem!(p3_0, i).with(|__s| __s.y) == 2));
                ({
                    Pair::inc(
                        LvalueRef::bind(({ (*x3.borrow()).decay().offset((i as usize)) })),
                        10,
                    )
                });
                assert!((elem!(p3_0, i).with(|__s| __s.x) == 11));
                assert!((elem!(p3_0, i).with(|__s| __s.y) == 12));
            }
            i.prefix_inc();
        }
    }
    reset_array(
        (x3.as_pointer()).bind_lvalue(),
        (Ptr::alloc_array(
            (0..50_usize)
                .map(|_| <Pair>::default())
                .collect::<Box<[Pair]>>(),
        ))
        .to_owned_opt(),
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < 50) {
            'for_body: {
                ({ (*x3.borrow()).decay().offset((i as usize)) }).write(Pair {
                    x: -1_i32,
                    y: -2_i32,
                });
            }
            i.prefix_inc();
        }
    }
    let mut p3_1: Ptr<Pair> = ({ (*x3.borrow()).decay() });
    assert!(({ (p3_0).clone() } != { (p3_1).clone() }));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 50) {
            'for_body: {
                assert!((elem!(p3_1, i).with(|__s| __s.x) == -1_i32));
                assert!((elem!(p3_1, i).with(|__s| __s.y) == -2_i32));
                ({
                    Pair::inc(
                        LvalueRef::bind(({ (*x3.borrow()).decay().offset((i as usize)) })),
                        -10_i32,
                    )
                });
                assert!((elem!(p3_1, i).with(|__s| __s.x) == -11_i32));
                assert!((elem!(p3_1, i).with(|__s| __s.y) == -12_i32));
            }
            i.prefix_inc();
        }
    }
}
pub fn unique_ptr_that_wraps_container_3() {
    let v: Value<Option<Value<Box<[Vec<i8>]>>>> = Rc::new(RefCell::new(Some(Rc::new(
        RefCell::new((0..(2_usize)).map(|_| vec![0]).collect::<Box<[_]>>()),
    ))));
    let _dtor_v = DestroyGuard::new(&v);
    assert!(
        ({
            (((*({ (*v.borrow()).decay().offset((0_usize)) })
                .upgrade()
                .deref())
            .len()
                - 1)
                == 0_usize)
        })
    );
    assert!(
        ({
            (((*({ (*v.borrow()).decay().offset((1_usize)) })
                .upgrade()
                .deref())
            .len()
                - 1)
                == 0_usize)
        })
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(8)]
    pub y: i64,
}
impl Point {
    pub fn constructor_1(this: Ptr<Self>, mut a: i32, mut b: i32) {
        field!(this, x).write(a);
        field!(this, y).write((b as i64));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct SelfPointer {
    #[offset(0)]
    #[byte_size(8)]
    pub self_: Ptr<SelfPointer>,
}
impl SelfPointer {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: i32) {
        field!(this, self_).write((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Incremented {
    #[offset(0)]
    pub n: i32,
}
impl Incremented {
    pub fn constructor_1(this: Ptr<Self>, mut a: i32) {
        field!(this, n).write(a);
        field!(this, n).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct MoveCounter {
    #[offset(0)]
    pub moves: i32,
}
impl MoveCounter {
    pub fn constructor_1(this: Ptr<Self>, mut a: i32) {
        field!(this, moves).write(a);
    }
    pub fn constructor_2(this: Ptr<Self>, o: RvalueRef<MoveCounter>) {
        let o = o.as_pointer();
        field!(this, moves).write((o.with(|__s| __s.moves) + 1));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct DestroyCounter {
    #[offset(0)]
    #[byte_size(8)]
    pub target: Ptr<i32>,
}
impl DestroyCounter {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, target).write((p).clone());
    }
}
impl Destructible for DestroyCounter {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.target.clone()).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct Text {
    #[offset(0)]
    pub constant: bool,
}
impl Text {
    pub fn constructor_1(this: Ptr<Self>, mut s: Ptr<i8>) {
        field!(this, constant).write(false);
        field!(this, constant).write((s).is_null());
    }
    pub fn constructor_2(this: Ptr<Self>, mut s: Ptr<i8>) {
        field!(this, constant).write(false);
        field!(this, constant).write(!((s).is_null()));
    }
}
pub fn make_unique_constructors_4() {
    let k: Value<i32> = Rc::new(RefCell::new(5));
    let simple: Value<UniquePtr<Point>> = Rc::new(RefCell::new(UniquePtr::<Point>::make({
        let __v: Value<Point> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Point::constructor_1(__v.as_pointer(), 3, 4);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    })));
    let _dtor_simple = DestroyGuard::new(&simple);
    let lvalues: Value<UniquePtr<Point>> = Rc::new(RefCell::new(UniquePtr::<Point>::make({
        let __v: Value<Point> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Point::constructor_1(__v.as_pointer(), { (*k.borrow()) }, { (*k.borrow()) });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    })));
    let _dtor_lvalues = DestroyGuard::new(&lvalues);
    let copy: Value<UniquePtr<Point>> = Rc::new(RefCell::new(UniquePtr::<Point>::make({
        (*({ (*simple.borrow()).get() }).upgrade().deref())
    })));
    let _dtor_copy = DestroyGuard::new(&copy);
    assert!(
        ((({ (*simple.borrow()).get() }).with(|__s| __s.x) == 3)
            && (({ (*simple.borrow()).get() }).with(|__s| __s.y) == 4_i64))
    );
    assert!(
        ((({ (*lvalues.borrow()).get() }).with(|__s| __s.x) == 5)
            && (({ (*lvalues.borrow()).get() }).with(|__s| __s.y) == 5_i64))
    );
    assert!(
        ((({ (*copy.borrow()).get() }).with(|__s| __s.x) == 3)
            && (({ (*copy.borrow()).get() }).with(|__s| __s.y) == 4_i64))
    );
    let reads_last: Value<UniquePtr<Point>> = Rc::new(RefCell::new(UniquePtr::<Point>::make((
        <LvalueRef<i32>>::bind(k.as_pointer()),
        <RvalueRef<i32>>::bind(
            ({ Rc::new(RefCell::new((*k.borrow_mut()).postfix_inc())) }).as_pointer(),
        ),
    ))));
    let _dtor_reads_last = DestroyGuard::new(&reads_last);
    assert!(
        ((({ (*reads_last.borrow()).get() }).with(|__s| __s.x) == 6)
            && (({ (*reads_last.borrow()).get() }).with(|__s| __s.y) == 5_i64))
    );
    let self_: Value<UniquePtr<SelfPointer>> =
        Rc::new(RefCell::new(UniquePtr::<SelfPointer>::make((<RvalueRef<
            i32,
        >>::bind(
            (Rc::new(RefCell::new(1))).as_pointer(),
        ),))));
    let _dtor_self_ = DestroyGuard::new(&self_);
    assert!(
        ({ ({ (*self_.borrow()).get() }).with(|__s| __s.self_.clone()) } == {
            ({ (*self_.borrow()).get() })
        })
    );
    let body: Value<UniquePtr<Incremented>> =
        Rc::new(RefCell::new(UniquePtr::<Incremented>::make((<RvalueRef<
            i32,
        >>::bind(
            (Rc::new(RefCell::new(1))).as_pointer(),
        ),))));
    let _dtor_body = DestroyGuard::new(&body);
    assert!((({ (*body.borrow()).get() }).with(|__s| __s.n) == 2));
    let in_place: Value<UniquePtr<MoveCounter>> =
        Rc::new(RefCell::new(UniquePtr::<MoveCounter>::make((<RvalueRef<
            i32,
        >>::bind(
            (Rc::new(RefCell::new(0))).as_pointer(),
        ),))));
    let _dtor_in_place = DestroyGuard::new(&in_place);
    let moved: Value<UniquePtr<MoveCounter>> = Rc::new(RefCell::new({
        temporary!(__tmp_1: Value<MoveCounter > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        UniquePtr::<MoveCounter>::make((<RvalueRef<MoveCounter>>::bind(temporary!(
            __tmp_1,
            MoveCounter::constructor_1(__tmp_1.as_pointer(), 0)
        )),))
    }));
    let _dtor_moved = DestroyGuard::new(&moved);
    assert!(
        ((({ (*in_place.borrow()).get() }).with(|__s| __s.moves) == 0)
            && (({ (*moved.borrow()).get() }).with(|__s| __s.moves) == 1))
    );
    let buffer: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"a\0")));
    let text: Value<Ptr<i8>> = Rc::new(RefCell::new(buffer.decay()));
    let constant_text: Value<Ptr<i8>> = Rc::new(RefCell::new(buffer.decay()));
    {
        temporary!(__tmp_2: Value<UniquePtr<Text> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (!((*temporary!(
                __tmp_2 = Rc::new(RefCell::new(UniquePtr::<Text>::make((
                    <LvalueRef<Ptr<i8>>>::bind(text.as_pointer()),
                ))))
            )
            .upgrade()
            .deref())
            .get()
            .with(|__s| __s.constant)))
        )
    };
    {
        temporary!(__tmp_3: Value<UniquePtr<Text> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((*temporary!(
                __tmp_3 = Rc::new(RefCell::new(UniquePtr::<Text>::make((
                    <LvalueRef<Ptr<i8>>>::bind(constant_text.as_pointer()),
                    OverloadMarker::<1>,
                ))))
            )
            .upgrade()
            .deref())
            .get()
            .with(|__s| __s.constant))
        )
    };
    let size: Value<usize> = Rc::new(RefCell::new(6_usize));
    let from_size: Value<UniquePtr<Point>> = Rc::new(RefCell::new(UniquePtr::<Point>::make({
        let __v: Value<Point> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Point::constructor_1(__v.as_pointer(), { ((*size.borrow()) as i32) }, {
            ((*size.borrow()) as i32)
        });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    })));
    let _dtor_from_size = DestroyGuard::new(&from_size);
    let moves: Value<UniquePtr<MoveCounter>> =
        Rc::new(RefCell::new(UniquePtr::<MoveCounter>::make((<LvalueRef<
            u64,
        >>::bind(
            (size.as_pointer()).reinterpret_cast::<u64>(),
        ),))));
    let _dtor_moves = DestroyGuard::new(&moves);
    let scalar: Value<UniquePtr<u64>> = Rc::new(RefCell::new(UniquePtr::<u64>::make({
        ((*size.borrow()) as u64)
    })));
    let _dtor_scalar = DestroyGuard::new(&scalar);
    let array: Value<Option<Value<Box<[i32]>>>> =
        Rc::new(RefCell::new(Some(Rc::new(RefCell::new(
            (0..({ (*size.borrow()) }))
                .map(|_| 0_i32)
                .collect::<Box<[_]>>(),
        )))));
    let _dtor_array = DestroyGuard::new(&array);
    assert!(
        (((({ (*from_size.borrow()).get() }).with(|__s| __s.y) == 6_i64)
            && (({ (*moves.borrow()).get() }).with(|__s| __s.moves) == 6))
            && ((({ (*scalar.borrow()).get() }).read()) == 6_u64))
    );
    assert!(
        ((({
            (*array.borrow())
                .decay()
                .offset(({ (*size.borrow()).wrapping_sub(1_usize) }))
        })
        .read())
            == 0)
    );
    let destroyed: Value<i32> = Rc::new(RefCell::new(0));
    let counter: Value<UniquePtr<DestroyCounter>> = Rc::new(RefCell::new(UniquePtr::<
        DestroyCounter,
    >::make((
        <RvalueRef<Ptr<i32>>>::bind((Rc::new(RefCell::new((destroyed.as_pointer())))).as_pointer()),
    ))));
    let _dtor_counter = DestroyGuard::new(&counter);
    assert!(
        ({
            ((*destroyed.borrow()) == 0)
                && ({ ({ (*counter.borrow()).get() }).with(|__s| __s.target.clone()) } == {
                    (destroyed.as_pointer())
                })
        })
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x: Value<UniquePtr<i32>> = Rc::new(RefCell::new(UniquePtr::<i32>::make(0)));
    let _dtor_x = DestroyGuard::new(&x);
    let safe_ptr: Value<UniquePtr<SafePointer>> = Rc::new(RefCell::new({
        temporary!(__tmp_4: Value<SafePointer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        UniquePtr::<SafePointer>::make((<RvalueRef<SafePointer>>::bind(temporary!(
            __tmp_4 = Rc::new(RefCell::new(SafePointer {
                ptr: (*x.borrow_mut()).take(),
            }))
        )),))
    }));
    let _dtor_safe_ptr = DestroyGuard::new(&safe_ptr);
    ({ DoStuffWithSafePointer_0(LvalueRef::bind(safe_ptr.as_pointer())) });
    {
        temporary!(__tmp_5: Value<UniquePtr<SafePointer> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_5 = Rc::new(RefCell::new((*safe_ptr.borrow_mut()).take())));
                Consume_1(ParameterObject::bind(__tmp_5.as_pointer()))
            }) == 60)
        )
    };
    let p: Value<UniquePtr<i32>> = Rc::new(RefCell::new(UniquePtr::new((Ptr::alloc(1)))));
    let _dtor_p = DestroyGuard::new(&p);
    UniquePtr::reset((p.as_pointer()).bind_lvalue(), (Ptr::alloc(2)));
    assert!(((({ (*p.borrow()).get() }).read()) == 2));
    UniquePtr::reset((p.as_pointer()).bind_lvalue(), Ptr::null());
    assert!(({ (*p.borrow()).is_null() }));
    ({ unique_ptr_that_wraps_container_3() });
    ({ make_unique_constructors_4() });
    return 0;
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(LvalueRef<i32>, RvalueRef<i32>), OrphanRuleMarker> for Point {
    fn construct_from(p: Ptr<Self>, __args: (LvalueRef<i32>, RvalueRef<i32>)) {
        let (args_1, args_2) = __args;
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Point::constructor_1(__p.clone(), (args_1.read()), (args_2.read()));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<i32>,), OrphanRuleMarker> for SelfPointer {
    fn construct_from(p: Ptr<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            SelfPointer::constructor_1(__p.clone(), (args.read()));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<i32>,), OrphanRuleMarker> for Incremented {
    fn construct_from(p: Ptr<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Incremented::constructor_1(__p.clone(), (args.read()));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<i32>,), OrphanRuleMarker> for MoveCounter {
    fn construct_from(p: Ptr<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            MoveCounter::constructor_1(__p.clone(), (args.read()));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<Self>,), OrphanRuleMarker> for MoveCounter {
    fn construct_from(p: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            MoveCounter::constructor_2(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        });
    }
}
impl ConstructibleFrom<(LvalueRef<Ptr<i8>>,), OrphanRuleMarker> for Text {
    fn construct_from(p: Ptr<Self>, __args: (LvalueRef<Ptr<i8>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Text::constructor_1(__p.clone(), (args.read()));
            __p
        });
    }
}
impl ConstructibleFrom<(LvalueRef<Ptr<i8>>, OverloadMarker<1>), OrphanRuleMarker> for Text {
    fn construct_from(p: Ptr<Self>, __args: (LvalueRef<Ptr<i8>>, OverloadMarker<1>)) {
        let (args, _) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Text::constructor_2(__p.clone(), (args.read()));
            __p
        });
    }
}
impl ConstructibleFrom<(LvalueRef<u64>,), OrphanRuleMarker> for MoveCounter {
    fn construct_from(p: Ptr<Self>, __args: (LvalueRef<u64>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            MoveCounter::constructor_1(__p.clone(), ((args.read()) as i32));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<Ptr<i32>>,), OrphanRuleMarker> for DestroyCounter {
    fn construct_from(p: Ptr<Self>, __args: (RvalueRef<Ptr<i32>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            DestroyCounter::constructor_1(__p.clone(), (args.read()));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<Self>,), OrphanRuleMarker> for SafePointer {
    fn construct_from(p: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            SafePointer::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        });
    }
}
impl Constructor<()> for Pair {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub fn __cpp2rust_init_globals() {}
