#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C, packed(2))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Two {
    pub a: libc::c_char,
    pub b: i32,
    pub c: f64,
    pub d: i16,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Inner {
    pub x: u16,
    pub y: u32,
}
#[repr(C, packed(1))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Rec {
    pub kind: u8,
    pub in_: Inner,
    pub id: u64,
    pub f: [f32; 3],
    __bits0: [u8; 2],
    pub name: *const libc::c_char,
}
impl Rec {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).kind).write(1_u8);
        (&raw mut (*this).in_).write(Inner { x: 2_u16, y: 3_u32 });
        (&raw mut (*this).id).write(4_u64);
        (&raw mut (*this).f).write([1_f32, 2_f32, 3_f32]);
        (&raw mut (*this).__bits0).write([0; 2]);
        (*this).__bits0.set_bits::<u32>(0, 5, 6_u32);
        (*this).__bits0.set_bits::<u32>(5, 11, 7_u32);
        (&raw mut (*this).name).write(c"nm".as_ptr());
    }
    pub unsafe fn next(this: LvalueRef<Self>) -> u64 {
        let this = this.as_ptr() as *mut Rec;
        return match &raw mut ((*this).id) {
            __tmp_0 => {
                let mut __tmp_1 = __tmp_0.read_unaligned();
                let __result = *__tmp_1.prefix_inc();
                __tmp_0.write_unaligned(__tmp_1);
                __result
            }
        };
    }
    pub unsafe fn sum(this: LvalueRef<Const<Self>>) -> f32 {
        let this = this.as_ptr() as *const Rec;
        let mut s: f32 = 0_f32;
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (3) {
                'for_body: {
                    s += (*this).f[(i) as usize];
                }
                i.postfix_inc();
            }
        }
        return s;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Same {
    pub a: i32,
    pub b: libc::c_char,
}
pub unsafe fn get_0(mut p: *const u8) -> u32 {
    let mut t: u32 = 0_u32;
    {
        let mut __tmp_2 = { (&mut t as *mut u32) as *mut ::libc::c_void };
        let mut __tmp_3 = { p as *const ::libc::c_void };
        if (::std::mem::size_of::<u32>()) != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, ::std::mem::size_of::<u32>())
        }
        (__tmp_2)
    };
    return t;
}
pub unsafe fn get_1(mut p: *const u8) -> u64 {
    let mut t: u64 = 0_u64;
    {
        let mut __tmp_4 = { (&mut t as *mut u64) as *mut ::libc::c_void };
        let mut __tmp_5 = { p as *const ::libc::c_void };
        if (::std::mem::size_of::<u64>()) != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_5, __tmp_4, ::std::mem::size_of::<u64>())
        }
        (__tmp_4)
    };
    return t;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(
        c"%zu %zu %zu %zu\n".as_ptr() as *const libc::c_char,
        ::std::mem::size_of::<Two>(),
        ::std::mem::size_of::<Rec>(),
        ::std::mem::size_of::<Same>(),
        ::std::mem::align_of::<Rec>(),
    );
    let mut t: Two = Two {
        a: ('a' as libc::c_char),
        b: 1,
        c: 2.5_f64,
        d: 3_i16,
    };
    let mut old: i32 = match &raw mut (t.b) {
        __tmp_6 => {
            let mut __tmp_7 = __tmp_6.read_unaligned();
            let __result = __tmp_7.postfix_inc();
            __tmp_6.write_unaligned(__tmp_7);
            __result
        }
    };
    match &raw mut (t.b) {
        __tmp_8 => {
            let mut __tmp_9 = __tmp_8.read_unaligned();
            let __result = *__tmp_9.prefix_dec();
            __tmp_8.write_unaligned(__tmp_9);
            __result
        }
    };
    t.b += 5;
    t.c *= 2_f64;
    match &raw mut (t.c) {
        __tmp_10 => {
            let mut __tmp_11 = __tmp_10.read_unaligned();
            let __result = __tmp_11.postfix_inc();
            __tmp_10.write_unaligned(__tmp_11);
            __result
        }
    };
    let mut z: i32 = {
        t.b = 9;
        t.b
    };
    libc::printf(
        c"%d %d %d %.1f %d\n".as_ptr() as *const libc::c_char,
        old,
        t.b,
        z,
        t.c,
        t.d as i32,
    );
    object!(r, Rec::constructor_1());
    r.in_.y = (r.in_.y).wrapping_add(10_u32);
    match &raw mut (r.in_.x) {
        __tmp_12 => {
            let mut __tmp_13 = __tmp_12.read_unaligned();
            let __result = __tmp_13.postfix_inc();
            __tmp_12.write_unaligned(__tmp_13);
            __result
        }
    };
    r.id <<= 2;
    r.f[(1) as usize] += 0.5_f32;
    match &raw mut (r.f[(2) as usize]) {
        __tmp_14 => {
            let mut __tmp_15 = __tmp_14.read_unaligned();
            let __result = __tmp_15.postfix_inc();
            __tmp_14.write_unaligned(__tmp_15);
            __result
        }
    };
    match ({ 30 }, &mut (r.__bits0)) {
        (__tmp_16, __tmp_17) => {
            (*__tmp_17).set_bits::<u32>(
                0,
                5,
                (((*__tmp_17).bits::<u32>(0, 5) as i32) + __tmp_16) as u32,
            );
        }
    };
    match ({}, &mut (r.__bits0)) {
        (_, __tmp_18) => {
            (*__tmp_18).set_bits::<u32>(5, 11, (*__tmp_18).bits::<u32>(5, 11).wrapping_sub(1));
        }
    };
    libc::printf(
        c"%u %u %llu %.1f %d %d %s\n".as_ptr() as *const libc::c_char,
        r.in_.x as i32,
        r.in_.y,
        Rec::next(LvalueRef::bind(&raw mut r)),
        Rec::sum(LvalueRef::bind(&raw const r)) as f64,
        r.__bits0.bits::<u32>(0, 5) as i32,
        r.__bits0.bits::<u32>(5, 11) as i32,
        r.name,
    );
    let mut b: [u8; 39] = [0_u8; 39];
    {
        let mut __tmp_19 = { b.as_mut_ptr() as *mut ::libc::c_void };
        let mut __tmp_20 = { (&mut r as *mut Rec) as *const ::libc::c_void };
        if (::std::mem::size_of::<Rec>()) != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_20, __tmp_19, ::std::mem::size_of::<Rec>())
        }
        (__tmp_19)
    };
    libc::printf(
        c"%u %llu\n".as_ptr() as *const libc::c_char,
        get_0((b.as_mut_ptr().offset((5) as isize)).cast_const()),
        get_1((b.as_mut_ptr().offset((9) as isize)).cast_const()),
    );
    let mut s: Rec = r;
    let mut in_: Inner = s.in_;
    in_.y = 1_u32;
    s.in_ = in_;
    object!(v, CxxVector<Rec>, |v| Constructor::construct(
        v,
        (2_usize, (&mut s).bind_lvalue_const())
    ));
    (*(v).element(1_usize)).id = 77_u64;
    match &raw mut ((*(v).element(1_usize)).name) {
        __tmp_21 => {
            let mut __tmp_22 = __tmp_21.read_unaligned();
            let __result = __tmp_22.postfix_inc();
            __tmp_21.write_unaligned(__tmp_22);
            __result
        }
    };
    libc::printf(
        c"%u %u %llu %s\n".as_ptr() as *const libc::c_char,
        r.in_.y,
        (*(v).element(0_usize)).in_.y,
        (*(v).element(1_usize)).id,
        (*(v).element(1_usize)).name,
    );
    let mut p: *mut Rec = &mut (*(v).element(0_usize)) as *mut Rec;
    (*p).id = if (*p).in_.y != 0 {
        ((*p).id).wrapping_add(1_u64)
    } else {
        0_u64
    };
    let mut raw_: *mut u8 = (&raw mut (*p).id as *mut u64) as *mut u8;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*raw_.offset((0) as isize)) as i32,
    );
    (*p).f[((*p).kind) as usize] = 8_f32;
    libc::printf(
        c"%.1f %d\n".as_ptr() as *const libc::c_char,
        (*p).f[(1) as usize] as f64,
        ((((*p).id) > (5_u64)) && (((*p).f[(1) as usize]) < (9_f32))) as i32,
    );
    0
}
pub unsafe fn allocator_allocate_2(
    self_: LvalueRef<CxxAllocator<Rec>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Rec {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Rec>;
    return <CxxAllocator<Rec> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_3(_a0: LvalueRef<Const<CxxAllocator<Rec>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Rec>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Rec>() as u64) as usize;
}
pub unsafe fn allocator_construct_4(
    _a0: LvalueRef<CxxAllocator<Rec>>,
    mut object: *mut Rec,
    args: LvalueRef<Const<Rec>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Rec>;
    let args = args.as_ptr() as *const Rec;
    {
        let __p: *mut Rec = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_5(
    _a0: LvalueRef<CxxAllocator<Rec>>,
    mut object: *mut Rec,
    args: RvalueRef<Rec>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Rec>;
    let args = args.as_ptr() as *mut Rec;
    {
        let __p: *mut Rec = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_6(_a0: LvalueRef<CxxAllocator<Rec>>, mut object: *mut Rec) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Rec>;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Rec {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for Rec {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
