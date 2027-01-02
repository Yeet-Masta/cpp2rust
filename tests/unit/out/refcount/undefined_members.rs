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
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct Iter {}
impl Iter {}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(1)]
pub struct Move {}
impl Move {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(1)]
pub struct Holder_Iter_ {
    #[offset(0)]
    #[byte_size(1)]
    pub t: Iter,
}
impl Holder_Iter_ {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Holder_Iter_>>) {
        let _a0 = _a0.const_cast();
        Iter::constructor_2(field_ptr!(this, t), LvalueRef::bind(field_ptr!(_a0, t)));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Holder_Iter_>) {
        let _a0 = _a0.as_pointer();
        Iter::constructor_2(field_ptr!(this, t), LvalueRef::bind(field_ptr!(_a0, t)));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Iter::constructor_1(field_ptr!(this, t));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    const _: () = assert!(true, "std::is_default_constructible_v<Local>");;
    const _: () = assert!(true, "std::is_move_constructible_v<Local>");;
    const _: () = assert!(true, "!std::is_copy_constructible_v<Local>");;
    printf!(b"%d\n", false as i32);
    printf!(b"%zu\n", ::std::mem::size_of::<i32>());
    printf!(b"%zu\n", ::std::mem::size_of::<i64>());
    object!(mut v, CxxVector<i32>, |v| CxxVector::construct(
        v,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        let __begin1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut i: i32 =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read();
            printf!(b"%d\n", i);
        }
    }
    0
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(1)]
pub struct Local_1 {}
impl Local_1 {}
impl Iter {
    pub fn constructor_1(this: Ptr<Self>) {
        unreachable!("Iter::Iter is never defined")
    }
}
impl Iter {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Iter>>) {
        unreachable!("Iter::Iter is never defined")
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
impl MoveAssignable for Move {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("Move::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
}
