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
pub struct list {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<list>,
    #[offset(8)]
    #[byte_size(8)]
    pub prev: Ptr<list>,
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct pt {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(56)]
pub struct job {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    pub name: Box<[i8]>,
    #[offset(8)]
    #[byte_size(16)]
    pub all: list,
    #[offset(24)]
    pub prio: i32,
    #[offset(32)]
    #[byte_size(16)]
    pub ready: list,
    #[offset(48)]
    #[byte_size(8)]
    pub at: pt,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(176)]
pub struct owner {
    #[offset(0)]
    pub tag: i32,
    #[offset(8)]
    #[byte_size(56)]
    pub main: job,
    #[offset(64)]
    #[byte_size(112)]
    #[array_len(2)]
    pub more: Box<[job]>,
}
pub fn add_0(mut n: Ptr<list>, mut h: Ptr<list>) {
    field!(n, next).write((h).clone());
    field!(n, prev).write(h.with(|__s| __s.prev.clone()));
    field!(h.with(|__s| __s.prev.clone()), next).write((n).clone());
    field!(h, prev).write((n).clone());
}
pub fn del_1(mut n: Ptr<list>) {
    field!(n.with(|__s| __s.prev.clone()), next).write(n.with(|__s| __s.next.clone()));
    field!(n.with(|__s| __s.next.clone()), prev).write(n.with(|__s| __s.prev.clone()));
    let __rhs = {
        field!(n, prev).write((n).clone());
        n.with(|__s| __s.prev.clone())
    };
    field!(n, next).write(__rhs);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let all: Value<list> = <Value<list>>::default();
    let ready: Value<list> = <Value<list>>::default();
    (*all.borrow_mut()).next = {
        {
            (*all.borrow_mut()).prev = (all.as_pointer());
            { (*all.borrow()).prev.clone() }
        }
    };
    (*ready.borrow_mut()).next = {
        {
            (*ready.borrow_mut()).prev = (ready.as_pointer());
            { (*ready.borrow()).prev.clone() }
        }
    };
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                let mut j: Ptr<job> = libcc2rs::c_malloc((56usize)).reinterpret_cast::<job>();
                {
                    let mut __tmp_0 = { array_field_ptr!(j, name) };
                    let __b = (Ptr::<i8>::from_string_literal(b"j%d")).with_c_bytes(|__fmt| {
                        libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(i).into()]))
                    });
                    (__tmp_0).write_c_bytes(&__b);
                    elem!((__tmp_0), __b.len()).write(0);
                    __b.len() as i32
                };
                field!(j, prio).write((i * i));
                field!(field!(j, at), x).write(i);
                field!(field!(j, at), y).write(-i);
                ({ add_0((field_ptr!(j, all)), (all.as_pointer())) });
                if ((i % 2) != 0) {
                    ({ add_0((field_ptr!(j, ready)), (ready.as_pointer())) });
                }
            }
            i.postfix_inc();
        }
    }
    let o: Value<owner> = <Value<owner>>::default();
    {
        let mut __tmp_1 = { (o.as_pointer()).to_any() };
        (__tmp_1).memset((0) as u8, (176usize));
        ((__tmp_1).clone())
    };
    {
        let mut __tmp_2 = { array_field_ptr!(field_ptr!(o.as_pointer(), main), name) };
        let mut __s = (Ptr::<i8>::from_string_literal(b"main")).to_c_u8_bytes();
        __s.push(0);
        (__tmp_2).write_c_bytes(&__s);
        ((__tmp_2).clone())
    };
    {
        let mut __tmp_3 = {
            array_field_ptr!(
                array_field_ptr!(o.as_pointer(), more).offset((1) as isize),
                name
            )
        };
        let mut __s = (Ptr::<i8>::from_string_literal(b"m1")).to_c_u8_bytes();
        __s.push(0);
        (__tmp_3).write_c_bytes(&__s);
        ((__tmp_3).clone())
    };
    (*o.borrow_mut()).main.prio = 50;
    field!(array_elem!(o.as_pointer(), more, 1), prio).write(60);
    ({
        add_0(
            (field_ptr!(field_ptr!(o.as_pointer(), main), ready)),
            (ready.as_pointer()),
        )
    });
    ({
        add_0(
            (field_ptr!(
                array_field_ptr!(o.as_pointer(), more).offset((1) as isize),
                ready
            )),
            (ready.as_pointer()),
        )
    });
    let arr: Value<Box<[job]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        job {
            name: i8::array_from_literal(b"a0\0\0\0\0\0\0"),
            all: <list>::default(),
            prio: 0_i32,
            ready: <list>::default(),
            at: <pt>::default(),
        },
        job {
            name: i8::array_from_literal(b"a1\0\0\0\0\0\0"),
            all: <list>::default(),
            prio: 9,
            ready: <list>::default(),
            at: <pt>::default(),
        },
        <job>::default(),
    ])));
    ({
        add_0(
            (field_ptr!(arr.decay().offset(1), ready)),
            (ready.as_pointer()),
        )
    });
    {
        let mut p: Ptr<list> = { (*ready.borrow()).next.clone() };
        'loop_: while ({ (p).clone() } != { (ready.as_pointer()) }) {
            'for_body: {
                let mut j: Ptr<job> =
                    (((p).reinterpret_cast::<i8>().offset(-((32_usize) as isize)))
                        .reinterpret_cast::<job>());
                field!(j, prio).with_mut(|__v| __v.postfix_inc());
                printf!(b"%s=%d ", array_field_ptr!(j, name), j.with(|__s| __s.prio));
            }
            p = p.with(|__s| __s.next.clone());
        }
    }
    printf!(
        b"\n%d %d %d\n",
        { (*o.borrow()).main.prio },
        array_elem!(o.as_pointer(), more, 1).with(|__s| __s.prio),
        { (*arr.borrow())[(1) as usize].prio }
    );
    let mut y: Ptr<i32> = (field_ptr!(field_ptr!(arr.decay().offset(2), at), y));
    field!(
        (((y).reinterpret_cast::<i8>().offset(-((4_usize) as isize))).reinterpret_cast::<pt>()),
        x
    )
    .write(12);
    let mut pp: Ptr<pt> = (field_ptr!(arr.decay().offset(2), at));
    field!(
        (((pp).reinterpret_cast::<i8>().offset(-((48_usize) as isize))).reinterpret_cast::<job>()),
        prio
    )
    .write(13);
    printf!(b"%d %d\n", { (*arr.borrow())[(2) as usize].at.x }, {
        (*arr.borrow())[(2) as usize].prio
    });
    let mut p: Ptr<list> = { (*all.borrow()).next.clone() };
    'loop_: while ({ (p).clone() } != { (all.as_pointer()) }) {
        let mut n: Ptr<list> = p.with(|__s| __s.next.clone());
        let mut j: Ptr<job> = (((p).reinterpret_cast::<i8>().offset(-((8_usize) as isize)))
            .reinterpret_cast::<job>());
        ({ del_1((p).clone()) });
        printf!(
            b"%s %d,%d ",
            array_field_ptr!(j, name),
            j.with(|__s| __s.at.x),
            j.with(|__s| __s.at.y)
        );
        libcc2rs::c_free(((j).to_any()));
        p = (n).clone();
    }
    printf!(
        b"%d\n",
        (({ { (*all.borrow()).next.clone() } } == { (all.as_pointer()) }) as i32)
    );
    let mut ow: Ptr<owner> = (((field_ptr!(o.as_pointer(), main))
        .reinterpret_cast::<i8>()
        .offset(-((8_usize) as isize)))
    .reinterpret_cast::<owner>());
    field!(ow, tag).write(4);
    printf!(b"%d\n", { (*o.borrow()).tag });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
