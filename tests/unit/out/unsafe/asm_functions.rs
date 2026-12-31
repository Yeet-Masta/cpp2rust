#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn bswap_0(mut x: u32) -> u32 {
    {
        let __place0 = &raw mut *(&mut x);
        let __out0_value = (x) as u32;
        let __out0: u32;
        ::core::arch::asm!("bswap {__out0:e}", __out0 = inlateout(reg) __out0_value => __out0, options(att_syntax));
        *__place0 = __out0 as u32;
    };
    return x;
}
pub unsafe fn bswap_1(mut x: u64) -> u64 {
    {
        let __place0 = &raw mut *(&mut x);
        let __out0_value = (x) as u64;
        let __out0: u64;
        ::core::arch::asm!("bswap {__out0:r}", __out0 = inlateout(reg) __out0_value => __out0, options(att_syntax));
        *__place0 = __out0 as u64;
    };
    return x;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Spin {
    pub v: i32,
}
impl Spin {
    pub unsafe fn lock(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Spin);
        let mut one: i32 = 1;
        let mut __do_while = true;
        'loop_: while __do_while || (one != 0) {
            __do_while = false;
            one = 1;
            {
                let __place0 = &raw mut *(&mut one);
                let __out1 = &raw const *(&mut (*this).v);
                let __out0_value = (one) as u32;
                let __out0: u32;
                ::core::arch::asm!("xchgl {__out0:e}, ({__out1:r})", __out1 = in(reg) __out1, __out0 = inlateout(reg) __out0_value => __out0, options(att_syntax));
                *__place0 = __out0 as i32;
            };
        }
    }
    pub unsafe fn unlock(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Spin);
        {
            let __out0 = &raw const *(&mut (*this).v);
            ::core::arch::asm!("movl $0, ({__out0:r})", __out0 = in(reg) __out0, options(att_syntax));
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Spin {
    fn default() -> Self {
        unsafe { Spin { v: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Out {
    pub eax: u32,
    pub ebx: u32,
    pub ecx: u32,
    pub edx: u32,
}
pub unsafe fn cpuid_2(mut l: u32) -> Out {
    let mut o: Out = <Out>::default();
    {
        let __place0 = &raw mut *(&mut o.eax);
        let __place1 = &raw mut *(&mut o.ebx);
        let __place2 = &raw mut *(&mut o.ecx);
        let __place3 = &raw mut *(&mut o.edx);
        let __out0_value = (l) as u32;
        let __out0: u32;
        let __out1: u32;
        let __out2_value = (0) as u32;
        let __out2: u32;
        let __out3: u32;
        ::core::arch::asm!("pushq %rbx\n\tcpuid\n\tmovl %ebx, %esi\n\tpopq %rbx", inlateout("eax") __out0_value => __out0, lateout("esi") __out1, inlateout("ecx") __out2_value => __out2, lateout("edx") __out3, options(att_syntax));
        *__place0 = __out0 as u32;
        *__place1 = __out1 as u32;
        *__place2 = __out2 as u32;
        *__place3 = __out3 as u32;
    };
    return o;
}
pub unsafe fn addc_3(mut r: *mut u64, mut a: *const u64, mut b: *const u64, mut n: i64) -> u64 {
    let mut c: u64 = 0_u64;
    {
        let mut i: i64 = 0_i64;
        'loop_: while ((i) < (n)) {
            'for_body: {
                {
                    let __place0 = &raw mut *(&mut c);
                    let __out0_value = (c) as u64;
                    let __out0: u64;
                    let __in1_value = (a) as u64;
                    let __in2_value = (b) as u64;
                    let __in3_value = (r) as u64;
                    let __in4_value = (i) as u64;
                    ::core::arch::asm!("addq $-1, {__out0:r}\n\tmovq ({__in1:r},{__in4:r},8), %r8\n\tadcq ({__in2:r},{__in4:r},8), %r8\n\tmovq %r8, ({__in3:r},{__in4:r},8)\n\tsetc {__out0:l}\n\tmovzbl {__out0:l}, {__out0:e}", __out0 = inout(reg) __out0_value => __out0, __in1 = in(reg) __in1_value, __in2 = in(reg) __in2_value, __in3 = in(reg) __in3_value, __in4 = in(reg) __in4_value, out("r8") _, options(att_syntax));
                    *__place0 = __out0 as u64;
                };
            }
            i.prefix_inc();
        }
    }
    return c;
}
pub unsafe fn withbx_4(mut a: i32, mut p: *mut i32, z: LvalueRef<bool>) -> i32 {
    let z = (z.as_ptr() as *mut bool);
    let mut r: i32 = 0_i32;
    {
        let __place0 = &raw mut *(&mut r);
        let __place1 = &raw mut *(z);
        let __in3 = &raw const *(p);
        let __out0_value = (10) as u32;
        let __out0: u32;
        let __out1: u32;
        let __in2_value = (a) as u32;
        ::core::arch::asm!("xchgq %rbx, %rcx\naddl %eax, %ebx\n\taddl (%rsi), %ebx\nsetz %dl\nmovzbl %dl, %edx\nxchgq %rbx, %rcx", in("rsi") __in3, inout("ecx") __out0_value => __out0, out("edx") __out1, in("eax") __in2_value, options(att_syntax));
        *__place0 = __out0 as i32;
        *__place1 = __out1 as u8 != 0;
    };
    return r;
}
pub unsafe fn clob_5(mut a: i32) -> i32 {
    let mut r: i32 = 0_i32;
    {
        let __place0 = &raw mut *(&mut r);
        let __out0: u32;
        let __in1_value = (a) as u32;
        ::core::arch::asm!("movq %rbx, %rax\nmovl %edx, %ebx\n\tleal 1(%rbx), %ecx\nmovq %rax, %rbx", out("ecx") __out0, in("edx") __in1_value, out("rax") _, options(att_syntax));
        *__place0 = __out0 as i32;
    };
    return r;
}
pub unsafe fn parity_6(mut c: u8) -> bool {
    let mut p: bool = false;
    {
        let __place0 = &raw mut *(&mut p);
        let __out0: u32;
        let __in1_value = (c) as u32;
        ::core::arch::asm!("testb {__in1:l}, {__in1:l}\n\tsetnp {__out0:l}", __out0 = lateout(reg) __out0, __in1 = in(reg) __in1_value, options(att_syntax));
        *__place0 = __out0 as u8 != 0;
    };
    return p;
}
::core::arch::global_asm!(
    ".globl sum3\nsum3:\n\tmovslq (%rsi), %rax\n\taddq %rdi, %rax\n\tcvttsd2si %xmm0, %rdi\n\taddq %rdi, %rax\n\tret\n.globl _Z4overi\n_Z4overi:\n\tmovslq %edi, %rax\n\tnegq %rax\n\tret",
    options(att_syntax)
);
pub unsafe fn sum3_7(a0: i64, a1: *const i32, a2: f64) -> i64 {
    unsafe extern "C" {
        #[link_name = "sum3"]
        fn __function(a0: i64, a1: *const i32, a2: f64) -> i64;
    }
    __function(a0, a1, a2)
}
pub unsafe fn over_8(a0: i32) -> i64 {
    unsafe extern "C" {
        #[link_name = "_Z4overi"]
        fn __function(a0: i32) -> i64;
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
    libc::printf(
        c"%x %lx\n".as_ptr() as *const libc::c_char,
        (bswap_0(287454020_u32)),
        (bswap_1(1234605616436508552_u64)),
    );
    let mut s: Spin = <Spin>::default();
    Spin::lock(LvalueRef::bind(&raw mut s));
    libc::printf(
        c"%d ".as_ptr() as *const libc::c_char,
        (::libcc2rs::volatile_load_unsafe(&mut s.v)),
    );
    Spin::unlock(LvalueRef::bind(&raw mut s));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (::libcc2rs::volatile_load_unsafe(&mut s.v)),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (((cpuid_2(0_u32).ebx) != (0_u32)) as i32),
    );
    let mut a: [u64; 2] = [!0_u64, 1_u64];
    let mut b: [u64; 2] = [1_u64, 2_u64];
    let mut r: [u64; 2] = [0_u64; 2];
    libc::printf(
        c"%lu ".as_ptr() as *const libc::c_char,
        (addc_3(
            r.as_mut_ptr(),
            (a.as_mut_ptr()).cast_const(),
            (b.as_mut_ptr()).cast_const(),
            2_i64,
        )),
    );
    libc::printf(
        c"%lu %lu\n".as_ptr() as *const libc::c_char,
        (r[(0) as usize]),
        (r[(1) as usize]),
    );
    let mut q: i32 = -15_i32;
    let mut z: bool = false;
    let mut w: i32 = withbx_4(5, (&mut q as *mut i32), LvalueRef::bind(&mut z));
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (w),
        (z as i32),
        (clob_5(8)),
    );
    libc::printf(
        c"%d%d\n".as_ptr() as *const libc::c_char,
        (parity_6(3_u8) as i32),
        (parity_6(1_u8) as i32),
    );
    let mut i: i32 = 5;
    libc::printf(
        c"%ld %ld\n".as_ptr() as *const libc::c_char,
        (sum3_7(1_i64, (&mut i as *mut i32).cast_const(), 3.7_f64)),
        (over_8(9)),
    );
    let mut f: f32 = 1.5_f32;
    let mut g: f32 = 2_f32;
    {
        let __place0 = &raw mut *(&mut f);
        let __out0_value = f;
        let __out0: f32;
        let __in1_value = g;
        ::core::arch::asm!("mulss {__in1}, {__out0}", __out0 = inlateout(xmm_reg) __out0_value => __out0, __in1 = in(xmm_reg) __in1_value, options(att_syntax));
        *__place0 = __out0;
    };
    libc::printf(c"%g\n".as_ptr() as *const libc::c_char, (f as f64));
    let mut e: E_9 = E_9_B;
    let mut ei: i32 = 0_i32;
    {
        let __place0 = &raw mut *(&mut ei);
        let __out0: u32;
        let __in1_value = ((e) as i32) as u32;
        ::core::arch::asm!("movl {__in1:e}, {__out0:e}", __out0 = lateout(reg) __out0, __in1 = in(reg) __in1_value, options(att_syntax));
        *__place0 = __out0 as i32;
    };
    libc::printf(c"%d {%d}\n".as_ptr() as *const libc::c_char, (ei), (0));
    return 0;
}
pub type E_9 = u32;
pub const E_9_A: E_9 = 0;
pub const E_9_B: E_9 = 7;
pub unsafe fn __cpp2rust_init_globals() {}
