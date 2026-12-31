extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(48)]
pub struct body {
    #[offset(0)]
    #[byte_size(16)]
    pub at: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
    #[offset(16)]
    #[byte_size(16)]
    pub speed: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
    #[offset(32)]
    pub tag: i8,
}
pub fn advance_0(
    mut b: Ptr<body>,
    mut dt: f32,
) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    {
        let __rhs = ({ b.with(|__s| __s.speed.clone()) } * {
            <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::splat(dt)
        });
        field!(b, at).with_mut(|__v| *__v = *__v + __rhs)
    };
    return b.with(|__s| __s.at.clone());
}
pub fn dot_1(
    a: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
    b: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
) -> f32 {
    let a: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(a));
    let b: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(b));
    let p: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(((*a.borrow()) * (*b.borrow()))));
    return ((((*p.borrow()).lanes[(0) as usize] + (*p.borrow()).lanes[(1) as usize])
        + (*p.borrow()).lanes[(2) as usize])
        + (*p.borrow()).lanes[(3) as usize]);
}
pub fn show_2(v: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>) {
    let v: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(v));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                printf!(b"%d ", (*v.borrow()).lanes[(i) as usize]);
            }
            i.prefix_inc();
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
}
pub fn sum_3(mut p: Ptr<f32>, mut n: i32) -> f32 {
    let s: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f32; 4],
            ::libcc2rs::Align16,
        >>::from_first([0_f32])));
    let mut i: i32 = 0;
    'loop_: while ((i + 4) <= n) {
        'for_body: {
            let x: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
                <Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>>::default();
            {
                let mut __tmp_0 = { (x.as_pointer()).to_any() };
                (__tmp_0).memcpy(
                    &((p.offset((i) as isize)).to_any()),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()),
                );
                ((__tmp_0).clone())
            };
            (*s.borrow_mut()) += (*x.borrow()).clone();
        }
        i += 4;
    }
    let mut r: f32 = ((((*s.borrow()).lanes[(0) as usize] + (*s.borrow()).lanes[(1) as usize])
        + (*s.borrow()).lanes[(2) as usize])
        + (*s.borrow()).lanes[(3) as usize]);
    'loop_: while (i < n) {
        'for_body: {
            r += (elem!(p, i).read());
        }
        i.prefix_inc();
    }
    return r;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [i32; 4],
            ::libcc2rs::Align16,
        >>::new([1, -2_i32, 3, 4])));
    let b: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
        (((*a.borrow()) * <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::splat(2))
            + <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::splat(1)),
    ));
    ({ show_2({ (*b.borrow()).clone() }) });
    ({
        show_2({
            ((*a.borrow()).clone()).lanes_gt(
                <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::splat(2),
            )
        })
    });
    ({ show_2({ ((*a.borrow()).clone()).lanes_eq((*b.borrow()).clone()) }) });
    ({ show_2({ -(*a.borrow()) }) });
    ({ show_2({ !(*a.borrow()) }) });
    ({
        show_2({ ((*a.borrow()) << <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::splat(2)) })
    });
    ({
        show_2({ ((*a.borrow()) >> <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::splat(1)) })
    });
    ({
        show_2({ ((*a.borrow()) % <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::splat(2)) })
    });
    ({
        show_2({
            (((*a.borrow()) & <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::splat(3))
                | <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::splat(8))
        })
    });
    ({
        show_2({
            ((*b.borrow())
                - ((*a.borrow()) / <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::splat(2)))
        })
    });
    (*a.borrow_mut()).lanes[(1) as usize] = 40;
    (*a.borrow_mut()).lanes[(2) as usize].postfix_inc();
    (*a.borrow_mut()) += (*b.borrow()).clone();
    (*a.borrow_mut()) <<= <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::splat(1);
    ({ show_2({ (*a.borrow()).clone() }) });
    let u: Value<::libcc2rs::Vector<[u32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [u32; 4],
            ::libcc2rs::Align16,
        >>::new([
            4294967295_u32,
            2_u32,
            3_u32,
            4_u32,
        ])));
    (*u.borrow_mut()) += <::libcc2rs::Vector<[u32; 4], ::libcc2rs::Align16>>::splat(1_u32);
    printf!(
        b"%u %u\n",
        (*u.borrow()).lanes[(0) as usize],
        (*u.borrow()).lanes[(3) as usize]
    );
    let f: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f32; 4],
            ::libcc2rs::Align16,
        >>::new([
            1.5_f32, 2_f32, 3_f32, 4_f32,
        ])));
    printf!(
        b"%g %g\n",
        (({ dot_1({ (*f.borrow()).clone() }, { (*f.borrow()).clone() },) }) as f64),
        ((*f.borrow()).lanes[(2) as usize] as f64)
    );
    let body: Value<body> = Rc::new(RefCell::new(body {
        at: <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::new([0_f32, 0_f32, 0_f32, 1_f32]),
        speed: <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::new([
            1_f32, 2_f32, 3_f32, 0_f32,
        ]),
        tag: (('t' as i32) as i8),
    }));
    ({ advance_0((body.as_pointer()), 0.5_f32) });
    let at: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(({ advance_0((body.as_pointer()), 0.5_f32) })));
    printf!(
        b"%g %g %g %zu %zu\n",
        ((*at.borrow()).lanes[(0) as usize] as f64),
        ((*at.borrow()).lanes[(1) as usize] as f64),
        ((*body.borrow()).at.lanes[(2) as usize] as f64),
        48usize,
        ::std::mem::align_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()
    );
    let data: Value<Box<[f32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_f32, 2_f32, 3_f32, 4_f32, 5_f32, 6_f32, 7_f32,
    ])));
    printf!(b"%g\n", (({ sum_3(data.decay(), 7,) }) as f64));
    let bits: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        >((*f.borrow()).clone())));
    printf!(b"%#x\n", (*bits.borrow()).lanes[(0) as usize]);
    let mut two: u64 = ::libcc2rs::bit_cast::<::libcc2rs::Vector<[i32; 2], ::libcc2rs::Align8>, u64>(
        <::libcc2rs::Vector<[i32; 2], ::libcc2rs::Align8>>::new([1, 2]),
    );
    printf!(b"%#llx\n", (two as u64));
    let shuffled: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [i32; 4],
            ::libcc2rs::Align16,
        >>::shuffle(
            (*a.borrow()).clone(),
            (*b.borrow()).clone(),
            [3, 2, 5, 4],
        )));
    ({ show_2({ (*shuffled.borrow()).clone() }) });
    ({
        show_2({
            <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::convert_from((*f.borrow()).clone())
        })
    });
    let bytes: Value<::libcc2rs::Vector<[u8; 16], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [u8; 16],
            ::libcc2rs::Align16,
        >>::from_first([0_u8])));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 16) {
            'for_body: {
                (*bytes.borrow_mut()).lanes[(i) as usize] = ((i * 20) as u8);
            }
            i.prefix_inc();
        }
    }
    (*bytes.borrow_mut()) += <::libcc2rs::Vector<[u8; 16], ::libcc2rs::Align16>>::splat(10_u8);
    printf!(
        b"%d %d\n",
        ((*bytes.borrow()).lanes[(15) as usize] as i32),
        ((*bytes.borrow()).lanes[(2) as usize] as i32)
    );
    let p: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f32; 4],
            ::libcc2rs::Align16,
        >>::new([1_f32, 2_f32, 3_f32, 4_f32])));
    (*p.borrow_mut()).lanes[(0) as usize] = 10_f32;
    {
        let __lanes =
            <::libcc2rs::Vector<[f32; 2], ::libcc2rs::Align8>>::pick((*p.borrow()).clone(), [1, 0]);
        (*p.borrow_mut()).put([2, 3], __lanes);
    };
    printf!(
        b"%g %g %g %g\n",
        ((*p.borrow()).lanes[(0) as usize] as f64),
        ((*p.borrow()).lanes[(1) as usize] as f64),
        ((*p.borrow()).lanes[(2) as usize] as f64),
        ((*p.borrow()).lanes[(3) as usize] as f64)
    );
    let q: Value<::libcc2rs::Vector<[f32; 3], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f32; 3],
            ::libcc2rs::Align16,
        >>::pick(
            (*p.borrow()).clone(), [2, 1, 0]
        )));
    printf!(
        b"%g %g %g %zu\n",
        ((*q.borrow()).lanes[(0) as usize] as f64),
        ((*q.borrow()).lanes[(1) as usize] as f64),
        ((*q.borrow()).lanes[(2) as usize] as f64),
        ::std::mem::size_of::<::libcc2rs::Vector<[f32; 3], ::libcc2rs::Align16>>()
    );
    let h: Value<::libcc2rs::Vector<[f32; 2], ::libcc2rs::Align8>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f32; 2],
            ::libcc2rs::Align8,
        >>::pick((*p.borrow()).clone(), [2, 3])));
    let joined: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f32; 4],
            ::libcc2rs::Align16,
        >>::new([
            (*h.borrow()).lanes[(0) as usize],
            (*h.borrow()).lanes[(1) as usize],
            5_f32,
            6_f32,
        ])));
    printf!(
        b"%g %g %g\n",
        ((*h.borrow()).lanes[(0) as usize] as f64),
        ((*joined.borrow()).lanes[(1) as usize] as f64),
        ((*joined.borrow()).lanes[(3) as usize] as f64)
    );
    let grid: Value<Box<[::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::new([1_f32, 2_f32, 3_f32, 4_f32]),
            <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::new([5_f32, 6_f32, 7_f32, 8_f32]),
        ])));
    let mut g: Ptr<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = grid.decay();
    index!(elem!(g, 1), 2).write(70_f32);
    printf!(
        b"%g %g\n",
        (((g.offset((1) as isize)).read()).lanes[(2) as usize] as f64),
        ((elem!((grid.decay().reinterpret_cast::<f32>()), 5).read()) as f64)
    );
    let mut lane: Ptr<f32> = (grid.decay().offset(0))
        .reinterpret_cast::<f32>()
        .offset((1) as isize);
    lane.write(20_f32);
    printf!(
        b"%g\n",
        ((*grid.borrow())[(0) as usize].lanes[(1) as usize] as f64)
    );
    let z: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f32; 4],
            ::libcc2rs::Align16,
        >>::from_first([])));
    printf!(b"%g\n", ((*z.borrow()).lanes[(3) as usize] as f64));
    let d: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f64; 2],
            ::libcc2rs::Align16,
        >>::new([1_f64, 2_f64])));
    (*d.borrow_mut()) /= <::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>::splat(4_f64);
    printf!(
        b"%g %g\n",
        (*d.borrow()).lanes[(0) as usize],
        (*d.borrow()).lanes[(1) as usize]
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
