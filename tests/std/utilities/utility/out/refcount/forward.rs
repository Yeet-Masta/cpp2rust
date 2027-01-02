extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
pub fn test_1() {
    let mut source: i32 = 1;
    let mut target: i32 = source;
    assert!(target == 1);
    assert!(source == 1);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p9_move_trivially_copyable_Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
pub fn test_2() {
    let mut source: p9_move_trivially_copyable_Point =
        p9_move_trivially_copyable_Point { x: 1, y: 2 };
    let mut target: p9_move_trivially_copyable_Point = source;
    assert!((target.x == 1) && (target.y == 2));
    assert!((source.x == 1) && (source.y == 2));
    let mut assigned: p9_move_trivially_copyable_Point =
        p9_move_trivially_copyable_Point { x: 0, y: 0 };
    let mut other: p9_move_trivially_copyable_Point =
        p9_move_trivially_copyable_Point { x: 3, y: 4 };
    assigned = other;
    assert!((assigned.x == 3) && (assigned.y == 4));
    assert!((other.x == 3) && (other.y == 4));
    object!(
        mut points,
        CxxVector<p9_move_trivially_copyable_Point>,
        |points| CxxVector::construct(points, ())
    );
    let element: Value<p9_move_trivially_copyable_Point> =
        Rc::new(RefCell::new(p9_move_trivially_copyable_Point {
            x: 5,
            y: 6,
        }));
    CxxVector::push_back(&mut points, { *element.borrow() });
    assert!(
        (field!((points).element(0_usize), x).read() == 5)
            && (field!((points).element(0_usize), y).read() == 6)
    );
    assert!(({ (*element.borrow()).x } == 5) && ({ (*element.borrow()).y } == 6));
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct p10_move_constructor_A {
    #[offset(0)]
    pub value: i32,
}
impl p10_move_constructor_A {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
    }
    pub fn constructor_2(this: Ptr<Self>, other: RvalueRef<p10_move_constructor_A>) {
        let other = other.as_pointer();
        field!(this, value).write(field!(other, value).read());
        field!(other, value).write(0);
    }
}
pub fn test_3() {
    object!(source, p10_move_constructor_A::constructor_1(1));
    object!(
        target,
        p10_move_constructor_A::constructor_2(RvalueRef::bind(source.as_pointer()))
    );
    assert!({ (*target.borrow()).value } == 1);
    assert!({ (*source.borrow()).value } == 0);
    object!(mut values, CxxVector<p10_move_constructor_A>, |values| {
        CxxVector::construct(values, ())
    });
    object!(element, p10_move_constructor_A::constructor_1(2));
    CxxVector::push_back(&mut values, (element.as_pointer()).bind_rvalue());
    assert!(field!((values).element(0_usize), value).read() == 2);
    assert!({ (*element.borrow()).value } == 0);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        test_1()
    };
    {
        test_2()
    };
    {
        test_3()
    };
    return 0;
}
thread_local!(
    pub static disable_sized_range_4: Value<bool> = Rc::new(RefCell::new(false));
);
impl Constructor<(RvalueRef<Self>,)> for p9_move_trivially_copyable_Point {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for p10_move_constructor_A {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        p10_move_constructor_A::constructor_2(__return.clone(), RvalueRef::bind((args).clone()));
    }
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
    let _ = in_place_index_0.with(|_| ());
    let _ = disable_sized_range_4.with(|_| ());
}
