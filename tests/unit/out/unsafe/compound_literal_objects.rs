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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub a: i32,
    pub n: *const libc::c_char,
}
pub static mut g_0: std::cell::LazyCell<*mut i32> = std::cell::LazyCell::new(|| unsafe {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut __literal0_1)).as_mut_ptr()
});
pub static mut gs_2: std::cell::LazyCell<*mut S> = std::cell::LazyCell::new(|| unsafe {
    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut __literal1_3)) as *mut S)
});
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut __literal2: [i32; 3] = [0_i32; 3];
    let mut __literal3: S = <S>::default();
    let mut __literal4: S = <S>::default();
    let mut __literal5: i32 = 0_i32;
    let mut __literal6: i32 = 0_i32;
    let mut __literal7: [*mut S; 3] = [std::ptr::null_mut(); 3];
    let mut p: *mut i32 = (*{
        __literal2 = [1, 2, 3];
        (&mut __literal2 as *mut [i32; 3])
    })
    .as_mut_ptr();
    (*p.offset((1) as isize)) = 9;
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*p.offset((0) as isize)),
        (*p.offset((1) as isize)),
    );
    let mut s: *mut S = (&mut (*{
        __literal3 = S {
            a: 4,
            n: std::ptr::null(),
        };
        (&mut __literal3 as *mut S)
    }) as *mut S);
    (*s).a.postfix_inc();
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*s).a),
    );
    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut g_0)).offset((0) as isize)).postfix_inc();
    libc::printf(
        (c"%d %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut g_0)).offset((0) as isize)),
        ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut gs_2))).n),
    );
    let mut last: *mut S = std::ptr::null_mut();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                let mut q: *mut S = (&mut (*{
                    __literal4 = S {
                        a: i,
                        n: (c"l".as_ptr().cast_mut()).cast_const(),
                    };
                    (&mut __literal4 as *mut S)
                }) as *mut S);
                (*q).a += 10;
                if ((i) == (2)) {
                    {
                        last = q;
                        libc::printf(
                            (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                            ((*last).a),
                        )
                    };
                }
            }
            i.postfix_inc();
        }
    }
    let mut k: i32 = ((3)
        + (*(&mut (*{
            __literal5 = 4;
            (&mut __literal5 as *mut i32)
        }) as *mut i32)));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (k),
    );
    let mut z: *mut i32 = (&mut (*{
        __literal6 = k;
        (&mut __literal6 as *mut i32)
    }) as *mut i32);
    (*z) += 1;
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*z),
        (k),
    );
    let mut arr: [S; 2] = [
        S {
            a: 1,
            n: (c"a".as_ptr().cast_mut()).cast_const(),
        },
        S {
            a: 2,
            n: (c"b".as_ptr().cast_mut()).cast_const(),
        },
    ];
    let mut pp: *mut *mut S = (*{
        __literal7 = [
            (&mut arr[(0) as usize] as *mut S),
            (&mut arr[(1) as usize] as *mut S),
            std::ptr::null_mut(),
        ];
        (&mut __literal7 as *mut [*mut S; 3])
    })
    .as_mut_ptr();
    'loop_: while !(*pp).is_null() {
        'for_body: {
            libc::printf(
                (c"%s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                ((*(*pp)).n),
            );
        }
        pp.postfix_inc();
    }
    libc::printf((c"\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (cm_4()),
    );
    return 0;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct P {
    pub n: i32,
    pub v: *mut i32,
}
pub static mut count_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn next_6() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut count_5)).prefix_inc());
}
pub unsafe fn cm_4() -> i32 {
    let mut __literal8: [i32; 3] = [0_i32; 3];
    let mut __literal9: [libc::c_char; 4] = [(0 as libc::c_char); 4];
    let mut __literal10: [libc::c_char; 4] = [(0 as libc::c_char); 4];
    let mut __literal11: [i32; 3] = [0_i32; 3];
    let mut x: i32 = 1;
    let mut y: i32 = 2;
    let mut p: *mut i32 = (&mut y as *mut i32);
    (*{
        x = 5;
        p
    }) = 7;
    (*{
        x.postfix_inc();
        (&mut x as *mut i32)
    }) += 2;
    let mut q: P = P {
        n: 3,
        v: (*{
            __literal8 = [next_6(), next_6(), next_6()];
            (&mut __literal8 as *mut [i32; 3])
        })
        .as_mut_ptr(),
    };
    let mut s: *const libc::c_char = ((*{
        __literal9 = std::mem::transmute(*b"abc\0");
        (&mut __literal9 as *mut [libc::c_char; 4])
    })
    .as_mut_ptr())
    .cast_const();
    let mut t: *const libc::c_char = (*{
        __literal10 = [
            (('x' as i32) as libc::c_char),
            (('y' as i32) as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
        ];
        (&__literal10 as *const [libc::c_char; 4])
    })
    .as_ptr();
    libc::printf(
        (c"%d %d %d %s %s %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (x),
        (y),
        (*q.v.offset((2) as isize)),
        (s),
        (t),
        (::std::mem::size_of::<[i32; 2]>()),
    );
    let mut total: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                {
                    let mut k: *mut i32 = (*{
                        __literal11 = [i, ((i) + (1)), -1_i32];
                        (&mut __literal11 as *mut [i32; 3])
                    })
                    .as_mut_ptr();
                    'loop_: while ((*k) >= (0)) {
                        'for_body: {
                            total += (*k);
                        }
                        k.postfix_inc();
                    }
                }
            }
            i.postfix_inc();
        }
    }
    return total;
}
pub static mut __literal0_1: std::cell::LazyCell<[i32; 3]> =
    std::cell::LazyCell::new(|| unsafe { [7, 8, 9] });
pub static mut __literal1_3: std::cell::LazyCell<S> = std::cell::LazyCell::new(|| unsafe {
    S {
        a: 5,
        n: (c"five".as_ptr().cast_mut()).cast_const(),
    }
});
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const g_0);
    std::cell::LazyCell::force(&*&raw const gs_2);
    std::cell::LazyCell::force(&*&raw const count_5);
    std::cell::LazyCell::force(&*&raw const __literal0_1);
    std::cell::LazyCell::force(&*&raw const __literal1_3);
}
