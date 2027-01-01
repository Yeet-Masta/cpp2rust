extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn __get_cpuid_max_0(mut leaf: u32, mut sig: Ptr<u32>) -> u32 {
    let eax: Value<u32> = Rc::new(RefCell::new(0_u32));
    let ebx: Value<u32> = Rc::new(RefCell::new(0_u32));
    let ecx: Value<u32> = Rc::new(RefCell::new(0_u32));
    let edx: Value<u32> = Rc::new(RefCell::new(0_u32));
    {
        let __place0 = eax.as_pointer();
        let __place1 = ebx.as_pointer();
        let __place2 = ecx.as_pointer();
        let __place3 = edx.as_pointer();
        let __out0_value = (leaf) as u32;
        let __out0: u32;
        let __out1: u32;
        let __out2: u32;
        let __out3: u32;
        ::libcc2rs::safe_asm!("xchgq %rbx, %rsi\ncpuid\nxchgq %rbx, %rsi", inlateout("eax") __out0_value => __out0, out("esi") __out1, lateout("ecx") __out2, lateout("edx") __out3, options(att_syntax));
        __place0.write(__out0 as u32);
        __place1.write(__out1 as u32);
        __place2.write(__out2 as u32);
        __place3.write(__out3 as u32);
    };
    if !(sig).is_null() {
        sig.write({ (*ebx.borrow()) });
    }
    return (*eax.borrow());
}
pub fn __get_cpuid_1(
    mut leaf: u32,
    mut eax: Ptr<u32>,
    mut ebx: Ptr<u32>,
    mut ecx: Ptr<u32>,
    mut edx: Ptr<u32>,
) -> i32 {
    let mut max: u32 = ({ __get_cpuid_max_0((leaf & 2147483648_u32), Ptr::<u32>::null()) });
    if ((max == 0_u32) || (max < leaf)) {
        return 0;
    }
    {
        let __place0 = (eax).clone();
        let __place1 = (ebx).clone();
        let __place2 = (ecx).clone();
        let __place3 = (edx).clone();
        let __out0_value = (leaf) as u32;
        let __out0: u32;
        let __out1: u32;
        let __out2: u32;
        let __out3: u32;
        ::libcc2rs::safe_asm!("xchgq %rbx, %rsi\ncpuid\nxchgq %rbx, %rsi", inlateout("eax") __out0_value => __out0, out("esi") __out1, lateout("ecx") __out2, lateout("edx") __out3, options(att_syntax));
        __place0.write(__out0 as u32);
        __place1.write(__out1 as u32);
        __place2.write(__out2 as u32);
        __place3.write(__out3 as u32);
    };
    return 1;
}
pub fn __get_cpuid_count_2(
    mut leaf: u32,
    mut subleaf: u32,
    mut eax: Ptr<u32>,
    mut ebx: Ptr<u32>,
    mut ecx: Ptr<u32>,
    mut edx: Ptr<u32>,
) -> i32 {
    let mut max: u32 = ({ __get_cpuid_max_0((leaf & 2147483648_u32), Ptr::<u32>::null()) });
    if ((max == 0_u32) || (max < leaf)) {
        return 0;
    }
    {
        let __place0 = (eax).clone();
        let __place1 = (ebx).clone();
        let __place2 = (ecx).clone();
        let __place3 = (edx).clone();
        let __out0_value = (leaf) as u32;
        let __out0: u32;
        let __out1: u32;
        let __out2_value = (subleaf) as u32;
        let __out2: u32;
        let __out3: u32;
        ::libcc2rs::safe_asm!("xchgq %rbx, %rsi\ncpuid\nxchgq %rbx, %rsi", inlateout("eax") __out0_value => __out0, out("esi") __out1, inlateout("ecx") __out2_value => __out2, lateout("edx") __out3, options(att_syntax));
        __place0.write(__out0 as u32);
        __place1.write(__out1 as u32);
        __place2.write(__out2 as u32);
        __place3.write(__out3 as u32);
    };
    return 1;
}
pub fn mulhi_3(mut a: u64, mut b: u64, mut lo: Ptr<u64>) -> u64 {
    let hi: Value<u64> = Rc::new(RefCell::new(0_u64));
    {
        let __place0 = (lo).clone();
        let __place1 = hi.as_pointer();
        let __out0_value = (a) as u64;
        let __out0: u64;
        let __out1: u64;
        let __in3_value = (b) as u64;
        ::libcc2rs::safe_asm!("mulq {__in3:r}", __in3 = in(reg) __in3_value, inlateout("rax") __out0_value => __out0, lateout("rdx") __out1, options(att_syntax));
        __place0.write(__out0 as u64);
        __place1.write(__out1 as u64);
    };
    return (*hi.borrow());
}
pub fn cpuid_4(mut leaf: u32, mut a: Ptr<u32>, mut b: Ptr<u32>, mut c: Ptr<u32>, mut d: Ptr<u32>) {
    {
        let __place0 = (a).clone();
        let __place1 = (b).clone();
        let __place2 = (c).clone();
        let __place3 = (d).clone();
        let __out0_value = (leaf) as u32;
        let __out0: u32;
        let __out1: u32;
        let __out2_value = (0) as u32;
        let __out2: u32;
        let __out3: u32;
        ::libcc2rs::safe_asm!("xchgq %rbx, %rsi\ncpuid\nxchgq %rbx, %rsi", inlateout("eax") __out0_value => __out0, out("esi") __out1, inlateout("ecx") __out2_value => __out2, lateout("edx") __out3, options(att_syntax));
        __place0.write(__out0 as u32);
        __place1.write(__out1 as u32);
        __place2.write(__out2 as u32);
        __place3.write(__out3 as u32);
    };
}
pub fn rol_5(x: u32, mut n: u8) -> u32 {
    let x: Value<u32> = Rc::new(RefCell::new(x));
    {
        let __place0 = x.as_pointer();
        let __out0_value = (*x.borrow()) as u32;
        let __out0: u32;
        let __in1_value = (n) as u32;
        ::libcc2rs::safe_asm!("roll %cl, {__out0:e}", __out0 = inlateout(reg) __out0_value => __out0, in("ecx") __in1_value, options(att_syntax));
        __place0.write(__out0 as u32);
    };
    return (*x.borrow());
}
pub fn cas_6(mut p: Ptr<i32>, old: i32, mut neu: i32) -> i32 {
    let old: Value<i32> = Rc::new(RefCell::new(old));
    let ok: Value<u8> = Rc::new(RefCell::new(0_u8));
    {
        let __place0 = ok.as_pointer();
        let __place1 = (p).clone();
        let mut __out1_memory = (__place1.read()) as u32 as u128;
        let __out1 = &raw mut __out1_memory;
        let __place2 = old.as_pointer();
        let __out0: u32;
        let __out2_value = (*old.borrow()) as u32;
        let __out2: u32;
        let __in3_value = (neu) as u32;
        ::libcc2rs::safe_asm!("lock; cmpxchgl {__in3:e}, ({__out1:r})\n\tsete {__out0:l}", __out1 = in(reg) __out1, __out0 = lateout(reg) __out0, __in3 = in(reg) __in3_value, inlateout("eax") __out2_value => __out2, options(att_syntax));
        __place0.write(__out0 as u8);
        __place1.write((__out1_memory as u32) as i32);
        __place2.write(__out2 as i32);
    };
    return ((*ok.borrow()) as i32);
}
pub fn cmp_7(mut a: i32, mut b: i32) -> i32 {
    let lt: Value<i32> = Rc::new(RefCell::new(0_i32));
    {
        let __place0 = lt.as_pointer();
        let __out0: u32;
        let __in1_value = (a) as u32;
        let __in2_value = (b) as u32;
        ::libcc2rs::safe_asm!("cmpl {__in2:e}, {__in1:e}\nsetl {__out0:l}\nmovzbl {__out0:l}, {__out0:e}", __out0 = out(reg) __out0, __in1 = in(reg) __in1_value, __in2 = in(reg) __in2_value, options(att_syntax));
        __place0.write(__out0 as i32);
    };
    return (*lt.borrow());
}
pub fn root_8(mut x: f64) -> f64 {
    let r: Value<f64> = Rc::new(RefCell::new(0_f64));
    {
        let __place0 = r.as_pointer();
        let __out0: f64;
        let __in1_value = x;
        ::libcc2rs::safe_asm!("sqrtsd {__in1}, {__out0}", __out0 = lateout(xmm_reg) __out0, __in1 = in(xmm_reg) __in1_value, options(att_syntax));
        __place0.write(__out0);
    };
    return (*r.borrow());
}
pub fn loop_9(n: i32) -> i32 {
    let n: Value<i32> = Rc::new(RefCell::new(n));
    let s: Value<i32> = Rc::new(RefCell::new(0));
    {
        let __place0 = s.as_pointer();
        let __place1 = n.as_pointer();
        let __out0_value = (*s.borrow()) as u32;
        let __out0: u32;
        let __out1_value = (*n.borrow()) as u32;
        let __out1: u32;
        ::libcc2rs::safe_asm!("1:\n\taddl {__out1:e}, {__out0:e}\n\tdecl {__out1:e}\n\tjnz 1b", __out0 = inlateout(reg) __out0_value => __out0, __out1 = inlateout(reg) __out1_value => __out1, options(att_syntax));
        __place0.write(__out0 as i32);
        __place1.write(__out1 as i32);
    };
    return (*s.borrow());
}
pub fn swap16_10(x: u16) -> u16 {
    let x: Value<u16> = Rc::new(RefCell::new(x));
    {
        let __place0 = x.as_pointer();
        let __out0_value = (*x.borrow()) as u32;
        let __out0: u32;
        ::libcc2rs::safe_asm!("xchgb {__out0:h}, {__out0:l}", __out0 = inlateout(reg_abcd) __out0_value => __out0, options(att_syntax));
        __place0.write(__out0 as u16);
    };
    return (*x.borrow());
}
pub fn add128_11(mut r: Ptr<u64>, mut a: Ptr<u64>) {
    {
        let __place0 = r.offset((0) as isize);
        let __place1 = r.offset((1) as isize);
        let mut __in3_memory = (elem!(a, 1).read()) as u64 as u128;
        let __in3 = &raw mut __in3_memory;
        let __out0_value = (elem!(r, 0).read()) as u64;
        let __out0: u64;
        let __out1_value = (elem!(r, 1).read()) as u64;
        let __out1: u64;
        let __in2_value = (elem!(a, 0).read()) as u64;
        ::libcc2rs::safe_asm!("addq {__in2:r}, {__out0:r}\n\tadcq ({__in3:r}), {__out1:r}", __in3 = in(reg) __in3, __out0 = inlateout(reg) __out0_value => __out0, __out1 = inlateout(reg) __out1_value => __out1, __in2 = in(reg) __in2_value, options(att_syntax));
        __place0.write(__out0 as u64);
        __place1.write(__out1 as u64);
    };
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct C {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(4)]
    pub v: Box<[u32]>,
    #[offset(16)]
    pub d: f64,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let lo: Value<u64> = Rc::new(RefCell::new(0_u64));
    let mut hi: u64 = ({ mulhi_3(18446744073709551615_u64, 16_u64, (lo.as_pointer())) });
    printf!(b"%lx %lx\n", hi, (*lo.borrow()));
    let r: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_u32; 4])));
    ({
        cpuid_4(
            0_u32,
            r.decay(),
            r.decay().offset((1) as isize),
            r.decay().offset((2) as isize),
            r.decay().offset((3) as isize),
        )
    });
    let v: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 13])));
    {
        let mut __tmp_0 = { (v.decay()).to_any() };
        (__tmp_0).memcpy(&((r.decay().offset(1)).to_any()), (4_usize));
        ((__tmp_0).clone())
    };
    {
        let mut __tmp_1 = { (v.decay().offset((4) as isize)).to_any() };
        (__tmp_1).memcpy(&((r.decay().offset(3)).to_any()), (4_usize));
        ((__tmp_1).clone())
    };
    {
        let mut __tmp_2 = { (v.decay().offset((8) as isize)).to_any() };
        (__tmp_2).memcpy(&((r.decay().offset(2)).to_any()), (4_usize));
        ((__tmp_2).clone())
    };
    {
        let mut __bytes = (v.decay()).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    printf!(b"%x\n", ({ rol_5(2147483649_u32, 4_u8,) }));
    let x: Value<i32> = Rc::new(RefCell::new(5));
    printf!(b"%d ", ({ cas_6((x.as_pointer()), 5, 9,) }));
    printf!(b"%d ", (*x.borrow()));
    printf!(b"%d\n", ({ cas_6((x.as_pointer()), 5, 1,) }));
    printf!(b"%d %d\n", ({ cmp_7(1, 2,) }), ({ cmp_7(2, 1,) }));
    printf!(
        b"%g %d %x\n",
        ({ root_8(2.25_f64,) }),
        ({ loop_9(10,) }),
        (({ swap16_10(4660_u16,) }) as i32)
    );
    let y: Value<i32> = Rc::new(RefCell::new(1));
    {
        let __place0 = y.as_pointer();
        let mut __out0_memory = (__place0.read()) as u32 as u128;
        let __out0 = &raw mut __out0_memory;
        ::libcc2rs::safe_asm!("addl $40, ({__out0:r})\n\tsubl $2, ({__out0:r})", __out0 = in(reg) __out0, options(att_syntax));
        __place0.write((__out0_memory as u32) as i32);
    };
    printf!(b"%d\n", (*y.borrow()));
    {
        ::libcc2rs::safe_asm!("nop", options(att_syntax));
    };
    {
        ::libcc2rs::safe_asm!("pause", options(att_syntax));
    };
    {
        ::libcc2rs::safe_asm!("rep; nop", options(att_syntax));
    };
    {
        ::libcc2rs::safe_asm!("mfence", options(att_syntax));
    };
    let lo32: Value<u32> = Rc::new(RefCell::new(0_u32));
    let hi32: Value<u32> = Rc::new(RefCell::new(0_u32));
    {
        let __place0 = lo32.as_pointer();
        let __place1 = hi32.as_pointer();
        let __out0: u32;
        let __out1: u32;
        ::libcc2rs::safe_asm!("rdtsc", lateout("eax") __out0, lateout("edx") __out1, options(att_syntax));
        __place0.write(__out0 as u32);
        __place1.write(__out1 as u32);
    };
    printf!(
        b"%d\n",
        ((((((*hi32.borrow()) as u64) << 32) | ((*lo32.borrow()) as u64)) != 0_u64) as i32)
    );
    let a: Value<Box<[u64]>> = Rc::new(RefCell::new(Box::<[_]>::from([!0_u64, 1_u64])));
    let b: Value<Box<[u64]>> = Rc::new(RefCell::new(Box::<[_]>::from([2_u64, 3_u64])));
    ({ add128_11(a.decay(), b.decay()) });
    printf!(
        b"%lu %lu\n",
        (*a.borrow())[(0) as usize],
        (*a.borrow())[(1) as usize]
    );
    let c: Value<C> = Rc::new(RefCell::new(C {
        v: Box::<[_]>::from([1_u32, 2_u32, 3_u32, 4_u32]),
        d: 4_f64,
    }));
    {
        let __place0 = array_field_ptr!(c.as_pointer(), v).offset((2) as isize);
        let __out0_value = (array_elem!(c.as_pointer(), v, 1).read()) as u32;
        let __out0: u32;
        ::libcc2rs::safe_asm!("bswap {__out0:e}", __out0 = inlateout(reg) __out0_value => __out0, options(att_syntax));
        __place0.write(__out0 as u32);
    };
    {
        let __place0 = field_ptr!(c.as_pointer(), d);
        let mut __in1_memory = (({ (*c.borrow()).d }).to_bits()) as u64 as u128;
        let __in1 = &raw mut __in1_memory;
        let __out0: f64;
        ::libcc2rs::safe_asm!("sqrtsd ({__in1:r}), {__out0}", __in1 = in(reg) __in1, __out0 = lateout(xmm_reg) __out0, options(att_syntax));
        __place0.write(__out0);
    };
    printf!(b"%x %g\n", (array_elem!(c.as_pointer(), v, 2).read()), {
        (*c.borrow()).d
    });
    let ebx: Value<u32> = Rc::new(RefCell::new(0_u32));
    {
        let __place0 = ebx.as_pointer();
        let __out0: u32;
        let __in1_value = (0) as u32;
        let __in2_value = (0) as u32;
        ::libcc2rs::safe_asm!("pushq %rbx\n\tcpuid\n\tmovl %ebx, %esi\n\tpopq %rbx", lateout("esi") __out0, in("eax") __in1_value, in("ecx") __in2_value, out("rdx") _, options(att_syntax));
        __place0.write(__out0 as u32);
    };
    printf!(
        b"%d\n",
        (((*ebx.borrow()) == (*r.borrow())[(1) as usize]) as i32)
    );
    let a2: Value<u32> = Rc::new(RefCell::new(0_u32));
    let b2: Value<u32> = Rc::new(RefCell::new(0_u32));
    let c2: Value<u32> = Rc::new(RefCell::new(0_u32));
    let d2: Value<u32> = Rc::new(RefCell::new(0_u32));
    {
        let __place0 = a2.as_pointer();
        let __place1 = b2.as_pointer();
        let __place2 = c2.as_pointer();
        let __place3 = d2.as_pointer();
        let __out0_value = (0) as u32;
        let __out0: u32;
        let __out1: u32;
        let __out2_value = (0) as u32;
        let __out2: u32;
        let __out3: u32;
        ::libcc2rs::safe_asm!("xchgq %rbx, {__out1:r}\n\tcpuid\n\txchgq %rbx, {__out1:r}", __out1 = lateout(reg) __out1, inlateout("eax") __out0_value => __out0, inlateout("ecx") __out2_value => __out2, lateout("edx") __out3, options(att_syntax));
        __place0.write(__out0 as u32);
        __place1.write(__out1 as u32);
        __place2.write(__out2 as u32);
        __place3.write(__out3 as u32);
    };
    printf!(
        b"%d\n",
        (((*b2.borrow()) == (*r.borrow())[(1) as usize]) as i32)
    );
    {
        let __place0 = a2.as_pointer();
        let __place1 = b2.as_pointer();
        let __place2 = c2.as_pointer();
        let __place3 = d2.as_pointer();
        let __out0_value = (0) as u32;
        let __out0: u32;
        let __out1: u32;
        let __out2_value = (0) as u32;
        let __out2: u32;
        let __out3: u32;
        ::libcc2rs::safe_asm!("mov %rbx, %rsi\n\tcpuid\n\txchg %rbx, %rsi", inlateout("eax") __out0_value => __out0, lateout("esi") __out1, inlateout("ecx") __out2_value => __out2, lateout("edx") __out3, options(att_syntax));
        __place0.write(__out0 as u32);
        __place1.write(__out1 as u32);
        __place2.write(__out2 as u32);
        __place3.write(__out3 as u32);
    };
    printf!(
        b"%d\n",
        (((*b2.borrow()) == (*r.borrow())[(1) as usize]) as i32)
    );
    let l: Value<i64> = Rc::new(RefCell::new(0_i64));
    {
        let __place0 = l.as_pointer();
        let __out0: u64;
        let __in1_value = (10_i64) as u64;
        ::libcc2rs::safe_asm!("leaq 4({__in1:r},{__in1:r},2), {__out0:r}", __out0 = lateout(reg) __out0, __in1 = in(reg) __in1_value, options(att_syntax));
        __place0.write(__out0 as i64);
    };
    printf!(b"%ld\n", (*l.borrow()));
    let cw: Value<u16> = Rc::new(RefCell::new(0_u16));
    {
        let __place0 = cw.as_pointer();
        let mut __out0_memory = (__place0.read()) as u16 as u128;
        let __out0 = &raw mut __out0_memory;
        ::libcc2rs::safe_asm!("fnstcw ({__out0:r})", __out0 = in(reg) __out0, options(att_syntax));
        __place0.write((__out0_memory as u16) as u16);
    };
    printf!(b"%x\n", ((*cw.borrow()) as i32));
    let e0: Value<u32> = Rc::new(RefCell::new(0_u32));
    let e1: Value<u32> = Rc::new(RefCell::new(0_u32));
    let e2: Value<u32> = Rc::new(RefCell::new(0_u32));
    let e3: Value<u32> = Rc::new(RefCell::new(0_u32));
    if (({
        __get_cpuid_1(
            1_u32,
            (e0.as_pointer()),
            (e1.as_pointer()),
            (e2.as_pointer()),
            (e3.as_pointer()),
        )
    }) != 0)
    {
        printf!(
            b"%d %d\n",
            (!(!(((*e2.borrow()) & 1048576_u32) != 0)) as i32),
            (!(!(((*e3.borrow()) & 67108864_u32) != 0)) as i32)
        );
    }
    if (({
        __get_cpuid_count_2(
            7_u32,
            0_u32,
            (e0.as_pointer()),
            (e1.as_pointer()),
            (e2.as_pointer()),
            (e3.as_pointer()),
        )
    }) != 0)
    {
        printf!(b"%d\n", (!(!(((*e1.borrow()) & 32_u32) != 0)) as i32));
    }
    printf!(
        b"%d\n",
        ((({ __get_cpuid_max_0(0_u32, Ptr::<u32>::null(),) }) == (*r.borrow())[(0) as usize])
            as i32)
    );
    0
}
pub fn __cpp2rust_init_globals() {}
