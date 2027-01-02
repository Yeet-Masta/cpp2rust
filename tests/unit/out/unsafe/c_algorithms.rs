#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Br_struct {
    pub p: *const u8,
    pub end: *const u8,
    pub bits: u64,
    pub n: i32,
}
pub unsafe fn get_0(mut b: *mut Br_struct, mut n: i32) -> u32 {
    'loop_: while ((*b).n) < (n) {
        (*b).bits |= ((if ((*b).p) < ((*b).end) {
            (*(*b).p.postfix_inc()) as i32
        } else {
            0
        }) as u64)
            << ((*b).n);
        (*b).n += 8;
    }
    let mut r: u32 = (((*b).bits) & (((1_u64) << (n)).wrapping_sub(1_u64))) as u32;
    (*b).bits >>= n;
    (*b).n -= n;
    return r;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Bw_struct {
    pub p: *mut u8,
    pub n: usize,
    pub acc: u64,
    pub k: i32,
}
pub unsafe fn put_1(mut b: *mut Bw_struct, mut v: u32, mut n: i32) {
    (*b).acc |= (v as u64) << ((*b).k);
    (*b).k += n;
    'loop_: while ((*b).k) >= (8) {
        (*(*b).p.offset(((*b).n.postfix_inc()) as isize)) = (*b).acc as u8;
        (*b).acc >>= 8;
        (*b).k -= 8;
    }
}
pub unsafe fn lz_2(mut s: *const u8, mut n: usize, mut o: *mut u8) -> usize {
    let mut w: Bw_struct = Bw_struct {
        p: o,
        n: 0_usize,
        acc: 0_u64,
        k: 0,
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut head_3)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..(::std::mem::size_of::<[i32; 4096]>()) {
            *byte_0.offset(offset as isize) = (255) as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut head_3)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < (n) {
            let mut best: i32 = 0;
            let mut d: i32 = 0;
            if ((i).wrapping_add(3_usize)) <= (n) {
                let mut h: u32 = (((((((*s.offset((i) as isize)) as i32) << (16))
                    | (((*s.offset(((i).wrapping_add(1_usize)) as isize)) as i32) << (8)))
                    | ((*s.offset(((i).wrapping_add(2_usize)) as isize)) as i32))
                    as u32)
                    .wrapping_mul(2654435761_u32 as u32))
                    >> (20);
                let mut j: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut head_3))[(h) as usize];
                (*std::cell::LazyCell::force_mut(&mut *&raw mut head_3))[(h) as usize] = i as i32;
                if ((j) >= (0)) && (((i).wrapping_sub(j as usize)) < (4096_usize)) {
                    'loop_: while ((best) < (18))
                        && (((i).wrapping_add(best as usize)) < (n))
                        && (((*s.offset(((j) + (best)) as isize)) as i32)
                            == ((*s.offset(((i).wrapping_add(best as usize)) as isize)) as i32))
                    {
                        best.postfix_inc();
                    }
                    d = ((i).wrapping_sub(j as usize)) as i32;
                }
            }
            if (best) >= (3) {
                put_1(&mut w as *mut Bw_struct, 1_u32, 1);
                put_1(&mut w as *mut Bw_struct, d as u32, 12);
                put_1(&mut w as *mut Bw_struct, ((best) - (3)) as u32, 4);
                i = (i).wrapping_add(best as usize);
            } else {
                put_1(&mut w as *mut Bw_struct, 0_u32, 1);
                put_1(
                    &mut w as *mut Bw_struct,
                    (*s.offset((i.postfix_inc()) as isize)) as u32,
                    8,
                );
            };
        }
    }
    put_1(&mut w as *mut Bw_struct, 0_u32, 7);
    return w.n;
}
static mut head_3: std::cell::LazyCell<[i32; 4096]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 4096] });
pub unsafe fn unlz_4(mut s: *const u8, mut n: usize, mut o: *mut u8, mut m: usize) {
    let mut b: Br_struct = Br_struct {
        p: s,
        end: s.offset((n) as isize),
        bits: 0_u64,
        n: 0,
    };
    let mut q: *mut u8 = o;
    'loop_: while (q) < (o.offset((m) as isize)) {
        if get_0(&mut b as *mut Br_struct, 1) != 0 {
            let mut d: i32 = get_0(&mut b as *mut Br_struct, 12) as i32;
            let mut l: i32 = ((get_0(&mut b as *mut Br_struct, 4)).wrapping_add(3_u32)) as i32;
            'loop_: while l.postfix_dec() != 0 {
                {
                    (*q) = *q.offset((-d) as isize);
                    q.postfix_inc()
                };
            }
        } else {
            (*q.postfix_inc()) = get_0(&mut b as *mut Br_struct, 8) as u8;
        }
    }
}
pub unsafe fn sha256_5(mut data: *const ::libc::c_void, mut len: usize, mut out: *mut u8) {
    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut K_6))[(0) as usize] != 0) {
        let mut n: i32 = 0;
        {
            let mut p: i32 = 2;
            'loop_: while (n) < (64) {
                'for_body: {
                    let mut prime: bool = true;
                    {
                        let mut q: i32 = 2;
                        'loop_: while ((q) * (q)) <= (p) {
                            'for_body: {
                                if ((p) % (q)) == (0) {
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
                    if (n) < (8) {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut H0_7))[(n) as usize] =
                            (((r) - ((r).floor())) * (4294967296_f64)) as u32;
                    }
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut K_6))
                        [(n.postfix_inc()) as usize] =
                        (((c) - ((c).floor())) * (4294967296_f64)) as u32;
                }
                p.postfix_inc();
            }
        }
    }
    let mut h: [u32; 8] = [0_u32; 8];
    {
        let mut __tmp_0 = { h.as_mut_ptr() as *mut ::libc::c_void };
        if (::std::mem::size_of::<[u32; 8]>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut H0_7)).as_mut_ptr()
                    as *const ::libc::c_void,
                __tmp_0,
                ::std::mem::size_of::<[u32; 8]>(),
            )
        }
        (__tmp_0)
    };
    let mut tot: usize = ((((len).wrapping_add(9_usize)).wrapping_add(63_usize))
        .wrapping_div(64_usize))
    .wrapping_mul(64_usize);
    let mut m: *mut u8 = c_calloc(tot, 1_usize) as *mut u8;
    {
        let mut __tmp_1 = { m as *mut ::libc::c_void };
        if (len) != 0 {
            ::std::ptr::copy_nonoverlapping(data, __tmp_1, len)
        }
        (__tmp_1)
    };
    (*m.offset((len) as isize)) = 128_u8;
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (8) {
            'for_body: {
                (*m.offset((((tot).wrapping_sub(1_usize)).wrapping_sub(i as usize)) as isize)) =
                    (((len as u64).wrapping_mul(8_u64)) >> ((8) * (i))) as u8;
            }
            i.postfix_inc();
        }
    }
    {
        let mut o: usize = 0_usize;
        'loop_: while (o) < (tot) {
            'for_body: {
                let mut w: [u32; 64] = [0_u32; 64];
                {
                    let mut i: i32 = 0;
                    'loop_: while (i) < (16) {
                        'for_body: {
                            w[(i) as usize] = (((((*m
                                .offset(((o).wrapping_add(((4) * (i)) as usize)) as isize))
                                as u32)
                                << (24))
                                | ((((*m.offset(
                                    (((o).wrapping_add(((4) * (i)) as usize)).wrapping_add(1_usize))
                                        as isize,
                                )) as i32)
                                    << (16)) as u32))
                                | ((((*m.offset(
                                    (((o).wrapping_add(((4) * (i)) as usize)).wrapping_add(2_usize))
                                        as isize,
                                )) as i32)
                                    << (8)) as u32))
                                | ((*m.offset(
                                    (((o).wrapping_add(((4) * (i)) as usize)).wrapping_add(3_usize))
                                        as isize,
                                )) as u32);
                        }
                        i.postfix_inc();
                    }
                }
                {
                    let mut i: i32 = 16;
                    'loop_: while (i) < (64) {
                        'for_body: {
                            w[(i) as usize] = (((w[((i) - (16)) as usize]).wrapping_add(
                                ((((w[((i) - (15)) as usize]) >> (7))
                                    | ((w[((i) - (15)) as usize]) << ((32) - (7))))
                                    ^ (((w[((i) - (15)) as usize]) >> (18))
                                        | ((w[((i) - (15)) as usize]) << ((32) - (18)))))
                                    ^ ((w[((i) - (15)) as usize]) >> (3)),
                            ))
                            .wrapping_add(w[((i) - (7)) as usize]))
                            .wrapping_add(
                                ((((w[((i) - (2)) as usize]) >> (17))
                                    | ((w[((i) - (2)) as usize]) << ((32) - (17))))
                                    ^ (((w[((i) - (2)) as usize]) >> (19))
                                        | ((w[((i) - (2)) as usize]) << ((32) - (19)))))
                                    ^ ((w[((i) - (2)) as usize]) >> (10)),
                            );
                        }
                        i.postfix_inc();
                    }
                }
                let mut v: [u32; 8] = [0_u32; 8];
                {
                    let mut __tmp_2 = { v.as_mut_ptr() as *mut ::libc::c_void };
                    let mut __tmp_3 = { h.as_mut_ptr() as *const ::libc::c_void };
                    if (::std::mem::size_of::<[u32; 8]>()) != 0 {
                        ::std::ptr::copy_nonoverlapping(
                            __tmp_3,
                            __tmp_2,
                            ::std::mem::size_of::<[u32; 8]>(),
                        )
                    }
                    (__tmp_2)
                };
                {
                    let mut i: i32 = 0;
                    'loop_: while (i) < (64) {
                        'for_body: {
                            let mut t1: u32 = ((((v[(7) as usize]).wrapping_add(
                                ((((v[(4) as usize]) >> (6))
                                    | ((v[(4) as usize]) << ((32) - (6))))
                                    ^ (((v[(4) as usize]) >> (11))
                                        | ((v[(4) as usize]) << ((32) - (11)))))
                                    ^ (((v[(4) as usize]) >> (25))
                                        | ((v[(4) as usize]) << ((32) - (25)))),
                            ))
                            .wrapping_add(
                                ((v[(4) as usize]) & (v[(5) as usize]))
                                    ^ ((!v[(4) as usize]) & (v[(6) as usize])),
                            ))
                            .wrapping_add(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut K_6))[(i) as usize],
                            ))
                            .wrapping_add(w[(i) as usize]);
                            let mut t2: u32 = (((((v[(0) as usize]) >> (2))
                                | ((v[(0) as usize]) << ((32) - (2))))
                                ^ (((v[(0) as usize]) >> (13))
                                    | ((v[(0) as usize]) << ((32) - (13)))))
                                ^ (((v[(0) as usize]) >> (22))
                                    | ((v[(0) as usize]) << ((32) - (22)))))
                                .wrapping_add(
                                    (((v[(0) as usize]) & (v[(1) as usize]))
                                        ^ ((v[(0) as usize]) & (v[(2) as usize])))
                                        ^ ((v[(1) as usize]) & (v[(2) as usize])),
                                );
                            {
                                let mut __tmp_4 =
                                    { v.as_mut_ptr().offset((1) as isize) as *mut ::libc::c_void };
                                let mut __tmp_5 = { v.as_mut_ptr() as *const ::libc::c_void };
                                if ((7_usize).wrapping_mul(::std::mem::size_of::<u32>() as usize))
                                    != 0
                                {
                                    ::std::ptr::copy(
                                        __tmp_5,
                                        __tmp_4,
                                        (7_usize)
                                            .wrapping_mul(::std::mem::size_of::<u32>() as usize),
                                    )
                                }
                                (__tmp_4)
                            };
                            v[(4) as usize] = (v[(4) as usize]).wrapping_add(t1);
                            v[(0) as usize] = (t1).wrapping_add(t2);
                        }
                        i.postfix_inc();
                    }
                }
                {
                    let mut i: i32 = 0;
                    'loop_: while (i) < (8) {
                        'for_body: {
                            h[(i) as usize] = (h[(i) as usize]).wrapping_add(v[(i) as usize]);
                        }
                        i.postfix_inc();
                    }
                }
            }
            o = (o).wrapping_add(64_usize);
        }
    }
    c_free(m as *mut ::libc::c_void);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (32) {
            'for_body: {
                (*out.offset((i) as isize)) =
                    ((h[((i) / (4)) as usize]) >> ((24) - ((8) * ((i) % (4))))) as u8;
            }
            i.postfix_inc();
        }
    }
}
static mut K_6: std::cell::LazyCell<[u32; 64]> =
    std::cell::LazyCell::new(|| unsafe { [0_u32; 64] });
static mut H0_7: std::cell::LazyCell<[u32; 8]> = std::cell::LazyCell::new(|| unsafe { [0_u32; 8] });
pub static mut ep_8: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub unsafe fn atom_9() -> f64 {
    'loop_: while libcc2rs::ctype::isspace(
        ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8))) as u8) as i32,
    ) != 0
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8)).postfix_inc();
    }
    if ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8))) as i32) == ('(' as i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8)).postfix_inc();
        let mut v: f64 = expr_10();
        if ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8))) as i32) == (')' as i32) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8)).postfix_inc();
        }
        return v;
    }
    if ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8))) as i32) == ('-' as i32) {
        return {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8)).postfix_inc();
            -atom_9()
        };
    }
    let mut e: *mut libc::c_char = std::ptr::null_mut();
    let mut v: f64 = libc::strtod(
        *std::cell::LazyCell::force_mut(&mut *&raw mut ep_8),
        &mut e as *mut *mut libc::c_char,
    );
    if (e) == ((*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8)) as *mut libc::c_char) {
        let mut f: Option<unsafe fn(f64) -> f64> = None;
        if !(libc::strncmp(
            *std::cell::LazyCell::force_mut(&mut *&raw mut ep_8),
            (c"sin".as_ptr().cast_mut()).cast_const(),
            3_usize,
        ) != 0)
        {
            f = Some(sin_pointer_11 as unsafe fn(f64) -> f64);
        } else if !(libc::strncmp(
            *std::cell::LazyCell::force_mut(&mut *&raw mut ep_8),
            (c"sqrt".as_ptr().cast_mut()).cast_const(),
            4_usize,
        ) != 0)
        {
            {
                f = Some(sqrt_pointer_12 as unsafe fn(f64) -> f64);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8)).postfix_inc()
            };
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8)) =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8))
                .wrapping_add((3 as i32) as usize);
        return if !(f).is_none() {
            (f).unwrap()(atom_9())
        } else {
            (f32::NAN) as f64
        };
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8)) = (e).cast_const();
    return v;
}
pub unsafe fn pw_13() -> f64 {
    let mut a: f64 = atom_9();
    'loop_: while ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8))) as i32) == (' ' as i32)
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8)).postfix_inc();
    }
    return if ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8))) as i32) == ('^' as i32) {
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8)).postfix_inc();
            (a).powf(pw_13())
        }
    } else {
        a
    };
}
pub unsafe fn term_14() -> f64 {
    let mut a: f64 = pw_13();
    'loop_: while true {
        'loop_: while ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8))) as i32)
            == (' ' as i32)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8)).postfix_inc();
        }
        if ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8))) as i32) == ('*' as i32) {
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8)).postfix_inc();
                a *= pw_13()
            };
        } else if ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8))) as i32) == ('/' as i32)
        {
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8)).postfix_inc();
                a /= pw_13()
            };
        } else {
            return a;
        };
    }
    0_f64
}
pub unsafe fn expr_10() -> f64 {
    let mut a: f64 = term_14();
    'loop_: while true {
        'switch: {
            match { (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8))) as i32 } {
                __v if __v == ('+' as i32) => {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8)).postfix_inc();
                    a += term_14();
                    break 'switch;
                }
                __v if __v == ('-' as i32) => {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8)).postfix_inc();
                    a -= term_14();
                    break 'switch;
                }
                __v if __v == (' ' as i32) => {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8)).postfix_inc();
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
pub static mut sud_15: std::cell::LazyCell<[[i32; 9]; 9]> =
    std::cell::LazyCell::new(|| unsafe { [[0_i32; 9]; 9] });
pub unsafe fn ok_16(mut r: i32, mut c: i32, mut v: i32) -> bool {
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (9) {
            'for_body: {
                if (((*libcc2rs::get_lazy(&raw mut sud_15))[(r) as usize][(i) as usize]) == (v))
                    || (((*libcc2rs::get_lazy(&raw mut sud_15))[(i) as usize][(c) as usize]) == (v))
                    || (((*libcc2rs::get_lazy(&raw mut sud_15))
                        [((((r) / (3)) * (3)) + ((i) / (3))) as usize]
                        [((((c) / (3)) * (3)) + ((i) % (3))) as usize])
                        == (v))
                {
                    return false;
                }
            }
            i.postfix_inc();
        }
    }
    return true;
}
pub unsafe fn solve_17(mut p: i32) -> bool {
    if (p) == (81) {
        return true;
    }
    let mut x: *mut i32 = ((*libcc2rs::get_lazy(&raw mut sud_15))
        .as_mut_ptr()
        .offset(((p) / (9)) as isize) as *mut i32)
        .offset(((p) % (9)) as isize) as *mut i32;
    if (*x) != 0 {
        return solve_17((p) + (1));
    }
    {
        let mut v: i32 = 1;
        'loop_: while (v) <= (9) {
            'for_body: {
                if {
                    let _r: i32 = (p) / (9);
                    let _c: i32 = (p) % (9);
                    ok_16(_r, _c, v)
                } {
                    (*x) = v;
                    if solve_17((p) + (1)) {
                        return true;
                    }
                    (*x) = 0;
                }
            }
            v.postfix_inc();
        }
    }
    return false;
}
pub unsafe fn life_18(mut g: *mut [u8; 16]) {
    let mut n: [[u8; 16]; 16] = [[0_u8; 16]; 16];
    {
        let mut y: i32 = 0;
        'loop_: while (y) < (16) {
            'for_body: {
                {
                    let mut x: i32 = 0;
                    'loop_: while (x) < (16) {
                        'for_body: {
                            let mut c: i32 = 0;
                            {
                                let mut d: i32 = 0;
                                'loop_: while (d) < (9) {
                                    'for_body: {
                                        if (d) != (4) {
                                            c += (*g.offset(
                                                ((((y) + ((d) / (3))) + (15)) % (16)) as isize,
                                            ))
                                                [((((x) + ((d) % (3))) + (15)) % (16)) as usize]
                                                as i32;
                                        }
                                    }
                                    d.postfix_inc();
                                }
                            }
                            n[(y) as usize][(x) as usize] = ((((c) == (3))
                                || (((c) == (2))
                                    && (((*g.offset((y) as isize))[(x) as usize] as i32) != 0)))
                                as i32)
                                as u8;
                        }
                        x.postfix_inc();
                    }
                }
            }
            y.postfix_inc();
        }
    }
    {
        let mut __tmp_6 = { g as *mut ::libc::c_void };
        let mut __tmp_7 = { n.as_mut_ptr() as *const ::libc::c_void };
        if (::std::mem::size_of::<[[u8; 16]; 16]>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                __tmp_7,
                __tmp_6,
                ::std::mem::size_of::<[[u8; 16]; 16]>(),
            )
        }
        (__tmp_6)
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut txt: *const libc::c_char =
        (c"the rain in spain falls mainly on the plain; the rain in spain stays."
            .as_ptr()
            .cast_mut())
        .cast_const();
    let mut n: usize = (libc::strlen(txt)).wrapping_add(1_usize);
    let mut z: [u8; 256] = [0_u8; 256];
    let mut back: [u8; 256] = [0_u8; 256];
    let mut k: usize = lz_2(txt as *const u8, n, z.as_mut_ptr());
    unlz_4((z.as_mut_ptr()).cast_const(), k, back.as_mut_ptr(), n);
    libc::printf(
        (c"%zu %zu %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        n,
        k,
        libc::strcmp(txt, (back.as_mut_ptr() as *mut libc::c_char).cast_const()),
    );
    let mut d: [u8; 32] = [0_u8; 32];
    sha256_5(
        c"abc".as_ptr().cast_mut() as *const ::libc::c_void,
        3_usize,
        d.as_mut_ptr(),
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (32) {
            'for_body: {
                libc::printf(
                    (c"%02x".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    d[(i) as usize] as i32,
                );
            }
            i.postfix_inc();
        }
    }
    libc::puts((c"".as_ptr().cast_mut()).cast_const());
    let mut es: [*const libc::c_char; 5] = [
        (c"1+2*3".as_ptr().cast_mut()).cast_const(),
        (c"(1+2)*-3".as_ptr().cast_mut()).cast_const(),
        (c"2^3^2".as_ptr().cast_mut()).cast_const(),
        (c"sqrt(16)/ 4 + sin(0)".as_ptr().cast_mut()).cast_const(),
        (c"10 - 4 - 3".as_ptr().cast_mut()).cast_const(),
    ];
    {
        let mut i: usize = 0_usize;
        'loop_: while (i)
            < ((::std::mem::size_of::<[*const libc::c_char; 5]>() as usize)
                .wrapping_div(::std::mem::size_of::<*const libc::c_char>() as usize))
        {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ep_8)) = es[i];
                libc::printf(
                    (c"%s = %g%s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    es[i],
                    expr_10(),
                    if ((i).wrapping_add(1_usize))
                        < ((::std::mem::size_of::<[*const libc::c_char; 5]>() as usize)
                            .wrapping_div(::std::mem::size_of::<*const libc::c_char>() as usize))
                    {
                        c"; ".as_ptr().cast_mut()
                    } else {
                        c"\n".as_ptr().cast_mut()
                    },
                );
            }
            i.postfix_inc();
        }
    }
    let mut p: *const libc::c_char =
        (c"530070000600195000098000060800060003400803001700020006060000280000419005000080079"
            .as_ptr()
            .cast_mut())
        .cast_const();
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (81) {
            'for_body: {
                (*libcc2rs::get_lazy(&raw mut sud_15))[((i) / (9)) as usize]
                    [((i) % (9)) as usize] = ((*p.offset((i) as isize)) as i32) - ('0' as i32);
            }
            i.postfix_inc();
        }
    }
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        solve_17(0) as i32,
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (9) {
            'for_body: {
                libc::printf(
                    (c"%d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    (*libcc2rs::get_lazy(&raw mut sud_15))[(8) as usize][(i) as usize],
                );
            }
            i.postfix_inc();
        }
    }
    libc::puts((c"".as_ptr().cast_mut()).cast_const());
    let mut g: [[u8; 16]; 16] = [
        [0; 16],
        [
            0_u8, 0_u8, 1_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8,
        ],
        [
            0_u8, 0_u8, 0_u8, 1_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8,
        ],
        [
            0_u8, 1_u8, 1_u8, 1_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8,
        ],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
        [0; 16],
    ];
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (64) {
            'for_body: {
                life_18(g.as_mut_ptr());
            }
            i.postfix_inc();
        }
    }
    let mut live: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (256) {
            'for_body: {
                live += g[((i) / (16)) as usize][((i) % (16)) as usize] as i32;
            }
            i.postfix_inc();
        }
    }
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        live,
        g[(1) as usize][(2) as usize] as i32,
    );
    let mut t: ::libc::tm = {
        let mut __record: ::libc::tm = std::mem::zeroed();
        __record.tm_mday = 30;
        __record.tm_mon = 1;
        __record.tm_year = 124;
        __record
    };
    let mut tt: ::libc::time_t = libc::timegm(&mut t as *mut ::libc::tm);
    let mut b: [libc::c_char; 64] = [0 as libc::c_char; 64];
    libc::strftime(
        b.as_mut_ptr(),
        ::std::mem::size_of::<[libc::c_char; 64]>(),
        (c"%Y-%m-%d %A %j".as_ptr().cast_mut()).cast_const(),
        (libc::gmtime((&raw mut tt as *mut ::libc::time_t).cast_const())).cast_const(),
    );
    libc::puts((b.as_mut_ptr()).cast_const());
    let mut mat: *mut [i32; 3] =
        c_malloc((3_usize).wrapping_mul(::std::mem::size_of::<[i32; 3]>() as usize))
            as *mut [i32; 3];
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (9) {
            'for_body: {
                (*mat.offset(((i) / (3)) as isize))[((i) % (3)) as usize] = (i) * (i);
            }
            i.postfix_inc();
        }
    }
    let mut tr: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (3) {
            'for_body: {
                tr += (*mat.offset((i) as isize))[(i) as usize];
            }
            i.postfix_inc();
        }
    }
    libc::printf(
        (c"%d %g %.3e %a\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        tr,
        2.220446049250313e-16_f64,
        12345.678_f64,
        0.5_f64,
    );
    c_free(mat as *mut ::libc::c_void);
    return 0;
}
pub unsafe fn sin_pointer_11(mut arg0: f64) -> f64 {
    return (arg0).sin();
}
pub unsafe fn sqrt_pointer_12(mut arg0: f64) -> f64 {
    return (arg0).sqrt();
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const ep_8);
    std::cell::LazyCell::force(&*&raw const sud_15);
}
