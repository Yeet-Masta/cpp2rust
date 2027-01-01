extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static counter_0: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn next_1() -> i32 {
    return *(*counter_0.with(Value::clone).borrow_mut()).prefix_inc();
}
pub fn twice_2() -> i32 {
    return ({ next_1() }) + ({ next_1() });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Local_3 {
    #[offset(0)]
    pub v: i32,
}
impl Local_3 {
    pub fn bump(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return field!(this, v).with_mut(|__v| __v.prefix_inc().clone());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Local_3 {
    fn default() -> Self {
        { Local_3 { v: 0 } }
    }
}
thread_local!(
    pub static local_4: Value<Local_3> = Rc::new(RefCell::new(<Local_3>::default()));
);
pub fn tcount_5() -> i32 {
    return *(*n_6.with(Value::clone).borrow_mut()).prefix_inc();
}
thread_local!(
    static n_6: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn shared_7() -> i32 {
    return *(*n_8.with(Value::clone).borrow_mut()).prefix_inc();
}
thread_local!(
    static n_8: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static limit_9: Value<i32> = Rc::new(RefCell::new(10));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        next_1()
    };
    {
        twice_2()
    };
    {
        shared_7()
    };
    {
        Local_3::bump(LvalueRef::bind(local_4.with(|v| v.as_pointer())))
    };
    {
        tcount_5()
    };
    let mut b: i32 = { b_run_10() };
    printf!(
        b"%d %d %d %d %d %d %d\n",
        { next_1() },
        { twice_2() },
        b,
        { shared_7() },
        { Local_3::bump(LvalueRef::bind(local_4.with(|v| v.as_pointer())),) },
        { tcount_5() },
        ((limit_9.with(|v| v.as_pointer())) == ({ b_limit_11() })) as i32
    );
    return 0;
}
thread_local!(
    pub static counter_12: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn next_13() -> i32 {
    return *(*counter_12.with(Value::clone).borrow_mut()).prefix_inc();
}
pub fn twice_14() -> i32 {
    return ({ next_13() }) + ({ next_13() });
}
thread_local!(
    pub static local_15: Value<Local_3> = Rc::new(RefCell::new(<Local_3>::default()));
);
pub fn tcount_16() -> i32 {
    return *(*n_17.with(Value::clone).borrow_mut()).prefix_inc();
}
thread_local!(
    static n_17: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static limit_18: Value<i32> = Rc::new(RefCell::new(10));
);
pub fn b_run_10() -> i32 {
    printf!(
        b"%d %d %d %d %d\n",
        { next_13() },
        { twice_14() },
        { shared_7() },
        { Local_3::bump(LvalueRef::bind(local_15.with(|v| v.as_pointer())),) },
        { tcount_16() }
    );
    return { next_13() };
}
pub fn b_limit_11() -> Ptr<i32> {
    return limit_18.with(|v| v.as_pointer());
}
pub fn __cpp2rust_init_globals() {
    let _ = counter_0.with(|_| ());
    let _ = local_4.with(|_| ());
    let _ = limit_9.with(|_| ());
    let _ = counter_12.with(|_| ());
    let _ = local_15.with(|_| ());
    let _ = limit_18.with(|_| ());
}
