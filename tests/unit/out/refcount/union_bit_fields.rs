extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn count11_0() -> i32 {
    return (*calls_1.with(Value::clone).borrow_mut()).postfix_inc();
}
thread_local!(
    static calls_1: Value<i32> = Rc::new(RefCell::new(11));
);
pub fn count12_2() -> i32 {
    return (*calls_3.with(Value::clone).borrow_mut()).postfix_inc();
}
thread_local!(
    static calls_3: Value<i32> = Rc::new(RefCell::new(12));
);
pub fn count13_4() -> i32 {
    return (*calls_5.with(Value::clone).borrow_mut()).postfix_inc();
}
thread_local!(
    static calls_5: Value<i32> = Rc::new(RefCell::new(13));
);
pub fn count21_6() -> i32 {
    return (*calls_7.with(Value::clone).borrow_mut()).postfix_inc();
}
thread_local!(
    static calls_7: Value<i32> = Rc::new(RefCell::new(21));
);
pub fn count22_8() -> i32 {
    return (*calls_9.with(Value::clone).borrow_mut()).postfix_inc();
}
thread_local!(
    static calls_9: Value<i32> = Rc::new(RefCell::new(22));
);
pub fn count23_10() -> i32 {
    return (*calls_11.with(Value::clone).borrow_mut()).postfix_inc();
}
thread_local!(
    static calls_11: Value<i32> = Rc::new(RefCell::new(23));
);
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct U {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl U {
    pub fn all(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn low(this: Ptr<Self>) -> BitsPtr<i32> {
        BitsPtr::new(this.reinterpret_cast(), 3)
    }
    pub fn mid(this: Ptr<Self>) -> BitsPtr<u32> {
        BitsPtr::new(this.reinterpret_cast(), 12)
    }
    pub fn big(this: Ptr<Self>) -> BitsPtr<i64> {
        BitsPtr::new(this.reinterpret_cast(), 40)
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(1)]
pub struct V {
    #[offset(0)]
    #[byte_size(1)]
    #[array_len(1)]
    __bytes: Box<[u8]>,
}
impl V {}
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct W {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl W {
    pub fn a(this: Ptr<Self>) -> BitsPtr<u32> {
        BitsPtr::new(this.reinterpret_cast(), 9)
    }
}
thread_local!(
    pub static w_13: Value<W> = Rc::new(RefCell::new({
        let __u: Value<W> = Rc::new(RefCell::new(<W as ZeroInitialization>::zero_init()));
        W::a(__u.as_pointer()).write(511_u32);
        Rc::try_unwrap(__u).ok().unwrap().into_inner()
    }));
);
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct A8_struct {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    pub c: Box<[i8]>,
}
thread_local!(
    pub static pad0_14: Value<i8> = Rc::new(RefCell::new(0_i8));
);
thread_local!(
    pub static a8_15: Value<A8_struct> = <Value<A8_struct>>::default();
);
thread_local!(
    pub static buf_16: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..3).map(|_| 0_i8).collect::<Box<[i8]>>()));
);
pub fn sum_17(n: i32, __args: Box<[VaArg]>) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let n: Value<i32> = Rc::new(RefCell::new(n));
    let lists: Value<Box<[Ptr<VaArg>]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| Ptr::<VaArg>::default())
            .collect::<Box<[Ptr<VaArg>]>>(),
    ));
    let mut p: Ptr<Ptr<VaArg>> = lists.decay();
    (lists.decay().offset(0)).write(__args.decay());
    let mut s: i32 = 0;
    'loop_: while (*n.borrow_mut()).postfix_dec() != 0 {
        s += p.with_mut(|__v| __v.arg::<i32>());
    }
    let _ = p.postfix_inc();
    return { s * 10 } + { ((p - lists.decay()) as i64) as i32 };
}
pub fn vla_18(mut a: i32, mut b: Ptr<i32>, mut c: i32, mut d: Ptr<i32>) -> i32 {
    let _ = a.postfix_inc();
    let _ = c.postfix_inc();
    return (a * 10) + c;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        count11_0()
    };
    {
        count11_0()
    };
    {
        count12_2()
    };
    printf!(
        b"%d %d %d %d\n",
        { count11_0() },
        { count12_2() },
        { count13_4() },
        { count21_6() }
    );
    let u: Value<U> = Rc::new(RefCell::new({
        let __u: Value<U> = Rc::new(RefCell::new(<U as ZeroInitialization>::zero_init()));
        U::all(__u.as_pointer()).write(74565);
        Rc::try_unwrap(__u).ok().unwrap().into_inner()
    }));
    printf!(
        b"%d %u\n",
        U::low(u.as_pointer()).read(),
        (U::mid(u.as_pointer()).read()) as i32
    );
    {
        match ({ 2 }, &(U::low(u.as_pointer()))) {
            (__tmp_0, __tmp_1) => __tmp_1.with_mut(|__tmp_1| {
                (*__tmp_1) = ((__tmp_0) << 29) >> 29;
            }),
        }
    };
    {
        match ({ 1 }, &(U::mid(u.as_pointer()))) {
            (__tmp_2, __tmp_3) => __tmp_3.with_mut(|__tmp_3| {
                (*__tmp_3) = ((((*__tmp_3) as i32) + __tmp_2) as u32) & 0xfff;
            }),
        }
    };
    printf!(
        b"%x %d %u %zu\n",
        U::all(u.as_pointer()).read(),
        U::low(u.as_pointer()).read(),
        (U::mid(u.as_pointer()).read()) as i32,
        8usize
    );
    let t: Value<U> = Rc::new(RefCell::new({
        let __u: Value<U> = Rc::new(RefCell::new(<U as ZeroInitialization>::zero_init()));
        U::low(__u.as_pointer()).write(-1_i32);
        Rc::try_unwrap(__u).ok().unwrap().into_inner()
    }));
    printf!(
        b"%d %zu %u %zu\n",
        U::low(t.as_pointer()).read(),
        1usize,
        (W::a(w_13.with(|v| v.as_pointer())).read()) as i32,
        4usize
    );
    let mut x: i32 = 5;
    if (Ptr::<i8>::from_string_literal(b"hello").offset(
        ({
            x.postfix_inc();
            1_i32
        }) as isize,
    ))
    .to_c_string_iterator()
    .count()
        != 4_usize
    {
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"bad")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
    }
    printf!(b"%d\n", x);
    let l8: Value<A8_struct> = <Value<A8_struct>>::default();
    printf!(
        b"%d %d\n",
        (((a8_15.with(|v| v.as_pointer())).to_int()).wrapping_rem(8_usize)) as i32,
        (((l8.as_pointer()).to_int()).wrapping_rem(8_usize)) as i32
    );
    (*buf_16.with(Value::clone).borrow_mut())[(1) as usize] = ('b' as i32) as i8;
    printf!(
        b"%c\n",
        ({
            let __idx0 = (1) as usize;
            buf_16.with(|rc| rc.borrow()[__idx0])
        }) as i32
    );
    printf!(b"%d\n", {
        sum_17(3, Box::new([(1).into(), (2).into(), (3).into()]))
    });
    let e: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..10).map(|_| 0_i32).collect::<Box<[i32]>>()));
    printf!(b"%d\n", { vla_18(1, e.decay(), 1, e.decay(),) });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = w_13.with(|_| ());
    let _ = pad0_14.with(|_| ());
    let _ = a8_15.with(|_| ());
    let _ = buf_16.with(|_| ());
}
