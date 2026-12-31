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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct D {
    pub a: i32,
    pub b: i32,
    __bits0: [u8; 1],
}
impl D {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const D);
        return ::libcc2rs::volatile_load_unsafe((&(*this).b as *const i32).cast_mut());
    }
    pub unsafe fn set(this: LvalueRef<Self>, mut x: i32) {
        let this = (this.as_ptr() as *mut D);
        ::libcc2rs::volatile_store_unsafe(&mut (*this).b, x);
    }
}
pub unsafe fn load_0(x: LvalueRef<Const<Volatile<i32>>>) -> i32 {
    let x = (x.as_ptr() as *const i32);
    return ::libcc2rs::volatile_load_unsafe((x as *const i32).cast_mut());
}
pub unsafe fn store_1(x: LvalueRef<Volatile<f64>>, mut v: f64) {
    let x = (x.as_ptr() as *mut f64);
    ::libcc2rs::volatile_store_unsafe(x, v);
}
pub type E = i32;
pub const E_A: E = 0;
pub const E_B: E = 1;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut v: i32 = 1;
    let mut w: i32 = 0_i32;
    let mut a: i32 = (({
        let __a = 4;
        ::libcc2rs::volatile_store_unsafe(&mut v, __a.clone());
        __a
    }) + (1));
    {
        let __a = 6;
        ::libcc2rs::volatile_store_unsafe(
            (match ({ 5 }, (&mut w as *mut i32)) {
                (__tmp_1, __tmp_0) => {
                    __tmp_0.write(__tmp_1);
                    __tmp_0
                }
            }),
            __a,
        )
    };
    {
        let __p = (match ({ 2 }, (&mut v as *mut i32)) {
            (__tmp_3, __tmp_2) => {
                __tmp_2.write((*__tmp_2) + __tmp_3);
                __tmp_2
            }
        });
        let __a = 1 as i32;
        ::libcc2rs::volatile_update_unsafe(__p, |__v: i32| __v.wrapping_add(__a));
    };
    let mut b: i32 = {
        let __a = ::libcc2rs::volatile_load_unsafe(&mut v);
        ::libcc2rs::volatile_store_unsafe(&mut w, __a.clone());
        __a
    };
    let r: *mut i32 = &mut v;
    {
        let __p = r;
        let __a = 3;
        ::libcc2rs::volatile_update_unsafe(__p, |__v: i32| __v * __a);
    };
    libc::printf(
        c"%d %d %d %d\n".as_ptr() as *const libc::c_char,
        (a),
        (b),
        (::libcc2rs::volatile_load_unsafe(&mut v)),
        (::libcc2rs::volatile_load_unsafe(&mut w)),
    );
    let mut d: D = D {
        a: 1,
        b: 2,
        __bits0: [0u8; 1].with_bits::<i32>(0, 5, 3),
    };
    let q: *mut D = &mut d;
    D::set(LvalueRef::bind(&raw mut (*q)), 9);
    {
        let __p = &mut (*q).a;
        let __a = 1 as i32;
        ::libcc2rs::volatile_update_unsafe(__p, |__v: i32| __v.wrapping_add(__a));
    };
    match ({ 7 }, &mut ((*q).__bits0)) {
        (__tmp_4, __tmp_5) => {
            (*__tmp_5).set_bits::<i32>(0, 5, __tmp_4);
        }
    };
    match ({ 2 }, &mut ((*q).__bits0)) {
        (__tmp_6, __tmp_7) => {
            (*__tmp_7).set_bits::<i32>(0, 5, (*__tmp_7).bits::<i32>(0, 5) + __tmp_6);
        }
    };
    libc::printf(
        c"%d %d %d %d\n".as_ptr() as *const libc::c_char,
        (D::get(LvalueRef::bind(&raw const (*q)))),
        (::libcc2rs::volatile_load_unsafe(&mut (*q).a)),
        (d.__bits0.bits::<i32>(0, 5)),
        (load_0(LvalueRef::bind(&d.a))),
    );
    let mut x: f64 = 0_f64;
    store_1(LvalueRef::bind(&mut x), 2.5_f64);
    ::libcc2rs::volatile_store_unsafe(
        &mut x,
        ((::libcc2rs::volatile_load_unsafe(&mut x)) + (1_f64)),
    );
    let mut e: E = E_A;
    ::libcc2rs::volatile_store_unsafe(&mut e, E_B);
    let k: i64 = 5_i64;
    let mut arr: [libc::c_char; 3] = [
        ('a' as libc::c_char),
        ('b' as libc::c_char),
        (0 as libc::c_char),
    ];
    {
        let __p = &mut arr[(1) as usize];
        let __a = 1 as libc::c_char;
        ::libcc2rs::volatile_update_unsafe(__p, |__v: libc::c_char| __v.wrapping_add(__a));
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((::libcc2rs::volatile_load_unsafe(&mut i)) < (3)) {
            'for_body: {
                libc::printf(
                    c"%d".as_ptr() as *const libc::c_char,
                    (::libcc2rs::volatile_load_unsafe(
                        &mut arr[(::libcc2rs::volatile_load_unsafe(&mut i)) as usize],
                    ) as i32),
                );
            }
            ::libcc2rs::volatile_store_unsafe(
                &mut i,
                ((::libcc2rs::volatile_load_unsafe(&mut i)) + (1)),
            );
        }
    }
    let mut n: i32 = 3;
    let mut p: *mut i32 = ::std::hint::black_box((&mut n as *mut i32));
    ::libcc2rs::volatile_store_unsafe(
        ::libcc2rs::volatile_load_unsafe(&mut p),
        ((::libcc2rs::volatile_load_unsafe(::libcc2rs::volatile_load_unsafe(&mut p))) + (1)),
    );
    ::libcc2rs::volatile_store_unsafe(&mut p, (&mut v as *mut i32));
    let mut same: bool = ((::libcc2rs::volatile_load_unsafe(&mut p)) == (&mut v as *mut i32));
    libc::printf(
        c" %g %d %ld %d %d %d\n".as_ptr() as *const libc::c_char,
        (::libcc2rs::volatile_load_unsafe(&mut x)),
        (((::libcc2rs::volatile_load_unsafe(&mut e)) == (E_B)) as i32),
        (::libcc2rs::volatile_load_unsafe((&k as *const i64).cast_mut())),
        (n),
        (::libcc2rs::volatile_load_unsafe(::libcc2rs::volatile_load_unsafe(&mut p))),
        (same as i32),
    );
    let mut t: bool = false;
    if !(::libcc2rs::volatile_load_unsafe(&mut t)) {
        ::libcc2rs::volatile_store_unsafe(&mut t, true);
    }
    'loop_: while ::libcc2rs::volatile_load_unsafe(&mut t) {
        ::libcc2rs::volatile_store_unsafe(&mut t, false);
    }
    let mut l: FnPtr<fn() -> i32> = lambda!(
        {
            let v: *mut i32 = &mut v;
        },
        || -> i32 {
            return ::libcc2rs::volatile_load_unsafe(v);
        }
    );
    let mut c: i32 = ::libcc2rs::volatile_load_unsafe(if (l.call() != 0) {
        (&mut v as *mut i32)
    } else {
        (&mut w as *mut i32)
    });
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (if ::libcc2rs::volatile_load_unsafe(&mut t) {
            1
        } else {
            0
        }),
        (c),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
