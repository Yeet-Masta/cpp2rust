#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn __get_cpuid_max_0(mut leaf: u32, mut sig: *mut u32) -> u32 {
    let mut eax: u32 = 0_u32;
    let mut ebx: u32 = 0_u32;
    let mut ecx: u32 = 0_u32;
    let mut edx: u32 = 0_u32;
    {
        let __place0 = &raw mut *(&mut eax);
        let __place1 = &raw mut *(&mut ebx);
        let __place2 = &raw mut *(&mut ecx);
        let __place3 = &raw mut *(&mut edx);
        let __out0_value = (leaf) as u32;
        let __out0: u32;
        let __out1: u32;
        let __out2: u32;
        let __out3: u32;
        ::core::arch::asm!("xchgq %rbx, %rsi\ncpuid\nxchgq %rbx, %rsi", inlateout("eax") __out0_value => __out0, out("esi") __out1, lateout("ecx") __out2, lateout("edx") __out3, options(att_syntax));
        *__place0 = __out0 as u32;
        *__place1 = __out1 as u32;
        *__place2 = __out2 as u32;
        *__place3 = __out3 as u32;
    };
    if !(sig).is_null() {
        (*sig) = ebx;
    }
    return eax;
}
pub unsafe fn __get_cpuid_1(
    mut leaf: u32,
    mut eax: *mut u32,
    mut ebx: *mut u32,
    mut ecx: *mut u32,
    mut edx: *mut u32,
) -> i32 {
    let mut max: u32 = __get_cpuid_max_0(((leaf) & (2147483648_u32)), std::ptr::null_mut());
    if (((max) == (0_u32)) || ((max) < (leaf))) {
        return 0;
    }
    {
        let __place0 = &raw mut *(eax);
        let __place1 = &raw mut *(ebx);
        let __place2 = &raw mut *(ecx);
        let __place3 = &raw mut *(edx);
        let __out0_value = (leaf) as u32;
        let __out0: u32;
        let __out1: u32;
        let __out2: u32;
        let __out3: u32;
        ::core::arch::asm!("xchgq %rbx, %rsi\ncpuid\nxchgq %rbx, %rsi", inlateout("eax") __out0_value => __out0, out("esi") __out1, lateout("ecx") __out2, lateout("edx") __out3, options(att_syntax));
        *__place0 = __out0 as u32;
        *__place1 = __out1 as u32;
        *__place2 = __out2 as u32;
        *__place3 = __out3 as u32;
    };
    return 1;
}
pub unsafe fn __get_cpuid_count_2(
    mut leaf: u32,
    mut subleaf: u32,
    mut eax: *mut u32,
    mut ebx: *mut u32,
    mut ecx: *mut u32,
    mut edx: *mut u32,
) -> i32 {
    let mut max: u32 = __get_cpuid_max_0(((leaf) & (2147483648_u32)), std::ptr::null_mut());
    if (((max) == (0_u32)) || ((max) < (leaf))) {
        return 0;
    }
    {
        let __place0 = &raw mut *(eax);
        let __place1 = &raw mut *(ebx);
        let __place2 = &raw mut *(ecx);
        let __place3 = &raw mut *(edx);
        let __out0_value = (leaf) as u32;
        let __out0: u32;
        let __out1: u32;
        let __out2_value = (subleaf) as u32;
        let __out2: u32;
        let __out3: u32;
        ::core::arch::asm!("xchgq %rbx, %rsi\ncpuid\nxchgq %rbx, %rsi", inlateout("eax") __out0_value => __out0, out("esi") __out1, inlateout("ecx") __out2_value => __out2, lateout("edx") __out3, options(att_syntax));
        *__place0 = __out0 as u32;
        *__place1 = __out1 as u32;
        *__place2 = __out2 as u32;
        *__place3 = __out3 as u32;
    };
    return 1;
}
pub unsafe fn mulhi_3(mut a: u64, mut b: u64, mut lo: *mut u64) -> u64 {
    let mut hi: u64 = 0_u64;
    {
        let __place0 = &raw mut *(lo);
        let __place1 = &raw mut *(&mut hi);
        let __out0_value = (a) as u64;
        let __out0: u64;
        let __out1: u64;
        let __in3_value = (b) as u64;
        ::core::arch::asm!("mulq {__in3:r}", __in3 = in(reg) __in3_value, inlateout("rax") __out0_value => __out0, lateout("rdx") __out1, options(att_syntax));
        *__place0 = __out0 as u64;
        *__place1 = __out1 as u64;
    };
    return hi;
}
pub unsafe fn cpuid_4(
    mut leaf: u32,
    mut a: *mut u32,
    mut b: *mut u32,
    mut c: *mut u32,
    mut d: *mut u32,
) {
    {
        let __place0 = &raw mut *(a);
        let __place1 = &raw mut *(b);
        let __place2 = &raw mut *(c);
        let __place3 = &raw mut *(d);
        let __out0_value = (leaf) as u32;
        let __out0: u32;
        let __out1: u32;
        let __out2_value = (0) as u32;
        let __out2: u32;
        let __out3: u32;
        ::core::arch::asm!("xchgq %rbx, %rsi\ncpuid\nxchgq %rbx, %rsi", inlateout("eax") __out0_value => __out0, out("esi") __out1, inlateout("ecx") __out2_value => __out2, lateout("edx") __out3, options(att_syntax));
        *__place0 = __out0 as u32;
        *__place1 = __out1 as u32;
        *__place2 = __out2 as u32;
        *__place3 = __out3 as u32;
    };
}
pub unsafe fn rol_5(mut x: u32, mut n: u8) -> u32 {
    {
        let __place0 = &raw mut *(&mut x);
        let __out0_value = (x) as u32;
        let __out0: u32;
        let __in1_value = (n) as u32;
        ::core::arch::asm!("roll %cl, {__out0:e}", __out0 = inlateout(reg) __out0_value => __out0, in("ecx") __in1_value, options(att_syntax));
        *__place0 = __out0 as u32;
    };
    return x;
}
pub unsafe fn cas_6(mut p: *mut i32, mut old: i32, mut neu: i32) -> i32 {
    let mut ok: u8 = 0_u8;
    {
        let __place0 = &raw mut *(&mut ok);
        let __out1 = &raw const *(p);
        let __place2 = &raw mut *(&mut old);
        let __out0: u32;
        let __out2_value = (old) as u32;
        let __out2: u32;
        let __in3_value = (neu) as u32;
        ::core::arch::asm!("lock; cmpxchgl {__in3:e}, ({__out1:r})\n\tsete {__out0:l}", __out1 = in(reg) __out1, __out0 = lateout(reg) __out0, __in3 = in(reg) __in3_value, inlateout("eax") __out2_value => __out2, options(att_syntax));
        *__place0 = __out0 as u8;
        *__place2 = __out2 as i32;
    };
    return (ok as i32);
}
pub unsafe fn cmp_7(mut a: i32, mut b: i32) -> i32 {
    let mut lt: i32 = 0_i32;
    {
        let __place0 = &raw mut *(&mut lt);
        let __out0: u32;
        let __in1_value = (a) as u32;
        let __in2_value = (b) as u32;
        ::core::arch::asm!("cmpl {__in2:e}, {__in1:e}\nsetl {__out0:l}\nmovzbl {__out0:l}, {__out0:e}", __out0 = out(reg) __out0, __in1 = in(reg) __in1_value, __in2 = in(reg) __in2_value, options(att_syntax));
        *__place0 = __out0 as i32;
    };
    return lt;
}
pub unsafe fn root_8(mut x: f64) -> f64 {
    let mut r: f64 = 0_f64;
    {
        let __place0 = &raw mut *(&mut r);
        let __out0: f64;
        let __in1_value = x;
        ::core::arch::asm!("sqrtsd {__in1}, {__out0}", __out0 = lateout(xmm_reg) __out0, __in1 = in(xmm_reg) __in1_value, options(att_syntax));
        *__place0 = __out0;
    };
    return r;
}
pub unsafe fn loop_9(mut n: i32) -> i32 {
    let mut s: i32 = 0;
    {
        let __place0 = &raw mut *(&mut s);
        let __place1 = &raw mut *(&mut n);
        let __out0_value = (s) as u32;
        let __out0: u32;
        let __out1_value = (n) as u32;
        let __out1: u32;
        ::core::arch::asm!("1:\n\taddl {__out1:e}, {__out0:e}\n\tdecl {__out1:e}\n\tjnz 1b", __out0 = inlateout(reg) __out0_value => __out0, __out1 = inlateout(reg) __out1_value => __out1, options(att_syntax));
        *__place0 = __out0 as i32;
        *__place1 = __out1 as i32;
    };
    return s;
}
pub unsafe fn swap16_10(mut x: u16) -> u16 {
    {
        let __place0 = &raw mut *(&mut x);
        let __out0_value = (x) as u32;
        let __out0: u32;
        ::core::arch::asm!("xchgb {__out0:h}, {__out0:l}", __out0 = inlateout(reg_abcd) __out0_value => __out0, options(att_syntax));
        *__place0 = __out0 as u16;
    };
    return x;
}
pub unsafe fn add128_11(mut r: *mut u64, mut a: *const u64) {
    {
        let __place0 = &raw mut *(r.offset((0) as isize));
        let __place1 = &raw mut *(r.offset((1) as isize));
        let __in3 = &raw const *(a.offset((1) as isize));
        let __out0_value = (*r.offset((0) as isize)) as u64;
        let __out0: u64;
        let __out1_value = (*r.offset((1) as isize)) as u64;
        let __out1: u64;
        let __in2_value = (*a.offset((0) as isize)) as u64;
        ::core::arch::asm!("addq {__in2:r}, {__out0:r}\n\tadcq ({__in3:r}), {__out1:r}", __in3 = in(reg) __in3, __out0 = inlateout(reg) __out0_value => __out0, __out1 = inlateout(reg) __out1_value => __out1, __in2 = in(reg) __in2_value, options(att_syntax));
        *__place0 = __out0 as u64;
        *__place1 = __out1 as u64;
    };
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct C {
    pub v: [u32; 4],
    pub d: f64,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut lo: u64 = 0_u64;
    let mut hi: u64 = mulhi_3(18446744073709551615_u64, 16_u64, (&mut lo as *mut u64));
    libc::printf(
        (c"%lx %lx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (hi),
        (lo),
    );
    let mut r: [u32; 4] = [0_u32; 4];
    ({
        let _a: *mut u32 = r.as_mut_ptr();
        let _b: *mut u32 = r.as_mut_ptr().offset((1) as isize);
        let _c: *mut u32 = r.as_mut_ptr().offset((2) as isize);
        let _d: *mut u32 = r.as_mut_ptr().offset((3) as isize);
        cpuid_4(0_u32, _a, _b, _c, _d)
    });
    let mut v: [libc::c_char; 13] = [(0 as libc::c_char); 13];
    {
        let mut __tmp_0 = { (v.as_mut_ptr() as *mut ::libc::c_void) };
        let mut __tmp_1 = { ((&mut r[(1) as usize] as *mut u32) as *const ::libc::c_void) };
        if (4_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_1), (__tmp_0), (4_usize))
        }
        (__tmp_0)
    };
    {
        let mut __tmp_2 = { (v.as_mut_ptr().offset((4) as isize) as *mut ::libc::c_void) };
        let mut __tmp_3 = { ((&mut r[(3) as usize] as *mut u32) as *const ::libc::c_void) };
        if (4_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_3), (__tmp_2), (4_usize))
        }
        (__tmp_2)
    };
    {
        let mut __tmp_4 = { (v.as_mut_ptr().offset((8) as isize) as *mut ::libc::c_void) };
        let mut __tmp_5 = { ((&mut r[(2) as usize] as *mut u32) as *const ::libc::c_void) };
        if (4_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_5), (__tmp_4), (4_usize))
        }
        (__tmp_4)
    };
    libc::puts(((v.as_mut_ptr()).cast_const()));
    libc::printf(
        (c"%x\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (rol_5(2147483649_u32, 4_u8)),
    );
    let mut x: i32 = 5;
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (cas_6((&mut x as *mut i32), 5, 9)),
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (x),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (cas_6((&mut x as *mut i32), 5, 1)),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (cmp_7(1, 2)),
        (cmp_7(2, 1)),
    );
    libc::printf(
        (c"%g %d %x\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (root_8(2.25_f64)),
        (loop_9(10)),
        (swap16_10(4660_u16) as i32),
    );
    let mut y: i32 = 1;
    {
        let __out0 = &raw const *(&mut y);
        ::core::arch::asm!("addl $40, ({__out0:r})\n\tsubl $2, ({__out0:r})", __out0 = in(reg) __out0, options(att_syntax));
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (y),
    );
    {
        ::core::arch::asm!("nop", options(att_syntax));
    };
    {
        ::core::arch::asm!("pause", options(att_syntax));
    };
    {
        ::core::arch::asm!("rep; nop", options(att_syntax));
    };
    {
        ::core::arch::asm!("mfence", options(att_syntax));
    };
    let mut lo32: u32 = 0_u32;
    let mut hi32: u32 = 0_u32;
    {
        let __place0 = &raw mut *(&mut lo32);
        let __place1 = &raw mut *(&mut hi32);
        let __out0: u32;
        let __out1: u32;
        ::core::arch::asm!("rdtsc", lateout("eax") __out0, lateout("edx") __out1, options(att_syntax));
        *__place0 = __out0 as u32;
        *__place1 = __out1 as u32;
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((((hi32 as u64) << (32)) | (lo32 as u64)) != (0_u64)) as i32),
    );
    let mut a: [u64; 2] = [!0_u64, 1_u64];
    let mut b: [u64; 2] = [2_u64, 3_u64];
    add128_11(a.as_mut_ptr(), (b.as_mut_ptr()).cast_const());
    libc::printf(
        (c"%lu %lu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (a[(0) as usize]),
        (a[(1) as usize]),
    );
    let mut c: C = C {
        v: [1_u32, 2_u32, 3_u32, 4_u32],
        d: 4_f64,
    };
    {
        let __place0 = &raw mut *(&mut c.v[(2) as usize]);
        let __out0_value = (c.v[(1) as usize]) as u32;
        let __out0: u32;
        ::core::arch::asm!("bswap {__out0:e}", __out0 = inlateout(reg) __out0_value => __out0, options(att_syntax));
        *__place0 = __out0 as u32;
    };
    {
        let __place0 = &raw mut *(&mut c.d);
        let __in1 = &raw const *(&mut c.d);
        let __out0: f64;
        ::core::arch::asm!("sqrtsd ({__in1:r}), {__out0}", __in1 = in(reg) __in1, __out0 = lateout(xmm_reg) __out0, options(att_syntax));
        *__place0 = __out0;
    };
    libc::printf(
        (c"%x %g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c.v[(2) as usize]),
        (c.d),
    );
    let mut ebx: u32 = 0_u32;
    {
        let __place0 = &raw mut *(&mut ebx);
        let __out0: u32;
        let __in1_value = (0) as u32;
        let __in2_value = (0) as u32;
        ::core::arch::asm!("pushq %rbx\n\tcpuid\n\tmovl %ebx, %esi\n\tpopq %rbx", lateout("esi") __out0, in("eax") __in1_value, in("ecx") __in2_value, out("rdx") _, options(att_syntax));
        *__place0 = __out0 as u32;
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((ebx) == (r[(1) as usize])) as i32),
    );
    let mut a2: u32 = 0_u32;
    let mut b2: u32 = 0_u32;
    let mut c2: u32 = 0_u32;
    let mut d2: u32 = 0_u32;
    {
        let __place0 = &raw mut *(&mut a2);
        let __place1 = &raw mut *(&mut b2);
        let __place2 = &raw mut *(&mut c2);
        let __place3 = &raw mut *(&mut d2);
        let __out0_value = (0) as u32;
        let __out0: u32;
        let __out1: u32;
        let __out2_value = (0) as u32;
        let __out2: u32;
        let __out3: u32;
        ::core::arch::asm!("xchgq %rbx, {__out1:r}\n\tcpuid\n\txchgq %rbx, {__out1:r}", __out1 = lateout(reg) __out1, inlateout("eax") __out0_value => __out0, inlateout("ecx") __out2_value => __out2, lateout("edx") __out3, options(att_syntax));
        *__place0 = __out0 as u32;
        *__place1 = __out1 as u32;
        *__place2 = __out2 as u32;
        *__place3 = __out3 as u32;
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((b2) == (r[(1) as usize])) as i32),
    );
    {
        let __place0 = &raw mut *(&mut a2);
        let __place1 = &raw mut *(&mut b2);
        let __place2 = &raw mut *(&mut c2);
        let __place3 = &raw mut *(&mut d2);
        let __out0_value = (0) as u32;
        let __out0: u32;
        let __out1: u32;
        let __out2_value = (0) as u32;
        let __out2: u32;
        let __out3: u32;
        ::core::arch::asm!("mov %rbx, %rsi\n\tcpuid\n\txchg %rbx, %rsi", inlateout("eax") __out0_value => __out0, lateout("esi") __out1, inlateout("ecx") __out2_value => __out2, lateout("edx") __out3, options(att_syntax));
        *__place0 = __out0 as u32;
        *__place1 = __out1 as u32;
        *__place2 = __out2 as u32;
        *__place3 = __out3 as u32;
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((b2) == (r[(1) as usize])) as i32),
    );
    let mut l: i64 = 0_i64;
    {
        let __place0 = &raw mut *(&mut l);
        let __out0: u64;
        let __in1_value = (10_i64) as u64;
        ::core::arch::asm!("leaq 4({__in1:r},{__in1:r},2), {__out0:r}", __out0 = lateout(reg) __out0, __in1 = in(reg) __in1_value, options(att_syntax));
        *__place0 = __out0 as i64;
    };
    libc::printf(
        (c"%ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (l),
    );
    let mut cw: u16 = 0_u16;
    {
        let __out0 = &raw const *(&mut cw);
        ::core::arch::asm!("fnstcw ({__out0:r})", __out0 = in(reg) __out0, options(att_syntax));
    };
    libc::printf(
        (c"%x\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (cw as i32),
    );
    let mut e0: u32 = 0_u32;
    let mut e1: u32 = 0_u32;
    let mut e2: u32 = 0_u32;
    let mut e3: u32 = 0_u32;
    if (__get_cpuid_1(
        1_u32,
        (&mut e0 as *mut u32),
        (&mut e1 as *mut u32),
        (&mut e2 as *mut u32),
        (&mut e3 as *mut u32),
    ) != 0)
    {
        libc::printf(
            (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (!(!(((e2) & (1048576_u32)) != 0)) as i32),
            (!(!(((e3) & (67108864_u32)) != 0)) as i32),
        );
    }
    if (__get_cpuid_count_2(
        7_u32,
        0_u32,
        (&mut e0 as *mut u32),
        (&mut e1 as *mut u32),
        (&mut e2 as *mut u32),
        (&mut e3 as *mut u32),
    ) != 0)
    {
        libc::printf(
            (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (!(!(((e1) & (32_u32)) != 0)) as i32),
        );
    }
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((__get_cpuid_max_0(0_u32, std::ptr::null_mut())) == (r[(0) as usize])) as i32),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
