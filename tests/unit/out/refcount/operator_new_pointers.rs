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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Alloc {
    #[offset(0)]
    #[byte_size(8)]
    pub take: FnPtr<fn(usize) -> AnyPtr>,
    #[offset(8)]
    #[byte_size(8)]
    pub give: FnPtr<fn(AnyPtr)>,
}
thread_local!(
    pub static take_0: Value<FnPtr<fn(usize) -> AnyPtr>> =
        Rc::new(RefCell::new(FnPtr::<fn(usize) -> AnyPtr>::new(c_malloc)));
);
thread_local!(
    pub static give_2: Value<FnPtr<fn(AnyPtr)>> =
        Rc::new(RefCell::new(FnPtr::<fn(AnyPtr)>::new(c_free)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct S_int_ {}
pub fn mine_4(mut n: usize) -> AnyPtr {
    printf!(b"mine %zu\n", n);
    return libcc2rs::c_malloc(n);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut a: Alloc = Alloc {
        take: FnPtr::<fn(usize) -> AnyPtr>::new(c_malloc),
        give: FnPtr::<fn(AnyPtr)>::new(c_free),
    };
    let mut p: Ptr<i32> = ({ a.take.call(8_usize) }).reinterpret_cast::<i32>();
    elem!(p, 1).write(4);
    printf!(b"%d\n", elem!(p, 1).read());
    {
        a.give.call((p).to_any())
    };
    let mut q: Ptr<i32> =
        ({ (*take_0.with(Value::clone).borrow()).call(4_usize) }).reinterpret_cast::<i32>();
    q.write(5);
    printf!(b"%d\n", q.read());
    {
        (*give_2.with(Value::clone).borrow()).call((q).to_any())
    };
    take_0.with(|rc| *rc.borrow_mut() = FnPtr::<fn(usize) -> AnyPtr>::new(mine_4));
    give_2.with(|rc| *rc.borrow_mut() = FnPtr::<fn(AnyPtr)>::new(c_free));
    q = ({ (*take_0.with(Value::clone).borrow()).call(4_usize) }).reinterpret_cast::<i32>();
    q.write(6);
    printf!(b"%d\n", q.read());
    {
        (*give_2.with(Value::clone).borrow()).call((q).to_any())
    };
    a.take = FnPtr::<fn(usize) -> AnyPtr>::new(c_malloc);
    a.give = FnPtr::<fn(AnyPtr)>::new(c_free);
    {
        let __callee = (a.give).clone();
        __callee.call({ a.take.call(3_usize) })
    };
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = take_0.with(|_| ());
    let _ = give_2.with(|_| ());
}
