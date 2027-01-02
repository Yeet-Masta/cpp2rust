extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Two {
    #[offset(0)]
    pub a: i8,
    #[offset(2)]
    pub b: i32,
    #[offset(6)]
    pub c: f64,
    #[offset(14)]
    pub d: i16,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Inner {
    #[offset(0)]
    pub x: u16,
    #[offset(4)]
    pub y: u32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(39)]
pub struct Rec {
    #[offset(0)]
    pub kind: u8,
    #[offset(1)]
    #[byte_size(8)]
    pub in_: Inner,
    #[offset(9)]
    pub id: u64,
    #[offset(17)]
    #[byte_size(12)]
    #[array_len(3)]
    pub f: Box<[f32]>,
    #[offset(29)]
    #[bits(232, 5)]
    pub flags: u32,
    #[offset(29)]
    #[bits(237, 11)]
    pub rest: u32,
    #[offset(31)]
    #[byte_size(8)]
    pub name: Ptr<i8>,
}
impl Rec {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, kind).write(1_u8);
        field!(this, in_).write(Inner { x: 2_u16, y: 3_u32 });
        field!(this, id).write(4_u64);
        field!(this, f).write(Box::<[_]>::from([1_f32, 2_f32, 3_f32]));
        match ({ 6_u32 }, &(this)) {
            (__value, __object) => __object.with_mut(|__s| __s.flags = __value),
        };
        match ({ 7_u32 }, &(this)) {
            (__value, __object) => __object.with_mut(|__s| __s.rest = __value),
        };
        field!(this, name).write(Ptr::<i8>::from_string_literal(b"nm"));
    }
    pub fn next(this: LvalueRef<Self>) -> u64 {
        let this = this.as_pointer();
        return field!(this, id).with_mut(|__v| __v.prefix_inc().clone());
    }
    pub fn sum(this: LvalueRef<Const<Self>>) -> f32 {
        let this = this.const_cast();
        let mut s: f32 = 0_f32;
        {
            let mut i: i32 = 0;
            'loop_: while i < 3 {
                'for_body: {
                    s += array_elem!(this, f, i).read();
                }
                i.postfix_inc();
            }
        }
        return s;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Same {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i8,
}
pub fn get_0(mut p: Ptr<u8>) -> u32 {
    let t: Value<u32> = Rc::new(RefCell::new(0_u32));
    {
        let mut __tmp_0 = { (t.as_pointer()).to_any() };
        (__tmp_0).memcpy(&((p).to_any()), ::std::mem::size_of::<u32>());
        (__tmp_0).clone()
    };
    return *t.borrow();
}
pub fn get_1(mut p: Ptr<u8>) -> u64 {
    let t: Value<u64> = Rc::new(RefCell::new(0_u64));
    {
        let mut __tmp_1 = { (t.as_pointer()).to_any() };
        (__tmp_1).memcpy(&((p).to_any()), ::std::mem::size_of::<u64>());
        (__tmp_1).clone()
    };
    return *t.borrow();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(b"%zu %zu %zu %zu\n", 16usize, 39usize, 8usize, 1usize);
    let mut t: Two = Two {
        a: ('a' as i8),
        b: 1,
        c: 2.5_f64,
        d: 3_i16,
    };
    let mut old: i32 = t.b.postfix_inc();
    t.b.prefix_dec();
    t.b += 5;
    t.c *= 2_f64;
    t.c.postfix_inc();
    let mut z: i32 = {
        t.b = 9;
        t.b
    };
    printf!(b"%d %d %d %.1f %d\n", old, t.b, z, t.c, t.d as i32);
    object!(r, Rec::constructor_1());
    (*r.borrow_mut()).in_.y = { ({ (*r.borrow()).in_.y }).wrapping_add(10_u32) };
    (*r.borrow_mut()).in_.x.postfix_inc();
    (*r.borrow_mut()).id <<= 2;
    {
        array_elem!(r.as_pointer(), f, 1).with_mut(|__v| *__v = *__v + 0.5_f32)
    };
    array_elem!(r.as_pointer(), f, 2).with_mut(|__v| __v.postfix_inc());
    {
        match ({ 30 }, { r.as_pointer() }) {
            (__tmp_2, __tmp_3) => __tmp_3.with_mut(|__tmp_3| {
                (*__tmp_3).flags = ((((*__tmp_3).flags as i32) + __tmp_2) as u32) & 0x1f;
            }),
        }
    };
    {
        match ({}, { r.as_pointer() }) {
            (_, __tmp_4) => __tmp_4.with_mut(|__tmp_4| {
                (*__tmp_4).rest = ((*__tmp_4).rest.wrapping_sub(1)) & 0x7ff;
            }),
        }
    };
    printf!(
        b"%u %u %llu %.1f %d %d %s\n",
        { (*r.borrow()).in_.x } as i32,
        { (*r.borrow()).in_.y },
        { Rec::next(LvalueRef::bind(r.as_pointer()),) },
        ({ Rec::sum(LvalueRef::bind(r.as_pointer()),) }) as f64,
        { (*r.borrow()).flags } as i32,
        { (*r.borrow()).rest } as i32,
        { (*r.borrow()).name.clone() }
    );
    let b: Value<Box<[u8]>> = Rc::new(RefCell::new((0..39).map(|_| 0_u8).collect::<Box<[u8]>>()));
    {
        let mut __tmp_5 = { (b.decay()).to_any() };
        (__tmp_5).memcpy(&((r.as_pointer()).to_any()), 39usize);
        (__tmp_5).clone()
    };
    printf!(b"%u %llu\n", { get_0(b.decay().offset((5) as isize),) }, {
        get_1(b.decay().offset((9) as isize))
    });
    let mut s: Rec = (*r.borrow()).clone();
    let mut in_: Inner = s.in_;
    in_.y = 1_u32;
    s.in_ = in_;
    object!(mut v, CxxVector<Rec>, |v| CxxVector::construct(
        v,
        (2_usize, (s).clone())
    ));
    field!((v).element(1_usize), id).write(77_u64);
    field!((v).element(1_usize), name).with_mut(|__v| __v.postfix_inc());
    printf!(
        b"%u %u %llu %s\n",
        { (*r.borrow()).in_.y },
        field!(field!((v).element(0_usize), in_), y).read(),
        field!((v).element(1_usize), id).read(),
        field!((v).element(1_usize), name).cloned()
    );
    let mut p: Ptr<Rec> = (v).element(0_usize);
    field!(p, id).write(if field!(field!(p, in_), y).read() != 0 {
        (field!(p, id).read()).wrapping_add(1_u64)
    } else {
        0_u64
    });
    let mut raw_: Ptr<u8> = (field_ptr!(p, id)).reinterpret_cast::<u8>();
    printf!(b"%d\n", (elem!(raw_, 0).read()) as i32);
    array_elem!(p, f, field!(p, kind).read()).write(8_f32);
    printf!(
        b"%.1f %d\n",
        array_elem!(p, f, 1).read() as f64,
        ((field!(p, id).read() > 5_u64) && (array_elem!(p, f, 1).read() < 9_f32)) as i32
    );
    0
}
pub fn allocator_allocate_2(
    self_: LvalueRef<CxxAllocator<Rec>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Rec> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Rec> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_3(_a0: LvalueRef<Const<CxxAllocator<Rec>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(39usize as u64)
        as usize;
}
pub fn allocator_construct_4(
    _a0: LvalueRef<CxxAllocator<Rec>>,
    mut object: Ptr<Rec>,
    args: LvalueRef<Const<Rec>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Rec>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_construct_5(
    _a0: LvalueRef<CxxAllocator<Rec>>,
    mut object: Ptr<Rec>,
    args: RvalueRef<Rec>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Rec>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_destroy_6(_a0: LvalueRef<CxxAllocator<Rec>>, mut object: Ptr<Rec>) {
    let _a0 = _a0.as_pointer();
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Rec {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Rec {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
