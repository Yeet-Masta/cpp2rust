#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn f_0(mut i: i32) -> i32 {
    libc::printf(c"f%d ".as_ptr() as *const libc::c_char, i);
    return i;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, MoveAssignable)]
pub struct A {
    pub v: i32,
}
impl A {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32) {
        (&raw mut (*this).v).write(f_0(i));
    }
    pub unsafe fn m(this: LvalueRef<Self>, mut i: i32, mut j: i32) -> LvalueRef<A> {
        let this = this.as_ptr() as *mut A;
        f_0(j);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_shl(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = this.as_ptr() as *mut A;
        return 0;
    }
    pub unsafe fn operator_add_assign(this: LvalueRef<Self>, mut _a0: i32) -> LvalueRef<A> {
        let this = this.as_ptr() as *mut A;
        return LvalueRef::bind(&mut (*this));
    }
}
impl CopyAssignable for A {
    unsafe fn copy_assign(this: LvalueRef<Self>, _a0: LvalueRef<Const<A>>) -> LvalueRef<A> {
        let this = this.as_ptr() as *mut A;
        let _a0 = _a0.as_ptr() as *const A;
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct B {
    pub v: i32,
}
impl B {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut i: i32) {
        (&raw mut (*this).v).write(f_0(i));
    }
}
impl Default for B {
    fn default() -> Self {
        unsafe { B { v: 0 } }
    }
}
pub unsafe fn operator_shr_1(_a0: LvalueRef<A>, mut _a1: i32) -> i32 {
    let _a0 = _a0.as_ptr() as *mut A;
    return 0;
}
pub static mut a_2: std::cell::LazyCell<A> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: A = ZeroInitialization::zero_init();
        A::constructor_1(&raw mut __v, 0);
        __v
    }
});
pub static mut b_3: std::cell::LazyCell<B> = std::cell::LazyCell::new(|| unsafe { <B>::default() });
pub static mut si_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn afn_5(mut i: i32) -> *mut A {
    f_0(i);
    return &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut a_2)) as *mut A;
}
pub unsafe fn aref_6(mut i: i32) -> LvalueRef<A> {
    f_0(i);
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut a_2)));
}
pub unsafe fn bval_7(mut i: i32) -> B {
    return {
        let mut __v: B = ZeroInitialization::zero_init();
        B::constructor_2(&raw mut __v, i);
        __v
    };
}
pub unsafe fn bref_8(mut i: i32) -> LvalueRef<B> {
    f_0(i);
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut b_3)));
}
pub unsafe fn ip_9(mut i: i32) -> *mut i32 {
    f_0(i);
    return &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut si_4)) as *mut i32;
}
pub unsafe fn iref_10(mut i: i32) -> LvalueRef<i32> {
    f_0(i);
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut si_4)));
}
pub unsafe fn pm_11(
    mut i: i32,
) -> MemberFunctionPointer<Option<unsafe fn(LvalueRef<A>, i32, i32) -> LvalueRef<A>>> {
    f_0(i);
    return MemberFunctionPointer::new(Some(
        A::m as unsafe fn(LvalueRef<A>, i32, i32) -> LvalueRef<A>,
    ));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct P {
    pub x: i32,
}
impl P {
    pub unsafe fn operator_inc(this: LvalueRef<Self>) -> LvalueRef<P> {
        let this = this.as_ptr() as *mut P;
        (*this).x.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for P {
    fn default() -> Self {
        unsafe { P { x: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Q {
    pub p: P,
    pub q: P,
}
impl Q {
    pub unsafe fn constructor_1(this: *mut Self, mut a: P, mut b: P) {
        (&raw mut (*this).p).write(a);
        (&raw mut (*this).q).write(b);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct R {
    pub p: i32,
    pub q: i32,
}
impl R {
    pub unsafe fn constructor_1(this: *mut Self, mut a: i32, mut b: i32) {
        (&raw mut (*this).p).write(a);
        (&raw mut (*this).q).write(b);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct D {
    pub d: i32,
}
impl D {
    pub unsafe fn foo(this: LvalueRef<Self>, mut x: i32, mut y: *mut D) {
        let this = this.as_ptr() as *mut D;
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (((y as usize).wrapping_sub(this as usize).cast_signed()
                / ::std::mem::size_of::<D>().cast_signed()) as i64) as i32,
        );
        (*this).d = x;
    }
}
pub static mut d_12: std::cell::LazyCell<[D; 2]> =
    std::cell::LazyCell::new(|| unsafe { [D { d: 1 }, D { d: 2 }] });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut ar: [i32; 4] = [0_i32; 4];
    let mut i: i32 = 0_i32;
    let mut r: R = unsafe { <R>::zero_init() };
    let mut j: *mut i32 = <*mut i32>::default();
    let mut s: R = unsafe { <R>::zero_init() };
    let mut t: R = unsafe { <R>::zero_init() };
    let mut p: P = <P>::default();
    let mut q: Q = unsafe { <Q>::zero_init() };
    let mut dp: *mut D = std::ptr::null_mut();
    let mut x: [i32; 4] = [0_i32; 4];
    let mut bb: i32 = 0_i32;
    let mut xp: *mut i32 = std::ptr::null_mut();
    let mut z: i32 = 0_i32;
    let mut l: i32 = 0_i32;
    let mut k: i32 = 0_i32;
    goto_block!({
        '__entry: {
            {
                temporary!(__tmp_0: A = ZeroInitialization::zero_init());
                {
                    let __object = &raw mut (*((A::m(
                        LvalueRef::bind(
                            &mut (*(temporary!(__tmp_0, A::constructor_1(&raw mut __tmp_0, 1)))),
                        ),
                        f_0(2),
                        3,
                    ))
                    .as_ptr() as *mut A));
                    let _i: i32 = f_0(4);
                    A::m(LvalueRef::bind(__object), _i, 5)
                }
            };
            libc::puts(c"".as_ptr());
            A::m(
                LvalueRef::bind(&raw mut (*((aref_6(6)).as_ptr() as *mut A))),
                f_0(7),
                8,
            );
            libc::puts(c"".as_ptr());
            let _arg0: *mut A = (aref_6(9)).as_ptr() as *mut A;
            let __callee = pm_11(10);
            __callee.call(LvalueRef::bind(_arg0), f_0(11), 12);
            libc::puts(c"".as_ptr());
            A::m(LvalueRef::bind(&raw mut (*afn_5(12))), f_0(13), 14);
            libc::puts(c"".as_ptr());
            let _arg0: *mut A = &mut (*afn_5(15));
            let __callee = pm_11(16);
            __callee.call(LvalueRef::bind(_arg0), f_0(17), 18);
            libc::puts(c"".as_ptr());
            {
                temporary!(__tmp_1: A = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_1, A::constructor_1(&raw mut __tmp_1, 18));
                    assign!((*((aref_6(19,)).as_ptr() as *mut A)) = __tmp_1)
                }
            };
            libc::puts(c"".as_ptr());
            (*((iref_10(21)).as_ptr() as *mut i32)) = f_0(20);
            libc::puts(c"".as_ptr());
            {
                let _arg0: i32 = f_0(22);
                A::operator_add_assign(
                    LvalueRef::bind(&raw mut (*((aref_6(23)).as_ptr() as *mut A))),
                    _arg0,
                )
            };
            libc::puts(c"".as_ptr());
            (*((bref_8(25)).as_ptr() as *mut B)) = bval_7(24);
            libc::puts(c"".as_ptr());
            (*({
                f_0(27);
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut b_3))
            })) = bval_7(26);
            libc::puts(c"".as_ptr());
            ar = [0_i32; 4];
            i = 0;
            ar[(i.postfix_inc()) as usize] = i;
            libc::printf(c"%d\n".as_ptr() as *const libc::c_char, ar[(0) as usize]);
            {
                let __object = &raw mut (*afn_5(20).offset(((f_0(21)) - (21)) as isize));
                let _i: i32 = f_0(22);
                A::m(LvalueRef::bind(__object), _i, 23)
            };
            libc::puts(c"".as_ptr());
            (*ip_9(24).offset(((f_0(25)) - (25)) as isize)) = 0;
            libc::puts(c"".as_ptr());
            {
                let __object = &raw mut (*({
                    let __offset = ((f_0(20)) - (20)) as isize;
                    afn_5(21).offset(__offset)
                }));
                let _i: i32 = f_0(22);
                A::m(LvalueRef::bind(__object), _i, 23)
            };
            libc::puts(c"".as_ptr());
            (*({
                let __offset = ((f_0(24)) - (24)) as isize;
                ip_9(25).offset(__offset)
            })) = 0;
            libc::puts(c"".as_ptr());
            libc::printf(
                c"%d\n".as_ptr() as *const libc::c_char,
                *({
                    let __offset = ((f_0(1)) - (1)) as isize;
                    ip_9(2).offset(__offset)
                }),
            );
            A::operator_shl(
                LvalueRef::bind(&raw mut (*((aref_6(24)).as_ptr() as *mut A))),
                f_0(25),
            );
            (*((iref_10(26)).as_ptr() as *mut i32)) << (f_0(27));
            {
                let _arg0: *mut A = (aref_6(26)).as_ptr() as *mut A;
                operator_shr_1(LvalueRef::bind(_arg0), f_0(27))
            };
            (*((iref_10(28)).as_ptr() as *mut i32)) >> (f_0(29));
            libc::puts(c"".as_ptr());
            i = 0;
            r = {
                let mut __v: R = ZeroInitialization::zero_init();
                R::constructor_1(&raw mut __v, *i.prefix_inc(), *i.prefix_inc());
                __v
            };
            libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, r.p, r.q);
            j = &mut i;
            s = {
                let mut __v: R = ZeroInitialization::zero_init();
                R::constructor_1(&raw mut __v, *(*j).prefix_inc(), *(*j).prefix_inc());
                __v
            };
            libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, s.p, s.q);
            i = 0;
            t = {
                let mut __v: R = ZeroInitialization::zero_init();
                R::constructor_1(&raw mut __v, *i.prefix_inc(), *i.prefix_inc());
                __v
            };
            libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, t.p, t.q);
            p = <P>::default();
            q = {
                let mut __v: Q = ZeroInitialization::zero_init();
                Q::constructor_1(
                    &raw mut __v,
                    *((P::operator_inc(LvalueRef::bind(&raw mut p))).as_ptr() as *mut P),
                    *((P::operator_inc(LvalueRef::bind(&raw mut p))).as_ptr() as *mut P),
                );
                __v
            };
            libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, q.p.x, q.q.x);
            dp =
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut d_12))[(0) as usize] as *mut D;
            {
                let __object = &raw mut (*dp);
                let _y: *mut D = *dp.prefix_inc();
                D::foo(LvalueRef::bind(__object), 3, _y)
            };
            libc::printf(
                c"%d %d\n".as_ptr() as *const libc::c_char,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut d_12))[(0) as usize].d,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut d_12))[(1) as usize].d,
            );
            x = [1, 2, 3, 4];
            bb = 1;
            xp = x.as_mut_ptr();
            z = *{
                bb = 4;
                xp
            }
            .offset(
                ({
                    bb *= 2;
                    3_i32
                }) as isize,
            );
            libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, bb, z);
            bb = 1;
            z = *({
                let __offset = ({
                    bb = 3;
                    2_i32
                }) as isize;
                {
                    bb *= 2;
                    xp
                }
                .offset(__offset)
            });
            libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, bb, z);
            l = 0;
            k = 0;
        }
        'outer: {
            if k != 0 {
                return 0;
            }
            {
                goto_block!({
                    '__entry: {}
                    'outer_2594: {
                        if (*l.prefix_inc()) < (3) {
                            goto!('outer_2594);
                        }
                    }
                });
            };
            libc::printf(c"%d\n".as_ptr() as *const libc::c_char, l);
            k = 1;
            goto!('outer);
        }
    });
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const a_2);
    std::cell::LazyCell::force(&*&raw const b_3);
    std::cell::LazyCell::force(&*&raw const si_4);
    std::cell::LazyCell::force(&*&raw const d_12);
}
