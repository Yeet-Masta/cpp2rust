extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn g_0(mut n: i32) -> i32 {
    let mut m: i32 = n + 1;
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(
        (0..(m as i64)).map(|_| 0_i32).collect::<Box<[i32]>>(),
    ));
    {
        let mut __tmp_0 = { (a.decay()).to_any() };
        (__tmp_0).memset(
            (0) as u8,
            ((m as i64) as usize).wrapping_mul(::std::mem::size_of::<i32>() as usize),
        );
        (__tmp_0).clone()
    };
    return ((((m as i64) as usize).wrapping_mul(::std::mem::size_of::<i32>() as usize))
        .wrapping_add(::std::mem::size_of::<i32>() as usize)) as i32;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut n: i32 = 5;
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new(
        (0..(n as i64)).map(|_| 0_i8).collect::<Box<[i8]>>(),
    ));
    {
        let mut __tmp_1 = { (b.decay()).to_any() };
        (__tmp_1).memset(
            (('x' as i8) as i32) as u8,
            ((n as i64) as usize).wrapping_mul(::std::mem::size_of::<i8>() as usize),
        );
        (__tmp_1).clone()
    };
    printf!(
        b"%zu %c\n",
        ((n as i64) as usize).wrapping_mul(::std::mem::size_of::<i8>() as usize),
        (*b.borrow())[(4) as usize] as i32
    );
    let f: Value<FnPtr<Generic>> = Rc::new(RefCell::new(lambda!(Generic, {}, |x: LvalueRef<
        Const<i32>,
    >| {
        let x = x.const_cast();
        let mut len: i32 = x.read();
        let c: Value<Box<[i8]>> = Rc::new(RefCell::new(
            (0..(len as i64)).map(|_| 0_i8).collect::<Box<[i8]>>(),
        ));
        {
            let mut __tmp_2 = { (c.decay()).to_any() };
            (__tmp_2).memset(
                (('y' as i8) as i32) as u8,
                ((len as i64) as usize).wrapping_mul(::std::mem::size_of::<i8>() as usize),
            );
            (__tmp_2).clone()
        };
        printf!(
            b"%zu %c\n",
            ((len as i64) as usize).wrapping_mul(::std::mem::size_of::<i8>() as usize),
            (*c.borrow())[(len - 1) as usize] as i32
        );
    })));
    {
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_3 = Rc::new(RefCell::new(7)));
            (*f.borrow())
                .spec::<fn(LvalueRef<Const<i32>>)>(0)
                .call(LvalueRef::bind(__tmp_3.as_pointer()))
        }
    };
    let h: Value<FnPtr<fn(i32)>> = Rc::new(RefCell::new(FnPtr::<fn(i32)>::new(|mut x: i32| {
        let c: Value<Box<[i16]>> = Rc::new(RefCell::new(
            (0..(x as i64)).map(|_| 0_i16).collect::<Box<[i16]>>(),
        ));
        {
            let mut __tmp_4 = { (c.decay()).to_any() };
            (__tmp_4).memset(
                (0) as u8,
                ((x as i64) as usize).wrapping_mul(::std::mem::size_of::<i16>() as usize),
            );
            (__tmp_4).clone()
        };
        printf!(
            b"%zu %d\n",
            ((x as i64) as usize).wrapping_mul(::std::mem::size_of::<i16>() as usize),
            (*c.borrow())[(x - 1) as usize] as i32
        );
    })));
    {
        (*h.borrow()).call(6)
    };
    printf!(b"%d\n", { g_0(3,) });
    0
}
thread_local!(
    pub static global_1: Value<FnPtr<fn(i32)>> =
        Rc::new(RefCell::new(FnPtr::<fn(i32)>::new(|mut x: i32| {
            let c: Value<Box<[i8]>> = Rc::new(RefCell::new(
                (0..(x as i64)).map(|_| 0_i8).collect::<Box<[i8]>>(),
            ));
            {
                let mut __tmp_5 = { (c.decay()).to_any() };
                (__tmp_5).memset(
                    (('z' as i8) as i32) as u8,
                    ((x as i64) as usize).wrapping_mul(::std::mem::size_of::<i8>() as usize),
                );
                (__tmp_5).clone()
            };
            printf!(
                b"%zu %c\n",
                ((x as i64) as usize).wrapping_mul(::std::mem::size_of::<i8>() as usize),
                (*c.borrow())[(x - 1) as usize] as i32
            );
        })));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct Last {}
impl Destructible for Last {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            (*global_1.with(Value::clone).borrow()).call(9)
        };
    }
}
thread_local!(
    pub static last_2: Value<Last> = {
        let __static: Value<Last> = Rc::new(RefCell::new(<Last>::default()));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                last_2.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn __cpp2rust_init_globals() {
    let _ = global_1.with(|_| ());
    let _ = last_2.with(|_| ());
}
