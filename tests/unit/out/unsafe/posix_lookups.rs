#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn cmp_0(mut a: *const ::libc::c_void, mut b: *const ::libc::c_void) -> i32 {
    return ((*(a as *const i32)) - (*(b as *const i32)));
}
pub unsafe fn show_1(mut node: *const ::libc::c_void, mut v: u32, mut depth: i32) {
    if (((v) == ((1_i32) as u32)) || ((v) == ((3_i32) as u32))) {
        libc::printf(
            (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (*(*(node as *const *mut i32))),
        );
    };
}
pub unsafe fn drop_2(mut p: *mut ::libc::c_void) {
    c_free((p));
}
pub unsafe fn trees_3() {
    let mut root: *mut ::libc::c_void = (0 as *mut ::libc::c_void);
    let mut keys: [i32; 5] = [5, 2, 9, 2, 7];
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (5)) {
            'for_body: {
                let mut k: *mut i32 = (c_malloc((::std::mem::size_of::<i32>())) as *mut i32);
                (*k) = keys[(i) as usize];
                let mut n: *mut *mut i32 = (libcc2rs::tsearch(
                    (k as *const ::libc::c_void),
                    (&mut root as *mut *mut ::libc::c_void),
                    std::mem::transmute::<
                        Option<unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32>,
                        Option<
                            unsafe extern "C" fn(
                                *const ::libc::c_void,
                                *const ::libc::c_void,
                            ) -> i32,
                        >,
                    >(
                        (Some(
                            cmp_0 as unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32,
                        )),
                    ),
                ) as *mut *mut i32);
                if ((*n) != (k)) {
                    libc::printf(
                        (c"dup %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                        (*(*n)),
                    );
                    c_free((k as *mut ::libc::c_void));
                }
            }
            i.postfix_inc();
        }
    }
    libcc2rs::twalk(
        ((root).cast_const()),
        std::mem::transmute::<
            Option<unsafe fn(*const ::libc::c_void, u32, i32)>,
            Option<unsafe extern "C" fn(*const ::libc::c_void, u32, i32)>,
        >((Some(show_1 as unsafe fn(*const ::libc::c_void, u32, i32)))),
    );
    libc::puts(((c"".as_ptr().cast_mut()).cast_const()));
    let mut x: i32 = 9;
    let mut f: *mut *mut i32 = (libcc2rs::tfind(
        ((&mut x as *mut i32) as *const ::libc::c_void),
        ((&mut root as *mut *mut ::libc::c_void).cast_const()),
        std::mem::transmute::<
            Option<unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32>,
            Option<unsafe extern "C" fn(*const ::libc::c_void, *const ::libc::c_void) -> i32>,
        >((Some(cmp_0 as unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32))),
    ) as *mut *mut i32);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (if !(f).is_null() { (*(*f)) } else { -1_i32 }),
    );
    let mut old: *mut i32 = (*f);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((!((libcc2rs::tdelete(
            ((&mut x as *mut i32) as *const ::libc::c_void),
            (&mut root as *mut *mut ::libc::c_void),
            std::mem::transmute::<
                Option<unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32>,
                Option<unsafe extern "C" fn(*const ::libc::c_void, *const ::libc::c_void) -> i32>,
            >(
                (Some(cmp_0 as unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32))
            ),
        ))
        .is_null())) as i32),
    );
    c_free((old as *mut ::libc::c_void));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libcc2rs::tfind(
            ((&mut x as *mut i32) as *const ::libc::c_void),
            ((&mut root as *mut *mut ::libc::c_void).cast_const()),
            std::mem::transmute::<
                Option<unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32>,
                Option<unsafe extern "C" fn(*const ::libc::c_void, *const ::libc::c_void) -> i32>,
            >(
                (Some(cmp_0 as unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32))
            ),
        ))
        .is_null()) as i32),
    );
    libcc2rs::twalk(
        ((root).cast_const()),
        std::mem::transmute::<
            Option<unsafe fn(*const ::libc::c_void, u32, i32)>,
            Option<unsafe extern "C" fn(*const ::libc::c_void, u32, i32)>,
        >((Some(show_1 as unsafe fn(*const ::libc::c_void, u32, i32)))),
    );
    libc::puts(((c"".as_ptr().cast_mut()).cast_const()));
    libcc2rs::tdestroy(
        (root),
        std::mem::transmute::<
            Option<unsafe fn(*mut ::libc::c_void)>,
            Option<unsafe extern "C" fn(*mut ::libc::c_void)>,
        >((Some(drop_2 as unsafe fn(*mut ::libc::c_void)))),
    );
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct node {
    pub next: *mut node,
    pub prev: *mut node,
    pub v: i32,
}
pub unsafe fn lists_4() {
    let mut a: node = node {
        next: std::ptr::null_mut(),
        prev: std::ptr::null_mut(),
        v: 1,
    };
    let mut b: node = node {
        next: std::ptr::null_mut(),
        prev: std::ptr::null_mut(),
        v: 2,
    };
    let mut c: node = node {
        next: std::ptr::null_mut(),
        prev: std::ptr::null_mut(),
        v: 3,
    };
    libcc2rs::insque(
        ((&mut a as *mut node) as *mut ::libc::c_void),
        (0 as *mut ::libc::c_void),
    );
    libcc2rs::insque(
        ((&mut c as *mut node) as *mut ::libc::c_void),
        ((&mut a as *mut node) as *mut ::libc::c_void),
    );
    libcc2rs::insque(
        ((&mut b as *mut node) as *mut ::libc::c_void),
        ((&mut a as *mut node) as *mut ::libc::c_void),
    );
    {
        let mut n: *mut node = (&mut a as *mut node);
        'loop_: while !(n).is_null() {
            'for_body: {
                libc::printf(
                    (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    ((*n).v),
                );
            }
            n = (*n).next;
        }
    }
    libcc2rs::remque(((&mut b as *mut node) as *mut ::libc::c_void));
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*a.next).v),
        ((*c.prev).v),
    );
}
pub unsafe fn tables_5() {
    let mut names: [*mut libc::c_char; 3] = [
        c"one".as_ptr().cast_mut(),
        c"two".as_ptr().cast_mut(),
        c"three".as_ptr().cast_mut(),
    ];
    libcc2rs::hcreate((10_usize));
    {
        let mut i: i64 = 0_i64;
        'loop_: while ((i) < (3_i64)) {
            'for_body: {
                let mut e: libcc2rs::Entry = ({
                    let mut __record: libcc2rs::Entry = libcc2rs::Entry {
                        key: std::ptr::null_mut(),
                        data: std::ptr::null_mut(),
                    };
                    __record.key = names[(i) as usize];
                    __record.data = (((i) + (1_i64)) as *mut ::libc::c_void);
                    __record
                });
                if !(!(libcc2rs::hsearch((e), (1_u32))).is_null()) {
                    libc::puts(((c"full".as_ptr().cast_mut()).cast_const()));
                }
            }
            i.postfix_inc();
        }
    }
    let mut q: libcc2rs::Entry = ({
        let mut __record: libcc2rs::Entry = libcc2rs::Entry {
            key: std::ptr::null_mut(),
            data: std::ptr::null_mut(),
        };
        __record.key = c"two".as_ptr().cast_mut();
        __record.data = (0 as *mut ::libc::c_void);
        __record
    });
    let mut r: *mut libcc2rs::Entry = libcc2rs::hsearch((q), (0_u32));
    libc::printf(
        (c"%s %ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*r).key),
        ((*r).data as i64),
    );
    q.key = c"four".as_ptr().cast_mut();
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libcc2rs::hsearch((q), (0_u32))).is_null()) as i32),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ESRCH)) as i32),
    );
    libcc2rs::hdestroy();
}
pub unsafe fn only_txt_6(mut d: *const ::libc::dirent) -> i32 {
    let mut e: *const libc::c_char =
        (libc::strrchr(((*d).d_name.as_ptr()), ('.' as i32))).cast_const();
    return (((!(e).is_null())
        && (!(libc::strcmp((e), ((c".txt".as_ptr().cast_mut()).cast_const())) != 0)))
        as i32);
}
pub unsafe fn reverse_7(
    mut a: *mut *const ::libc::dirent,
    mut b: *mut *const ::libc::dirent,
) -> i32 {
    return libc::strcmp(((*(*b)).d_name.as_ptr()), ((*(*a)).d_name.as_ptr()));
}
pub unsafe fn dirs_8() {
    let mut dir: [libc::c_char; 15] = std::mem::transmute(*b"/tmp/dirXXXXXX\0");
    if ((!(!(libc::mkdtemp((dir.as_mut_ptr()))).is_null()))
        || (libc::chdir(((dir.as_mut_ptr()).cast_const())) != 0))
    {
        return;
    }
    let mut n: [*const libc::c_char; 3] = [
        (c"b.txt".as_ptr().cast_mut()).cast_const(),
        (c"a.txt".as_ptr().cast_mut()).cast_const(),
        (c"c.log".as_ptr().cast_mut()).cast_const(),
    ];
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                libc::close((libc::creat(n[(i) as usize] as *const libc::c_char, 384_u32 as u32)));
            }
            i.postfix_inc();
        }
    }
    let mut l: *mut *mut ::libc::dirent = std::ptr::null_mut();
    let mut k: i32 = libcc2rs::unsafe_dirent::scandir(
        ((c".".as_ptr().cast_mut()).cast_const()),
        (&mut l as *mut *mut *mut ::libc::dirent),
        std::mem::transmute::<
            Option<unsafe fn(*const ::libc::dirent) -> i32>,
            Option<extern "C" fn(*const ::libc::dirent) -> i32>,
        >((Some(only_txt_6 as unsafe fn(*const ::libc::dirent) -> i32))),
        std::mem::transmute::<
            Option<unsafe fn(*mut *const ::libc::dirent, *mut *const ::libc::dirent) -> i32>,
            Option<extern "C" fn(*mut *const ::libc::dirent, *mut *const ::libc::dirent) -> i32>,
        >(
            (Some(
                alphasort_pointer_9
                    as unsafe fn(*mut *const ::libc::dirent, *mut *const ::libc::dirent) -> i32,
            )),
        ),
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (k)) {
            'for_body: {
                libc::printf(
                    (c"%s ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    ((*(*l.offset((i) as isize))).d_name.as_mut_ptr()),
                );
                c_free(((*l.offset((i) as isize)) as *mut ::libc::c_void));
            }
            i.postfix_inc();
        }
    }
    c_free((l as *mut ::libc::c_void));
    libc::puts(((c"".as_ptr().cast_mut()).cast_const()));
    k = libcc2rs::unsafe_dirent::scandir(
        ((c".".as_ptr().cast_mut()).cast_const()),
        (&mut l as *mut *mut *mut ::libc::dirent),
        std::mem::transmute::<
            Option<unsafe fn(*const ::libc::dirent) -> i32>,
            Option<extern "C" fn(*const ::libc::dirent) -> i32>,
        >((Some(only_txt_6 as unsafe fn(*const ::libc::dirent) -> i32))),
        std::mem::transmute::<
            Option<unsafe fn(*mut *const ::libc::dirent, *mut *const ::libc::dirent) -> i32>,
            Option<extern "C" fn(*mut *const ::libc::dirent, *mut *const ::libc::dirent) -> i32>,
        >(
            (Some(
                reverse_7
                    as unsafe fn(*mut *const ::libc::dirent, *mut *const ::libc::dirent) -> i32,
            )),
        ),
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (k)) {
            'for_body: {
                libc::printf(
                    (c"%s ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    ((*(*l.offset((i) as isize))).d_name.as_mut_ptr()),
                );
                c_free(((*l.offset((i) as isize)) as *mut ::libc::c_void));
            }
            i.postfix_inc();
        }
    }
    c_free((l as *mut ::libc::c_void));
    k = libcc2rs::unsafe_dirent::scandir(
        ((c".".as_ptr().cast_mut()).cast_const()),
        (&mut l as *mut *mut *mut ::libc::dirent),
        std::mem::transmute::<
            Option<unsafe fn(*const ::libc::dirent) -> i32>,
            Option<extern "C" fn(*const ::libc::dirent) -> i32>,
        >((None)),
        std::mem::transmute::<
            Option<unsafe fn(*mut *const ::libc::dirent, *mut *const ::libc::dirent) -> i32>,
            Option<extern "C" fn(*mut *const ::libc::dirent, *mut *const ::libc::dirent) -> i32>,
        >(
            (Some(
                alphasort_pointer_9
                    as unsafe fn(*mut *const ::libc::dirent, *mut *const ::libc::dirent) -> i32,
            )),
        ),
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (k),
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (k)) {
            'for_body: {
                c_free(((*l.offset((i) as isize)) as *mut ::libc::c_void));
            }
            i.postfix_inc();
        }
    }
    c_free((l as *mut ::libc::c_void));
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libcc2rs::unsafe_dirent::scandir(
            ((c"/nonexistent".as_ptr().cast_mut()).cast_const()),
            (&mut l as *mut *mut *mut ::libc::dirent),
            std::mem::transmute::<
                Option<unsafe fn(*const ::libc::dirent) -> i32>,
                Option<extern "C" fn(*const ::libc::dirent) -> i32>,
            >((None)),
            std::mem::transmute::<
                Option<unsafe fn(*mut *const ::libc::dirent, *mut *const ::libc::dirent) -> i32>,
                Option<
                    extern "C" fn(*mut *const ::libc::dirent, *mut *const ::libc::dirent) -> i32,
                >,
            >((None)),
        )),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ENOENT)) as i32),
    );
    let mut d: *mut ::libc::DIR = libc::opendir(((c".".as_ptr().cast_mut()).cast_const()));
    let mut c: i32 = 0;
    'loop_: while !(libc::readdir((d))).is_null() {
        c.postfix_inc();
    }
    libc::rewinddir(d as *mut ::libc::DIR);
    'loop_: while !(libc::readdir((d))).is_null() {
        c.postfix_inc();
    }
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c),
    );
    libc::closedir((d));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                libc::unlink((n[(i) as usize]));
            }
            i.postfix_inc();
        }
    }
    if (libc::chdir(((c"/".as_ptr().cast_mut()).cast_const())) != 0) {
        return;
    }
    libc::rmdir(((dir.as_mut_ptr()).cast_const()));
}
pub unsafe fn users_10() {
    let mut g: *mut ::libc::group = libc::getgrgid(0_u32 as u32);
    libc::printf(
        (c"%s %u %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*g).gr_name),
        ((*g).gr_gid),
        ((!(((*g).gr_mem).is_null())) as i32),
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*libc::getgrnam((c"root".as_ptr().cast_mut()).cast_const() as *const libc::c_char))
            .gr_gid),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libc::getgrnam(
            (c"no-such-group".as_ptr().cast_mut()).cast_const() as *const libc::c_char
        ))
        .is_null()) as i32),
    );
    libc::printf(
        (c"%s ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*libc::getpwnam((c"root".as_ptr().cast_mut()).cast_const() as *const libc::c_char))
            .pw_dir),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libc::getpwnam(
            (c"no-such-user".as_ptr().cast_mut()).cast_const() as *const libc::c_char
        ))
        .is_null()) as i32),
    );
    let mut gs: [u32; 64] = [0_u32; 64];
    let mut n: i32 = libc::getgroups(0 as i32, std::ptr::null_mut() as *mut u32);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((n) == (libc::getgroups(64 as i32, gs.as_mut_ptr() as *mut u32))) as i32),
    );
}
pub unsafe fn strings_11() {
    let mut b: [libc::c_char; 8] = [(0 as libc::c_char); 8];
    libc::printf(
        (c"%zu %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libcc2rs::unsafe_cstring::strlcpy(
            (b.as_mut_ptr()),
            ((c"abcdefghij".as_ptr().cast_mut()).cast_const()),
            (::std::mem::size_of::<[libc::c_char; 8]>()),
        )),
        (b.as_mut_ptr()),
    );
    libc::strcpy((b.as_mut_ptr()), ((c"ab".as_ptr().cast_mut()).cast_const()));
    libc::printf(
        (c"%zu %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libcc2rs::unsafe_cstring::strlcat(
            (b.as_mut_ptr()),
            ((c"cdefghij".as_ptr().cast_mut()).cast_const()),
            (::std::mem::size_of::<[libc::c_char; 8]>()),
        )),
        (b.as_mut_ptr()),
    );
    let mut p: i32 = 0_i32;
    let mut s: i32 = 0_i32;
    let mut t: [libc::c_char; 32] = [(0 as libc::c_char); 32];
    libc::strcpy(
        (t.as_mut_ptr()),
        ((libcc2rs::unsafe_stdlib::ecvt(
            (-3.14159_f64),
            (4),
            (&mut p as *mut i32),
            (&mut s as *mut i32),
        ))
        .cast_const()),
    );
    libc::printf(
        (c"%s %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (t.as_mut_ptr()),
        (p),
        (((s) != (0)) as i32),
    );
    libc::strcpy(
        (t.as_mut_ptr()),
        ((libcc2rs::unsafe_stdlib::fcvt(
            (1234.5_f64),
            (2),
            (&mut p as *mut i32),
            (&mut s as *mut i32),
        ))
        .cast_const()),
    );
    libc::printf(
        (c"%s %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (t.as_mut_ptr()),
        (p),
        (s),
    );
    libc::printf(
        (c"%s %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libcc2rs::unsafe_stdlib::gcvt((0.1_f64), (6), (t.as_mut_ptr()))),
        (c"x".as_ptr().cast_mut()),
    );
    libc::putenv(((*std::cell::LazyCell::force_mut(&mut *&raw mut e_12)).as_mut_ptr()));
    libc::printf(
        (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::getenv(((c"PV".as_ptr().cast_mut()).cast_const()))),
    );
    libc::putenv((c"PV".as_ptr().cast_mut()));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libc::getenv(((c"PV".as_ptr().cast_mut()).cast_const()))).is_null()) as i32),
    );
    let mut o: [libc::c_char; 17] = std::mem::transmute(*b"ro,size=10,bad=1\0");
    let mut op: *mut libc::c_char = o.as_mut_ptr();
    let mut v: *mut libc::c_char = std::ptr::null_mut();
    let tk: [*mut libc::c_char; 3] = [
        c"ro".as_ptr().cast_mut(),
        c"size".as_ptr().cast_mut(),
        std::ptr::null_mut(),
    ];
    'loop_: while ((*op) != 0) {
        let mut i: i32 = libcc2rs::unsafe_stdlib::getsubopt(
            (&mut op as *mut *mut libc::c_char),
            (tk.as_ptr()),
            (&mut v as *mut *mut libc::c_char),
        );
        libc::printf(
            (c"%d %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (i),
            (if !(v).is_null() {
                v
            } else {
                c"-".as_ptr().cast_mut()
            }),
        );
    }
}
static mut e_12: std::cell::LazyCell<[libc::c_char; 7]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"PV=1=2\0") });
pub unsafe fn system__13() {
    let mut b: [libc::c_char; 64] = [(0 as libc::c_char); 64];
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((((libc::ttyname(0 as i32)).is_null()) || (true)) as i32),
    );
    libc::printf(
        (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libcc2rs::unsafe_unistd::ctermid((b.as_mut_ptr()))),
    );
    libc::printf(
        (c"%d %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libc::confstr(
            (0_i32) as i32,
            b.as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
        )) == ((libc::strlen(((b.as_mut_ptr()).cast_const()))).wrapping_add(1_usize)))
            as i32),
        (b.as_mut_ptr()),
    );
    let mut cwd: *mut libc::c_char = libcc2rs::unsafe_unistd::get_current_dir_name();
    libc::printf(
        (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (cwd),
    );
    c_free((cwd as *mut ::libc::c_void));
    let mut r: [u8; 16] = [0_u8; 16];
    libc::printf(
        (c"%zd %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::getrandom(
            (r.as_mut_ptr() as *mut ::libc::c_void) as *mut ::libc::c_void,
            16_usize as usize,
            0_u32 as u32,
        )),
        (libc::getentropy(
            (r.as_mut_ptr() as *mut ::libc::c_void) as *mut ::libc::c_void,
            16_usize as usize,
        )),
    );
    libc::openlog(
        ((c"probe".as_ptr().cast_mut()).cast_const()),
        (1),
        ((1) << (3)),
    );
    libcc2rs::unsafe_syslog::syslog(
        (6),
        ((c"%s %d %m".as_ptr().cast_mut()).cast_const()),
        Box::<[VaArg]>::from([(c"x".as_ptr().cast_mut()).into(), (3).into()]).iter(),
    );
    closelog_foreign();
    let mut fd: i32 = libc::open(
        (c"/dev/null".as_ptr().cast_mut()).cast_const() as *const i8,
        ::libc::O_RDWR as i32,
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::dup3(fd as i32, 20 as i32, ::libc::O_CLOEXEC as i32)),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::fcntl(20 as i32, 1 as i32)),
    );
    libc::close((20));
    libc::close((fd));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    trees_3();
    lists_4();
    tables_5();
    dirs_8();
    users_10();
    strings_11();
    system__13();
    return 0;
}
pub unsafe fn alphasort_pointer_9(
    mut arg0: *mut *const ::libc::dirent,
    mut arg1: *mut *const ::libc::dirent,
) -> i32 {
    return libcc2rs::unsafe_dirent::alphasort((arg0), (arg1));
}
::libcc2rs::foreign_function_unsafe!(closelog_foreign = closelog() -> ());
pub unsafe fn __cpp2rust_init_globals() {}
