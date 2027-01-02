extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct Br_struct {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<u8>,
    #[offset(8)]
    #[byte_size(8)]
    pub end: Ptr<u8>,
    #[offset(16)]
    pub bits: u64,
    #[offset(24)]
    pub n: i32,
}
pub fn get_0(mut b: Ptr<Br_struct>, mut n: i32) -> u32 {
    'loop_: while { field!(b, n).read() } < { n } {
        {
            let __rhs = {
                (if { field!(b, p).cloned() } < { field!(b, end).cloned() } {
                    (field!(b, p).with_mut(|__v| __v.postfix_inc()).read()) as i32
                } else {
                    0
                }) as u64
            } << { field!(b, n).read() };
            field!(b, bits).with_mut(|__v| *__v = *__v | __rhs)
        };
        {
            field!(b, n).with_mut(|__v| *__v = *__v + 8)
        };
    }
    let mut r: u32 = ({ field!(b, bits).read() } & { (1_u64 << n).wrapping_sub(1_u64) }) as u32;
    {
        field!(b, bits).with_mut(|__v| *__v = *__v >> n)
    };
    {
        field!(b, n).with_mut(|__v| *__v = *__v - n)
    };
    return r;
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct Bw_struct {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<u8>,
    #[offset(8)]
    pub n: usize,
    #[offset(16)]
    pub acc: u64,
    #[offset(24)]
    pub k: i32,
}
pub fn put_1(mut b: Ptr<Bw_struct>, mut v: u32, mut n: i32) {
    {
        let __rhs = { v as u64 } << { field!(b, k).read() };
        field!(b, acc).with_mut(|__v| *__v = *__v | __rhs)
    };
    {
        field!(b, k).with_mut(|__v| *__v = *__v + n)
    };
    'loop_: while field!(b, k).read() >= 8 {
        let __rhs = field!(b, acc).read() as u8;
        elem!(
            field!(b, p).cloned(),
            field!(b, n).with_mut(|__v| __v.postfix_inc())
        )
        .write(__rhs);
        {
            field!(b, acc).with_mut(|__v| *__v = *__v >> 8)
        };
        {
            field!(b, k).with_mut(|__v| *__v = *__v - 8)
        };
    }
}
pub fn lz_2(mut s: Ptr<u8>, mut n: usize, mut o: Ptr<u8>) -> usize {
    let w: Value<Bw_struct> = Rc::new(RefCell::new(Bw_struct {
        p: (o).clone(),
        n: 0_usize,
        acc: 0_u64,
        k: 0,
    }));
    {
        ((head_3.with(|v| v.decay())).to_any())
            .memset((255) as u8, ::std::mem::size_of::<[i32; 4096]>());
        (head_3.with(|v| v.decay())).to_any()
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while i < n {
            let mut best: i32 = 0;
            let mut d: i32 = 0;
            if (i).wrapping_add(3_usize) <= n {
                let mut h: u32 = (((((((elem!(s, i).read()) as i32) << 16)
                    | (((elem!(s, (i).wrapping_add(1_usize)).read()) as i32) << 8))
                    | ((elem!(s, (i).wrapping_add(2_usize)).read()) as i32))
                    as u32)
                    .wrapping_mul(2654435761_u32 as u32))
                    >> 20;
                let mut j: i32 = {
                    let __idx0 = (h) as usize;
                    head_3.with(|rc| rc.borrow()[__idx0])
                };
                (*head_3.with(Value::clone).borrow_mut())[(h) as usize] = i as i32;
                if (j >= 0) && ((i).wrapping_sub(j as usize) < 4096_usize) {
                    'loop_: while (best < 18)
                        && ((i).wrapping_add(best as usize) < n)
                        && ({ (elem!(s, j + best).read()) as i32 } == {
                            (elem!(s, (i).wrapping_add(best as usize)).read()) as i32
                        })
                    {
                        best.postfix_inc();
                    }
                    d = ((i).wrapping_sub(j as usize)) as i32;
                }
            }
            if best >= 3 {
                {
                    put_1(w.as_pointer(), 1_u32, 1)
                };
                {
                    put_1(w.as_pointer(), d as u32, 12)
                };
                {
                    put_1(w.as_pointer(), (best - 3) as u32, 4)
                };
                i = { (i).wrapping_add(best as usize) };
            } else {
                {
                    put_1(w.as_pointer(), 0_u32, 1)
                };
                {
                    put_1(w.as_pointer(), (elem!(s, i.postfix_inc()).read()) as u32, 8)
                };
            };
        }
    }
    ({ put_1(w.as_pointer(), 0_u32, 7) });
    return { (*w.borrow()).n };
}
thread_local!(
    static head_3: Value<Box<[i32]>> = Rc::new(RefCell::new(
        (0..4096).map(|_| 0_i32).collect::<Box<[i32]>>(),
    ));
);
pub fn unlz_4(mut s: Ptr<u8>, mut n: usize, mut o: Ptr<u8>, mut m: usize) {
    let b: Value<Br_struct> = Rc::new(RefCell::new(Br_struct {
        p: (s).clone(),
        end: s.offset((n) as isize),
        bits: 0_u64,
        n: 0,
    }));
    let mut q: Ptr<u8> = (o).clone();
    'loop_: while { (q).clone() } < { o.offset((m) as isize) } {
        if ({ get_0(b.as_pointer(), 1) }) != 0 {
            let mut d: i32 = ({ get_0(b.as_pointer(), 12) }) as i32;
            let mut l: i32 = (({ get_0(b.as_pointer(), 4) }).wrapping_add(3_u32)) as i32;
            'loop_: while l.postfix_dec() != 0 {
                {
                    q.write(elem!(q, -d).read());
                    q.postfix_inc()
                };
            }
        } else {
            let __rhs = ({ get_0(b.as_pointer(), 8) }) as u8;
            q.postfix_inc().write(__rhs);
        }
    }
}
pub fn sha256_5(mut data: AnyPtr, mut len: usize, mut out: Ptr<u8>) {
    if !(({
        let __idx0 = (0) as usize;
        K_6.with(|rc| rc.borrow()[__idx0])
    }) != 0)
    {
        let mut n: i32 = 0;
        {
            let mut p: i32 = 2;
            'loop_: while n < 64 {
                'for_body: {
                    let mut prime: bool = true;
                    {
                        let mut q: i32 = 2;
                        'loop_: while (q * q) <= p {
                            'for_body: {
                                if (p % q) == 0 {
                                    prime = false;
                                    break 'loop_;
                                }
                            }
                            q.postfix_inc();
                        }
                    }
                    if !(prime) {
                        break 'for_body;
                    }
                    let mut c: f64 = (p as f64).cbrt();
                    let mut r: f64 = (p as f64).sqrt();
                    if n < 8 {
                        (*H0_7.with(Value::clone).borrow_mut())[(n) as usize] =
                            ((r - (r).floor()) * 4294967296_f64) as u32;
                    }
                    (*K_6.with(Value::clone).borrow_mut())[(n.postfix_inc()) as usize] =
                        ((c - (c).floor()) * 4294967296_f64) as u32;
                }
                p.postfix_inc();
            }
        }
    }
    let h: Value<Box<[u32]>> = Rc::new(RefCell::new((0..8).map(|_| 0_u32).collect::<Box<[u32]>>()));
    {
        let mut __tmp_0 = { (h.decay()).to_any() };
        (__tmp_0).memcpy(
            &((H0_7.with(|v| v.decay())).to_any()),
            ::std::mem::size_of::<[u32; 8]>(),
        );
        (__tmp_0).clone()
    };
    let mut tot: usize = ((((len).wrapping_add(9_usize)).wrapping_add(63_usize))
        .wrapping_div(64_usize))
    .wrapping_mul(64_usize);
    let mut m: Ptr<u8> = libcc2rs::c_calloc(tot, 1_usize).reinterpret_cast::<u8>();
    {
        let mut __tmp_1 = { (m).to_any() };
        (__tmp_1).memcpy(&(data), len);
        (__tmp_1).clone()
    };
    elem!(m, len).write(128_u8);
    {
        let mut i: i32 = 0;
        'loop_: while i < 8 {
            'for_body: {
                elem!(m, ((tot).wrapping_sub(1_usize)).wrapping_sub(i as usize))
                    .write(((len as u64).wrapping_mul(8_u64) >> (8 * i)) as u8);
            }
            i.postfix_inc();
        }
    }
    {
        let mut o: usize = 0_usize;
        'loop_: while o < tot {
            'for_body: {
                let mut w: [u32; 64] = [0_u32; 64];
                {
                    let mut i: i32 = 0;
                    'loop_: while i < 16 {
                        'for_body: {
                            w[(i) as usize] = (((((elem!(m, (o).wrapping_add((4 * i) as usize))
                                .read())
                                as u32)
                                << 24)
                                | ((((elem!(
                                    m,
                                    ((o).wrapping_add((4 * i) as usize)).wrapping_add(1_usize)
                                )
                                .read()) as i32)
                                    << 16) as u32))
                                | ((((elem!(
                                    m,
                                    ((o).wrapping_add((4 * i) as usize)).wrapping_add(2_usize)
                                )
                                .read()) as i32)
                                    << 8) as u32))
                                | ((elem!(
                                    m,
                                    ((o).wrapping_add((4 * i) as usize)).wrapping_add(3_usize)
                                )
                                .read()) as u32);
                        }
                        i.postfix_inc();
                    }
                }
                {
                    let mut i: i32 = 16;
                    'loop_: while i < 64 {
                        'for_body: {
                            w[(i) as usize] = (((w[(i - 16) as usize]).wrapping_add(
                                ((((w[(i - 15) as usize]) >> (7))
                                    | ((w[(i - 15) as usize]) << (32 - (7))))
                                    ^ (((w[(i - 15) as usize]) >> (18))
                                        | ((w[(i - 15) as usize]) << (32 - (18)))))
                                    ^ (w[(i - 15) as usize] >> 3),
                            ))
                            .wrapping_add(w[(i - 7) as usize]))
                            .wrapping_add(
                                ((((w[(i - 2) as usize]) >> (17))
                                    | ((w[(i - 2) as usize]) << (32 - (17))))
                                    ^ (((w[(i - 2) as usize]) >> (19))
                                        | ((w[(i - 2) as usize]) << (32 - (19)))))
                                    ^ (w[(i - 2) as usize] >> 10),
                            );
                        }
                        i.postfix_inc();
                    }
                }
                let v: Value<Box<[u32]>> =
                    Rc::new(RefCell::new((0..8).map(|_| 0_u32).collect::<Box<[u32]>>()));
                {
                    let mut __tmp_2 = { (v.decay()).to_any() };
                    (__tmp_2).memcpy(&((h.decay()).to_any()), ::std::mem::size_of::<[u32; 8]>());
                    (__tmp_2).clone()
                };
                {
                    let mut i: i32 = 0;
                    'loop_: while i < 64 {
                        'for_body: {
                            let mut t1: u32 = (((((*v.borrow())[(7) as usize]).wrapping_add(
                                (((((*v.borrow())[(4) as usize]) >> (6))
                                    | (((*v.borrow())[(4) as usize]) << (32 - (6))))
                                    ^ ((((*v.borrow())[(4) as usize]) >> (11))
                                        | (((*v.borrow())[(4) as usize]) << (32 - (11)))))
                                    ^ ((((*v.borrow())[(4) as usize]) >> (25))
                                        | (((*v.borrow())[(4) as usize]) << (32 - (25)))),
                            ))
                            .wrapping_add(
                                ((*v.borrow())[(4) as usize] & (*v.borrow())[(5) as usize])
                                    ^ (!(*v.borrow())[(4) as usize] & (*v.borrow())[(6) as usize]),
                            ))
                            .wrapping_add({
                                let __idx0 = (i) as usize;
                                K_6.with(|rc| rc.borrow()[__idx0])
                            }))
                            .wrapping_add(w[(i) as usize]);
                            let mut t2: u32 = ((((((*v.borrow())[(0) as usize]) >> (2))
                                | (((*v.borrow())[(0) as usize]) << (32 - (2))))
                                ^ ((((*v.borrow())[(0) as usize]) >> (13))
                                    | (((*v.borrow())[(0) as usize]) << (32 - (13)))))
                                ^ ((((*v.borrow())[(0) as usize]) >> (22))
                                    | (((*v.borrow())[(0) as usize]) << (32 - (22)))))
                                .wrapping_add(
                                    (((*v.borrow())[(0) as usize] & (*v.borrow())[(1) as usize])
                                        ^ ((*v.borrow())[(0) as usize]
                                            & (*v.borrow())[(2) as usize]))
                                        ^ ((*v.borrow())[(1) as usize]
                                            & (*v.borrow())[(2) as usize]),
                                );
                            {
                                let mut __tmp_3 = { (v.decay().offset((1) as isize)).to_any() };
                                (__tmp_3).memcpy(
                                    &((v.decay()).to_any()),
                                    (7_usize).wrapping_mul(::std::mem::size_of::<u32>() as usize),
                                );
                                (__tmp_3).clone()
                            };
                            (*v.borrow_mut())[(4) as usize] =
                                { ((*v.borrow())[(4) as usize]).wrapping_add(t1) };
                            (*v.borrow_mut())[(0) as usize] = (t1).wrapping_add(t2);
                        }
                        i.postfix_inc();
                    }
                }
                {
                    let mut i: i32 = 0;
                    'loop_: while i < 8 {
                        'for_body: {
                            (*h.borrow_mut())[(i) as usize] = {
                                ((*h.borrow())[(i) as usize])
                                    .wrapping_add((*v.borrow())[(i) as usize])
                            };
                        }
                        i.postfix_inc();
                    }
                }
            }
            o = { (o).wrapping_add(64_usize) };
        }
    }
    libcc2rs::c_free((m).to_any());
    {
        let mut i: i32 = 0;
        'loop_: while i < 32 {
            'for_body: {
                elem!(out, i)
                    .write({ ((*h.borrow())[(i / 4) as usize] >> (24 - (8 * (i % 4)))) as u8 });
            }
            i.postfix_inc();
        }
    }
}
thread_local!(
    static K_6: Value<Box<[u32]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_u32).collect::<Box<[u32]>>()));
);
thread_local!(
    static H0_7: Value<Box<[u32]>> =
        Rc::new(RefCell::new((0..8).map(|_| 0_u32).collect::<Box<[u32]>>()));
);
thread_local!(
    pub static ep_8: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
);
pub fn atom_9() -> f64 {
    'loop_: while libcc2rs::ctype::isspace({
        (((*ep_8.with(Value::clone).borrow()).read()) as u8) as i32
    }) != 0
    {
        (*ep_8.with(Value::clone).borrow_mut()).postfix_inc();
    }
    if (((*ep_8.with(Value::clone).borrow()).read()) as i32) == ('(' as i32) {
        (*ep_8.with(Value::clone).borrow_mut()).postfix_inc();
        let mut v: f64 = { expr_10() };
        if (((*ep_8.with(Value::clone).borrow()).read()) as i32) == (')' as i32) {
            (*ep_8.with(Value::clone).borrow_mut()).postfix_inc();
        }
        return v;
    }
    if (((*ep_8.with(Value::clone).borrow()).read()) as i32) == ('-' as i32) {
        return {
            (*ep_8.with(Value::clone).borrow_mut()).postfix_inc();
            -({ atom_9() })
        };
    }
    let e: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut v: f64 = libcc2rs::c_strtod(
        { (*ep_8.with(Value::clone).borrow()).clone() },
        e.as_pointer(),
    );
    if { (*e.borrow()).clone() } == { (*ep_8.with(Value::clone).borrow()).clone() } {
        let mut f: FnPtr<fn(f64) -> f64> = FnPtr::<fn(f64) -> f64>::null();
        if !({
            let mut __it1 = (*ep_8.with(Value::clone).borrow())
                .to_c_string_iterator()
                .take(3_usize);
            let mut __it2 = (Ptr::<i8>::from_string_literal(b"sin"))
                .to_c_string_iterator()
                .take(3_usize);
            loop {
                let __c1 = __it1.next();
                let __c2 = __it2.next();
                if __c1 != __c2 {
                    break (__c1.unwrap_or(0) as u8 as i32) - (__c2.unwrap_or(0) as u8 as i32);
                }
                if __c1.is_none() {
                    break 0;
                }
            }
        } != 0)
        {
            f = FnPtr::<fn(f64) -> f64>::new(sin_pointer_11);
        } else if !({
            let mut __it1 = (*ep_8.with(Value::clone).borrow())
                .to_c_string_iterator()
                .take(4_usize);
            let mut __it2 = (Ptr::<i8>::from_string_literal(b"sqrt"))
                .to_c_string_iterator()
                .take(4_usize);
            loop {
                let __c1 = __it1.next();
                let __c2 = __it2.next();
                if __c1 != __c2 {
                    break (__c1.unwrap_or(0) as u8 as i32) - (__c2.unwrap_or(0) as u8 as i32);
                }
                if __c1.is_none() {
                    break 0;
                }
            }
        } != 0)
        {
            {
                f = FnPtr::<fn(f64) -> f64>::new(sqrt_pointer_12);
                (*ep_8.with(Value::clone).borrow_mut()).postfix_inc()
            };
        }
        ep_8.with(|rc| *rc.borrow_mut() += 3);
        return if !(f).is_null() {
            {
                let __callee = (f).clone();
                __callee.call({ atom_9() })
            }
        } else {
            (f32::NAN) as f64
        };
    }
    ep_8.with(|rc| *rc.borrow_mut() = (*e.borrow()).clone());
    return v;
}
pub fn pw_13() -> f64 {
    let mut a: f64 = { atom_9() };
    'loop_: while (((*ep_8.with(Value::clone).borrow()).read()) as i32) == (' ' as i32) {
        (*ep_8.with(Value::clone).borrow_mut()).postfix_inc();
    }
    return if (((*ep_8.with(Value::clone).borrow()).read()) as i32) == ('^' as i32) {
        {
            (*ep_8.with(Value::clone).borrow_mut()).postfix_inc();
            (a).powf({ pw_13() })
        }
    } else {
        a
    };
}
pub fn term_14() -> f64 {
    let mut a: f64 = { pw_13() };
    'loop_: while true {
        'loop_: while (((*ep_8.with(Value::clone).borrow()).read()) as i32) == (' ' as i32) {
            (*ep_8.with(Value::clone).borrow_mut()).postfix_inc();
        }
        if (((*ep_8.with(Value::clone).borrow()).read()) as i32) == ('*' as i32) {
            {
                (*ep_8.with(Value::clone).borrow_mut()).postfix_inc();
                a *= { pw_13() }
            };
        } else if (((*ep_8.with(Value::clone).borrow()).read()) as i32) == ('/' as i32) {
            {
                (*ep_8.with(Value::clone).borrow_mut()).postfix_inc();
                a /= { pw_13() }
            };
        } else {
            return a;
        };
    }
    0_f64
}
pub fn expr_10() -> f64 {
    let mut a: f64 = { term_14() };
    'loop_: while true {
        'switch: {
            match { ((*ep_8.with(Value::clone).borrow()).read()) as i32 } {
                __v if __v == ('+' as i32) => {
                    (*ep_8.with(Value::clone).borrow_mut()).postfix_inc();
                    a += { term_14() };
                    break 'switch;
                }
                __v if __v == ('-' as i32) => {
                    (*ep_8.with(Value::clone).borrow_mut()).postfix_inc();
                    a -= { term_14() };
                    break 'switch;
                }
                __v if __v == (' ' as i32) => {
                    (*ep_8.with(Value::clone).borrow_mut()).postfix_inc();
                    break 'switch;
                }
                _ => {
                    return a;
                }
            }
        };
    }
    0_f64
}
thread_local!(
    pub static sud_15: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(
        (0..9)
            .map(|_| (0..9).map(|_| 0_i32).collect::<Box<[i32]>>())
            .collect::<Box<[Box<[i32]>]>>(),
    ));
);
pub fn ok_16(mut r: i32, mut c: i32, mut v: i32) -> bool {
    {
        let mut i: i32 = 0;
        'loop_: while i < 9 {
            'for_body: {
                if (({
                    let __idx0 = (r) as usize;
                    let __idx1 = (i) as usize;
                    sud_15.with(|rc| rc.borrow()[__idx0][__idx1])
                }) == v)
                    || (({
                        let __idx0 = (i) as usize;
                        let __idx1 = (c) as usize;
                        sud_15.with(|rc| rc.borrow()[__idx0][__idx1])
                    }) == v)
                    || (({
                        let __idx0 = (((r / 3) * 3) + (i / 3)) as usize;
                        let __idx1 = (((c / 3) * 3) + (i % 3)) as usize;
                        sud_15.with(|rc| rc.borrow()[__idx0][__idx1])
                    }) == v)
                {
                    return false;
                }
            }
            i.postfix_inc();
        }
    }
    return true;
}
pub fn solve_17(mut p: i32) -> bool {
    if p == 81 {
        return true;
    }
    let mut x: Ptr<i32> = sud_15
        .with(|v| v.decay())
        .offset(p / 9)
        .decay()
        .offset(p % 9);
    if (x.read()) != 0 {
        return { solve_17(p + 1) };
    }
    {
        let mut v: i32 = 1;
        'loop_: while v <= 9 {
            'for_body: {
                if { ok_16(p / 9, p % 9, v) } {
                    x.write(v);
                    if { solve_17(p + 1) } {
                        return true;
                    }
                    x.write(0);
                }
            }
            v.postfix_inc();
        }
    }
    return false;
}
pub fn life_18(mut g: Ptr<Box<[u8]>>) {
    let n: Value<Box<[Box<[u8]>]>> = Rc::new(RefCell::new(
        (0..16)
            .map(|_| (0..16).map(|_| 0_u8).collect::<Box<[u8]>>())
            .collect::<Box<[Box<[u8]>]>>(),
    ));
    {
        let mut y: i32 = 0;
        'loop_: while y < 16 {
            'for_body: {
                {
                    let mut x: i32 = 0;
                    'loop_: while x < 16 {
                        'for_body: {
                            let mut c: i32 = 0;
                            {
                                let mut d: i32 = 0;
                                'loop_: while d < 9 {
                                    'for_body: {
                                        if d != 4 {
                                            c += (elem!(
                                                g.offset((((y + (d / 3)) + 15) % 16) as isize)
                                                    .decay(),
                                                ((x + (d % 3)) + 15) % 16
                                            )
                                            .read())
                                                as i32;
                                        }
                                    }
                                    d.postfix_inc();
                                }
                            }
                            (*n.borrow_mut())[(y) as usize][(x) as usize] =
                                (((c == 3)
                                    || ((c == 2)
                                        && (((elem!(g.offset((y) as isize).decay(), x).read())
                                            as i32)
                                            != 0))) as i32) as u8;
                        }
                        x.postfix_inc();
                    }
                }
            }
            y.postfix_inc();
        }
    }
    {
        let mut __tmp_4 = { (g.decay()).to_any() };
        (__tmp_4).memcpy(
            &((n.decay().decay()).to_any()),
            ::std::mem::size_of::<[[u8; 16]; 16]>(),
        );
        (__tmp_4).clone()
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut txt: Ptr<i8> = Ptr::<i8>::from_string_literal(
        b"the rain in spain falls mainly on the plain; the rain in spain stays.",
    );
    let mut n: usize = ((txt).to_c_string_iterator().count()).wrapping_add(1_usize);
    let z: Value<Box<[u8]>> = Rc::new(RefCell::new((0..256).map(|_| 0_u8).collect::<Box<[u8]>>()));
    let back: Value<Box<[u8]>> =
        Rc::new(RefCell::new((0..256).map(|_| 0_u8).collect::<Box<[u8]>>()));
    let mut k: usize = { lz_2(txt.reinterpret_cast::<u8>(), n, z.decay()) };
    {
        unlz_4(z.decay(), k, back.decay(), n)
    };
    printf!(b"%zu %zu %d\n", n, k, {
        let mut __it1 = (txt).to_c_string_iterator();
        let mut __it2 = (back.decay().reinterpret_cast::<i8>()).to_c_string_iterator();
        loop {
            let __c1 = __it1.next();
            let __c2 = __it2.next();
            if __c1 != __c2 {
                break (__c1.unwrap_or(0) as u8 as i32) - (__c2.unwrap_or(0) as u8 as i32);
            }
            if __c1.is_none() {
                break 0;
            }
        }
    });
    let d: Value<Box<[u8]>> = Rc::new(RefCell::new((0..32).map(|_| 0_u8).collect::<Box<[u8]>>()));
    {
        sha256_5(
            (Ptr::<i8>::from_string_literal(b"abc")).to_any(),
            3_usize,
            d.decay(),
        )
    };
    {
        let mut i: i32 = 0;
        'loop_: while i < 32 {
            'for_body: {
                printf!(b"%02x", (*d.borrow())[(i) as usize] as i32);
            }
            i.postfix_inc();
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    let es: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"1+2*3"),
        Ptr::<i8>::from_string_literal(b"(1+2)*-3"),
        Ptr::<i8>::from_string_literal(b"2^3^2"),
        Ptr::<i8>::from_string_literal(b"sqrt(16)/ 4 + sin(0)"),
        Ptr::<i8>::from_string_literal(b"10 - 4 - 3"),
    ])));
    {
        let mut i: usize = 0_usize;
        'loop_: while i < (40usize as usize).wrapping_div(8usize as usize) {
            'for_body: {
                ep_8.with(|rc| *rc.borrow_mut() = ((*es.borrow())[(i) as usize]).clone());
                printf!(
                    b"%s = %g%s",
                    { ((*es.borrow())[(i) as usize]).clone() },
                    { expr_10() },
                    if (i).wrapping_add(1_usize) < (40usize as usize).wrapping_div(8usize as usize)
                    {
                        Ptr::<i8>::from_string_literal(b"; ")
                    } else {
                        Ptr::<i8>::from_string_literal(b"\n")
                    }
                );
            }
            i.postfix_inc();
        }
    }
    let mut p: Ptr<i8> = Ptr::<i8>::from_string_literal(
        b"530070000600195000098000060800060003400803001700020006060000280000419005000080079",
    );
    {
        let mut i: i32 = 0;
        'loop_: while i < 81 {
            'for_body: {
                (*sud_15.with(Value::clone).borrow_mut())[(i / 9) as usize][(i % 9) as usize] =
                    ((elem!(p, i).read()) as i32) - ('0' as i32);
            }
            i.postfix_inc();
        }
    }
    printf!(b"%d ", ({ solve_17(0,) }) as i32);
    {
        let mut i: i32 = 0;
        'loop_: while i < 9 {
            'for_body: {
                printf!(b"%d", {
                    let __idx0 = (8) as usize;
                    let __idx1 = (i) as usize;
                    sud_15.with(|rc| rc.borrow()[__idx0][__idx1])
                });
            }
            i.postfix_inc();
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    let g: Value<Box<[Box<[u8]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Box::<[_]>::from([0; 16]),
        Box::<[_]>::from([
            0_u8, 0_u8, 1_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8,
        ]),
        Box::<[_]>::from([
            0_u8, 0_u8, 0_u8, 1_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8,
        ]),
        Box::<[_]>::from([
            0_u8, 1_u8, 1_u8, 1_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8,
        ]),
        Box::<[_]>::from([0; 16]),
        Box::<[_]>::from([0; 16]),
        Box::<[_]>::from([0; 16]),
        Box::<[_]>::from([0; 16]),
        Box::<[_]>::from([0; 16]),
        Box::<[_]>::from([0; 16]),
        Box::<[_]>::from([0; 16]),
        Box::<[_]>::from([0; 16]),
        Box::<[_]>::from([0; 16]),
        Box::<[_]>::from([0; 16]),
        Box::<[_]>::from([0; 16]),
        Box::<[_]>::from([0; 16]),
    ])));
    {
        let mut i: i32 = 0;
        'loop_: while i < 64 {
            'for_body: {
                {
                    life_18(g.decay())
                };
            }
            i.postfix_inc();
        }
    }
    let mut live: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while i < 256 {
            'for_body: {
                live += (*g.borrow())[(i / 16) as usize][(i % 16) as usize] as i32;
            }
            i.postfix_inc();
        }
    }
    printf!(
        b"%d %d\n",
        live,
        (*g.borrow())[(1) as usize][(2) as usize] as i32
    );
    let t: Value<libcc2rs::Tm> = Rc::new(RefCell::new({
        let mut __record: libcc2rs::Tm = Default::default();
        __record.tm_mday = 30;
        __record.tm_mon = 1;
        __record.tm_year = 124;
        __record
    }));
    let tt: Value<::libc::time_t> = Rc::new(RefCell::new(libcc2rs::c_timegm(t.as_pointer())));
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    {
        let mut __tmp_5 = { b.decay() };
        let __dt = (libcc2rs::c_gmtime(tt.as_pointer())).with(|__tm| __tm.to_civil());
        let __text = match __dt {
            Ok(__d) => (Ptr::<i8>::from_string_literal(b"%Y-%m-%d %A %j")).with_c_bytes(|__fmt| {
                __fmt
                    .utf8_chunks()
                    .map(|__c| {
                        jiff::fmt::strtime::format(__c.valid(), __d)
                            .map(|__s| [__s.as_bytes(), __c.invalid()].concat())
                    })
                    .collect::<Result<Vec<_>, _>>()
                    .map_or(Vec::new(), |__v| __v.concat())
            }),
            Err(_) => Vec::new(),
        };
        if __text.is_empty() || __text.len() + 1 > (::std::mem::size_of::<[i8; 64]>()) {
            0
        } else {
            (__tmp_5).write_c_bytes(&__text);
            elem!(__tmp_5, __text.len()).write(0);
            __text.len()
        }
    };
    {
        let mut __bytes = (b.decay()).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    let mut mat: Ptr<Box<[i32]>> =
        libcc2rs::c_malloc((3_usize).wrapping_mul(::std::mem::size_of::<[i32; 3]>() as usize))
            .reinterpret_cast::<i32>()
            .to_array(3);
    {
        let mut i: i32 = 0;
        'loop_: while i < 9 {
            'for_body: {
                elem!(mat.offset((i / 3) as isize).decay(), i % 3).write(i * i);
            }
            i.postfix_inc();
        }
    }
    let mut tr: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while i < 3 {
            'for_body: {
                tr += elem!(mat.offset((i) as isize).decay(), i).read();
            }
            i.postfix_inc();
        }
    }
    printf!(
        b"%d %g %.3e %a\n",
        tr,
        2.220446049250313e-16_f64,
        12345.678_f64,
        0.5_f64
    );
    libcc2rs::c_free((mat.decay()).to_any());
    return 0;
}
pub fn sin_pointer_11(mut arg0: f64) -> f64 {
    return (arg0).sin();
}
pub fn sqrt_pointer_12(mut arg0: f64) -> f64 {
    return (arg0).sqrt();
}
pub fn __cpp2rust_init_globals() {
    let _ = ep_8.with(|_| ());
    let _ = sud_15.with(|_| ());
}
