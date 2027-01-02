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
#[byte_size(8)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Point {
    pub fn sum(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, x).read() + field!(this, y).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(24)]
    pub values: CxxVector<i32>,
    #[offset(24)]
    #[byte_size(24)]
    pub points: CxxVector<Point>,
}
impl Holder {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Holder>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(
            field_ptr!(this, values),
            ((field_ptr!(_a0, values)).bind_rvalue(),),
        );
        CxxVector::construct(
            field_ptr!(this, points),
            ((field_ptr!(_a0, points)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct(field_ptr!(this, values), ());
        CxxVector::construct(field_ptr!(this, points), ());
    }
}
pub fn push_and_index_0(v: LvalueRef<CxxVector<i32>>) -> i32 {
    let v = v.as_pointer();
    CxxVector::push_back(((v).clone()).bind_lvalue(), 42);
    return (((*v.upgrade().deref()).size()) as i32) - 1;
}
pub fn sum_ref_1(v: LvalueRef<Const<CxxVector<i32>>>) -> i32 {
    let v = v.const_cast();
    let mut s: i32 = 0;
    {
        let mut i: usize = 0_usize;
        'loop_: while { i } < { (*v.upgrade().deref()).size() } {
            'for_body: {
                s += ({ (*v.upgrade().deref()).element(i) }).read();
            }
            i.prefix_inc();
        }
    }
    return s;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, CxxVector<i32>, |v| CxxVector::construct(
        v.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    ({ (*v.borrow()).element(0_usize) }).write(10);
    assert!((({ (*v.borrow()).element(0_usize) }).read()) == 10);
    {
        ({ (*v.borrow()).element(1_usize) }).with_mut(|__v| *__v = *__v + 5)
    };
    ({ (*v.borrow()).element(2_usize) }).with_mut(|__v| __v.postfix_inc());
    assert!(
        ((({ (*v.borrow()).element(1_usize) }).read()) == 7)
            && ((({ (*v.borrow()).element(2_usize) }).read()) == 4)
    );
    let __rhs = ({ (*v.borrow()).element(1_usize) }).read();
    ({ (*v.borrow()).element(0_usize) }).write(__rhs);
    assert!((({ (*v.borrow()).element(0_usize) }).read()) == 7);
    ({ (*v.borrow()).element(1_usize) }).write(0);
    assert!(
        ({
            let mut __tmp_0 = { (({ (*v.borrow()).element(1_usize) }).read()) as usize };
            { (*v.borrow()).element(__tmp_0) }
        }
        .read())
            == 7
    );
    let mut i: i32 = 0;
    ({ (*v.borrow()).element(i.postfix_inc() as usize) }).write(3);
    assert!((i == 1) && ((({ (*v.borrow()).element(0_usize) }).read()) == 3));
    assert!(
        ({
            let mut __tmp_1 = { ({ push_and_index_0(LvalueRef::bind(v.as_pointer())) }) as usize };
            { (*v.borrow()).element(__tmp_1) }
        }
        .read())
            == 42
    );
    {
        let mut __tmp_2 = { ({ push_and_index_0(LvalueRef::bind(v.as_pointer())) }) as usize };
        { (*v.borrow()).element(__tmp_2) }
    }
    .write(5);
    assert!({
        ((*v.borrow()).size() == 5_usize) && ((({ (*v.borrow()).element(4_usize) }).read()) == 5)
    });
    let mut p: Ptr<i32> = { (*v.borrow()).element(2_usize) };
    p.write(9);
    assert!((({ (*v.borrow()).element(2_usize) }).read()) == 9);
    assert!(({ sum_ref_1(LvalueRef::bind(v.as_pointer()),) }) == ((((3 + 0) + 9) + 42) + 5));
    object!(h, Holder::constructor_1());
    CxxVector::resize((field_ptr!(h.as_pointer(), values)).bind_lvalue(), 2_usize);
    ({ ((*h.borrow()).values).element(1_usize) }).write(6);
    CxxVector::push_back(
        (field_ptr!(h.as_pointer(), points)).bind_lvalue(),
        Point { x: 1, y: 2 },
    );
    field!({ ((*h.borrow()).points).element(0_usize) }, y).write(5);
    assert!((({ ((*h.borrow()).values).element(1_usize) }).read()) == 6);
    assert!(({ Point::sum(LvalueRef::bind({ ((*h.borrow()).points).element(0_usize) }),) }) == 6);
    let mut hp: Ptr<Holder> = h.as_pointer();
    let __rhs = (({ ((*hp.upgrade().deref()).values).element(1_usize) }).read()) + 1;
    ({ ((*hp.upgrade().deref()).values).element(0_usize) }).write(__rhs);
    let __rhs = ({ ((*hp.upgrade().deref()).values).element(0_usize) }).read();
    field!({ ((*hp.upgrade().deref()).points).element(0_usize) }, x).write(__rhs);
    assert!(
        ((({ ((*h.borrow()).values).element(0_usize) }).read()) == 7)
            && (field!({ ((*h.borrow()).points).element(0_usize) }, x).read() == 7)
    );
    let mut q: Point = *({ ((*h.borrow()).points).element(0_usize) })
        .upgrade()
        .deref();
    q.x = 0;
    assert!(field!({ ((*h.borrow()).points).element(0_usize) }, x).read() == 7);
    object!(mut grid, CxxVector<CxxVector<i32>>, |grid| {
        CxxVector::construct(grid, ())
    });
    {
        temporary!(__tmp_3: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            &mut grid,
            (temporary!(
                __tmp_3,
                CxxVector::construct(__tmp_3.as_pointer(), (3_usize, 0))
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_4: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            &mut grid,
            (temporary!(
                __tmp_4,
                CxxVector::construct(__tmp_4.as_pointer(), (3_usize, 0))
            ))
            .bind_rvalue(),
        )
    };
    ({ (*(grid).element(1_usize).upgrade().deref()).element(2_usize) }).write(8);
    assert!(
        ((({ (*(grid).element(1_usize).upgrade().deref()).element(2_usize) }).read()) == 8)
            && ((({ (*(grid).element(0_usize).upgrade().deref()).element(2_usize) }).read()) == 0)
    );
    let __rhs = ({ (*(grid).element(1_usize).upgrade().deref()).element(2_usize) }).read();
    ({ (*(grid).element(0_usize).upgrade().deref()).element(1_usize) }).write(__rhs);
    let __rhs = ({ (*(grid).element(0_usize).upgrade().deref()).element(1_usize) }).read();
    {
        ({ (*(grid).element(1_usize).upgrade().deref()).element(0_usize) })
            .with_mut(|__v| *__v = *__v + __rhs)
    };
    assert!(
        ((({ (*(grid).element(0_usize).upgrade().deref()).element(1_usize) }).read()) == 8)
            && ((({ (*(grid).element(1_usize).upgrade().deref()).element(0_usize) }).read()) == 8)
    );
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[i32]>::from([4, 5, 6])));
    (*a.borrow_mut())[1_usize] = { (*a.borrow())[0_usize] } + { (*a.borrow())[2_usize] };
    assert!({ (*a.borrow())[1_usize] } == 10);
    return 0;
}
pub fn allocator_allocate_2(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_3(
    self_: LvalueRef<CxxAllocator<Point>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Point> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Point> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_4(
    self_: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<CxxVector<i32>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<CxxVector<i32>> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_max_size_5(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_6(_a0: LvalueRef<Const<CxxAllocator<Point>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_max_size_7(_a0: LvalueRef<Const<CxxAllocator<CxxVector<i32>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(24usize as u64)
        as usize;
}
pub fn allocator_construct_8(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_9(
    _a0: LvalueRef<CxxAllocator<Point>>,
    mut object: Ptr<Point>,
    args: LvalueRef<Const<Point>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Point>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_10(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_11(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(0_i32);
        __p
    };
}
pub fn allocator_construct_12(
    _a0: LvalueRef<CxxAllocator<Point>>,
    mut object: Ptr<Point>,
    args: RvalueRef<Point>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Point>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_13(
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: Ptr<CxxVector<i32>>,
    args: RvalueRef<CxxVector<i32>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<CxxVector<i32>>();
        CxxVector::construct(__p.clone(), (((args).clone()).bind_rvalue(),));
        __p
    };
}
pub fn allocator_destroy_14(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_15(_a0: LvalueRef<CxxAllocator<Point>>, mut object: Ptr<Point>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_16(
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: Ptr<CxxVector<i32>>,
) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_operator_EqualEqual_17(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_18(
    _a0: LvalueRef<Const<CxxAllocator<Point>>>,
    _a1: LvalueRef<Const<CxxAllocator<Point>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Point {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Point {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
