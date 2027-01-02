extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    object!(a, CxxVector<i32>, |a| CxxVector::construct(
        a.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2,])))).decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(b, CxxVector<i32>, |b| CxxVector::construct(
        b.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2,])))).decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(c, CxxVector<i32>, |c| CxxVector::construct(
        c.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    assert!(
        (Cpp17EqualityComparable::is_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )) && (!(NotEqualComparable::is_not_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )))
    );
    assert!(
        (NotEqualComparable::is_not_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (c.as_pointer()).bind_lvalue_const()
        )) && (!(Cpp17EqualityComparable::is_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (c.as_pointer()).bind_lvalue_const()
        )))
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct ordering_Key {
    #[offset(0)]
    pub v: i32,
}
impl ordering_Key {
    pub fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<ordering_Key>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return { field!(this, v).read() } < { field!(o, v).read() };
    }
}
pub fn test_1() {
    object!(a, CxxVector<ordering_Key>, |a| CxxVector::construct(
        a.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([
                ordering_Key { v: 1 },
                ordering_Key { v: 2 },
            ]))))
            .decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(b, CxxVector<ordering_Key>, |b| CxxVector::construct(
        b.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([
                ordering_Key { v: 1 },
                ordering_Key { v: 3 },
            ]))))
            .decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(c, CxxVector<ordering_Key>, |c| CxxVector::construct(
        c.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([
                ordering_Key { v: 1 },
                ordering_Key { v: 2 },
                ordering_Key { v: 0 },
            ]))))
            .decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    assert!(
        (LessThanComparable::is_less(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )) && (!(LessThanComparable::is_less(
            (b.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        ))) && (LessThanComparable::is_less(
            (a.as_pointer()).bind_lvalue_const(),
            (c.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (GreaterThanComparable::is_greater(
            (b.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )) && (!(GreaterThanComparable::is_greater(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )))
    );
    assert!(
        (LessEqualComparable::is_less_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )) && (LessEqualComparable::is_less_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )) && (!(LessEqualComparable::is_less_equal(
            (b.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )))
    );
    assert!(
        (GreaterEqualComparable::is_greater_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )) && (GreaterEqualComparable::is_greater_equal(
            (b.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )) && (!(GreaterEqualComparable::is_greater_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )))
    );
}
pub fn test_2() {
    object!(a, CxxVector<f64>, |a| CxxVector::construct(
        a.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([(f32::NAN) as f64, 1_f64,])))).decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(b, CxxVector<f64>, |b| CxxVector::construct(
        b.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([(f32::NAN) as f64, 2_f64,])))).decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    assert!(
        (LessThanComparable::is_less(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )) && (GreaterThanComparable::is_greater(
            (b.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )) && (LessEqualComparable::is_less_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )) && (!(GreaterEqualComparable::is_greater_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )))
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        test_0()
    };
    {
        test_1()
    };
    {
        test_2()
    };
    return 0;
}
pub fn allocator_allocate_3(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_4(
    self_: LvalueRef<CxxAllocator<ordering_Key>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<ordering_Key> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<ordering_Key> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_allocate_5(
    self_: LvalueRef<CxxAllocator<f64>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<f64> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<f64> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_6(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_7(_a0: LvalueRef<Const<CxxAllocator<ordering_Key>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(4usize as u64)
        as usize;
}
pub fn allocator_max_size_8(_a0: LvalueRef<Const<CxxAllocator<f64>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<f64>() as u64) as usize;
}
pub fn allocator_construct_9(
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
pub fn allocator_construct_10(
    _a0: LvalueRef<CxxAllocator<ordering_Key>>,
    mut object: Ptr<ordering_Key>,
    args: LvalueRef<Const<ordering_Key>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<ordering_Key>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_11(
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
pub fn allocator_construct_12(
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
pub fn allocator_construct_13(
    _a0: LvalueRef<CxxAllocator<ordering_Key>>,
    mut object: Ptr<ordering_Key>,
    args: RvalueRef<ordering_Key>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<ordering_Key>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_14(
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
pub fn allocator_destroy_15(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_16(
    _a0: LvalueRef<CxxAllocator<ordering_Key>>,
    mut object: Ptr<ordering_Key>,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_17(_a0: LvalueRef<CxxAllocator<f64>>, mut object: Ptr<f64>) {
    let _a0 = _a0.as_pointer();
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for ordering_Key {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write({
            Self::operator_lt(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for ordering_Key {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for ordering_Key {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
