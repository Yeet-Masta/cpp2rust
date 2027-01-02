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
thread_local!(
    pub static copies_1: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static moves_2: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct Elem {
    #[offset(0)]
    pub v: i32,
}
impl Elem {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<Elem>>) {
        let other = other.const_cast();
        field!(this, v).write(field!(other, v).read() + 100);
        (*copies_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<Elem>) {
        let other = other.as_pointer();
        field!(this, v).write(field!(other, v).read() + 1000);
        field!(other, v).write(-1_i32);
        (*moves_2.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct Two {
    #[offset(0)]
    #[byte_size(4)]
    pub a: Elem,
    #[offset(4)]
    #[byte_size(4)]
    pub b: Elem,
}
impl Two {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Two>>) {
        let _a0 = _a0.const_cast();
        Elem::constructor_2(field_ptr!(this, a), LvalueRef::bind(field_ptr!(_a0, a)));
        Elem::constructor_2(field_ptr!(this, b), LvalueRef::bind(field_ptr!(_a0, b)));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Two>) {
        let _a0 = _a0.as_pointer();
        Elem::constructor_3(field_ptr!(this, a), RvalueRef::bind(field_ptr!(_a0, a)));
        Elem::constructor_3(field_ptr!(this, b), RvalueRef::bind(field_ptr!(_a0, b)));
    }
}
pub fn make_two_3(__return: Ptr<Two>) {
    {
        Elem::constructor_1(field_ptr!(__return.clone(), a), 1);
        Elem::constructor_1(field_ptr!(__return.clone(), b), 2);
    };
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(t, Two, |t| {
        Elem::constructor_1(field_ptr!(t.clone(), a), 1);
        Elem::constructor_1(field_ptr!(t.clone(), b), 2);
    });
    let mut base_copies: i32 = copies_1.with(|rc| *rc.borrow());
    let mut base_moves: i32 = moves_2.with(|rc| *rc.borrow());
    object!(
        __decomp_4,
        Two::constructor_2(LvalueRef::bind(t.as_pointer()))
    );
    assert!(copies_1.with(|rc| *rc.borrow()) == (base_copies + 2));
    assert!(moves_2.with(|rc| *rc.borrow()) == base_moves);
    assert!({ (*__decomp_4.borrow()).a.v } == 101);
    assert!({ (*__decomp_4.borrow()).b.v } == 102);
    let __decomp_5: Ptr<Two> = t.as_pointer();
    assert!(copies_1.with(|rc| *rc.borrow()) == (base_copies + 2));
    assert!({ (*__decomp_5.upgrade().deref()).a.v } == 1);
    field!(field!(__decomp_5, a), v).write(50);
    assert!({ (*t.borrow()).a.v } == 50);
    object!(
        __decomp_6,
        Two::constructor_3(RvalueRef::bind(t.as_pointer()))
    );
    assert!(moves_2.with(|rc| *rc.borrow()) == (base_moves + 2));
    assert!({ (*__decomp_6.borrow()).a.v } == 1050);
    assert!({ (*__decomp_6.borrow()).b.v } == 1002);
    assert!({ (*t.borrow()).a.v } == -1_i32);
    let mut before_copies: i32 = copies_1.with(|rc| *rc.borrow());
    let mut before_moves: i32 = moves_2.with(|rc| *rc.borrow());
    object!(__decomp_7, Two, |__decomp_7| ({
        make_two_3(__decomp_7.clone())
    }));
    assert!(copies_1.with(|rc| *rc.borrow()) == before_copies);
    assert!(moves_2.with(|rc| *rc.borrow()) == before_moves);
    assert!({ (*__decomp_7.borrow()).a.v } == 1);
    object!(p, (Value<Elem>, Value<Elem>), |p| {
        temporary!(__tmp_0: Value<Elem > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<Elem > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_0, Elem::constructor_1(__tmp_0.as_pointer(), 7));
            temporary!(__tmp_1, Elem::constructor_1(__tmp_1.as_pointer(), 8));
            pair_construct_8(
                p.clone(),
                RvalueRef::bind(__tmp_0.as_pointer()),
                RvalueRef::bind(__tmp_1.as_pointer()),
            )
        }
    });
    before_copies = copies_1.with(|rc| *rc.borrow());
    object!(__decomp_9, (Value<Elem>, Value<Elem>), |__decomp_9| {
        Constructor::construct(__decomp_9.clone(), ((p.as_pointer()).bind_lvalue_const(),))
    });
    let x: Ptr<Elem> = { (*__decomp_9.borrow()).get_value::<0>().as_pointer() };
    let y: Ptr<Elem> = { (*__decomp_9.borrow()).get_value::<1>().as_pointer() };
    assert!(copies_1.with(|rc| *rc.borrow()) == (before_copies + 2));
    assert!({ (*x.upgrade().deref()).v } == ({ (*(*p.borrow()).0.borrow()).v } + 100));
    assert!({ (*y.upgrade().deref()).v } == ({ (*(*p.borrow()).1.borrow()).v } + 100));
    return 0;
}
pub fn pair_construct_8(
    __return: Ptr<(Value<Elem>, Value<Elem>)>,
    first: RvalueRef<Elem>,
    second: RvalueRef<Elem>,
) {
    let first = first.as_pointer();
    let second = second.as_pointer();
    {
        Elem::constructor_3(
            (__return.clone()).with(|__p| __p.0.as_pointer()),
            RvalueRef::bind((first).clone()),
        );
        Elem::constructor_3(
            (__return.clone()).with(|__p| __p.1.as_pointer()),
            RvalueRef::bind((second).clone()),
        );
    };
    return;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Elem {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        Elem::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Elem {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Elem::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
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
    let _ = copies_1.with(|_| ());
    let _ = moves_2.with(|_| ());
}
