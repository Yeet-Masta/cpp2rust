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
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut p: Ptr<Point> = {
        let __m = { operator_new_1((8_usize) as usize) };
        let __p = __m.offset(0).reinterpret_cast::<Point>();
        (__p.clone()).write(Point { x: 1, y: 2 });
        __p
    };
    let mut a: Ptr<i32> = {
        let __n = (3_usize) as usize;
        let __m = { operator_new_1((__n * 4) as usize) };
        let __first = __m.offset(0).reinterpret_cast::<i32>();
        {
            let __p = __first.clone().offset(0 as isize);
            (__p.clone()).write(4);
        }
        {
            let __p = __first.clone().offset(1 as isize);
            (__p.clone()).write(5);
        }
        {
            let __p = __first.clone().offset(2 as isize);
            (__p.clone()).write(6);
        }
        for __i in 3..__n {
            let __p = __first.clone().offset(__i as isize);
            (__p.clone()).write(0_i32);
        }
        __m.offset(0).reinterpret_cast::<i32>()
    };
    printf!(
        b"%d %d %d\n",
        field!(p, y).read(),
        elem!(a, 2).read(),
        allocations_0.with(|rc| *rc.borrow())
    );
    let mut memory: AnyPtr = { operator_new_1(8_usize) };
    let mut function: FnPtr<fn(usize) -> AnyPtr> =
        FnPtr::<fn(usize) -> AnyPtr>::new(operator_new_1);
    let mut other: AnyPtr = { function.call(8_usize) };
    let mut array: AnyPtr = { operator_new_1(16_usize) };
    {
        operator_delete_2((array).clone())
    };
    printf!(b"%d\n", allocations_0.with(|rc| *rc.borrow()));
    {
        operator_delete_2((memory).clone())
    };
    {
        operator_delete_2((other).clone())
    };
    {
        let __p = (p).clone();
        if !__p.is_null() {
            {
                operator_delete_2(__p.to_any())
            };
        }
    };
    {
        let __p = (a).clone();
        if !__p.is_null() {
            let __m = __p.to_any();
            {
                operator_delete_2(__m)
            };
        }
    };
    printf!(b"%d\n", allocations_0.with(|rc| *rc.borrow()));
    0
}
thread_local!(
    pub static allocations_0: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn operator_new_1(mut size: usize) -> AnyPtr {
    (*allocations_0.with(Value::clone).borrow_mut()).prefix_inc();
    return libcc2rs::c_malloc(size);
}
pub fn operator_delete_2(mut ptr: AnyPtr) {
    (*allocations_0.with(Value::clone).borrow_mut()).prefix_dec();
    libcc2rs::c_free((ptr).clone());
}
pub fn __cpp2rust_init_globals() {
    let _ = allocations_0.with(|_| ());
}
