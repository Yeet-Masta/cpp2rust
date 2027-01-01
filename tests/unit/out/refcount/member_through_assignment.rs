extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(40)]
pub struct page {
    #[offset(0)]
    pub v: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<page>,
    #[offset(16)]
    #[byte_size(8)]
    pub prev: Ptr<page>,
    #[offset(24)]
    #[byte_size(12)]
    #[array_len(3)]
    pub a: Box<[i32]>,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct cache {
    #[offset(0)]
    #[byte_size(8)]
    pub first: Ptr<page>,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x: Value<page> = Rc::new(RefCell::new(page {
        v: 1,
        next: Ptr::<page>::null(),
        prev: Ptr::<page>::null(),
        a: Box::<[_]>::from([0; 3]),
    }));
    let y: Value<page> = Rc::new(RefCell::new(page {
        v: 2,
        next: Ptr::<page>::null(),
        prev: Ptr::<page>::null(),
        a: Box::<[_]>::from([0; 3]),
    }));
    let z: Value<page> = Rc::new(RefCell::new(page {
        v: 3,
        next: Ptr::<page>::null(),
        prev: Ptr::<page>::null(),
        a: Box::<[_]>::from([0; 3]),
    }));
    let c: Value<cache> = Rc::new(RefCell::new(cache {
        first: (x.as_pointer()),
    }));
    let mut pc: Ptr<cache> = (c.as_pointer());
    let mut pp: Ptr<Ptr<page>> = (field_ptr!(pc, first));
    let mut p: Ptr<page> = (y.as_pointer());
    field!(
        ({
            field!(p, next).write((pp.read()));
            field!(p, next).cloned()
        }),
        prev
    )
    .write((p).clone());
    pp.write((p).clone());
    printf!(
        b"%d %d\n",
        field!({ (*y.borrow()).next.clone() }, v).read(),
        field!({ (*x.borrow()).prev.clone() }, v).read()
    );
    field!(
        ({
            p = (z.as_pointer());
            (p).clone()
        }),
        v
    )
    .write(5);
    array_elem!(
        ({
            field!(p, next).write((x.as_pointer()));
            field!(p, next).cloned()
        }),
        a,
        1
    )
    .write(8);
    {
        field!(
            ({
                field!(pc, first).write((p).clone());
                field!(pc, first).cloned()
            }),
            v
        )
        .with_mut(|__v| *__v = *__v + 2)
    };
    printf!(
        b"%d %d %d\n",
        { (*z.borrow()).v },
        (array_elem!(x.as_pointer(), a, 1).read()),
        field!({ (*c.borrow()).first.clone() }, v).read()
    );
    let mut i: i32 = field!(
        ({
            field!(p, prev).write((y.as_pointer()));
            field!(p, prev).cloned()
        }),
        v
    )
    .read();
    array_elem!(
        ({
            field!(p, prev).write((y.as_pointer()));
            field!(p, prev).cloned()
        }),
        a,
        2
    )
    .with_mut(|__v| __v.postfix_inc());
    let mut q: Ptr<i32> = array_field_ptr!(
        ({
            p = (x.as_pointer());
            (p).clone()
        }),
        a
    );
    elem!(q, 0).write(4);
    ({
        q = array_field_ptr!(y.as_pointer(), a);
        (q).clone()
    })
    .write(6);
    elem!(
        ({
            q = array_field_ptr!(y.as_pointer(), a);
            (q).clone()
        }),
        1
    )
    .write(7);
    printf!(
        b"%d %d %d %d %d\n",
        i,
        (array_elem!(y.as_pointer(), a, 2).read()),
        (array_elem!(x.as_pointer(), a, 0).read()),
        (array_elem!(y.as_pointer(), a, 0).read()),
        (array_elem!(y.as_pointer(), a, 1).read())
    );
    field!(
        {
            p.prefix_dec();
            {
                p = (y.as_pointer());
                (p).clone()
            }
        },
        v
    )
    .write(11);
    field!(
        (if (i != 0) {
            (x.as_pointer())
        } else {
            (y.as_pointer())
        }),
        v
    )
    .write(12);
    field!(
        ({
            p += 0;
            (p).clone()
        }),
        v
    )
    .with_mut(|__v| __v.postfix_inc());
    printf!(b"%d %d\n", { (*y.borrow()).v }, { (*x.borrow()).v });
    let tv: Value<libcc2rs::Timeval> = Rc::new(RefCell::new(Default::default()));
    printf!(b"%d\n", {
        let mut __tmp_0 = { (tv.as_pointer()) };
        match nix::time::clock_gettime(nix::time::ClockId::CLOCK_REALTIME) {
            Ok(__ts) => {
                (__tmp_0).with_mut(|__tv| {
                    __tv.tv_sec = __ts.tv_sec() as i64;
                    __tv.tv_usec = (__ts.tv_nsec() / 1000) as i64;
                });
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
