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
pub struct fg {
    #[offset(0)]
    pub jointype: u8,
    #[offset(1)]
    #[bits(8, 3)]
    pub isX: u32,
    #[offset(1)]
    #[bits(11, 5)]
    pub y: u32,
    #[offset(8)]
    #[byte_size(8)]
    pub q: Ptr<i32>,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct item {
    #[offset(0)]
    #[byte_size(16)]
    pub fg: fg,
    #[offset(16)]
    pub s: i16,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct sys {
    #[offset(0)]
    #[byte_size(8)]
    pub name: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub cur: FnPtr<fn()>,
}
thread_local!(
    pub static table_0: Value<Box<[sys]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        sys {
            name: Ptr::<i8>::from_string_literal(b"fcntl"),
            cur: FnPtr::<fn(i32, i32, Box<[VaArg]>) -> i32>::new(c_fcntl).cast::<fn()>(),
        },
        sys {
            name: Ptr::<i8>::from_string_literal(b"mremap"),
            cur: FnPtr::<fn(AnyPtr, usize, usize, i32, Box<[VaArg]>) -> AnyPtr>::new(c_mremap)
                .cast::<fn()>(),
        },
        sys {
            name: Ptr::<i8>::from_string_literal(b"ioctl"),
            cur: FnPtr::<fn(i32, u64, Box<[VaArg]>) -> i32>::new(c_ioctl).cast::<fn()>(),
        },
        sys {
            name: Ptr::<i8>::from_string_literal(b"open"),
            cur: FnPtr::<fn(Ptr<i8>, i32, Box<[VaArg]>) -> i32>::new(c_open).cast::<fn()>(),
        },
        sys {
            name: Ptr::<i8>::from_string_literal(b"close"),
            cur: FnPtr::<fn(i32) -> i32>::new(close_pointer_5).cast::<fn()>(),
        },
    ])));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let it: Value<Box<[item]>> = Rc::new(RefCell::new(
        (0..3).map(|_| <item>::default()).collect::<Box<[item]>>(),
    ));
    {
        let mut __tmp_0 = { (it.decay()).to_any() };
        (__tmp_0).memset((0) as u8, (72usize));
        ((__tmp_0).clone())
    };
    (*it.borrow_mut())[(1) as usize].fg.jointype = 4_u8;
    (*it.borrow_mut())[(2) as usize].s = 1_i16;
    (*it.borrow_mut())[(2) as usize].fg.jointype = {
        (({ (*it.borrow())[(2) as usize].fg.jointype } as i32)
            | ({ (*it.borrow())[(1) as usize].fg.jointype } as i32)) as u8
    };
    {
        let __tmp_1 = (({
            (*it.borrow_mut())[(1) as usize].fg.jointype =
                { (({ (*it.borrow())[(1) as usize].fg.jointype } as i32) | 3) as u8 };
            { (*it.borrow())[(1) as usize].fg.jointype }
        }) as i32);
        (*it.borrow_mut())[(0) as usize].fg.jointype =
            { (({ (*it.borrow())[(0) as usize].fg.jointype } as i32) | __tmp_1) as u8 }
    };
    {
        match (
            {
                (({
                    match ({ 9_u32 }, { field_ptr!(it.decay().offset(1), fg) }) {
                        (__tmp_2, __tmp_3) => __tmp_3.with_mut(|__tmp_3| {
                            (*__tmp_3).y = ((__tmp_2) & 0x1f);
                            (*__tmp_3).y
                        }),
                    }
                }) as i32)
            },
            { field_ptr!(it.decay().offset(0), fg) },
        ) {
            (__tmp_4, __tmp_5) => __tmp_5.with_mut(|__tmp_5| {
                (*__tmp_5).isX = (((((*__tmp_5).isX as i32) | __tmp_4) as u32) & 0x7);
            }),
        }
    };
    {
        let __tmp_6 = (({
            (*it.borrow_mut())[(1) as usize].s =
                { (({ (*it.borrow())[(1) as usize].s } as i32) - 70000) as i16 };
            { (*it.borrow())[(1) as usize].s }
        }) as i32);
        (*it.borrow_mut())[(2) as usize].s =
            { (({ (*it.borrow())[(2) as usize].s } as i32) + __tmp_6) as i16 }
    };
    printf!(
        b"%d %d %d %d %d %d %d\n",
        ({ (*it.borrow())[(0) as usize].fg.jointype } as i32),
        ({ (*it.borrow())[(1) as usize].fg.jointype } as i32),
        ({ (*it.borrow())[(2) as usize].fg.jointype } as i32),
        ({ (*it.borrow())[(0) as usize].fg.isX } as i32),
        ({ (*it.borrow())[(1) as usize].fg.y } as i32),
        ({ (*it.borrow())[(2) as usize].s } as i32),
        ({ (*it.borrow())[(1) as usize].s } as i32)
    );
    let mut all: u8 = 0_u8;
    all = {
        ((all as i32)
            | (({
                (*it.borrow_mut())[(0) as usize].fg.jointype =
                    { (*it.borrow())[(1) as usize].fg.jointype };
                { (*it.borrow())[(0) as usize].fg.jointype }
            }) as i32)) as u8
    };
    let mut k: i32 = 0;
    k += (({
        (*it.borrow_mut())[(0) as usize].s = { (*it.borrow())[(2) as usize].s };
        { (*it.borrow())[(0) as usize].s }
    }) as i32);
    k |= (({
        match ({ 6_u32 }, { field_ptr!(it.decay().offset(0), fg) }) {
            (__tmp_7, __tmp_8) => __tmp_8.with_mut(|__tmp_8| {
                (*__tmp_8).isX = ((__tmp_7) & 0x7);
                (*__tmp_8).isX
            }),
        }
    }) as i32);
    printf!(
        b"%d %d %d\n",
        (all as i32),
        k,
        ({ (*it.borrow())[(0) as usize].fg.isX } as i32)
    );
    let mut fd: i32 = ({
        ({
            (*table_0.with(Value::clone).borrow())[(3) as usize]
                .cur
                .clone()
        }
        .cast::<fn(Ptr<i8>, i32, Box<[VaArg]>) -> i32>())
        .call(
            Ptr::<i8>::from_string_literal(b"/dev/null"),
            ::libc::O_RDWR,
            Box::new([]),
        )
    });
    let mut fl: i32 = ({
        ({
            (*table_0.with(Value::clone).borrow())[(0) as usize]
                .cur
                .clone()
        }
        .cast::<fn(i32, i32, Box<[VaArg]>) -> i32>())
        .call(fd, 3, Box::new([]))
    });
    printf!(b"%d\n", (fl & 3));
    printf!(
        b"%d\n",
        ({
            ({
                (*table_0.with(Value::clone).borrow())[(0) as usize]
                    .cur
                    .clone()
            }
            .cast::<fn(i32, i32, Box<[VaArg]>) -> i32>())
            .call(fd, 2, Box::new([(1).into()]))
        })
    );
    printf!(
        b"%d\n",
        ({
            ({
                (*table_0.with(Value::clone).borrow())[(0) as usize]
                    .cur
                    .clone()
            }
            .cast::<fn(i32, i32, Box<[VaArg]>) -> i32>())
            .call(fd, 1, Box::new([]))
        })
    );
    let n: Value<i32> = Rc::new(RefCell::new(0));
    printf!(
        b"%d\n",
        ((({
            ({
                (*table_0.with(Value::clone).borrow())[(2) as usize]
                    .cur
                    .clone()
            }
            .cast::<fn(i32, u64, Box<[VaArg]>) -> i32>())
            .call(fd, 21531_u64, Box::new([(n.as_pointer()).into()]))
        }) < 0) as i32)
    );
    printf!(
        b"%d\n",
        ({
            ({
                (*table_0.with(Value::clone).borrow())[(4) as usize]
                    .cur
                    .clone()
            }
            .cast::<fn(i32) -> i32>())
            .call(fd)
        })
    );
    let mut m: Ptr<i8> = libcc2rs::c_mmap(
        (AnyPtr::default()),
        (4096_usize),
        (1 | 2),
        (2 | 32),
        (-1_i32),
        (0 as ::libc::off_t),
    )
    .reinterpret_cast::<i8>();
    elem!(m, 5).write((('q' as i32) as i8));
    m = ({
        ({
            (*table_0.with(Value::clone).borrow())[(1) as usize]
                .cur
                .clone()
        }
        .cast::<fn(AnyPtr, usize, usize, i32, Box<[VaArg]>) -> AnyPtr>())
        .call((m).to_any(), 4096_usize, 8192_usize, 1, Box::new([]))
    })
    .reinterpret_cast::<i8>();
    elem!(m, 8000).write(1_i8);
    printf!(b"%c\n", ((elem!(m, 5).read()) as i32));
    libcc2rs::c_munmap(((m).to_any()), (8192_usize));
    return 0;
}
pub fn close_pointer_5(mut arg0: i32) -> i32 {
    return FdRegistry::close((arg0));
}
pub fn __cpp2rust_init_globals() {
    let _ = table_0.with(|_| ());
}
