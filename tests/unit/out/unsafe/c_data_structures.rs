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
pub struct __jmp_buf_tag {
    pub __target: [u64; 2],
    pub __mask_was_saved: i32,
    pub __saved_mask: u64,
}
pub unsafe fn __cpp2rust_save_mask_0(mut env: *mut __jmp_buf_tag, mut save: i32) -> *mut u64 {
    (*env).__mask_was_saved = save;
    if save != 0 {
        let mut error: i32 = 0;
        (*env).__saved_mask = {
            let (__mask, __error) = libcc2rs::signal_mask(-1_i32, 0_u64);
            (&mut error as *mut i32).write(__error);
            __mask
        };
    }
    return (*env).__target.as_mut_ptr();
}
pub unsafe fn longjmp_1(mut env: *mut __jmp_buf_tag, mut value: i32) {
    if (*env).__mask_was_saved != 0 {
        let mut error: i32 = 0;
        {
            let (__mask, __error) = libcc2rs::signal_mask(2, (*env).__saved_mask);
            (&mut error as *mut i32).write(__error);
            __mask
        };
    }
    libcc2rs::long_jump(
        (*env).__target[(0) as usize],
        (*env).__target[(1) as usize],
        value,
    );
}
#[repr(C, align(16))]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Chunk {
    pub next: *mut Chunk,
    pub used: usize,
    pub cap: usize,
    __pad0: [u8; 8],
    pub data: [u8; 0],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Arena_struct {
    pub head: *mut Chunk,
    pub total: usize,
    pub oom: *mut [__jmp_buf_tag; 1],
}
pub unsafe fn arena_alloc_2(mut a: *mut Arena_struct, mut n: usize) -> *mut ::libc::c_void {
    n = ((n).wrapping_add(15_usize)) & (!(15 as usize));
    if ((((*a).total).wrapping_add(n)) > (((1) << (20)) as usize)) && (!((*a).oom).is_null()) {
        longjmp_1((*(*a).oom).as_mut_ptr(), 7);
    }
    if (!(!((*a).head).is_null())) || ((((*(*a).head).used).wrapping_add(n)) > ((*(*a).head).cap)) {
        let mut cap: usize = if (n) > (4096_usize) { n } else { 4096_usize };
        let mut c: *mut Chunk =
            c_malloc((::std::mem::size_of::<Chunk>() as u64).wrapping_add(cap as u64) as usize)
                as *mut Chunk;
        (*c).next = (*a).head;
        (*c).used = 0_usize;
        (*c).cap = cap;
        (*a).head = c;
    }
    let mut p: *mut ::libc::c_void = (*(*a).head)
        .data
        .as_mut_ptr()
        .offset(((*(*a).head).used) as isize)
        as *mut ::libc::c_void;
    (*(*a).head).used = ((*(*a).head).used).wrapping_add(n);
    (*a).total = ((*a).total).wrapping_add(n);
    return {
        let byte_0 = (p) as *mut u8;
        for offset in 0..(n) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (p)
    };
}
pub unsafe fn arena_free_3(mut a: *mut Arena_struct) {
    'loop_: while !((*a).head).is_null() {
        let mut n: *mut Chunk = (*(*a).head).next;
        c_free((*a).head as *mut ::libc::c_void);
        (*a).head = n;
    }
    (*a).total = 0_usize;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Sb_struct {
    pub p: *mut libc::c_char,
    pub n: usize,
    pub cap: usize,
}
pub unsafe fn sb_fmt_4(mut s: *mut Sb_struct, mut f: *const libc::c_char, __args: Box<[VaArg]>) {
    let mut ap: *const VaArg = ::std::ptr::null();
    let mut aq: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    aq = ap.clone();
    let mut n: i32 = libcc2rs::unsafe_va::vsnprintf(std::ptr::null_mut(), 0_usize, f, ap);
    'loop_: while ((((*s).n).wrapping_add(n as usize)).wrapping_add(1_usize)) > ((*s).cap) {
        (*s).p = c_realloc((*s).p as *mut ::libc::c_void, {
            (*s).cap = if (*s).cap != 0 {
                ((*s).cap).wrapping_mul(2_usize)
            } else {
                16_usize
            };
            (*s).cap
        }) as *mut libc::c_char;
    }
    libcc2rs::unsafe_va::vsnprintf(
        (*s).p.offset(((*s).n) as isize),
        ((n) + (1)) as usize,
        f,
        aq,
    );
    (*s).n = ((*s).n).wrapping_add(n as usize);
}
pub type anon_5 = u32;
pub const anon_5_ORDER: anon_5 = 4;
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Bt {
    pub n: i32,
    pub leaf: bool,
    pub key: [i32; 7],
    pub kid: [*mut Bt; 8],
}
pub unsafe fn bt_split_6(mut a: *mut Arena_struct, mut x: *mut Bt, mut i: i32) {
    let mut y: *mut Bt = (*x).kid[(i) as usize];
    let mut z: *mut Bt = arena_alloc_2(a, ::std::mem::size_of::<Bt>()) as *mut Bt;
    (*z).leaf = (*y).leaf;
    (*z).n = (anon_5_ORDER as i32) - (1);
    {
        let mut __tmp_0 = { (*z).key.as_mut_ptr() as *mut ::libc::c_void };
        let mut __tmp_1 = {
            (*y).key.as_mut_ptr().offset((anon_5_ORDER as i32) as isize) as *const ::libc::c_void
        };
        if ((((anon_5_ORDER as i32) - (1)) as usize)
            .wrapping_mul(::std::mem::size_of::<i32>() as usize))
            != 0
        {
            ::std::ptr::copy_nonoverlapping(
                __tmp_1,
                __tmp_0,
                (((anon_5_ORDER as i32) - (1)) as usize)
                    .wrapping_mul(::std::mem::size_of::<i32>() as usize),
            )
        }
        (__tmp_0)
    };
    if !((*y).leaf) {
        {
            let mut __tmp_2 = { (*z).kid.as_mut_ptr() as *mut ::libc::c_void };
            let mut __tmp_3 = {
                (&mut (*y).kid[(anon_5_ORDER as i32) as usize] as *mut *mut Bt)
                    as *const ::libc::c_void
            };
            if (((anon_5_ORDER as i32) as usize)
                .wrapping_mul(::std::mem::size_of::<*mut Bt>() as usize))
                != 0
            {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_3,
                    __tmp_2,
                    ((anon_5_ORDER as i32) as usize)
                        .wrapping_mul(::std::mem::size_of::<*mut Bt>() as usize),
                )
            }
            (__tmp_2)
        };
    }
    (*y).n = (anon_5_ORDER as i32) - (1);
    {
        let mut __tmp_4 = {
            ((*x).kid.as_mut_ptr().offset(((i) + (2)) as isize) as *mut *mut Bt)
                as *mut ::libc::c_void
        };
        let mut __tmp_5 = {
            ((*x).kid.as_mut_ptr().offset(((i) + (1)) as isize) as *mut *mut Bt)
                as *const ::libc::c_void
        };
        let mut __tmp_6 =
            { ((((*x).n) - (i)) as usize).wrapping_mul(::std::mem::size_of::<*mut Bt>() as usize) };
        if (__tmp_6) != 0 {
            ::std::ptr::copy(__tmp_5, __tmp_4, __tmp_6)
        }
        (__tmp_4)
    };
    (*x).kid[((i) + (1)) as usize] = z;
    {
        let mut __tmp_7 = {
            (*x).key
                .as_mut_ptr()
                .offset((i) as isize)
                .offset((1) as isize) as *mut ::libc::c_void
        };
        let mut __tmp_8 = { (*x).key.as_mut_ptr().offset((i) as isize) as *const ::libc::c_void };
        let mut __tmp_9 =
            { ((((*x).n) - (i)) as usize).wrapping_mul(::std::mem::size_of::<i32>() as usize) };
        if (__tmp_9) != 0 {
            ::std::ptr::copy(__tmp_8, __tmp_7, __tmp_9)
        }
        (__tmp_7)
    };
    (*x).key[(i) as usize] = (*y).key[((anon_5_ORDER as i32) - (1)) as usize];
    (*x).n.postfix_inc();
}
pub unsafe fn bt_insert_7(mut a: *mut Arena_struct, mut root: *mut *mut Bt, mut k: i32) {
    let mut __literal0: Bt = <Bt>::default();
    let mut r: *mut Bt = *root;
    if ((*r).n) == (((2) * (anon_5_ORDER as i32)) - (1)) {
        let mut s: *mut Bt = ({
            let mut __tmp_10 = { arena_alloc_2(a, ::std::mem::size_of::<Bt>()) };
            let mut __tmp_11 = {
                (&mut (*{
                    __literal0 = Bt {
                        n: 0_i32,
                        leaf: false,
                        key: [0; 7],
                        kid: std::array::from_fn::<_, 8, _>(|_| Default::default()),
                    };
                    &mut __literal0 as *mut Bt
                }) as *mut Bt) as *const ::libc::c_void
            };
            if (::std::mem::size_of::<Bt>()) != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_11, __tmp_10, ::std::mem::size_of::<Bt>())
            }
            (__tmp_10)
        }) as *mut Bt;
        (*s).kid[(0) as usize] = r;
        (*root) = s;
        bt_split_6(a, s, 0);
        r = s;
    }
    'loop_: while true {
        let mut i: i32 = ((*r).n) - (1);
        if (*r).leaf {
            'loop_: while ((i) >= (0)) && ((k) < ((*r).key[(i) as usize])) {
                'for_body: {
                    (*r).key[((i) + (1)) as usize] = (*r).key[(i) as usize];
                }
                i.postfix_dec();
            }
            (*r).key[((i) + (1)) as usize] = k;
            (*r).n.postfix_inc();
            return;
        }
        'loop_: while ((i) >= (0)) && ((k) < ((*r).key[(i) as usize])) {
            i.postfix_dec();
        }
        i.postfix_inc();
        if ((*(*r).kid[(i) as usize]).n) == (((2) * (anon_5_ORDER as i32)) - (1)) {
            bt_split_6(a, r, i);
            if (k) > ((*r).key[(i) as usize]) {
                i.postfix_inc();
            }
        }
        r = (*r).kid[(i) as usize];
    }
}
pub unsafe fn bt_walk_8(
    mut t: *const Bt,
    mut f: Option<unsafe fn(i32, *mut ::libc::c_void) -> i32>,
    mut ctx: *mut ::libc::c_void,
) -> i32 {
    let mut c: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i) <= ((*t).n) {
            'for_body: {
                if !((*t).leaf) {
                    c += bt_walk_8(((*t).kid[(i) as usize]).cast_const(), f, ctx);
                }
                if (i) < ((*t).n) {
                    c += (f).unwrap()((*t).key[(i) as usize], ctx);
                }
            }
            i.postfix_inc();
        }
    }
    return c;
}
pub unsafe fn check_sorted_9(mut k: i32, mut c: *mut ::libc::c_void) -> i32 {
    let mut last: *mut i32 = c as *mut i32;
    let mut ok: i32 = ((k) >= (*last)) as i32;
    (*last) = k;
    return ok;
}
pub type Op = u32;
pub const Op_OP_PUSH: Op = 0;
pub const Op_OP_ADD: Op = 1;
pub const Op_OP_MUL: Op = 2;
pub const Op_OP_SUB: Op = 3;
pub const Op_OP_JNZ: Op = 4;
pub const Op_OP_DUP: Op = 5;
pub const Op_OP_SWAP: Op = 6;
pub const Op_OP_OVER: Op = 7;
pub const Op_OP_PRINT: Op = 8;
pub const Op_OP_HALT: Op = 9;
pub const Op_OP_ROT: Op = 10;
pub const Op_NOPS: Op = 11;
pub static mut names_10: std::cell::LazyCell<[*const libc::c_char; 11]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (c"PUSH".as_ptr().cast_mut()).cast_const(),
            (c"ADD".as_ptr().cast_mut()).cast_const(),
            (c"MUL".as_ptr().cast_mut()).cast_const(),
            (c"SUB".as_ptr().cast_mut()).cast_const(),
            (c"JNZ".as_ptr().cast_mut()).cast_const(),
            (c"DUP".as_ptr().cast_mut()).cast_const(),
            (c"SWAP".as_ptr().cast_mut()).cast_const(),
            (c"OVER".as_ptr().cast_mut()).cast_const(),
            (c"PRINT".as_ptr().cast_mut()).cast_const(),
            (c"HALT".as_ptr().cast_mut()).cast_const(),
            (c"ROT".as_ptr().cast_mut()).cast_const(),
        ]
    });
pub unsafe fn vm_11(mut code: *const i32, mut out: *mut Sb_struct) -> i32 {
    let mut st: [i64; 32] = [0_i64; 32];
    let mut sp: *mut i64 = std::ptr::null_mut();
    let mut pc: *const i32 = std::ptr::null();
    let mut steps: i64 = 0_i64;
    goto_block!({
        '__entry: {
            sp = st.as_mut_ptr();
            pc = code;
            steps = 0_i64;
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                steps.prefix_inc();
                'switch: {
                    match {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut jt_12))
                            [(*pc.postfix_inc()) as usize] as u64
                    } {
                        __v if __v == 1_u64 => {
                            goto!('L_PUSH);
                        }
                        __v if __v == 2_u64 => {
                            goto!('L_ADD);
                        }
                        __v if __v == 3_u64 => {
                            goto!('L_MUL);
                        }
                        __v if __v == 4_u64 => {
                            goto!('L_SUB);
                        }
                        __v if __v == 5_u64 => {
                            goto!('L_JNZ);
                        }
                        __v if __v == 6_u64 => {
                            goto!('L_DUP);
                        }
                        __v if __v == 7_u64 => {
                            goto!('L_SWAP);
                        }
                        __v if __v == 8_u64 => {
                            goto!('L_OVER);
                        }
                        __v if __v == 9_u64 => {
                            goto!('L_PRINT);
                        }
                        __v if __v == 10_u64 => {
                            goto!('L_HALT);
                        }
                        __v if __v == 11_u64 => {
                            goto!('L_ROT);
                        }
                        _ => {}
                    }
                };
            }
        }
        'L_PUSH: {
            (*sp.postfix_inc()) = (*pc.postfix_inc()) as i64;
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                steps.prefix_inc();
                'switch: {
                    match {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut jt_12))
                            [(*pc.postfix_inc()) as usize] as u64
                    } {
                        __v if __v == 1_u64 => {
                            goto!('L_PUSH);
                        }
                        __v if __v == 2_u64 => {
                            goto!('L_ADD);
                        }
                        __v if __v == 3_u64 => {
                            goto!('L_MUL);
                        }
                        __v if __v == 4_u64 => {
                            goto!('L_SUB);
                        }
                        __v if __v == 5_u64 => {
                            goto!('L_JNZ);
                        }
                        __v if __v == 6_u64 => {
                            goto!('L_DUP);
                        }
                        __v if __v == 7_u64 => {
                            goto!('L_SWAP);
                        }
                        __v if __v == 8_u64 => {
                            goto!('L_OVER);
                        }
                        __v if __v == 9_u64 => {
                            goto!('L_PRINT);
                        }
                        __v if __v == 10_u64 => {
                            goto!('L_HALT);
                        }
                        __v if __v == 11_u64 => {
                            goto!('L_ROT);
                        }
                        _ => {}
                    }
                };
            }
        }
        'L_ADD: {
            sp.prefix_dec();
            (*sp.offset((-1_i32) as isize)) += *sp;
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                steps.prefix_inc();
                'switch: {
                    match {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut jt_12))
                            [(*pc.postfix_inc()) as usize] as u64
                    } {
                        __v if __v == 1_u64 => {
                            goto!('L_PUSH);
                        }
                        __v if __v == 2_u64 => {
                            goto!('L_ADD);
                        }
                        __v if __v == 3_u64 => {
                            goto!('L_MUL);
                        }
                        __v if __v == 4_u64 => {
                            goto!('L_SUB);
                        }
                        __v if __v == 5_u64 => {
                            goto!('L_JNZ);
                        }
                        __v if __v == 6_u64 => {
                            goto!('L_DUP);
                        }
                        __v if __v == 7_u64 => {
                            goto!('L_SWAP);
                        }
                        __v if __v == 8_u64 => {
                            goto!('L_OVER);
                        }
                        __v if __v == 9_u64 => {
                            goto!('L_PRINT);
                        }
                        __v if __v == 10_u64 => {
                            goto!('L_HALT);
                        }
                        __v if __v == 11_u64 => {
                            goto!('L_ROT);
                        }
                        _ => {}
                    }
                };
            }
        }
        'L_MUL: {
            sp.prefix_dec();
            (*sp.offset((-1_i32) as isize)) *= *sp.offset((0) as isize);
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                steps.prefix_inc();
                'switch: {
                    match {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut jt_12))
                            [(*pc.postfix_inc()) as usize] as u64
                    } {
                        __v if __v == 1_u64 => {
                            goto!('L_PUSH);
                        }
                        __v if __v == 2_u64 => {
                            goto!('L_ADD);
                        }
                        __v if __v == 3_u64 => {
                            goto!('L_MUL);
                        }
                        __v if __v == 4_u64 => {
                            goto!('L_SUB);
                        }
                        __v if __v == 5_u64 => {
                            goto!('L_JNZ);
                        }
                        __v if __v == 6_u64 => {
                            goto!('L_DUP);
                        }
                        __v if __v == 7_u64 => {
                            goto!('L_SWAP);
                        }
                        __v if __v == 8_u64 => {
                            goto!('L_OVER);
                        }
                        __v if __v == 9_u64 => {
                            goto!('L_PRINT);
                        }
                        __v if __v == 10_u64 => {
                            goto!('L_HALT);
                        }
                        __v if __v == 11_u64 => {
                            goto!('L_ROT);
                        }
                        _ => {}
                    }
                };
            }
        }
        'L_SUB: {
            sp.prefix_dec();
            (*sp.offset((-1_i32) as isize)) -= *sp.offset((0) as isize);
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                steps.prefix_inc();
                'switch: {
                    match {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut jt_12))
                            [(*pc.postfix_inc()) as usize] as u64
                    } {
                        __v if __v == 1_u64 => {
                            goto!('L_PUSH);
                        }
                        __v if __v == 2_u64 => {
                            goto!('L_ADD);
                        }
                        __v if __v == 3_u64 => {
                            goto!('L_MUL);
                        }
                        __v if __v == 4_u64 => {
                            goto!('L_SUB);
                        }
                        __v if __v == 5_u64 => {
                            goto!('L_JNZ);
                        }
                        __v if __v == 6_u64 => {
                            goto!('L_DUP);
                        }
                        __v if __v == 7_u64 => {
                            goto!('L_SWAP);
                        }
                        __v if __v == 8_u64 => {
                            goto!('L_OVER);
                        }
                        __v if __v == 9_u64 => {
                            goto!('L_PRINT);
                        }
                        __v if __v == 10_u64 => {
                            goto!('L_HALT);
                        }
                        __v if __v == 11_u64 => {
                            goto!('L_ROT);
                        }
                        _ => {}
                    }
                };
            }
        }
        'L_JNZ: {
            {
                let mut t: i32 = *pc.postfix_inc();
                if (*(*sp.prefix_dec())) != 0 {
                    pc = code.offset((t) as isize);
                }
            }
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                steps.prefix_inc();
                'switch: {
                    match {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut jt_12))
                            [(*pc.postfix_inc()) as usize] as u64
                    } {
                        __v if __v == 1_u64 => {
                            goto!('L_PUSH);
                        }
                        __v if __v == 2_u64 => {
                            goto!('L_ADD);
                        }
                        __v if __v == 3_u64 => {
                            goto!('L_MUL);
                        }
                        __v if __v == 4_u64 => {
                            goto!('L_SUB);
                        }
                        __v if __v == 5_u64 => {
                            goto!('L_JNZ);
                        }
                        __v if __v == 6_u64 => {
                            goto!('L_DUP);
                        }
                        __v if __v == 7_u64 => {
                            goto!('L_SWAP);
                        }
                        __v if __v == 8_u64 => {
                            goto!('L_OVER);
                        }
                        __v if __v == 9_u64 => {
                            goto!('L_PRINT);
                        }
                        __v if __v == 10_u64 => {
                            goto!('L_HALT);
                        }
                        __v if __v == 11_u64 => {
                            goto!('L_ROT);
                        }
                        _ => {}
                    }
                };
            }
        }
        'L_DUP: {
            (*sp) = *sp.offset((-1_i32) as isize);
            sp.postfix_inc();
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                steps.prefix_inc();
                'switch: {
                    match {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut jt_12))
                            [(*pc.postfix_inc()) as usize] as u64
                    } {
                        __v if __v == 1_u64 => {
                            goto!('L_PUSH);
                        }
                        __v if __v == 2_u64 => {
                            goto!('L_ADD);
                        }
                        __v if __v == 3_u64 => {
                            goto!('L_MUL);
                        }
                        __v if __v == 4_u64 => {
                            goto!('L_SUB);
                        }
                        __v if __v == 5_u64 => {
                            goto!('L_JNZ);
                        }
                        __v if __v == 6_u64 => {
                            goto!('L_DUP);
                        }
                        __v if __v == 7_u64 => {
                            goto!('L_SWAP);
                        }
                        __v if __v == 8_u64 => {
                            goto!('L_OVER);
                        }
                        __v if __v == 9_u64 => {
                            goto!('L_PRINT);
                        }
                        __v if __v == 10_u64 => {
                            goto!('L_HALT);
                        }
                        __v if __v == 11_u64 => {
                            goto!('L_ROT);
                        }
                        _ => {}
                    }
                };
            }
        }
        'L_SWAP: {
            {
                let mut t: i64 = *sp.offset((-1_i32) as isize);
                (*sp.offset((-1_i32) as isize)) = *sp.offset((-2_i32) as isize);
                (*sp.offset((-2_i32) as isize)) = t;
            }
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                steps.prefix_inc();
                'switch: {
                    match {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut jt_12))
                            [(*pc.postfix_inc()) as usize] as u64
                    } {
                        __v if __v == 1_u64 => {
                            goto!('L_PUSH);
                        }
                        __v if __v == 2_u64 => {
                            goto!('L_ADD);
                        }
                        __v if __v == 3_u64 => {
                            goto!('L_MUL);
                        }
                        __v if __v == 4_u64 => {
                            goto!('L_SUB);
                        }
                        __v if __v == 5_u64 => {
                            goto!('L_JNZ);
                        }
                        __v if __v == 6_u64 => {
                            goto!('L_DUP);
                        }
                        __v if __v == 7_u64 => {
                            goto!('L_SWAP);
                        }
                        __v if __v == 8_u64 => {
                            goto!('L_OVER);
                        }
                        __v if __v == 9_u64 => {
                            goto!('L_PRINT);
                        }
                        __v if __v == 10_u64 => {
                            goto!('L_HALT);
                        }
                        __v if __v == 11_u64 => {
                            goto!('L_ROT);
                        }
                        _ => {}
                    }
                };
            }
        }
        'L_OVER: {
            (*sp) = *sp.offset((-2_i32) as isize);
            sp.prefix_inc();
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                steps.prefix_inc();
                'switch: {
                    match {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut jt_12))
                            [(*pc.postfix_inc()) as usize] as u64
                    } {
                        __v if __v == 1_u64 => {
                            goto!('L_PUSH);
                        }
                        __v if __v == 2_u64 => {
                            goto!('L_ADD);
                        }
                        __v if __v == 3_u64 => {
                            goto!('L_MUL);
                        }
                        __v if __v == 4_u64 => {
                            goto!('L_SUB);
                        }
                        __v if __v == 5_u64 => {
                            goto!('L_JNZ);
                        }
                        __v if __v == 6_u64 => {
                            goto!('L_DUP);
                        }
                        __v if __v == 7_u64 => {
                            goto!('L_SWAP);
                        }
                        __v if __v == 8_u64 => {
                            goto!('L_OVER);
                        }
                        __v if __v == 9_u64 => {
                            goto!('L_PRINT);
                        }
                        __v if __v == 10_u64 => {
                            goto!('L_HALT);
                        }
                        __v if __v == 11_u64 => {
                            goto!('L_ROT);
                        }
                        _ => {}
                    }
                };
            }
        }
        'L_ROT: {
            {
                let mut t: i64 = *sp.offset((-3_i32) as isize);
                (*sp.offset((-3_i32) as isize)) = *sp.offset((-2_i32) as isize);
                (*sp.offset((-2_i32) as isize)) = *sp.offset((-1_i32) as isize);
                (*sp.offset((-1_i32) as isize)) = t;
            }
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                steps.prefix_inc();
                'switch: {
                    match {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut jt_12))
                            [(*pc.postfix_inc()) as usize] as u64
                    } {
                        __v if __v == 1_u64 => {
                            goto!('L_PUSH);
                        }
                        __v if __v == 2_u64 => {
                            goto!('L_ADD);
                        }
                        __v if __v == 3_u64 => {
                            goto!('L_MUL);
                        }
                        __v if __v == 4_u64 => {
                            goto!('L_SUB);
                        }
                        __v if __v == 5_u64 => {
                            goto!('L_JNZ);
                        }
                        __v if __v == 6_u64 => {
                            goto!('L_DUP);
                        }
                        __v if __v == 7_u64 => {
                            goto!('L_SWAP);
                        }
                        __v if __v == 8_u64 => {
                            goto!('L_OVER);
                        }
                        __v if __v == 9_u64 => {
                            goto!('L_PRINT);
                        }
                        __v if __v == 10_u64 => {
                            goto!('L_HALT);
                        }
                        __v if __v == 11_u64 => {
                            goto!('L_ROT);
                        }
                        _ => {}
                    }
                };
            }
        }
        'L_PRINT: {
            sb_fmt_4(
                out,
                (c"%ld;".as_ptr().cast_mut()).cast_const(),
                Box::new([(*(*sp.prefix_dec())).into()]),
            );
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                steps.prefix_inc();
                'switch: {
                    match {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut jt_12))
                            [(*pc.postfix_inc()) as usize] as u64
                    } {
                        __v if __v == 1_u64 => {
                            goto!('L_PUSH);
                        }
                        __v if __v == 2_u64 => {
                            goto!('L_ADD);
                        }
                        __v if __v == 3_u64 => {
                            goto!('L_MUL);
                        }
                        __v if __v == 4_u64 => {
                            goto!('L_SUB);
                        }
                        __v if __v == 5_u64 => {
                            goto!('L_JNZ);
                        }
                        __v if __v == 6_u64 => {
                            goto!('L_DUP);
                        }
                        __v if __v == 7_u64 => {
                            goto!('L_SWAP);
                        }
                        __v if __v == 8_u64 => {
                            goto!('L_OVER);
                        }
                        __v if __v == 9_u64 => {
                            goto!('L_PRINT);
                        }
                        __v if __v == 10_u64 => {
                            goto!('L_HALT);
                        }
                        __v if __v == 11_u64 => {
                            goto!('L_ROT);
                        }
                        _ => {}
                    }
                };
            }
        }
        'L_HALT: {
            return steps as i32;
        }
    });
    0_i32
}
static mut jt_12: std::cell::LazyCell<[*const ::libc::c_void; 11]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (1_u64 as *mut ::libc::c_void).cast_const(),
            (2_u64 as *mut ::libc::c_void).cast_const(),
            (3_u64 as *mut ::libc::c_void).cast_const(),
            (4_u64 as *mut ::libc::c_void).cast_const(),
            (5_u64 as *mut ::libc::c_void).cast_const(),
            (6_u64 as *mut ::libc::c_void).cast_const(),
            (7_u64 as *mut ::libc::c_void).cast_const(),
            (8_u64 as *mut ::libc::c_void).cast_const(),
            (9_u64 as *mut ::libc::c_void).cast_const(),
            (10_u64 as *mut ::libc::c_void).cast_const(),
            (11_u64 as *mut ::libc::c_void).cast_const(),
        ]
    });
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_14 {
    pub a: u8,
    pub b: u8,
    pub c: u8,
    pub d: u8,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_13 {
    pub word: u32,
    pub anon_14: anon_14,
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Hdr_struct {
    __bits0: [u8; 1],
    pub tos: u8,
    pub len: u16,
    pub src: anon_13,
}
pub unsafe fn csum_15(mut p: *const ::libc::c_void, mut n: usize) -> u16 {
    let mut b: *const u8 = p as *const u8;
    let mut s: u32 = 0_u32;
    'loop_: while (n) > (1_usize) {
        'for_body: {
            s = (s).wrapping_add(
                (((*b.offset((0) as isize)) as u32) << (8)) | ((*b.offset((1) as isize)) as u32),
            );
        }
        {
            n = (n).wrapping_sub(2_usize);
            b = (b).wrapping_add((2 as i32) as usize)
        };
    }
    if n != 0 {
        s = (s).wrapping_add((((*b) as i32) << (8)) as u32);
    }
    'loop_: while ((s) >> (16)) != 0 {
        s = ((s) & (65535_u32)).wrapping_add((s) >> (16));
    }
    return !s as u16;
}
pub unsafe fn cmpstr_16(mut a: *const ::libc::c_void, mut b: *const ::libc::c_void) -> i32 {
    return libc::strcmp(
        (*(a as *const *mut libc::c_char)).cast_const(),
        (*(b as *const *mut libc::c_char)).cast_const(),
    );
}
pub unsafe fn split_17(
    mut s: *mut libc::c_char,
    mut d: *const libc::c_char,
    mut out: *mut *mut libc::c_char,
    mut max: usize,
) -> usize {
    let mut n: usize = 0_usize;
    {
        let mut sv: *mut libc::c_char = std::ptr::null_mut();
        let mut t: *mut libc::c_char = libc::strtok_r(s, d, &mut sv as *mut *mut libc::c_char);
        'loop_: while (!(t).is_null()) && ((n) < (max)) {
            'for_body: {
                (*out.offset((n.postfix_inc()) as isize)) = t;
            }
            t = libc::strtok_r(std::ptr::null_mut(), d, &mut sv as *mut *mut libc::c_char);
        }
    }
    return n;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: Arena_struct = <Arena_struct>::default();
    let mut root: *mut Bt = std::ptr::null_mut();
    let mut x: u32 = 0_u32;
    let mut last: i32 = 0_i32;
    let mut jb: [__jmp_buf_tag; 1] = [<__jmp_buf_tag>::default(); 1];
    let mut got: i32 = 0_i32;
    let mut r: i32 = 0_i32;
    let mut sb: Sb_struct = <Sb_struct>::default();
    let mut fact: [i32; 17] = [0_i32; 17];
    let mut steps: i32 = 0_i32;
    let mut h: Hdr_struct = <Hdr_struct>::default();
    let mut text: [libc::c_char; 44] = [0 as libc::c_char; 44];
    let mut w: [*mut libc::c_char; 16] = [std::ptr::null_mut(); 16];
    let mut n: usize = 0_usize;
    let mut end: *mut libc::c_char = std::ptr::null_mut();
    let mut v: i64 = 0_i64;
    let mut dup: *mut libc::c_char = std::ptr::null_mut();
    let mut f: *mut ::libc::FILE = std::ptr::null_mut();
    let mut i5: i32 = 0_i32;
    let mut s5: [libc::c_char; 8] = [0 as libc::c_char; 8];
    let mut d5: f64 = 0_f64;
    let __jumps = ::libcc2rs::JumpFrame::new();
    loop {
        match __jumps.run::<i32>(|| unsafe {
            goto_block!({
                '__entry: {
                    if __jumps.enters(0) {
                        goto!('__setjmp_1);
                    }
                    a = Arena_struct {
                        head: std::ptr::null_mut(),
                        total: 0_usize,
                        oom: std::ptr::null_mut(),
                    };
                    root = arena_alloc_2(&mut a as *mut Arena_struct, ::std::mem::size_of::<Bt>())
                        as *mut Bt;
                    (*root).leaf = true;
                    x = 1_u32;
                    {
                        let mut i: i32 = 0;
                        'loop_: while (i) < (2000) {
                            'for_body: {
                                bt_insert_7(
                                    &mut a as *mut Arena_struct,
                                    &mut root as *mut *mut Bt,
                                    (({
                                        x = ((x).wrapping_mul(48271_u32 as u32))
                                            .wrapping_rem(2147483647_u32 as u32);
                                        x
                                    })
                                    .wrapping_rem(10000_u32))
                                        as i32,
                                );
                            }
                            i.postfix_inc();
                        }
                    }
                    last = -1_i32;
                    libc::printf(
                        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                        bt_walk_8(
                            (root).cast_const(),
                            Some(check_sorted_9 as unsafe fn(i32, *mut ::libc::c_void) -> i32),
                            (&mut last as *mut i32) as *mut ::libc::c_void,
                        ),
                        ((last) > (9000)) as i32,
                    );
                    a.oom = &mut jb as *mut [__jmp_buf_tag; 1];
                    got = 0;
                }
                '__setjmp_1: {
                    r = __jumps.set_unsafe(0, __cpp2rust_save_mask_0(jb.as_mut_ptr(), 0));
                    if !(r != 0) {
                        'loop_: while true {
                            arena_alloc_2(&mut a as *mut Arena_struct, 1000_usize);
                            {
                                let __p = &mut got;
                                let __a = 1 as i32;
                                ::libcc2rs::volatile_update_unsafe(__p, |__v: i32| {
                                    __v.wrapping_add(__a)
                                });
                            };
                        }
                    }
                    libc::printf(
                        (c"oom %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                        r,
                        ((::libcc2rs::volatile_load_unsafe(&mut got)) > (500)) as i32,
                    );
                    arena_free_3(&mut a as *mut Arena_struct);
                    sb = Sb_struct {
                        p: std::ptr::null_mut(),
                        n: 0_usize,
                        cap: 0_usize,
                    };
                    fact = [
                        Op_OP_PUSH as i32,
                        1,
                        Op_OP_PUSH as i32,
                        10,
                        Op_OP_DUP as i32,
                        Op_OP_ROT as i32,
                        Op_OP_MUL as i32,
                        Op_OP_SWAP as i32,
                        Op_OP_PUSH as i32,
                        1,
                        Op_OP_SUB as i32,
                        Op_OP_DUP as i32,
                        Op_OP_JNZ as i32,
                        4,
                        Op_OP_SWAP as i32,
                        Op_OP_PRINT as i32,
                        Op_OP_HALT as i32,
                    ];
                    steps = vm_11((fact.as_mut_ptr()).cast_const(), &mut sb as *mut Sb_struct);
                    sb_fmt_4(
                        &mut sb as *mut Sb_struct,
                        (c" %s/%s %05.1f|%-6s|%+d".as_ptr().cast_mut()).cast_const(),
                        Box::new([
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut names_10))
                                [(Op_OP_ROT as i32) as usize])
                                .into(),
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut names_10))
                                [(Op_OP_HALT as i32) as usize])
                                .into(),
                            (3.14159_f64).into(),
                            (c"ab".as_ptr().cast_mut()).into(),
                            (7).into(),
                        ]),
                    );
                    libc::printf(
                        (c"%d %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                        steps,
                        sb.p,
                    );
                    c_free(sb.p as *mut ::libc::c_void);
                    h = Hdr_struct {
                        __bits0: [0u8; 1]
                            .with_bits::<u8>(0, 4, 4_u8)
                            .with_bits::<u8>(4, 4, 5_u8),
                        tos: 0_u8,
                        len: 4660_u16,
                        src: anon_13 { word: 16777343_u32 },
                    };
                    libc::printf(
                        (c"%zu %d.%d.%d.%d %04x\n".as_ptr().cast_mut()).cast_const()
                            as *const libc::c_char,
                        ::std::mem::size_of::<Hdr_struct>(),
                        h.src.anon_14.a as i32,
                        h.src.anon_14.b as i32,
                        h.src.anon_14.c as i32,
                        h.src.anon_14.d as i32,
                        ({
                            let _p: *const ::libc::c_void =
                                (&mut h as *mut Hdr_struct) as *const ::libc::c_void;
                            let _n: usize = ::std::mem::size_of::<Hdr_struct>();
                            csum_15(_p, _n)
                        }) as i32,
                    );
                    text = std::mem::transmute(*b"the quick,brown fox;jumps over,the lazy dog\0");
                    n = split_17(
                        text.as_mut_ptr(),
                        (c" ,;".as_ptr().cast_mut()).cast_const(),
                        w.as_mut_ptr(),
                        16_usize,
                    );
                    libc::qsort(
                        w.as_mut_ptr() as *mut ::libc::c_void,
                        n,
                        ::std::mem::size_of::<*mut libc::c_char>(),
                        Some(std::mem::transmute::<
                            *const (),
                            unsafe extern "C" fn(
                                *const ::libc::c_void,
                                *const ::libc::c_void,
                            ) -> i32,
                        >(
                            (Some(
                                cmpstr_16
                                    as unsafe fn(
                                        *const ::libc::c_void,
                                        *const ::libc::c_void,
                                    ) -> i32,
                            ))
                            .expect("ub: null fn pointer call")
                                as *const (),
                        )),
                    );
                    {
                        let mut i: usize = 0_usize;
                        'loop_: while (i) < (n) {
                            'for_body: {
                                if (!(i != 0))
                                    || (libc::strcmp(
                                        (w[i]).cast_const(),
                                        (w[(i).wrapping_sub(1_usize)]).cast_const(),
                                    ) != 0)
                                {
                                    libc::printf(
                                        (c"%s%c".as_ptr().cast_mut()).cast_const()
                                            as *const libc::c_char,
                                        w[i],
                                        if ((i).wrapping_add(1_usize)) < (n) {
                                            ' ' as i32
                                        } else {
                                            '\n' as i32
                                        },
                                    );
                                }
                            }
                            i.postfix_inc();
                        }
                    };
                    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
                    v = libc::strtol(
                        (c"99999999999999999999".as_ptr().cast_mut()).cast_const(),
                        &mut end as *mut *mut libc::c_char,
                        10,
                    );
                    libc::printf(
                        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                        ((v) == (9223372036854775807_i64)) as i32,
                        ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ERANGE)) as i32,
                        (((*end) as i32) == (0)) as i32,
                    );
                    dup = libc::strndup((c"hello world".as_ptr().cast_mut()).cast_const(), 5_usize);
                    {
                        let mut p: *mut libc::c_char = dup;
                        'loop_: while (*p) != 0 {
                            'for_body: {
                                (*p) = ({
                                    let mut __tmp_12 = { (*p) as i32 };
                                    if (0..=255).contains(&(__tmp_12)) {
                                        ((__tmp_12) as u8).to_ascii_uppercase() as i32
                                    } else {
                                        __tmp_12
                                    }
                                }) as libc::c_char;
                            }
                            p.prefix_inc();
                        }
                    }
                    libc::puts((dup).cast_const());
                    c_free(dup as *mut ::libc::c_void);
                    f = libc::tmpfile();
                    libc::fprintf(
                        f as *mut ::libc::FILE,
                        (c"%d %s %lf\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                        5,
                        c"five".as_ptr().cast_mut(),
                        5.5_f64,
                    );
                    libc::rewind(f);
                    libc::printf(
                        (c"%d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                        libc::fscanf(
                            f as *mut ::libc::FILE,
                            (c"%d %7s %lf".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                            &mut i5 as *mut i32,
                            s5.as_mut_ptr(),
                            &mut d5 as *mut f64,
                        ),
                    );
                    libc::printf(
                        (c" %d %s %.2f\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                        i5,
                        s5.as_mut_ptr(),
                        d5,
                    );
                    libc::fclose(f);
                    return ::libcc2rs::Flow::Return(0);
                }
            });
            ::libcc2rs::Flow::Next
        }) {
            None => {}
            Some(::libcc2rs::Flow::Next) => break,
            Some(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            _ => unreachable!(),
        }
    }
    0_i32
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const names_10);
}
