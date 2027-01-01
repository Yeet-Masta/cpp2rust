extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct N_counter {}
impl N_counter {
    pub fn constructor_1(this: Ptr<Self>) {
        (*count_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<N_counter>>) {
        let _a0 = _a0.const_cast();
        (*count_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Destructible for N_counter {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*count_0.with(Value::clone).borrow_mut()).prefix_dec();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct N_other {
    #[offset(0)]
    pub id: i32,
    #[offset(4)]
    pub flag: bool,
}
impl N_other {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32) {
        field!(this, id).write(i);
        field!(this, flag).write(false);
        (*n_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn reset() {
        n_1.with(|rc| *rc.borrow_mut() = 0);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"ok")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    let mut p: Ptr<tc_int_> = Ptr::<tc_int_>::null();
    0
}
thread_local!(
    pub static count_0: Value<u64> = <Value<u64> as ZeroInitialization>::zero_init();
);

thread_local!(
    pub static n_1: Value<i32> = <Value<i32> as ZeroInitialization>::zero_init();
);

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
pub struct tc_int_;
pub fn __cpp2rust_init_globals() {}
