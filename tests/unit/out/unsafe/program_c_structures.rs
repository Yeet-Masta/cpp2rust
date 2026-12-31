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
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct list_head {
    pub next: *mut list_head,
    pub prev: *mut list_head,
}
pub unsafe fn list_add_tail_0(mut n: *mut list_head, mut h: *mut list_head) {
    (*n).prev = (*h).prev;
    (*n).next = h;
    (*(*h).prev).next = n;
    (*h).prev = n;
}
pub unsafe fn list_del_1(mut e: *mut list_head) {
    (*(*e).prev).next = (*e).next;
    (*(*e).next).prev = (*e).prev;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct task {
    pub id: i32,
    pub name: [libc::c_char; 16],
    pub node: list_head,
    __bits0: [u8; 1],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct rb {
    pub l: *mut rb,
    pub r: *mut rb,
    pub h: i32,
    pub key: [libc::c_char; 1],
}
pub unsafe fn h_2(mut n: *mut rb) -> i32 {
    return if !(n).is_null() { (*n).h } else { 0 };
}
pub unsafe fn up_3(mut n: *mut rb) {
    let mut a: i32 = h_2((*n).l);
    let mut b: i32 = h_2((*n).r);
    (*n).h = ((if ((a) > (b)) { a } else { b }) + (1));
}
pub unsafe fn rotr_4(mut y: *mut rb) -> *mut rb {
    let mut x: *mut rb = (*y).l;
    (*y).l = (*x).r;
    (*x).r = y;
    up_3(y);
    up_3(x);
    return x;
}
pub unsafe fn rotl_5(mut x: *mut rb) -> *mut rb {
    let mut y: *mut rb = (*x).r;
    (*x).r = (*y).l;
    (*y).l = x;
    up_3(x);
    up_3(y);
    return y;
}
pub unsafe fn ins_6(mut n: *mut rb, mut k: *const libc::c_char) -> *mut rb {
    if !(!(n).is_null()) {
        n = (c_malloc(((::std::mem::size_of::<rb>() as usize).wrapping_add(libc::strlen((k)))))
            as *mut rb);
        (*n).l = {
            (*n).r = std::ptr::null_mut();
            (*n).r
        };
        (*n).h = 1;
        libc::strcpy(((*n).key.as_mut_ptr()), (k));
        return n;
    }
    let mut c: i32 = libc::strcmp((k), (((*n).key.as_mut_ptr()).cast_const()));
    if ((c) < (0)) {
        (*n).l = ins_6((*n).l, k);
    } else if ((c) > (0)) {
        (*n).r = ins_6((*n).r, k);
    } else {
        return n;
    }
    up_3(n);
    let mut b: i32 = ((h_2((*n).l)) - (h_2((*n).r)));
    if ((b) > (1)) {
        if ((libc::strcmp((k), (((*(*n).l).key.as_mut_ptr()).cast_const()))) > (0)) {
            (*n).l = rotl_5((*n).l);
        }
        return rotr_4(n);
    }
    if ((b) < (-1_i32)) {
        if ((libc::strcmp((k), (((*(*n).r).key.as_mut_ptr()).cast_const()))) < (0)) {
            (*n).r = rotr_4((*n).r);
        }
        return rotl_5(n);
    }
    return n;
}
pub unsafe fn walk_7(
    mut n: *const rb,
    mut f: Option<unsafe fn(*const libc::c_char, *mut ::libc::c_void)>,
    mut ctx: *mut ::libc::c_void,
) {
    if !(!(n).is_null()) {
        return;
    }
    walk_7(((*n).l).cast_const(), f, ctx);
    (f).unwrap()((*n).key.as_ptr(), ctx);
    walk_7(((*n).r).cast_const(), f, ctx);
}
pub unsafe fn drop_8(mut n: *mut rb) {
    if !(n).is_null() {
        drop_8((*n).l);
        drop_8((*n).r);
        c_free((n as *mut ::libc::c_void));
    }
}
pub unsafe fn cat_9(mut k: *const libc::c_char, mut c: *mut ::libc::c_void) {
    libc::strcat((c as *mut libc::c_char), (k));
    libc::strcat(
        (c as *mut libc::c_char),
        ((c" ".as_ptr().cast_mut()).cast_const()),
    );
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct buf_struct {
    pub b: *mut u8,
    pub len: usize,
    pub cap: usize,
}
pub unsafe fn put_10(mut b: *mut buf_struct, mut p: *const ::libc::c_void, mut n: usize) {
    if ((((*b).len).wrapping_add(n)) > ((*b).cap)) {
        (*b).cap = (((*b).cap).wrapping_add(n)).wrapping_mul(2_usize);
        (*b).b = (c_realloc(((*b).b as *mut ::libc::c_void), ((*b).cap)) as *mut u8);
        assert!((!((*b).b).is_null()));
    }
    {
        let mut __tmp_0 = { ((*b).b.offset(((*b).len) as isize) as *mut ::libc::c_void) };
        if (n) != 0 {
            ::std::ptr::copy_nonoverlapping((p), (__tmp_0), (n))
        }
        (__tmp_0)
    };
    (*b).len = ((*b).len).wrapping_add(n);
}
pub unsafe fn put32_11(mut b: *mut buf_struct, mut v: u32) {
    let mut t: [u8; 4] = [
        (((v) >> (24)) as u8),
        (((v) >> (16)) as u8),
        (((v) >> (8)) as u8),
        (v as u8),
    ];
    ({
        let _p: *const ::libc::c_void = (t.as_mut_ptr() as *const ::libc::c_void);
        let _n: usize = ::std::mem::size_of::<[u8; 4]>();
        put_10(b, _p, _n)
    });
}
pub unsafe fn get32_12(mut p: *mut *const u8) -> u32 {
    let mut v: u32 = ((((((*(*p).offset((0) as isize)) as u32) << (24))
        | ((((*(*p).offset((1) as isize)) as i32) << (16)) as u32))
        | ((((*(*p).offset((2) as isize)) as i32) << (8)) as u32))
        | ((*(*p).offset((3) as isize)) as u32));
    (*p) = (*p).wrapping_add((4 as i32) as usize);
    return v;
}
pub unsafe fn strcasecmp_like_13(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    'loop_: while ((((*a) as i32) != 0) && ((((*a) as i32) | (32)) == (((*b) as i32) | (32)))) {
        {
            a.postfix_inc();
            b.postfix_inc()
        };
    }
    return ((((*a) as i32) | (32)) - (((*b) as i32) | (32)));
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_14 {
    pub f: f32,
    pub u: u32,
}
pub static mut pun_15: libcc2rs::LazyStatic<anon_14> =
    libcc2rs::LazyStatic::new(|| unsafe { <anon_14>::default() });
pub static mut cmps_16: libcc2rs::LazyStatic<
    [Option<unsafe fn(*const libc::c_char, *const libc::c_char) -> i32>; 2],
> = libcc2rs::LazyStatic::new(|| unsafe {
    [
        Some(strcmp_pointer_17 as unsafe fn(*const libc::c_char, *const libc::c_char) -> i32),
        Some(strcasecmp_like_13 as unsafe fn(*const libc::c_char, *const libc::c_char) -> i32),
    ]
});
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut q: list_head = <list_head>::default();
    let mut ts: [task; 4] = [<task>::default(); 4];
    let mut p: *mut list_head = std::ptr::null_mut();
    let mut r: *mut rb = std::ptr::null_mut();
    let mut words: [libc::c_char; 44] = [(0 as libc::c_char); 44];
    let mut o: [libc::c_char; 64] = [(0 as libc::c_char); 64];
    let mut b: buf_struct = <buf_struct>::default();
    let mut c: *const u8 = std::ptr::null();
    let mut a1: u32 = 0_u32;
    let mut a2: u32 = 0_u32;
    let mut fibn: i32 = 0_i32;
    let mut m: [[i32; 3]; 2] = [[0_i32; 3]; 2];
    let mut row: *mut [i32; 3] = std::ptr::null_mut();
    goto_block!({
        '__entry: {
            (*(&mut q as *mut list_head)).next = {
                (*(&mut q as *mut list_head)).prev = (&mut q as *mut list_head);
                (*(&mut q as *mut list_head)).prev
            };
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < (4)) {
                    'for_body: {
                        ts[(i) as usize] = task {
                            id: i,
                            name: [0; 16],
                            node: <list_head>::default(),
                            __bits0: [0u8; 1]
                                .with_bits::<u32>(0, 4, (((i) * (5)) as u32))
                                .with_bits::<u32>(4, 2, (i as u32)),
                        };
                        libc::snprintf(
                            ts[(i) as usize].name.as_mut_ptr() as *mut libc::c_char,
                            ::std::mem::size_of::<[libc::c_char; 16]>() as usize,
                            (c"task-%02d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                            (i),
                        );
                        list_add_tail_0(
                            (&mut ts[(i) as usize].node as *mut list_head),
                            (&mut q as *mut list_head),
                        );
                    }
                    i.postfix_inc();
                }
            }
            list_del_1((&mut ts[(1) as usize].node as *mut list_head));
            p = (*(&mut q as *mut list_head)).next;
            'loop_: while ((p) != (&mut q as *mut list_head)) {
                'for_body: {
                    let mut t: *mut task = ((((p) as *mut libc::c_char)
                        .offset(-((::std::mem::offset_of!(task, node)) as isize)))
                        as *mut task);
                    libc::printf(
                        (c"%s:%u:%u ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                        ((*t).name.as_mut_ptr()),
                        ((*t).__bits0.bits::<u32>(0, 4) as i32),
                        ((*t).__bits0.bits::<u32>(4, 2) as i32),
                    );
                }
                p = (*p).next;
            }
            libc::puts(((c"".as_ptr().cast_mut()).cast_const()));
            r = std::ptr::null_mut();
            words = std::mem::transmute(*b"the quick brown fox jumps over the lazy dog\0");
            {
                let mut s: *mut libc::c_char = std::ptr::null_mut();
                let mut w: *mut libc::c_char = libc::strtok_r(
                    (words.as_mut_ptr()),
                    ((c" ".as_ptr().cast_mut()).cast_const()),
                    (&mut s as *mut *mut libc::c_char),
                );
                'loop_: while !(w).is_null() {
                    'for_body: {
                        r = ins_6(r, (w).cast_const());
                    }
                    w = libc::strtok_r(
                        (std::ptr::null_mut()),
                        ((c" ".as_ptr().cast_mut()).cast_const()),
                        (&mut s as *mut *mut libc::c_char),
                    );
                }
            }
            o = [0 as libc::c_char; 64];
            walk_7(
                (r).cast_const(),
                Some(cat_9 as unsafe fn(*const libc::c_char, *mut ::libc::c_void)),
                (o.as_mut_ptr() as *mut ::libc::c_void),
            );
            libc::printf(
                (c"%s%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                (o.as_mut_ptr()),
                ((*r).h),
            );
            drop_8(r);
            b = buf_struct {
                b: std::ptr::null_mut(),
                len: 0_usize,
                cap: 0_usize,
            };
            put32_11((&mut b as *mut buf_struct), 3735928559_u32);
            put32_11((&mut b as *mut buf_struct), 42_u32);
            put_10(
                (&mut b as *mut buf_struct),
                (c"hi".as_ptr().cast_mut() as *const ::libc::c_void),
                3_usize,
            );
            c = (b.b).cast_const();
            a1 = get32_12((&mut c as *mut *const u8));
            a2 = get32_12((&mut c as *mut *const u8));
            libc::printf(
                (c"%08x %u %s %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                (a1),
                (a2),
                (c as *const libc::c_char),
                (b.len),
            );
            c_free((b.b as *mut ::libc::c_void));
            (*libcc2rs::LazyStatic::get(&raw mut pun_15)).f = 1.5_f32;
            libc::printf(
                (c"%#x %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                ((*libcc2rs::LazyStatic::get(&raw mut pun_15)).u),
                ((((*libcc2rs::LazyStatic::get(&raw mut cmps_16))[(0) as usize]).unwrap()(
                    (c"a".as_ptr().cast_mut()).cast_const(),
                    (c"a".as_ptr().cast_mut()).cast_const(),
                )) + (((*libcc2rs::LazyStatic::get(&raw mut cmps_16))[(1) as usize]).unwrap()(
                    (c"A".as_ptr().cast_mut()).cast_const(),
                    (c"a".as_ptr().cast_mut()).cast_const(),
                ))),
            );
            fibn = 0;
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < (20)) {
                    'for_body: {
                        fibn = {
                            (*libcc2rs::LazyStatic::get(&raw mut memo_18))[(i) as usize] =
                                if ((i) < (2)) {
                                    i
                                } else {
                                    (((*libcc2rs::LazyStatic::get(&raw mut memo_18))
                                        [((i) - (1)) as usize])
                                        + ((*libcc2rs::LazyStatic::get(&raw mut memo_18))
                                            [((i) - (2)) as usize]))
                                };
                            (*libcc2rs::LazyStatic::get(&raw mut memo_18))[(i) as usize]
                        };
                    }
                    i.postfix_inc();
                }
            }
            libc::printf(
                (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                (fibn),
            );
            goto!('end);
        }
        'end: {
            m = [[1, 2, 3], [4, 0_i32, 0_i32]];
            row = m.as_mut_ptr();
            libc::printf(
                (c"%d %d %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                ((*row.offset((1) as isize))[(0) as usize]),
                ((*(m.as_mut_ptr().offset((0) as isize)))[(2) as usize]),
                ((::std::mem::size_of::<[[i32; 3]; 2]>() as usize)
                    .wrapping_div((::std::mem::size_of::<[i32; 3]>() as usize))),
            );
            return 0;
        }
    });
    panic!("ub: non-void function does not return a value")
}
static mut memo_18: libcc2rs::LazyStatic<[i32; 20]> =
    libcc2rs::LazyStatic::new(|| unsafe { [0_i32; 20] });
pub unsafe fn strcmp_pointer_17(
    mut arg0: *const libc::c_char,
    mut arg1: *const libc::c_char,
) -> i32 {
    return libc::strcmp((arg0), (arg1));
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut pun_15);
    libcc2rs::LazyStatic::get(&raw mut cmps_16);
}
