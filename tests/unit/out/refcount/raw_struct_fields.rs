extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(6)]
pub struct inner {
    #[offset(0)]
    pub a: i16,
    #[offset(2)]
    #[byte_size(3)]
    #[array_len(3)]
    pub tag: Box<[i8]>,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(5656)]
pub struct state {
    #[offset(0)]
    pub id: i32,
    #[offset(4)]
    #[bits(32, 3)]
    pub flag: u32,
    #[offset(4)]
    #[bits(35, 29)]
    pub rest: u32,
    #[offset(8)]
    #[byte_size(1548)]
    #[array_len(6, 258)]
    pub codes: Box<[Box<[u8]>]>,
    #[offset(1556)]
    #[byte_size(48)]
    #[array_len(2, 3, 4)]
    pub cube: Box<[Box<[Box<[u16]>]>]>,
    #[offset(1604)]
    #[byte_size(24)]
    #[array_len(2, 2)]
    pub grid: Box<[Box<[inner]>]>,
    #[offset(1628)]
    #[byte_size(6)]
    pub one: inner,
    #[offset(1640)]
    #[byte_size(8)]
    pub next: Ptr<state>,
    #[offset(1648)]
    #[byte_size(8)]
    pub fn_: FnPtr<fn(Ptr<state>, i32) -> i32>,
    #[offset(1656)]
    #[byte_size(4000)]
    #[array_len(500)]
    pub big: Box<[f64]>,
}
pub fn zalloc_0(mut opaque: AnyPtr, mut n: usize, mut size: usize) -> AnyPtr {
    return libcc2rs::c_calloc((n), (size));
}
pub fn add_1(mut s: Ptr<state>, mut x: i32) -> i32 {
    return ({ field!(s, id).read() } + { x });
}
pub fn total_2(mut p: Ptr<u8>, mut n: i32) -> i32 {
    let mut t: i32 = 0;
    'loop_: while (n.postfix_dec() != 0) {
        t += ((p.postfix_inc().read()) as i32);
    }
    return t;
}
pub fn fill_3(mut row: Ptr<u8>, mut v: i32, mut n: i32) {
    {
        let mut i: i32 = 0;
        'loop_: while (i < n) {
            'for_body: {
                elem!(row, i).write((v as u8));
            }
            i.prefix_inc();
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut alloc: FnPtr<fn(AnyPtr, usize, usize) -> AnyPtr> =
        FnPtr::<fn(AnyPtr, usize, usize) -> AnyPtr>::new(zalloc_0);
    let mut s: Ptr<state> =
        ({ alloc.call((AnyPtr::default()), 1_usize, 5656usize) }).reinterpret_cast::<state>();
    field!(s, id).write(4);
    {
        match ({ 5_u32 }, &(s)) {
            (__tmp_0, __tmp_1) => __tmp_1.with_mut(|__tmp_1| {
                (*__tmp_1).flag = ((__tmp_0) & 0x7);
            }),
        }
    };
    {
        match ({ 1000_u32 }, &(s)) {
            (__tmp_2, __tmp_3) => __tmp_3.with_mut(|__tmp_3| {
                (*__tmp_3).rest = ((__tmp_2) & 0x1fffffff);
            }),
        }
    };
    field!(s, fn_).write(FnPtr::<fn(Ptr<state>, i32) -> i32>::new(add_1));
    field!(s, next).write((s).clone());
    {
        let mut t: i32 = 0;
        'loop_: while (t < 6) {
            'for_body: {
                {
                    let mut v: i32 = 0;
                    'loop_: while (v < 258) {
                        'for_body: {
                            index!(index!(field!(s, codes), t), v).write(((t * v) as u8));
                        }
                        v.prefix_inc();
                    }
                }
            }
            t.prefix_inc();
        }
    }
    index!(index!(index!(field!(s, cube), 1), 2), 3).write(77_u16);
    index!(index!(index!(field!(s, cube), 1), 2), 3).with_mut(|__v| __v.postfix_inc());
    index!(index!(index!(field!(s, cube), 0), 1), 2)
        .write({ ((index!(index!(index!(field!(s, cube), 0), 1), 2).read() as i32) + 5) as u16 });
    field!(index!(index!(field!(s, grid), 1), 0), a).write((-3_i32 as i16));
    array_elem!(
        array_field_ptr!(s, grid).offset(1).decay().offset(0),
        tag,
        2
    )
    .write((('z' as i32) as i8));
    field!(s, one).write({ ((*s.upgrade().deref()).grid[(1) as usize][(0) as usize]).clone() });
    field!(field!(s, one), a).write({ ((field!(field!(s, one), a).read() as i32) * 2) as i16 });
    {
        let mut i: i32 = 0;
        'loop_: while (i < 500) {
            'for_body: {
                array_elem!(s, big, i).write(((i as f64) * 0.5_f64));
            }
            i.prefix_inc();
        }
    }
    ({ fill_3(array_field_ptr!(s, codes).offset(2).decay(), 1, 258) });
    ({
        fill_3(
            (array_field_ptr!(s, codes).offset(3).decay().offset(250)),
            9,
            8,
        )
    });
    {
        let mut __tmp_4 = {
            (array_field_ptr!(s, cube)
                .offset(0)
                .decay()
                .offset(0)
                .decay())
            .to_any()
        };
        (__tmp_4).memset(
            (0) as u8,
            ((::std::mem::size_of::<[u16; 4]>() as usize).wrapping_mul(4_usize)),
        );
        ((__tmp_4).clone())
    };
    printf!(
        b"%d %u %u %d\n",
        field!(field!(s, next).cloned(), id).read(),
        (field!(s, flag).read() as i32),
        (field!(s, rest).read() as i32),
        ({ field!(s, fn_).cloned().call((s).clone(), 3,) })
    );
    printf!(
        b"%d %d %d %d\n",
        ({ total_2(array_field_ptr!(s, codes).offset(2).decay(), 258,) }),
        ({ total_2(array_field_ptr!(s, codes).offset(3).decay(), 258,) }),
        (index!(index!(field!(s, codes), 5), 51).read() as i32),
        (index!(
            index!(
                field!(field!(field!(s, next).cloned(), next).cloned(), codes),
                4
            ),
            4
        )
        .read() as i32)
    );
    printf!(
        b"%d %d %d\n",
        (index!(index!(index!(field!(s, cube), 1), 2), 3).read() as i32),
        (index!(index!(index!(field!(s, cube), 0), 1), 2).read() as i32),
        (index!(index!(index!(field!(s, cube), 1), 0), 0).read() as i32)
    );
    printf!(
        b"%d %c %d %c\n",
        (field!(index!(index!(field!(s, grid), 1), 0), a).read() as i32),
        (array_elem!(
            array_field_ptr!(s, grid).offset(1).decay().offset(0),
            tag,
            2
        )
        .read() as i32),
        (field!(field!(s, one), a).read() as i32),
        (array_elem!(field_ptr!(s, one), tag, 2).read() as i32)
    );
    let mut plane: Ptr<Box<[u16]>> = array_field_ptr!(s, cube).offset(1).decay();
    printf!(
        b"%d\n",
        ((elem!(plane.offset((2) as isize).decay(), 3).read()) as i32)
    );
    let mut sum: f64 = 0_f64;
    {
        let mut i: i32 = 0;
        'loop_: while (i < 500) {
            'for_body: {
                sum += array_elem!(s, big, i).read();
            }
            i.prefix_inc();
        }
    }
    printf!(b"%g\n", sum);
    let mut slot: Ptr<Ptr<CFile>> = libcc2rs::c_malloc(((8usize as usize).wrapping_mul(2_usize)))
        .reinterpret_cast::<Ptr<CFile>>();
    elem!(slot, 1).write(libcc2rs::c_stdout());
    fprintf!((elem!(slot, 1).read()), b"stream\n");
    libcc2rs::c_free(((slot).to_any()));
    libcc2rs::c_free(((s).to_any()));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
