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
pub struct Indexer_0 {
    #[offset(0)]
    pub total: i32,
}
impl Indexer_0 {
    pub fn add(this: LvalueRef<Self>, mut i: i32) {
        let this = this.as_pointer();
        {
            field!(this, total).with_mut(|__v| *__v = *__v + i)
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn run_2_2(mut p: Ptr<i32>) -> Indexer_0 {
        let i: Value<Indexer_0> = Rc::new(RefCell::new(<Indexer_0>::default()));
        {
            Indexer_0::step_1_2(LvalueRef::bind(i.as_pointer()), (p).clone())
        };
        return *i.borrow();
    }
    pub fn run_2_1(mut p: Ptr<i32>) -> Indexer_0 {
        let i: Value<Indexer_0> = Rc::new(RefCell::new(<Indexer_0>::default()));
        {
            Indexer_0::step_1_1(LvalueRef::bind(i.as_pointer()), (p).clone())
        };
        return *i.borrow();
    }
    pub fn get_4_int(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, total).read();
    }
}
impl Default for Indexer_0 {
    fn default() -> Self {
        { Indexer_0 { total: 0 } }
    }
}
impl Indexer_0 {
    pub fn step_1_2(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        {
            Indexer_0::add(LvalueRef::bind(this.clone()), elem!(p, 0).read())
        };
        {
            Indexer_0::add(LvalueRef::bind(this.clone()), elem!(p, 1).read())
        };
    }
}
impl Indexer_0 {
    pub fn step_1_1(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        {
            Indexer_0::add(LvalueRef::bind(this.clone()), (elem!(p, 0).read()) * 100)
        };
    }
}
impl Indexer_0 {
    pub fn get_4_double(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return (field!(this, total).read() as f64) / 2_f64;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Inside {}
impl Inside {
    pub fn f_1_1(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 100;
    }
    pub fn f_1_2(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 2;
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([3, 4])));
    {
        temporary!(__tmp_0: Value<Indexer_0 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<Indexer_0 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %g %d\n",
            { ({ Indexer_0::run_2_2(a.decay(),) }).total },
            { ({ Indexer_0::run_2_1(a.decay(),) }).total },
            {
                Indexer_0::get_4_double(LvalueRef::bind(temporary!(
                    __tmp_0 = Rc::new(RefCell::new({ Indexer_0::run_2_2(a.decay(),) }))
                )))
            },
            {
                Indexer_0::get_4_int(LvalueRef::bind(temporary!(
                    __tmp_1 = Rc::new(RefCell::new({ Indexer_0::run_2_1(a.decay(),) }))
                )))
            }
        )
    };
    let i: Value<Inside> = Rc::new(RefCell::new(<Inside>::default()));
    printf!(
        b"%d %d\n",
        { Inside::f_1_1(LvalueRef::bind(i.as_pointer()),) },
        { Inside::f_1_2(LvalueRef::bind(i.as_pointer()),) }
    );
    0
}
pub fn __cpp2rust_init_globals() {}
