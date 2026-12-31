#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn mulhi_0(mut a: u64, mut b: u64, mut lo: *mut u64) -> u64 {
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
pub unsafe fn cpuid_1(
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
pub unsafe fn rol_2(mut x: u32, mut n: u8) -> u32 {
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
pub unsafe fn cas_3(mut p: *mut i32, mut old: i32, mut neu: i32) -> i32 {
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
pub unsafe fn sys_write_4(mut fd: i32, mut buf: *const ::libc::c_void, mut n: usize) -> i64 {
    let mut ret: i64 = 0_i64;
    let mut rdi: i64 = (fd as i64);
    {
        let __place0 = &raw mut *(&mut ret);
        let __out0_value = (1 as i64) as u64;
        let __out0: u64;
        let __in2_value = (rdi) as u64;
        let __in3_value = (buf) as u64;
        let __in4_value = (n) as u64;
        ::core::arch::asm!("syscall", inlateout("rax") __out0_value => __out0, in("rdi") __in2_value, in("rsi") __in3_value, in("rdx") __in4_value, out("rcx") _, out("r11") _, options(att_syntax));
        *__place0 = __out0 as i64;
    };
    return ret;
}
pub unsafe fn my_strlen_5(mut s: *const libc::c_char) -> usize {
    let mut n: usize = 0_usize;
    {
        let __place0 = &raw mut *(&mut n);
        let __place1 = &raw mut *(&mut s);
        let __out0_value = (-1_i64) as u64;
        let __out0: u64;
        let __out1_value = (s) as u64;
        let __out1: u64;
        let __in2_value = (0) as u32;
        ::core::arch::asm!("repne scasb\n\tnotq %rcx\n\tdecq %rcx", inlateout("rcx") __out0_value => __out0, inlateout("rdi") __out1_value => __out1, in("eax") __in2_value, options(att_syntax));
        *__place0 = __out0 as usize;
        *__place1 = __out1 as *const libc::c_char;
    };
    return n;
}
pub unsafe fn copy_6(mut d: *mut ::libc::c_void, mut s: *const ::libc::c_void, mut n: usize) {
    {
        let __place0 = &raw mut *(&mut d);
        let __place1 = &raw mut *(&mut s);
        let __place2 = &raw mut *(&mut n);
        let __out0_value = (d) as u64;
        let __out0: u64;
        let __out1_value = (s) as u64;
        let __out1: u64;
        let __out2_value = (n) as u64;
        let __out2: u64;
        ::core::arch::asm!("rep movsb", inlateout("rdi") __out0_value => __out0, inlateout("rsi") __out1_value => __out1, inlateout("rcx") __out2_value => __out2, options(att_syntax));
        *__place0 = __out0 as *mut ::libc::c_void;
        *__place1 = __out1 as *const ::libc::c_void;
        *__place2 = __out2 as usize;
    };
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
::core::arch::global_asm!(
    ".text\n.globl twice_asm\n.type twice_asm, @function\ntwice_asm:\n\tleal (%rdi,%rdi), %eax\n\tret\n",
    options(att_syntax)
);
pub unsafe fn twice_asm_11(a0: i32) -> i32 {
    unsafe extern "C" {
        #[link_name = "twice_asm"]
        fn __function(a0: i32) -> i32;
    }
    __function(a0)
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut lo: u64 = 0_u64;
    let mut hi: u64 = mulhi_0(18446744073709551615_u64, 16_u64, (&mut lo as *mut u64));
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
        cpuid_1(0_u32, _a, _b, _c, _d)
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
    libc::printf(
        (c"%zu %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::strlen(((v.as_mut_ptr()).cast_const()))),
        (((r[(0) as usize]) > (0_u32)) as i32),
    );
    libc::printf(
        (c"%x\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (rol_2(2147483649_u32, 4_u8)),
    );
    let mut x: i32 = 5;
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (cas_3((&mut x as *mut i32), 5, 9)),
        (x),
        (cas_3((&mut x as *mut i32), 5, 1)),
    );
    libc::fflush((c_stdout()));
    libc::printf(
        (c"%ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (sys_write_4(
            1,
            (c"raw\n".as_ptr().cast_mut() as *const ::libc::c_void),
            4_usize,
        )),
    );
    libc::printf(
        (c"%zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (my_strlen_5((c"hello".as_ptr().cast_mut()).cast_const())),
    );
    let mut b: [libc::c_char; 6] = [(0 as libc::c_char); 6];
    copy_6(
        (b.as_mut_ptr() as *mut ::libc::c_void),
        (c"world".as_ptr().cast_mut() as *const ::libc::c_void),
        6_usize,
    );
    libc::puts(((b.as_mut_ptr()).cast_const()));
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
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (twice_asm_11(21)),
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
    ::libcc2rs::atomic_fence();
    let mut arr: [i32; 3] = [1, 2, 3];
    let mut out: i32 = 0_i32;
    {
        let __place0 = &raw mut *(&mut out);
        let __in1 = &raw const *(&mut arr[(0) as usize]);
        let __out0: u32;
        ::core::arch::asm!("movl 4({__in1:r}), {__out0:e}", __in1 = in(reg) __in1, __out0 = lateout(reg) __out0, options(att_syntax));
        *__place0 = __out0 as i32;
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (out),
    );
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
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
