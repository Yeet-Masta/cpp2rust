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
pub struct list {
    pub next: *mut list,
    pub prev: *mut list,
}
pub static mut head_0: std::cell::LazyCell<list> =
    std::cell::LazyCell::new(|| unsafe { unsafe { <list>::zero_init() } });
unsafe fn __init_head_0() {
    {
        (&raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut head_0)))).next)
            .write(
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut head_0)) as *mut list),
            );
        (&raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut head_0)))).prev)
            .write(
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut head_0)) as *mut list),
            );
    };
}
pub static mut other_1: std::cell::LazyCell<list> =
    std::cell::LazyCell::new(|| unsafe { unsafe { <list>::zero_init() } });
unsafe fn __init_other_1() {
    {
        (&raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut other_1)))).next)
            .write((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut other_1)) as *mut list));
        (&raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut other_1)))).prev)
            .write((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut other_1)) as *mut list));
    };
}
pub unsafe fn add_2(mut n: *mut list, mut h: *mut list) {
    (*n).next = (*h).next;
    (*n).prev = h;
    (*(*h).next).prev = n;
    (*h).next = n;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct item {
    pub v: i32,
    pub l: list,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct tree {
    pub n: *const libc::c_char,
    pub up: *mut tree,
    pub kid: [*mut tree; 2],
}
pub static mut rt_4: std::cell::LazyCell<tree> = std::cell::LazyCell::new(|| unsafe {
    tree {
        n: (c"rt".as_ptr().cast_mut()).cast_const(),
        up: std::ptr::null_mut(),
        kid: [
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut lf_3)) as *mut tree),
            std::ptr::null_mut(),
        ],
    }
});
pub static mut lf_3: std::cell::LazyCell<tree> =
    std::cell::LazyCell::new(|| unsafe { unsafe { <tree>::zero_init() } });
unsafe fn __init_lf_3() {
    {
        (&raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut lf_3)))).n)
            .write((c"lf".as_ptr().cast_mut()).cast_const());
        (&raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut lf_3)))).up)
            .write((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut rt_4)) as *mut tree));
        (&raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut lf_3)))).kid)
            .write([std::ptr::null_mut(), std::ptr::null_mut()]);
    };
}
pub static mut self_5: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { unsafe { <*mut ::libc::c_void>::zero_init() } });
unsafe fn __init_self_5() {
    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut self_5))).write(
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut self_5))
            as *mut *mut ::libc::c_void) as *mut ::libc::c_void),
    );
}
pub static mut arr_6: std::cell::LazyCell<[i32; 3]> =
    std::cell::LazyCell::new(|| unsafe { [1, 2, 3] });
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct ring {
    pub n: *mut ring,
    pub k: i32,
}
pub static mut rs_7: std::cell::LazyCell<[ring; 3]> =
    std::cell::LazyCell::new(|| unsafe { [<ring>::default(); 3] });
unsafe fn __init_rs_7() {
    {
        (&raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut rs_7))))[0]).write(
            ring {
                n: (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut rs_7))[(1) as usize]
                    as *mut ring),
                k: 1,
            },
        );
        (&raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut rs_7))))[1]).write(
            ring {
                n: (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut rs_7))[(2) as usize]
                    as *mut ring),
                k: 2,
            },
        );
        (&raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut rs_7))))[2]).write(
            ring {
                n: (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut rs_7))[(0) as usize]
                    as *mut ring),
                k: 3,
            },
        );
    };
}
pub static mut sz_8: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { ::std::mem::size_of::<usize>() });
pub static mut buf_9: std::cell::LazyCell<[libc::c_char; 4]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 4] });
pub static mut cur_10: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut buf_9))
            .as_mut_ptr()
            .offset((1) as isize)
    });
pub unsafe fn count_11(mut h: *mut list) -> i32 {
    let mut c: i32 = 0;
    {
        let mut p: *mut list = (*h).next;
        'loop_: while ((p) != (h)) {
            'for_body: {
                c += (*(((p as *mut libc::c_char)
                    .offset(-((::std::mem::offset_of!(item, l)) as isize)))
                    as *mut item))
                    .v;
            }
            p = (*p).next;
        }
    }
    return c;
}
pub unsafe fn once_12() -> i32 {
    let mut p: *mut list = (*std::cell::LazyCell::force_mut(&mut *&raw mut loc_13)).next;
    return if ((p)
        == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut loc_13)) as *mut list))
    {
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut n_14)).prefix_inc())
    } else {
        -1_i32
    };
}
static mut loc_13: std::cell::LazyCell<list> =
    std::cell::LazyCell::new(|| unsafe { unsafe { <list>::zero_init() } });
unsafe fn __init_loc_13() {
    {
        (&raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut loc_13)))).next)
            .write(
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut loc_13)) as *mut list),
            );
        (&raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut loc_13)))).prev)
            .write(
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut loc_13)) as *mut list),
            );
    };
}
static mut n_14: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: item = item {
        v: 5,
        l: <list>::default(),
    };
    let mut b: item = item {
        v: 6,
        l: <list>::default(),
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (count_11(
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut head_0)) as *mut list),
        )),
    );
    add_2(
        (&mut a.l as *mut list),
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut head_0)) as *mut list),
    );
    add_2(
        (&mut b.l as *mut list),
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut head_0)) as *mut list),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (count_11(
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut head_0)) as *mut list),
        )),
        (count_11(
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut other_1)) as *mut list),
        )),
    );
    libc::printf(
        (c"%s %s %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut rt_4)).kid[(0) as usize]).n),
        ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut lf_3)).up).n),
        ((*(*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut lf_3)).up).kid[(0) as usize]).up).n),
    );
    libc::printf(
        (c"%d %zu %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut self_5))
            == ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut self_5))
                as *mut *mut ::libc::c_void) as *mut ::libc::c_void)) as i32),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut sz_8)),
        ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut rs_7))[(2) as usize].n).n).k),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (once_12()),
        (once_12()),
    );
    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut cur_10)).offset((0) as isize)) =
        (('x' as i32) as libc::c_char);
    libc::printf(
        (c"%c %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut buf_9))[(1) as usize] as i32),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut arr_6))[(1) as usize]),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    __init_head_0();
    __init_other_1();
    __init_lf_3();
    __init_self_5();
    __init_rs_7();
    __init_loc_13();
    std::cell::LazyCell::force(&*&raw const head_0);
    std::cell::LazyCell::force(&*&raw const other_1);
    std::cell::LazyCell::force(&*&raw const rt_4);
    std::cell::LazyCell::force(&*&raw const lf_3);
    std::cell::LazyCell::force(&*&raw const self_5);
    std::cell::LazyCell::force(&*&raw const arr_6);
    std::cell::LazyCell::force(&*&raw const rs_7);
    std::cell::LazyCell::force(&*&raw const sz_8);
    std::cell::LazyCell::force(&*&raw const buf_9);
    std::cell::LazyCell::force(&*&raw const cur_10);
}
