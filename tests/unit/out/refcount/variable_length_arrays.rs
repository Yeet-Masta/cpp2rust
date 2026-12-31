extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
thread_local!(
    pub static calls_0: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn next_1(mut n: i32) -> i32 {
    (*calls_0.with(Value::clone).borrow_mut()).prefix_inc();
    return n;
}
pub fn sum_2(mut n: i32, mut m: i32, mut a: Ptr<f64>) -> f64 {
    let mut s: f64 = 0_f64;
    {
        let mut i: i32 = 0;
        'loop_: while (i < n) {
            'for_body: {
                {
                    let mut j: i32 = 0;
                    'loop_: while (j < m) {
                        'for_body: {
                            s += (elem!((a.offset(((i as i64) * (m as i64)) as isize)), j).read());
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    return s;
}
pub fn multiply_3(
    mut n: i32,
    mut k: i32,
    mut m: i32,
    mut a: Ptr<i32>,
    mut b: Ptr<i32>,
    mut c: Ptr<i32>,
) {
    {
        let mut i: i32 = 0;
        'loop_: while (i < n) {
            'for_body: {
                {
                    let mut j: i32 = 0;
                    'loop_: while (j < m) {
                        'for_body: {
                            elem!((c.offset(((i as i64) * (m as i64)) as isize)), j).write(0);
                            {
                                let mut l: i32 = 0;
                                'loop_: while (l < k) {
                                    'for_body: {
                                        {
                                            let __rhs = ({
                                                (elem!(
                                                    (a.offset(((i as i64) * (k as i64)) as isize)),
                                                    l
                                                )
                                                .read())
                                            } * {
                                                (elem!(
                                                    (b.offset(((l as i64) * (m as i64)) as isize)),
                                                    j
                                                )
                                                .read())
                                            });
                                            elem!((c.offset(((i as i64) * (m as i64)) as isize)), j)
                                                .with_mut(|__v| *__v = *__v + __rhs)
                                        };
                                    }
                                    l.postfix_inc();
                                }
                            }
                        }
                        j.postfix_inc();
                    }
                }
            }
            i.postfix_inc();
        }
    }
}
pub fn row_size_4(mut n: i32, mut rows: Ptr<i32>) -> usize {
    let mut __length0: i64 = (n as i64);
    {
        n = 100;
        return ((__length0 as usize).wrapping_mul((::std::mem::size_of::<i32>() as usize)));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn reverse_5(mut s: Ptr<i8>) -> i32 {
    let mut n: usize = (s).to_c_string_iterator().count();
    let mut __length0: i64 = (((n).wrapping_add(1_usize)) as i64);
    let copy: Value<Box<[i8]>> = Rc::new(RefCell::new(
        (0..__length0).map(|_| 0_i8).collect::<Box<[i8]>>(),
    ));
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < n) {
            'for_body: {
                (*copy.borrow_mut())[(i) as usize] =
                    (elem!(s, ((n).wrapping_sub(1_usize)).wrapping_sub(i)).read());
            }
            i.prefix_inc();
        }
    }
    (*copy.borrow_mut())[(n) as usize] = 0_i8;
    return printf!(b"%s\n", copy.decay());
}
pub fn recurse_6(mut n: i32) -> i32 {
    let mut __length0: i64 = ((n + 1) as i64);
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(
        (0..__length0).map(|_| 0_i32).collect::<Box<[i32]>>(),
    ));
    (*a.borrow_mut())[(n) as usize] = n;
    return if (n != 0) {
        (({ recurse_6((n - 1)) }) + (*a.borrow())[(n) as usize])
    } else {
        (*a.borrow())[(0) as usize]
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let n: Value<i32> = Rc::new(RefCell::new(0_i32));
    let m: Value<i32> = Rc::new(RefCell::new(0_i32));
    let __length0: Value<i64> = <Value<i64>>::default();
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Default::default()));
    let __length1: Value<i64> = <Value<i64>>::default();
    let grid: Value<Box<[f64]>> = Rc::new(RefCell::new(Default::default()));
    let row: Value<Ptr<f64>> = Rc::new(RefCell::new(Ptr::<f64>::null()));
    let heap: Value<Ptr<f64>> = Rc::new(RefCell::new(Ptr::<f64>::null()));
    let __length2: Value<i64> = <Value<i64>>::default();
    let cube: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Default::default()));
    let flat: Value<Ptr<i32>> = Rc::new(RefCell::new(Ptr::<i32>::null()));
    let x: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| (0..3).map(|_| 0_i32).collect::<Box<[i32]>>())
            .collect::<Box<[Box<[i32]>]>>(),
    ));
    let y: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(
        (0..3)
            .map(|_| (0..2).map(|_| 0_i32).collect::<Box<[i32]>>())
            .collect::<Box<[Box<[i32]>]>>(),
    ));
    let z: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| (0..2).map(|_| 0_i32).collect::<Box<[i32]>>())
            .collect::<Box<[Box<[i32]>]>>(),
    ));
    let __length3: Value<i64> = <Value<i64>>::default();
    let l1: Value<Box<[i32]>> = Rc::new(RefCell::new(Default::default()));
    let l2: Value<Box<[i32]>> = Rc::new(RefCell::new(Default::default()));
    let names: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Default::default()));
    let k: Value<i32> = Rc::new(RefCell::new(0_i32));
    let __length5: Value<i64> = <Value<i64>>::default();
    let again: Value<Box<[i32]>> = Rc::new(RefCell::new(Default::default()));
    let other: Value<Box<[f64]>> = Rc::new(RefCell::new(Default::default()));
    let pick: Value<Ptr<f64>> = Rc::new(RefCell::new(Ptr::<f64>::null()));
    let fn_: Value<FnPtr<fn(i32, i32, Ptr<f64>) -> f64>> =
        Rc::new(RefCell::new(FnPtr::<fn(i32, i32, Ptr<f64>) -> f64>::null()));
    let __length7: Value<i64> = <Value<i64>>::default();
    let uneven: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Default::default()));
    let u: Value<Ptr<Box<[i32]>>> = Rc::new(RefCell::new(Ptr::<Box<[i32]>>::null()));
    goto_block!({
        '__entry: {
            *n.borrow_mut() = 3;
            *m.borrow_mut() = 4;
            *__length0.borrow_mut() = ((*n.borrow()) as i64);
            *a.borrow_mut() = (0..(*__length0.borrow()))
                .map(|_| 0_i32)
                .collect::<Box<[i32]>>();
            {
                let mut i: i32 = 0;
                'loop_: while (i < (*n.borrow())) {
                    'for_body: {
                        (*a.borrow_mut())[(i) as usize] = (i * i);
                    }
                    i.prefix_inc();
                }
            }
            (*n.borrow_mut()) = 10;
            printf!(
                b"%zu %zu %d %d\n",
                (((*__length0.borrow()) as usize)
                    .wrapping_mul((::std::mem::size_of::<i32>() as usize))),
                (((*__length0.borrow()) as usize)
                    .wrapping_mul((::std::mem::size_of::<i32>() as usize)))
                .wrapping_div((::std::mem::size_of::<i32>() as usize)),
                (*a.borrow())[(2) as usize],
                ((a.decay().offset((1) as isize)).read())
            );
            (*n.borrow_mut()) = 3;
            *__length1.borrow_mut() = ((*n.borrow()) as i64);
            *grid.borrow_mut() = (0..((*__length1.borrow()) * ((*m.borrow()) as i64)))
                .map(|_| 0_f64)
                .collect::<Box<[f64]>>();
            {
                let mut i: i32 = 0;
                'loop_: while (i < (*n.borrow())) {
                    'for_body: {
                        {
                            let mut j: i32 = 0;
                            'loop_: while (j < (*m.borrow())) {
                                'for_body: {
                                    elem!(
                                        (grid.decay().offset(
                                            ((i as i64) * ((*m.borrow()) as i64)) as isize
                                        )),
                                        j
                                    )
                                    .write({ (((i * (*m.borrow())) + j) as f64) });
                                }
                                j.prefix_inc();
                            }
                        }
                    }
                    i.prefix_inc();
                }
            }
            printf!(
                b"%g %zu %zu %zu\n",
                ({ sum_2({ (*n.borrow()) }, { (*m.borrow()) }, grid.decay(),) }),
                ((((*__length1.borrow()) * ((*m.borrow()) as i64)) as usize)
                    .wrapping_mul((::std::mem::size_of::<f64>() as usize))),
                ((((*m.borrow()) as i64) as usize)
                    .wrapping_mul((::std::mem::size_of::<f64>() as usize))),
                ::std::mem::size_of::<f64>()
            );
            *row.borrow_mut() = grid.decay();
            (*row.borrow_mut()) += ((*m.borrow()) as i64);
            printf!(
                b"%g %g ",
                (elem!((*row.borrow()), 1).read()),
                (elem!(
                    ((*row.borrow()).offset((1_i64 * ((*m.borrow()) as i64)) as isize)),
                    2
                )
                .read())
            );
            (({
                (*row.borrow_mut()) += ((*m.borrow()) as i64);
                (*row.borrow()).clone()
            })
            .offset(-(((*m.borrow()) as i64) as isize)));
            printf!(
                b"%g %td ",
                (elem!(
                    ((*row.borrow()).offset((0_i64 * ((*m.borrow()) as i64)) as isize)),
                    0
                )
                .read()),
                ({ (((*row.borrow()).clone() - grid.decay()) as i64) } / {
                    ((*m.borrow()) as i64)
                })
            );
            (*row.borrow_mut()) -= (2_i64 * ((*m.borrow()) as i64));
            printf!(
                b"%g %d\n",
                ((*row.borrow()).read()),
                (({ (*row.borrow()).clone() } == { grid.decay() }) as i32)
            );
            *heap.borrow_mut() = libcc2rs::c_malloc(
                ({
                    (((((*n.borrow()) as i64) * ((*m.borrow()) as i64)) as usize)
                        .wrapping_mul((::std::mem::size_of::<f64>() as usize)))
                }),
            )
            .reinterpret_cast::<f64>();
            {
                let mut __tmp_0 = { (*heap.borrow()).to_any() };
                (__tmp_0).memcpy(
                    &((grid.decay()).to_any()),
                    ({
                        ((((*__length1.borrow()) * ((*m.borrow()) as i64)) as usize)
                            .wrapping_mul((::std::mem::size_of::<f64>() as usize)))
                    }),
                );
                ((__tmp_0).clone())
            };
            printf!(
                b"%g\n",
                ({
                    sum_2({ (*n.borrow()) }, { (*m.borrow()) }, {
                        (*heap.borrow()).clone()
                    })
                })
            );
            libcc2rs::c_free(({ (*heap.borrow()).to_any() }));
            *__length2.borrow_mut() = ((*n.borrow()) as i64);
            *cube.borrow_mut() = (0..((2_i64 * (*__length2.borrow())) * ((*m.borrow()) as i64)))
                .map(|_| (0..2).map(|_| 0_i32).collect::<Box<[i32]>>())
                .collect::<Box<[Box<[i32]>]>>();
            {
                let mut __tmp_1 = { (cube.decay().decay()).to_any() };
                (__tmp_1).memset(
                    (0) as u8,
                    ({
                        ((((2_i64 * (*__length2.borrow())) * ((*m.borrow()) as i64)) as usize)
                            .wrapping_mul((::std::mem::size_of::<[i32; 2]>() as usize)))
                    }),
                );
                ((__tmp_1).clone())
            };
            {
                let __place = elem!(
                    ((cube.decay().offset(
                        (1_i64 * ((*__length2.borrow()) * ((*m.borrow()) as i64))) as isize
                    ))
                    .offset((2_i64 * ((*m.borrow()) as i64)) as isize))
                    .offset((3) as isize)
                    .decay(),
                    1
                );
                __place.write(7)
            };
            *flat.borrow_mut() = cube.decay().elements();
            printf!(
                b"%zu %d %d\n",
                ((((2_i64 * (*__length2.borrow())) * ((*m.borrow()) as i64)) as usize)
                    .wrapping_mul((::std::mem::size_of::<[i32; 2]>() as usize))),
                (elem!((*flat.borrow()), ((((2 * 3) * 4) * 2) - 1)).read()),
                (elem!(
                    (((cube.decay().offset(
                        (1_i64 * ((*__length2.borrow()) * ((*m.borrow()) as i64))) as isize
                    ))
                    .offset((0_i64 * ((*__length2.borrow()) * ((*m.borrow()) as i64))) as isize))
                    .offset((2_i64 * ((*m.borrow()) as i64)) as isize))
                    .offset((3) as isize)
                    .decay(),
                    1
                )
                .read())
            );
            *x.borrow_mut() =
                Box::<[_]>::from([Box::<[_]>::from([1, 2, 3]), Box::<[_]>::from([4, 5, 6])]);
            *y.borrow_mut() = Box::<[_]>::from([
                Box::<[_]>::from([1, 0]),
                Box::<[_]>::from([0, 1]),
                Box::<[_]>::from([1, 1]),
            ]);
            ({
                multiply_3(
                    2,
                    3,
                    2,
                    x.decay().elements(),
                    y.decay().elements(),
                    z.decay().elements(),
                )
            });
            printf!(
                b"%d %d %d %d\n",
                (*z.borrow())[(0) as usize][(0) as usize],
                (*z.borrow())[(0) as usize][(1) as usize],
                (*z.borrow())[(1) as usize][(0) as usize],
                (*z.borrow())[(1) as usize][(1) as usize]
            );
            printf!(b"%zu\n", ({ row_size_4(4, Ptr::<i32>::null(),) }));
            *__length3.borrow_mut() = (({ next_1(5) }) as i64);
            *l1.borrow_mut() = (0..(*__length3.borrow()))
                .map(|_| 0_i32)
                .collect::<Box<[i32]>>();
            *l2.borrow_mut() = (0..(*__length3.borrow()))
                .map(|_| 0_i32)
                .collect::<Box<[i32]>>();
            {
                (*l1.borrow_mut())[(4) as usize] = 1;
                (*l2.borrow_mut())[(4) as usize] = 2
            };
            printf!(
                b"%zu %d %d %d\n",
                (((*__length3.borrow()) as usize)
                    .wrapping_mul((::std::mem::size_of::<i32>() as usize))),
                calls_0.with(|rc| *rc.borrow()),
                (*l1.borrow())[(4) as usize],
                (*l2.borrow())[(4) as usize]
            );
            printf!(
                b"%zu\n",
                (((({ next_1(6,) }) as i64) as usize)
                    .wrapping_mul((::std::mem::size_of::<i32>() as usize)))
                .wrapping_add((calls_0.with(|rc| *rc.borrow()) as usize))
            );
            {
                let mut i: i32 = 1;
                'loop_: while (i <= 3) {
                    'for_body: {
                        let mut __length4: i64 = (i as i64);
                        let points: Value<Box<[point]>> = Rc::new(RefCell::new(
                            (0..__length4)
                                .map(|_| <point>::default())
                                .collect::<Box<[point]>>(),
                        ));
                        (*points.borrow_mut())[(i - 1) as usize].x = i;
                        (*points.borrow_mut())[(i - 1) as usize].y = -i;
                        let mut last: Ptr<point> = (points.decay().offset((i - 1)));
                        printf!(
                            b"%zu %d %d ",
                            ((__length4 as usize).wrapping_mul((8usize as usize))),
                            last.with(|__s| __s.x),
                            { (*points.borrow())[(i - 1) as usize].y }
                        );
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
            ({ reverse_5(Ptr::<i8>::from_string_literal(b"variable")) });
            printf!(b"%d\n", ({ recurse_6(10,) }));
            *names.borrow_mut() = (0..((*m.borrow()) as i64))
                .map(|_| Ptr::<i8>::null())
                .collect::<Box<[Ptr<i8>]>>();
            {
                let mut i: i32 = 0;
                'loop_: while (i < (*m.borrow())) {
                    'for_body: {
                        (*names.borrow_mut())[(i) as usize] = if ((i % 2) != 0) {
                            Ptr::<i8>::from_string_literal(b"odd")
                        } else {
                            Ptr::<i8>::from_string_literal(b"even")
                        };
                    }
                    i.prefix_inc();
                }
            }
            {
                let mut __bytes = ((*names.borrow())[(3) as usize]).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => 0,
                    false => -1,
                }
            };
            *k.borrow_mut() = 0;
        }
        'again: {
            *__length5.borrow_mut() = (((*k.borrow()) + 1) as i64);
            *again.borrow_mut() = (0..(*__length5.borrow()))
                .map(|_| 0_i32)
                .collect::<Box<[i32]>>();
            (*again.borrow_mut())[(*k.borrow()) as usize] = (*k.borrow());
            if ((*again.borrow())[(*k.borrow()) as usize] < 3) {
                (*k.borrow_mut()).prefix_inc();
                goto!('again);
            }
            printf!(
                b"%d %zu\n",
                (*again.borrow())[(*k.borrow()) as usize],
                (((*__length5.borrow()) as usize)
                    .wrapping_mul((::std::mem::size_of::<i32>() as usize)))
            );
            switch!(match (*k.borrow()) {
                __v if __v == 3 => {
                    {
                        let mut __length6: i64 = ((*k.borrow()) as i64);
                        let buf: Value<Box<[i8]>> = Rc::new(RefCell::new(
                            (0..__length6).map(|_| 0_i8).collect::<Box<[i8]>>(),
                        ));
                        {
                            let mut __tmp_2 = { buf.decay() };
                            let mut __tmp_3 = {
                                ((__length6 as usize)
                                    .wrapping_mul((::std::mem::size_of::<i8>() as usize)))
                            };
                            let __b =
                                (Ptr::<i8>::from_string_literal(b"%d")).with_c_bytes(|__fmt| {
                                    libcc2rs::format_c(
                                        __fmt,
                                        &Box::<[VaArg]>::from([(12345).into()]),
                                    )
                                });
                            if (__tmp_3) > 0 {
                                let __n = ::std::cmp::min(__b.len(), (__tmp_3) - 1);
                                (__tmp_2).write_c_bytes(&__b[..__n]);
                                elem!((__tmp_2), __n).write(0);
                            }
                            __b.len() as i32
                        };
                        {
                            let mut __bytes = (buf.decay()).to_c_u8_bytes();
                            __bytes.push(b'\n');
                            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                                true => 0,
                                false => -1,
                            }
                        };
                    }
                }
                _ => {}
            });
            *other.borrow_mut() = (0..((*__length1.borrow()) * ((*m.borrow()) as i64)))
                .map(|_| 0_f64)
                .collect::<Box<[f64]>>();
            elem!(
                (other
                    .decay()
                    .offset((2_i64 * ((*m.borrow()) as i64)) as isize)),
                3
            )
            .write(1_f64);
            printf!(
                b"%zu %g\n",
                ((((*__length1.borrow()) * ((*m.borrow()) as i64)) as usize)
                    .wrapping_mul((::std::mem::size_of::<f64>() as usize))),
                (elem!(
                    (other
                        .decay()
                        .offset((2_i64 * ((*m.borrow()) as i64)) as isize)),
                    3
                )
                .read())
            );
            *pick.borrow_mut() = if ((*n.borrow()) > 2) {
                grid.decay()
            } else {
                other.decay()
            };
            printf!(
                b"%g\n",
                (elem!(
                    ((*pick.borrow()).offset((1_i64 * ((*m.borrow()) as i64)) as isize)),
                    1
                )
                .read())
            );
            *fn_.borrow_mut() = FnPtr::<fn(i32, i32, Ptr<f64>) -> f64>::new(sum_2);
            printf!(
                b"%g\n",
                ({
                    (*fn_.borrow()).call(1, { (*m.borrow()) }, {
                        (grid
                            .decay()
                            .offset((1_i64 * ((*m.borrow()) as i64)) as isize))
                    })
                })
            );
            *__length7.borrow_mut() = ((*n.borrow()) as i64);
            *uneven.borrow_mut() = (0..(*__length7.borrow()))
                .map(|_| (0..3).map(|_| 0_i32).collect::<Box<[i32]>>())
                .collect::<Box<[Box<[i32]>]>>();
            (*uneven.borrow_mut())[(2) as usize][(1) as usize] = 5;
            *u.borrow_mut() = uneven.decay().offset((2) as isize);
            printf!(
                b"%d %zu\n",
                ((*u.borrow()).read())[(1) as usize],
                (((*__length7.borrow()) as usize)
                    .wrapping_mul((::std::mem::size_of::<[i32; 3]>() as usize)))
            );
            return 0;
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_init_globals() {
    let _ = calls_0.with(|_| ());
}
