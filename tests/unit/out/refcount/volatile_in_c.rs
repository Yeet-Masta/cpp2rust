extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static flag_0: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static counter_1: Value<i32> = Rc::new(RefCell::new(3));
);
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct device {
    #[offset(0)]
    pub status: u32,
    #[offset(4)]
    pub data: u32,
    #[offset(8)]
    #[byte_size(16)]
    #[array_len(4)]
    pub regs: Box<[u32]>,
}
pub fn handler_2(mut s: i32) {
    {
        let __rhs = ::std::hint::black_box(s);
        let __access = ::libcc2rs::VolatileAccess::new();
        flag_0.with(|rc| *rc.borrow_mut() = __rhs)
    };
    {
        let __access = ::libcc2rs::VolatileAccess::new();
        counter_1.with(|rc| *rc.borrow_mut() += 2)
    };
    ::libcc2rs::VolatileAccess::new().get({
        (*counter_1.with(Value::clone).borrow_mut()).postfix_inc();
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ handler_2(14) });
    'loop_: while !(::libcc2rs::VolatileAccess::new().get({ flag_0.with(|rc| *rc.borrow()) }) != 0)
    {
    }
    printf!(
        b"%d %d\n",
        ((::libcc2rs::VolatileAccess::new().get({ flag_0.with(|rc| *rc.borrow()) }) == 14) as i32),
        ::libcc2rs::VolatileAccess::new().get({ counter_1.with(|rc| *rc.borrow()) })
    );
    let d: Value<device> = Rc::new(RefCell::new(device {
        status: 1_u32,
        data: 2_u32,
        regs: Box::<[_]>::from([3_u32, 4_u32, 5_u32, 6_u32]),
    }));
    let mut p: Ptr<device> = (d.as_pointer());
    let mut q: Ptr<device> = (p).clone();
    {
        let __access = ::libcc2rs::VolatileAccess::new();
        { field!(p, status).with_mut(|__v| *__v = *__v | 6_u32) }
    };
    {
        let __rhs = ::std::hint::black_box({
            let __access = ::libcc2rs::VolatileAccess::new();
            array_elem!(p, regs, 1).write(9_u32);
            (array_elem!(p, regs, 1).read())
        });
        let __access = ::libcc2rs::VolatileAccess::new();
        array_elem!(p, regs, 2).write(__rhs)
    };
    {
        let __access = ::libcc2rs::VolatileAccess::new();
        field!(q, data).write(7_u32)
    };
    field!(q, data).write({
        (q.with(|__s| __s.data))
            .wrapping_add(::libcc2rs::VolatileAccess::new().get({ q.with(|__s| __s.status) }))
    });
    let mut r: Ptr<u32> = array_field_ptr!(p, regs);
    {
        let __access = ::libcc2rs::VolatileAccess::new();
        r.postfix_inc().write(1_u32)
    };
    ::libcc2rs::VolatileAccess::new().get({
        r.with_mut(|__v| {
            __v.prefix_dec();
        });
    });
    {
        let __access = ::libcc2rs::VolatileAccess::new();
        { elem!(r, 2).with_mut(|__v| *__v = *__v << 1) }
    };
    printf!(
        b"%u %u %u %u %u %u\n",
        ::libcc2rs::VolatileAccess::new().get({ p.with(|__s| __s.status) }),
        { (*d.borrow()).data },
        ::libcc2rs::VolatileAccess::new().get({ (array_elem!(d.as_pointer(), regs, 0).read()) }),
        ::libcc2rs::VolatileAccess::new().get({ (array_elem!(d.as_pointer(), regs, 1).read()) }),
        ::libcc2rs::VolatileAccess::new().get({ (array_elem!(d.as_pointer(), regs, 2).read()) }),
        ::libcc2rs::VolatileAccess::new().get({ ((r.offset((2) as isize)).read()) })
    );
    let mut pp: Ptr<i32> = (counter_1.with(|v| v.as_pointer()));
    let mut old: i32 = ::libcc2rs::VolatileAccess::new().get({
        let __value = ::std::hint::black_box((pp).clone()).with_mut(|__v| __v.postfix_dec());
        __value
    });
    printf!(
        b"%d %d %d\n",
        old,
        ::libcc2rs::VolatileAccess::new().get({ (::std::hint::black_box((pp).clone()).read()) }),
        (({
            let __access = ::libcc2rs::VolatileAccess::new();
            counter_1.with(|rc| *rc.borrow_mut() = 4);
            counter_1.with(|rc| *rc.borrow())
        }) + 1)
    );
    let mut x: f64 = 1.5_f64;
    x *= 2_f64;
    printf!(b"%g\n", ::std::hint::black_box(x));
    let mut b: bool = true;
    if (((::std::hint::black_box(b) as i32) != 0)
        && (!({
            b = false;
            b
        })))
    {
        printf!(b"%d\n", (::std::hint::black_box(b) as i32));
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = flag_0.with(|_| ());
    let _ = counter_1.with(|_| ());
}
