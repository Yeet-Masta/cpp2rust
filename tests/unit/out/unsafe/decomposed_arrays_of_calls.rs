#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut n_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut arr_1: std::cell::LazyCell<[i32; 3]> =
    std::cell::LazyCell::new(|| unsafe { [1, 2, 3] });
pub static mut strs_2: std::cell::LazyCell<[Vec<libc::c_char>; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: [Vec<libc::c_char>; 2] = [
                std::slice::from_raw_parts(
                    c"a".as_ptr(),
                    (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec(),
                std::slice::from_raw_parts(
                    c"b".as_ptr(),
                    (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec(),
            ];
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut strs_2),
                ))
            });
            __static
        }
    });
pub unsafe fn get_3() -> *mut [i32; 3] {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut n_0)).prefix_inc();
    return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut arr_1));
}
pub unsafe fn gs_4() -> *mut [Vec<libc::c_char>; 2] {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut n_0)).prefix_inc();
    return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut strs_2));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct W {
    pub v: [i32; 3],
    pub s: [Vec<libc::c_char>; 2],
}
impl W {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).v).write([4, 5, 6]);
        (&raw mut (*this).s).write([
            std::slice::from_raw_parts(
                c"p".as_ptr(),
                (0..).take_while(|&i| *(c"p".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
            std::slice::from_raw_parts(
                c"q".as_ptr(),
                (0..).take_while(|&i| *(c"q".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
        ]);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<W>) {
        let _a0 = _a0.as_ptr() as *mut W;
        (&raw mut (*this).v).write(std::array::from_fn::<_, 3, _>(|__i: usize| (*_a0).v[__i]));
        (&raw mut (*this).s).write(std::array::from_fn::<_, 2, _>(|__i: usize| {
            std::mem::replace(&mut (*_a0).s[__i], vec![0])
        }));
    }
}
pub unsafe fn gw_6() -> LvalueRef<W> {
    std::cell::LazyCell::force(&*&raw const w_7);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut n_0)).prefix_inc();
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut w_7)));
}
static mut w_7: std::cell::LazyCell<W> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: W = {
            let mut __v: W = ZeroInitialization::zero_init();
            W::constructor_1(&raw mut __v);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                std::cell::LazyCell::force_mut(&mut *&raw mut w_7),
            ))
        });
        __static
    }
});
pub static mut k_8: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut m_9: std::cell::LazyCell<[[i32; 2]; 2]> =
    std::cell::LazyCell::new(|| unsafe { [[1, 2], [3, 4]] });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut __decomp_10: [i32; 3] = {
        let __tmp_0 = get_3();
        std::array::from_fn::<_, 3, _>(|__i: usize| (*__tmp_0)[__i])
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((__decomp_10[(0) as usize]) + (__decomp_10[(1) as usize])) + (__decomp_10[(2) as usize]),
        *std::cell::LazyCell::force_mut(&mut *&raw mut n_0),
    );
    let mut __decomp_11: [Vec<libc::c_char>; 2] = {
        let __tmp_1 = gs_4();
        std::array::from_fn::<_, 2, _>(|__i: usize| ((*__tmp_1)[__i]).clone())
    };
    let _dtor___decomp_11 = DestroyGuard::new(&raw mut __decomp_11);
    libc::printf(
        c"%s%s %d\n".as_ptr() as *const libc::c_char,
        (__decomp_11[(0) as usize]).as_ptr(),
        (__decomp_11[(1) as usize]).as_ptr(),
        *std::cell::LazyCell::force_mut(&mut *&raw mut n_0),
    );
    {
        let mut __s =
            ::std::slice::from_raw_parts(c"z".as_ptr(), libc::strlen(c"z".as_ptr())).to_vec();
        __s.push(0);
        (__decomp_11[(0) as usize]) = __s;
    };
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut strs_2))[(0) as usize]).as_ptr(),
    );
    let mut __decomp_12: [i32; 3] = {
        let __tmp_2 = &mut (*((gw_6()).as_ptr() as *mut W)).v;
        std::array::from_fn::<_, 3, _>(|__i: usize| (*__tmp_2)[__i])
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((__decomp_12[(0) as usize]) + (__decomp_12[(1) as usize])) + (__decomp_12[(2) as usize]),
        *std::cell::LazyCell::force_mut(&mut *&raw mut n_0),
    );
    let mut __decomp_13: [Vec<libc::c_char>; 2] = {
        let __tmp_3 = &mut (*((gw_6()).as_ptr() as *mut W)).s;
        std::array::from_fn::<_, 2, _>(|__i: usize| ((*__tmp_3)[__i]).clone())
    };
    let _dtor___decomp_13 = DestroyGuard::new(&raw mut __decomp_13);
    libc::printf(
        c"%s%s %d\n".as_ptr() as *const libc::c_char,
        (__decomp_13[(0) as usize]).as_ptr(),
        (__decomp_13[(1) as usize]).as_ptr(),
        *std::cell::LazyCell::force_mut(&mut *&raw mut n_0),
    );
    let mut __decomp_14: [i32; 2] = {
        let __tmp_4 = (*std::cell::LazyCell::force_mut(&mut *&raw mut m_9))
            .as_mut_ptr()
            .offset(((*std::cell::LazyCell::force_mut(&mut *&raw mut k_8)).postfix_inc()) as isize)
            as *mut [i32; 2];
        std::array::from_fn::<_, 2, _>(|__i: usize| (*__tmp_4)[__i])
    };
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        __decomp_14[(0) as usize],
        __decomp_14[(1) as usize],
        *std::cell::LazyCell::force_mut(&mut *&raw mut k_8),
    );
    let mut l: FnPtr<fn() -> i32> = lambda!(
        {
            let arr2: i32 = 1;
            #[move_constructor(W::constructor_4)]
            let w: W = (*((gw_6()).as_ptr() as *mut W)).clone();
        },
        || -> i32 {
            return (w.v[(0) as usize]) + (arr2);
        }
    );
    let _dtor_l = DestroyGuard::new(&raw mut l);
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        l.call(),
        *std::cell::LazyCell::force_mut(&mut *&raw mut n_0),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const n_0);
    std::cell::LazyCell::force(&*&raw const arr_1);
    std::cell::LazyCell::force(&*&raw const strs_2);
    std::cell::LazyCell::force(&*&raw const k_8);
    std::cell::LazyCell::force(&*&raw const m_9);
}
