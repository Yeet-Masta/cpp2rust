extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct S {
    #[offset(0)]
    pub a: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub n: Ptr<i8>,
}
thread_local!(
    pub static g_0: Value<Ptr<i32>> = Rc::new(RefCell::new(__literal0_1.with(|v| v.decay())));
);
thread_local!(
    pub static gs_2: Value<Ptr<S>> = Rc::new(RefCell::new((__literal1_3.with(|v| v.as_pointer()))));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let __literal2: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..3).map(|_| 0_i32).collect::<Box<[i32]>>()));
    let __literal3: Value<S> = <Value<S>>::default();
    let __literal4: Value<S> = <Value<S>>::default();
    let __literal5: Value<i32> = Rc::new(RefCell::new(0_i32));
    let __literal6: Value<i32> = Rc::new(RefCell::new(0_i32));
    let __literal7: Value<Box<[Ptr<S>]>> = Rc::new(RefCell::new(
        (0..3).map(|_| Ptr::<S>::null()).collect::<Box<[Ptr<S>]>>(),
    ));
    let mut p: Ptr<i32> = ({
        *__literal2.borrow_mut() = Box::<[_]>::from([1, 2, 3]);
        (__literal2.decay())
    });
    elem!(p, 1).write(9);
    printf!(b"%d %d\n", (elem!(p, 0).read()), (elem!(p, 1).read()));
    let mut s: Ptr<S> = ({
        (*__literal3.borrow_mut()) = S {
            a: 4,
            n: Ptr::<i8>::null(),
        };
        (__literal3.as_pointer())
    });
    field!(s, a).with_mut(|__v| __v.postfix_inc());
    printf!(b"%d\n", s.with(|__s| __s.a));
    elem!((*g_0.with(Value::clone).borrow()), 0).with_mut(|__v| __v.postfix_inc());
    printf!(
        b"%d %s\n",
        (elem!((*g_0.with(Value::clone).borrow()), 0).read()),
        (*gs_2.with(Value::clone).borrow()).with(|__s| __s.n.clone())
    );
    let mut last: Ptr<S> = Ptr::<S>::null();
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                let mut q: Ptr<S> = ({
                    (*__literal4.borrow_mut()) = S {
                        a: i,
                        n: Ptr::<i8>::from_string_literal(b"l"),
                    };
                    (__literal4.as_pointer())
                });
                {
                    field!(q, a).with_mut(|__v| *__v = *__v + 10)
                };
                if (i == 2) {
                    {
                        last = (q).clone();
                        printf!(b"%d\n", last.with(|__s| __s.a))
                    };
                }
            }
            i.postfix_inc();
        }
    }
    let mut k: i32 = (3
        + (({
            (*__literal5.borrow_mut()) = 4;
            (__literal5.as_pointer())
        })
        .read()));
    printf!(b"%d\n", k);
    let mut z: Ptr<i32> = ({
        (*__literal6.borrow_mut()) = k;
        (__literal6.as_pointer())
    });
    {
        z.with_mut(|__v| *__v = *__v + 1)
    };
    printf!(b"%d %d\n", (z.read()), k);
    let arr: Value<Box<[S]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        S {
            a: 1,
            n: Ptr::<i8>::from_string_literal(b"a"),
        },
        S {
            a: 2,
            n: Ptr::<i8>::from_string_literal(b"b"),
        },
    ])));
    let mut pp: Ptr<Ptr<S>> = ({
        *__literal7.borrow_mut() = Box::<[_]>::from([
            (arr.decay().offset(0)),
            (arr.decay().offset(1)),
            Ptr::<S>::null(),
        ]);
        (__literal7.decay())
    });
    'loop_: while !(pp.read()).is_null() {
        'for_body: {
            printf!(b"%s", (pp.read()).with(|__s| __s.n.clone()));
        }
        pp.postfix_inc();
    }
    printf!(b"\n");
    printf!(b"%d\n", ({ cm_4() }));
    return 0;
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct P {
    #[offset(0)]
    pub n: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub v: Ptr<i32>,
}
thread_local!(
    pub static count_5: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn next_6() -> i32 {
    return (*(*count_5.with(Value::clone).borrow_mut()).prefix_inc());
}
pub fn cm_4() -> i32 {
    let __literal8: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..3).map(|_| 0_i32).collect::<Box<[i32]>>()));
    let __literal9: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..4).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let __literal10: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..4).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let __literal11: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..3).map(|_| 0_i32).collect::<Box<[i32]>>()));
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let y: Value<i32> = Rc::new(RefCell::new(2));
    let mut p: Ptr<i32> = (y.as_pointer());
    {
        (*x.borrow_mut()) = 5;
        (p).clone()
    }
    .write(7);
    {
        let __place = {
            (*x.borrow_mut()).postfix_inc();
            (x.as_pointer())
        };
        __place.with_mut(|__v| *__v = *__v + 2)
    };
    let mut q: P = P {
        n: 3,
        v: ({
            *__literal8.borrow_mut() =
                Box::<[_]>::from([({ next_6() }), ({ next_6() }), ({ next_6() })]);
            (__literal8.decay())
        }),
    };
    let mut s: Ptr<i8> = ({
        *__literal9.borrow_mut() = i8::array_from_literal(b"abc\0");
        (__literal9.decay())
    });
    let mut t: Ptr<i8> = ({
        *__literal10.borrow_mut() =
            Box::<[_]>::from([(('x' as i32) as i8), (('y' as i32) as i8), 0_i8, 0_i8]);
        (__literal10.decay())
    });
    printf!(
        b"%d %d %d %s %s %zu\n",
        (*x.borrow()),
        (*y.borrow()),
        (elem!(q.v, 2).read()),
        (s).clone(),
        (t).clone(),
        ::std::mem::size_of::<[i32; 2]>()
    );
    let mut total: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                {
                    let mut k: Ptr<i32> = ({
                        *__literal11.borrow_mut() = Box::<[_]>::from([i, (i + 1), -1_i32]);
                        (__literal11.decay())
                    });
                    'loop_: while ((k.read()) >= 0) {
                        'for_body: {
                            total += (k.read());
                        }
                        k.postfix_inc();
                    }
                }
            }
            i.postfix_inc();
        }
    }
    return total;
}
thread_local!(
    pub static __literal0_1: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([7, 8, 9])));
);
thread_local!(
    pub static __literal1_3: Value<S> = Rc::new(RefCell::new(S {
        a: 5,
        n: Ptr::<i8>::from_string_literal(b"five"),
    }));
);
pub fn __cpp2rust_init_globals() {
    let _ = g_0.with(|_| ());
    let _ = gs_2.with(|_| ());
    let _ = count_5.with(|_| ());
    let _ = __literal0_1.with(|_| ());
    let _ = __literal1_3.with(|_| ());
}
