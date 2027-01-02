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
pub struct __jmp_buf_tag {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(2)]
    pub __target: Box<[u64]>,
    #[offset(16)]
    pub __mask_was_saved: i32,
    #[offset(24)]
    pub __saved_mask: u64,
}
pub fn __cpp2rust_save_mask_0(mut env: Ptr<__jmp_buf_tag>, mut save: i32) -> Ptr<u64> {
    field!(env, __mask_was_saved).write(save);
    if save != 0 {
        let error: Value<i32> = Rc::new(RefCell::new(0));
        let __rhs = {
            let (__mask, __error) = libcc2rs::signal_mask(-1_i32, 0_u64);
            (error.as_pointer()).write(__error);
            __mask
        };
        field!(env, __saved_mask).write(__rhs);
    }
    return array_field_ptr!(env, __target);
}
pub fn longjmp_1(mut env: Ptr<__jmp_buf_tag>, mut value: i32) {
    if field!(env, __mask_was_saved).read() != 0 {
        let error: Value<i32> = Rc::new(RefCell::new(0));
        {
            let (__mask, __error) = libcc2rs::signal_mask(2, field!(env, __saved_mask).read());
            (error.as_pointer()).write(__error);
            __mask
        };
    }
    libcc2rs::long_jump(
        array_elem!(env, __target, 0).read(),
        array_elem!(env, __target, 1).read(),
        value,
    );
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct Chunk {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<Chunk>,
    #[offset(8)]
    pub used: usize,
    #[offset(16)]
    pub cap: usize,
    #[offset(32)]
    #[byte_size(0)]
    #[array_len(0)]
    pub data: Box<[u8]>,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct Arena_struct {
    #[offset(0)]
    #[byte_size(8)]
    pub head: Ptr<Chunk>,
    #[offset(8)]
    pub total: usize,
    #[offset(16)]
    #[byte_size(8)]
    pub oom: Ptr<Box<[__jmp_buf_tag]>>,
}
pub fn arena_alloc_2(mut a: Ptr<Arena_struct>, mut n: usize) -> AnyPtr {
    n = ((n).wrapping_add(15_usize)) & !(15 as usize);
    if ((field!(a, total).read()).wrapping_add(n) > ((1 << 20) as usize))
        && (!(field!(a, oom).cloned()).is_null())
    {
        {
            longjmp_1(field!(a, oom).cloned().decay(), 7)
        };
    }
    if (!(!(field!(a, head).cloned()).is_null()))
        || ({ (field!(field!(a, head).cloned(), used).read()).wrapping_add(n) } > {
            field!(field!(a, head).cloned(), cap).read()
        })
    {
        let mut cap: usize = if n > 4096_usize { n } else { 4096_usize };
        let mut c: Ptr<Chunk> =
            libcc2rs::c_malloc((32usize as u64).wrapping_add(cap as u64) as usize)
                .reinterpret_cast::<Chunk>();
        field!(c, next).write(field!(a, head).cloned());
        field!(c, used).write(0_usize);
        field!(c, cap).write(cap);
        field!(a, head).write((c).clone());
    }
    let mut p: AnyPtr = (array_field_ptr!(field!(a, head).cloned(), data)
        .offset((field!(field!(a, head).cloned(), used).read()) as isize))
    .to_any();
    field!(field!(a, head).cloned(), used)
        .write({ (field!(field!(a, head).cloned(), used).read()).wrapping_add(n) });
    field!(a, total).write({ (field!(a, total).read()).wrapping_add(n) });
    return {
        (p).memset((0) as u8, n);
        (p).clone()
    };
}
pub fn arena_free_3(mut a: Ptr<Arena_struct>) {
    'loop_: while !(field!(a, head).cloned()).is_null() {
        let mut n: Ptr<Chunk> = field!(field!(a, head).cloned(), next).cloned();
        libcc2rs::c_free((field!(a, head).cloned()).to_any());
        field!(a, head).write((n).clone());
    }
    field!(a, total).write(0_usize);
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct Sb_struct {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i8>,
    #[offset(8)]
    pub n: usize,
    #[offset(16)]
    pub cap: usize,
}
pub fn sb_fmt_4(mut s: Ptr<Sb_struct>, f: Ptr<i8>, __args: Box<[VaArg]>) {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let f: Value<Ptr<i8>> = Rc::new(RefCell::new(f));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    let aq: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    (*aq.borrow_mut()) = (*ap.borrow_mut()).clone();
    let mut n: i32 =
        libcc2rs::c_vsnprintf(Ptr::<i8>::null(), 0_usize, { (*f.borrow()).clone() }, {
            (*ap.borrow()).clone()
        });
    'loop_: while { ((field!(s, n).read()).wrapping_add(n as usize)).wrapping_add(1_usize) } > {
        field!(s, cap).read()
    } {
        let __rhs = libcc2rs::c_realloc((field!(s, p).cloned()).to_any(), {
            field!(s, cap).write(if field!(s, cap).read() != 0 {
                (field!(s, cap).read()).wrapping_mul(2_usize)
            } else {
                16_usize
            });
            field!(s, cap).read()
        })
        .reinterpret_cast::<i8>();
        field!(s, p).write(__rhs);
    }
    libcc2rs::c_vsnprintf(
        field!(s, p).cloned().offset((field!(s, n).read()) as isize),
        (n + 1) as usize,
        { (*f.borrow()).clone() },
        { (*aq.borrow()).clone() },
    );
    field!(s, n).write({ (field!(s, n).read()).wrapping_add(n as usize) });
}
pub type anon_5 = u32;
pub const anon_5_ORDER: anon_5 = 4;
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(104)]
pub struct Bt {
    #[offset(0)]
    pub n: i32,
    #[offset(4)]
    pub leaf: bool,
    #[offset(8)]
    #[byte_size(28)]
    #[array_len(7)]
    pub key: Box<[i32]>,
    #[offset(40)]
    #[byte_size(64)]
    #[array_len(8)]
    pub kid: Box<[Ptr<Bt>]>,
}
pub fn bt_split_6(mut a: Ptr<Arena_struct>, mut x: Ptr<Bt>, mut i: i32) {
    let mut y: Ptr<Bt> = array_elem!(x, kid, i).cloned();
    let mut z: Ptr<Bt> = ({ arena_alloc_2((a).clone(), 104usize) }).reinterpret_cast::<Bt>();
    field!(z, leaf).write(field!(y, leaf).read());
    field!(z, n).write((anon_5_ORDER as i32) - 1);
    {
        let mut __tmp_0 = { (array_field_ptr!(z, key)).to_any() };
        (__tmp_0).memcpy(
            &((array_field_ptr!(y, key).offset((anon_5_ORDER as i32) as isize)).to_any()),
            (((anon_5_ORDER as i32) - 1) as usize)
                .wrapping_mul(::std::mem::size_of::<i32>() as usize),
        );
        (__tmp_0).clone()
    };
    if !(field!(y, leaf).read()) {
        {
            let mut __tmp_1 = { (array_field_ptr!(z, kid)).to_any() };
            (__tmp_1).memcpy(
                &((array_field_ptr!(y, kid).offset((anon_5_ORDER as i32) as isize)).to_any()),
                ((anon_5_ORDER as i32) as usize).wrapping_mul(8usize as usize),
            );
            (__tmp_1).clone()
        };
    }
    field!(y, n).write((anon_5_ORDER as i32) - 1);
    {
        let mut __tmp_2 = { (array_field_ptr!(x, kid).offset((i + 2) as isize)).to_any() };
        (__tmp_2).memcpy(
            &((array_field_ptr!(x, kid).offset((i + 1) as isize)).to_any()),
            (({ field!(x, n).read() } - { i }) as usize).wrapping_mul(8usize as usize),
        );
        (__tmp_2).clone()
    };
    array_elem!(x, kid, i + 1).write((z).clone());
    {
        let mut __tmp_3 = {
            (array_field_ptr!(x, key)
                .offset((i) as isize)
                .offset((1) as isize))
            .to_any()
        };
        (__tmp_3).memcpy(
            &((array_field_ptr!(x, key).offset((i) as isize)).to_any()),
            (({ field!(x, n).read() } - { i }) as usize)
                .wrapping_mul(::std::mem::size_of::<i32>() as usize),
        );
        (__tmp_3).clone()
    };
    array_elem!(x, key, i).write(array_elem!(y, key, (anon_5_ORDER as i32) - 1).read());
    field!(x, n).with_mut(|__v| __v.postfix_inc());
}
pub fn bt_insert_7(mut a: Ptr<Arena_struct>, mut root: Ptr<Ptr<Bt>>, mut k: i32) {
    let __literal0: Value<Bt> = <Value<Bt>>::default();
    let mut r: Ptr<Bt> = root.read();
    if field!(r, n).read() == ((2 * (anon_5_ORDER as i32)) - 1) {
        let mut s: Ptr<Bt> = {
            let mut __tmp_4 = { { arena_alloc_2((a).clone(), 104usize) } };
            (__tmp_4).memcpy(
                &({
                    ({
                        (*__literal0.borrow_mut()) = Bt {
                            n: 0_i32,
                            leaf: false,
                            key: Box::<[_]>::from([0; 7]),
                            kid: Box::<[_]>::from(std::array::from_fn::<_, 8, _>(|_| {
                                Default::default()
                            })),
                        };
                        __literal0.as_pointer()
                    })
                    .to_any()
                }),
                104usize,
            );
            (__tmp_4).clone()
        }
        .reinterpret_cast::<Bt>();
        array_elem!(s, kid, 0).write((r).clone());
        root.write((s).clone());
        {
            bt_split_6((a).clone(), (s).clone(), 0)
        };
        r = (s).clone();
    }
    'loop_: while true {
        let mut i: i32 = field!(r, n).read() - 1;
        if field!(r, leaf).read() {
            'loop_: while (i >= 0) && ({ k } < { array_elem!(r, key, i).read() }) {
                'for_body: {
                    array_elem!(r, key, i + 1).write(array_elem!(r, key, i).read());
                }
                i.postfix_dec();
            }
            array_elem!(r, key, i + 1).write(k);
            field!(r, n).with_mut(|__v| __v.postfix_inc());
            return;
        }
        'loop_: while (i >= 0) && ({ k } < { array_elem!(r, key, i).read() }) {
            i.postfix_dec();
        }
        i.postfix_inc();
        if field!(array_elem!(r, kid, i).cloned(), n).read() == ((2 * (anon_5_ORDER as i32)) - 1) {
            {
                bt_split_6((a).clone(), (r).clone(), i)
            };
            if { k } > { array_elem!(r, key, i).read() } {
                i.postfix_inc();
            }
        }
        r = array_elem!(r, kid, i).cloned();
    }
}
pub fn bt_walk_8(mut t: Ptr<Bt>, mut f: FnPtr<fn(i32, AnyPtr) -> i32>, mut ctx: AnyPtr) -> i32 {
    let mut c: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while { i } <= { field!(t, n).read() } {
            'for_body: {
                if !(field!(t, leaf).read()) {
                    c += { bt_walk_8(array_elem!(t, kid, i).cloned(), (f).clone(), (ctx).clone()) };
                }
                if { i } < { field!(t, n).read() } {
                    c += { f.call(array_elem!(t, key, i).read(), (ctx).clone()) };
                }
            }
            i.postfix_inc();
        }
    }
    return c;
}
pub fn check_sorted_9(mut k: i32, mut c: AnyPtr) -> i32 {
    let mut last: Ptr<i32> = c.reinterpret_cast::<i32>();
    let mut ok: i32 = ({ k } >= { last.read() }) as i32;
    last.write(k);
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
thread_local!(
    pub static names_10: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"PUSH"),
        Ptr::<i8>::from_string_literal(b"ADD"),
        Ptr::<i8>::from_string_literal(b"MUL"),
        Ptr::<i8>::from_string_literal(b"SUB"),
        Ptr::<i8>::from_string_literal(b"JNZ"),
        Ptr::<i8>::from_string_literal(b"DUP"),
        Ptr::<i8>::from_string_literal(b"SWAP"),
        Ptr::<i8>::from_string_literal(b"OVER"),
        Ptr::<i8>::from_string_literal(b"PRINT"),
        Ptr::<i8>::from_string_literal(b"HALT"),
        Ptr::<i8>::from_string_literal(b"ROT"),
    ])));
);
pub fn vm_11(mut code: Ptr<i32>, mut out: Ptr<Sb_struct>) -> i32 {
    let st: Value<Box<[i64]>> =
        Rc::new(RefCell::new((0..32).map(|_| 0_i64).collect::<Box<[i64]>>()));
    let sp: Value<Ptr<i64>> = Rc::new(RefCell::new(Ptr::<i64>::null()));
    let pc: Value<Ptr<i32>> = Rc::new(RefCell::new(Ptr::<i32>::null()));
    let steps: Value<i64> = Rc::new(RefCell::new(0_i64));
    goto_block!({
        '__entry: {
            *sp.borrow_mut() = st.decay();
            *pc.borrow_mut() = (code).clone();
            *steps.borrow_mut() = 0_i64;
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                (*steps.borrow_mut()).prefix_inc();
                'switch: {
                    match {
                        ({
                            let __idx0 = ((*pc.borrow_mut()).postfix_inc().read()) as usize;
                            jt_12.with(|rc| rc.borrow()[__idx0].clone())
                        })
                        .to_int() as u64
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
            let __rhs = ((*pc.borrow_mut()).postfix_inc().read()) as i64;
            (*sp.borrow_mut()).postfix_inc().write(__rhs);
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                (*steps.borrow_mut()).prefix_inc();
                'switch: {
                    match {
                        ({
                            let __idx0 = ((*pc.borrow_mut()).postfix_inc().read()) as usize;
                            jt_12.with(|rc| rc.borrow()[__idx0].clone())
                        })
                        .to_int() as u64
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
            (*sp.borrow_mut()).prefix_dec();
            {
                let __rhs = { (*sp.borrow()).read() };
                elem!(*sp.borrow(), -1_i32).with_mut(|__v| *__v = *__v + __rhs)
            };
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                (*steps.borrow_mut()).prefix_inc();
                'switch: {
                    match {
                        ({
                            let __idx0 = ((*pc.borrow_mut()).postfix_inc().read()) as usize;
                            jt_12.with(|rc| rc.borrow()[__idx0].clone())
                        })
                        .to_int() as u64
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
            (*sp.borrow_mut()).prefix_dec();
            {
                let __rhs = { elem!(*sp.borrow(), 0).read() };
                elem!(*sp.borrow(), -1_i32).with_mut(|__v| *__v = *__v * __rhs)
            };
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                (*steps.borrow_mut()).prefix_inc();
                'switch: {
                    match {
                        ({
                            let __idx0 = ((*pc.borrow_mut()).postfix_inc().read()) as usize;
                            jt_12.with(|rc| rc.borrow()[__idx0].clone())
                        })
                        .to_int() as u64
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
            (*sp.borrow_mut()).prefix_dec();
            {
                let __rhs = { elem!(*sp.borrow(), 0).read() };
                elem!(*sp.borrow(), -1_i32).with_mut(|__v| *__v = *__v - __rhs)
            };
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                (*steps.borrow_mut()).prefix_inc();
                'switch: {
                    match {
                        ({
                            let __idx0 = ((*pc.borrow_mut()).postfix_inc().read()) as usize;
                            jt_12.with(|rc| rc.borrow()[__idx0].clone())
                        })
                        .to_int() as u64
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
                let mut t: i32 = (*pc.borrow_mut()).postfix_inc().read();
                if ((*(*sp.borrow_mut()).prefix_dec()).read()) != 0 {
                    (*pc.borrow_mut()) = code.offset((t) as isize);
                }
            }
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                (*steps.borrow_mut()).prefix_inc();
                'switch: {
                    match {
                        ({
                            let __idx0 = ((*pc.borrow_mut()).postfix_inc().read()) as usize;
                            jt_12.with(|rc| rc.borrow()[__idx0].clone())
                        })
                        .to_int() as u64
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
            (*sp.borrow()).write({ elem!(*sp.borrow(), -1_i32).read() });
            (*sp.borrow_mut()).postfix_inc();
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                (*steps.borrow_mut()).prefix_inc();
                'switch: {
                    match {
                        ({
                            let __idx0 = ((*pc.borrow_mut()).postfix_inc().read()) as usize;
                            jt_12.with(|rc| rc.borrow()[__idx0].clone())
                        })
                        .to_int() as u64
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
                let mut t: i64 = elem!(*sp.borrow(), -1_i32).read();
                elem!(*sp.borrow(), -1_i32).write({ elem!(*sp.borrow(), -2_i32).read() });
                elem!(*sp.borrow(), -2_i32).write(t);
            }
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                (*steps.borrow_mut()).prefix_inc();
                'switch: {
                    match {
                        ({
                            let __idx0 = ((*pc.borrow_mut()).postfix_inc().read()) as usize;
                            jt_12.with(|rc| rc.borrow()[__idx0].clone())
                        })
                        .to_int() as u64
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
            (*sp.borrow()).write({ elem!(*sp.borrow(), -2_i32).read() });
            (*sp.borrow_mut()).prefix_inc();
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                (*steps.borrow_mut()).prefix_inc();
                'switch: {
                    match {
                        ({
                            let __idx0 = ((*pc.borrow_mut()).postfix_inc().read()) as usize;
                            jt_12.with(|rc| rc.borrow()[__idx0].clone())
                        })
                        .to_int() as u64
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
                let mut t: i64 = elem!(*sp.borrow(), -3_i32).read();
                elem!(*sp.borrow(), -3_i32).write({ elem!(*sp.borrow(), -2_i32).read() });
                elem!(*sp.borrow(), -2_i32).write({ elem!(*sp.borrow(), -1_i32).read() });
                elem!(*sp.borrow(), -1_i32).write(t);
            }
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                (*steps.borrow_mut()).prefix_inc();
                'switch: {
                    match {
                        ({
                            let __idx0 = ((*pc.borrow_mut()).postfix_inc().read()) as usize;
                            jt_12.with(|rc| rc.borrow()[__idx0].clone())
                        })
                        .to_int() as u64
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
            {
                sb_fmt_4(
                    (out).clone(),
                    Ptr::<i8>::from_string_literal(b"%ld;"),
                    Box::new([((*(*sp.borrow_mut()).prefix_dec()).read()).into()]),
                )
            };
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                (*steps.borrow_mut()).prefix_inc();
                'switch: {
                    match {
                        ({
                            let __idx0 = ((*pc.borrow_mut()).postfix_inc().read()) as usize;
                            jt_12.with(|rc| rc.borrow()[__idx0].clone())
                        })
                        .to_int() as u64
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
            return (*steps.borrow()) as i32;
        }
    });
    0_i32
}
thread_local!(
    static jt_12: Value<Box<[AnyPtr]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        <AnyPtr>::from_int((1_u64) as usize),
        <AnyPtr>::from_int((2_u64) as usize),
        <AnyPtr>::from_int((3_u64) as usize),
        <AnyPtr>::from_int((4_u64) as usize),
        <AnyPtr>::from_int((5_u64) as usize),
        <AnyPtr>::from_int((6_u64) as usize),
        <AnyPtr>::from_int((7_u64) as usize),
        <AnyPtr>::from_int((8_u64) as usize),
        <AnyPtr>::from_int((9_u64) as usize),
        <AnyPtr>::from_int((10_u64) as usize),
        <AnyPtr>::from_int((11_u64) as usize),
    ])));
);
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct anon_14 {
    #[offset(0)]
    pub a: u8,
    #[offset(1)]
    pub b: u8,
    #[offset(2)]
    pub c: u8,
    #[offset(3)]
    pub d: u8,
}
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct anon_13 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl anon_13 {
    pub fn word(this: Ptr<Self>) -> Ptr<u32> {
        this.reinterpret_cast()
    }
    pub fn anon_14(this: Ptr<Self>) -> Ptr<anon_14> {
        this.reinterpret_cast()
    }
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Hdr_struct {
    #[offset(0)]
    #[bits(0, 4)]
    pub ver: u8,
    #[offset(0)]
    #[bits(4, 4)]
    pub ihl: u8,
    #[offset(1)]
    pub tos: u8,
    #[offset(2)]
    pub len: u16,
    #[offset(4)]
    #[byte_size(4)]
    pub src: anon_13,
}
pub fn csum_15(mut p: AnyPtr, mut n: usize) -> u16 {
    let mut b: Ptr<u8> = p.reinterpret_cast::<u8>();
    let mut s: u32 = 0_u32;
    'loop_: while n > 1_usize {
        'for_body: {
            s = {
                (s).wrapping_add(
                    (((elem!(b, 0).read()) as u32) << 8) | ((elem!(b, 1).read()) as u32),
                )
            };
        }
        {
            n = { (n).wrapping_sub(2_usize) };
            b += 2
        };
    }
    if n != 0 {
        s = { (s).wrapping_add((((b.read()) as i32) << 8) as u32) };
    }
    'loop_: while (s >> 16) != 0 {
        s = (s & 65535_u32).wrapping_add(s >> 16);
    }
    return !s as u16;
}
pub fn cmpstr_16(mut a: AnyPtr, mut b: AnyPtr) -> i32 {
    return {
        let mut __it1 = (a.reinterpret_cast::<Ptr<i8>>().read()).to_c_string_iterator();
        let mut __it2 = (b.reinterpret_cast::<Ptr<i8>>().read()).to_c_string_iterator();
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
    };
}
pub fn split_17(mut s: Ptr<i8>, mut d: Ptr<i8>, mut out: Ptr<Ptr<i8>>, mut max: usize) -> usize {
    let mut n: usize = 0_usize;
    {
        let sv: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
        let mut t: Ptr<i8> = libcc2rs::c_strtok_r((s).clone(), (d).clone(), sv.as_pointer());
        'loop_: while (!(t).is_null()) && (n < max) {
            'for_body: {
                elem!(out, n.postfix_inc()).write((t).clone());
            }
            t = libcc2rs::c_strtok_r(Ptr::<i8>::null(), (d).clone(), sv.as_pointer());
        }
    }
    return n;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Arena_struct> = <Value<Arena_struct>>::default();
    let root: Value<Ptr<Bt>> = Rc::new(RefCell::new(Ptr::<Bt>::null()));
    let x: Value<u32> = Rc::new(RefCell::new(0_u32));
    let last: Value<i32> = Rc::new(RefCell::new(0_i32));
    let jb: Value<Box<[__jmp_buf_tag]>> = Rc::new(RefCell::new(
        (0..1)
            .map(|_| <__jmp_buf_tag>::default())
            .collect::<Box<[__jmp_buf_tag]>>(),
    ));
    let got: Value<i32> = Rc::new(RefCell::new(0_i32));
    let r: Value<i32> = Rc::new(RefCell::new(0_i32));
    let sb: Value<Sb_struct> = <Value<Sb_struct>>::default();
    let fact: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..17).map(|_| 0_i32).collect::<Box<[i32]>>()));
    let steps: Value<i32> = Rc::new(RefCell::new(0_i32));
    let h: Value<Hdr_struct> = <Value<Hdr_struct>>::default();
    let text: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..44).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let w: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(
        (0..16)
            .map(|_| Ptr::<i8>::null())
            .collect::<Box<[Ptr<i8>]>>(),
    ));
    let n: Value<usize> = Rc::new(RefCell::new(0_usize));
    let end: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let v: Value<i64> = Rc::new(RefCell::new(0_i64));
    let dup: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let f: Value<Ptr<CFile>> = Rc::new(RefCell::new(Ptr::null()));
    let i5: Value<i32> = Rc::new(RefCell::new(0_i32));
    let s5: Value<Box<[i8]>> = Rc::new(RefCell::new((0..8).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let d5: Value<f64> = Rc::new(RefCell::new(0_f64));
    let __jumps = ::libcc2rs::JumpFrame::new();
    loop {
        match __jumps.run::<i32>(|| {
            goto_block!({
                '__entry: {
                    if __jumps.enters(0) {
                        goto!('__setjmp_1);
                    }
                    *a.borrow_mut() = Arena_struct {
                        head: Ptr::<Chunk>::null(),
                        total: 0_usize,
                        oom: Ptr::<Box<[__jmp_buf_tag]>>::null(),
                    };
                    *root.borrow_mut() =
                        ({ arena_alloc_2(a.as_pointer(), 104usize) }).reinterpret_cast::<Bt>();
                    field!(*root.borrow(), leaf).write(true);
                    *x.borrow_mut() = 1_u32;
                    {
                        let mut i: i32 = 0;
                        'loop_: while i < 2000 {
                            'for_body: {
                                {
                                    bt_insert_7(a.as_pointer(), root.as_pointer(), {
                                        (({
                                            (*x.borrow_mut()) = {
                                                ((*x.borrow()).wrapping_mul(48271_u32 as u32))
                                                    .wrapping_rem(2147483647_u32 as u32)
                                            };
                                            *x.borrow()
                                        })
                                        .wrapping_rem(10000_u32))
                                            as i32
                                    })
                                };
                            }
                            i.postfix_inc();
                        }
                    }
                    *last.borrow_mut() = -1_i32;
                    printf!(
                        b"%d %d\n",
                        {
                            bt_walk_8(
                                { (*root.borrow()).clone() },
                                FnPtr::<fn(i32, AnyPtr) -> i32>::new(check_sorted_9),
                                (last.as_pointer()).to_any(),
                            )
                        },
                        ((*last.borrow()) > 9000) as i32
                    );
                    (*a.borrow_mut()).oom = jb.as_pointer();
                    *got.borrow_mut() = 0;
                }
                '__setjmp_1: {
                    *r.borrow_mut() = __jumps.set(0, { __cpp2rust_save_mask_0(jb.decay(), 0) });
                    if !((*r.borrow()) != 0) {
                        'loop_: while true {
                            {
                                arena_alloc_2(a.as_pointer(), 1000_usize)
                            };
                            ::libcc2rs::VolatileAccess::new().get({
                                (*got.borrow_mut()).postfix_inc();
                            });
                        }
                    }
                    printf!(
                        b"oom %d %d\n",
                        *r.borrow(),
                        (::libcc2rs::VolatileAccess::new().get({ *got.borrow() }) > 500) as i32
                    );
                    {
                        arena_free_3(a.as_pointer())
                    };
                    *sb.borrow_mut() = Sb_struct {
                        p: Ptr::<i8>::null(),
                        n: 0_usize,
                        cap: 0_usize,
                    };
                    *fact.borrow_mut() = Box::<[_]>::from([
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
                    ]);
                    *steps.borrow_mut() = { vm_11(fact.decay(), sb.as_pointer()) };
                    {
                        sb_fmt_4(
                            sb.as_pointer(),
                            Ptr::<i8>::from_string_literal(b" %s/%s %05.1f|%-6s|%+d"),
                            Box::new([
                                ({
                                    let __idx0 = (Op_OP_ROT as i32) as usize;
                                    names_10.with(|rc| rc.borrow()[__idx0].clone())
                                })
                                .into(),
                                ({
                                    let __idx0 = (Op_OP_HALT as i32) as usize;
                                    names_10.with(|rc| rc.borrow()[__idx0].clone())
                                })
                                .into(),
                                (3.14159_f64).into(),
                                (Ptr::<i8>::from_string_literal(b"ab")).into(),
                                (7).into(),
                            ]),
                        )
                    };
                    printf!(b"%d %s\n", *steps.borrow(), { (*sb.borrow()).p.clone() });
                    libcc2rs::c_free(({ (*sb.borrow()).p.clone() }).to_any());
                    *h.borrow_mut() = Hdr_struct {
                        ver: 4_u8,
                        ihl: 5_u8,
                        tos: 0_u8,
                        len: 4660_u16,
                        src: {
                            let __u: Value<anon_13> =
                                Rc::new(RefCell::new(<anon_13 as ZeroInitialization>::zero_init()));
                            anon_13::word(__u.as_pointer()).write(16777343_u32);
                            Rc::try_unwrap(__u).ok().unwrap().into_inner()
                        },
                    };
                    printf!(
                        b"%zu %d.%d.%d.%d %04x\n",
                        8usize,
                        field!(anon_13::anon_14(field_ptr!(h.as_pointer(), src)), a).read() as i32,
                        field!(anon_13::anon_14(field_ptr!(h.as_pointer(), src)), b).read() as i32,
                        field!(anon_13::anon_14(field_ptr!(h.as_pointer(), src)), c).read() as i32,
                        field!(anon_13::anon_14(field_ptr!(h.as_pointer(), src)), d).read() as i32,
                        ({ csum_15((h.as_pointer()).to_any(), 8usize,) }) as i32
                    );
                    *text.borrow_mut() =
                        i8::array_from_literal(b"the quick,brown fox;jumps over,the lazy dog\0");
                    *n.borrow_mut() = {
                        split_17(
                            text.decay(),
                            Ptr::<i8>::from_string_literal(b" ,;"),
                            w.decay(),
                            16_usize,
                        )
                    };
                    {
                        let __compare = FnPtr::<fn(AnyPtr, AnyPtr) -> i32>::new(cmpstr_16);
                        libcc2rs::c_sort(
                            (w.decay()).to_any(),
                            { *n.borrow() },
                            8usize,
                            |__a, __b| __compare.call(__a, __b),
                        )
                    };
                    {
                        let mut i: usize = 0_usize;
                        'loop_: while i < (*n.borrow()) {
                            'for_body: {
                                if (!(i != 0))
                                    || ({
                                        let mut __it1 =
                                            ((*w.borrow())[(i) as usize]).to_c_string_iterator();
                                        let mut __it2 = ((*w.borrow())
                                            [((i).wrapping_sub(1_usize)) as usize])
                                            .to_c_string_iterator();
                                        loop {
                                            let __c1 = __it1.next();
                                            let __c2 = __it2.next();
                                            if __c1 != __c2 {
                                                break (__c1.unwrap_or(0) as u8 as i32)
                                                    - (__c2.unwrap_or(0) as u8 as i32);
                                            }
                                            if __c1.is_none() {
                                                break 0;
                                            }
                                        }
                                    } != 0)
                                {
                                    printf!(
                                        b"%s%c",
                                        ((*w.borrow())[(i) as usize]).clone(),
                                        if (i).wrapping_add(1_usize) < (*n.borrow()) {
                                            ' ' as i32
                                        } else {
                                            '\n' as i32
                                        }
                                    );
                                }
                            }
                            i.postfix_inc();
                        }
                    };
                    libcc2rs::cpp2rust_errno().write(0);
                    *v.borrow_mut() = libcc2rs::c_strtol(
                        Ptr::<i8>::from_string_literal(b"99999999999999999999"),
                        end.as_pointer(),
                        10,
                    );
                    printf!(
                        b"%d %d %d\n",
                        { ((*v.borrow()) == 9223372036854775807_i64) as i32 },
                        ((libcc2rs::cpp2rust_errno().read()) == libc::ERANGE) as i32,
                        ((((*end.borrow()).read()) as i32) == 0) as i32
                    );
                    *dup.borrow_mut() = libcc2rs::c_strndup(
                        Ptr::<i8>::from_string_literal(b"hello world"),
                        5_usize,
                    );
                    {
                        let mut p: Ptr<i8> = (*dup.borrow()).clone();
                        'loop_: while (p.read()) != 0 {
                            'for_body: {
                                p.write(
                                    ({
                                        let mut __tmp_5 = { (p.read()) as i32 };
                                        if (0..=255).contains(&(__tmp_5)) {
                                            ((__tmp_5) as u8).to_ascii_uppercase() as i32
                                        } else {
                                            __tmp_5
                                        }
                                    }) as i8,
                                );
                            }
                            p.prefix_inc();
                        }
                    }
                    {
                        let mut __bytes = (*dup.borrow()).to_c_u8_bytes();
                        __bytes.push(b'\n');
                        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                            true => __bytes.len() as i32,
                            false => -1,
                        }
                    };
                    libcc2rs::c_free({ (*dup.borrow()).to_any() });
                    *f.borrow_mut() = libcc2rs::c_tmpfile();
                    fprintf!(
                        (*f.borrow()).clone(),
                        b"%d %s %lf\n",
                        5,
                        Ptr::<i8>::from_string_literal(b"five"),
                        5.5_f64
                    );
                    (*f.borrow()).with_mut(|__f| __f.rewind());
                    printf!(
                        b"%d",
                        libcc2rs::c_fscanf(
                            { (*f.borrow()).clone() },
                            Ptr::<i8>::from_string_literal(b"%d %7s %lf"),
                            &Box::<[VaArg]>::from([
                                (i5.as_pointer()).into(),
                                (s5.decay()).into(),
                                (d5.as_pointer()).into(),
                            ])
                        )
                    );
                    printf!(b" %d %s %.2f\n", *i5.borrow(), s5.decay(), *d5.borrow());
                    libcc2rs::c_fclose({ (*f.borrow()).clone() });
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
pub fn __cpp2rust_init_globals() {
    let _ = names_10.with(|_| ());
}
