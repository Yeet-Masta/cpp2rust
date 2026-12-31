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
pub struct re_pattern_buffer {
    pub buffer: *mut re_dfa_t,
    pub allocated: u64,
    pub used: u64,
    pub syntax: u64,
    pub fastmap: *mut libc::c_char,
    pub translate: *mut u8,
    pub re_nsub: usize,
    __bits0: [u8; 1],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct regmatch_t {
    pub rm_so: i32,
    pub rm_eo: i32,
}
pub unsafe fn on_error_0(mut path: *const libc::c_char, mut e: i32) -> i32 {
    libc::printf(
        (c"%s %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (path),
        (((e) == (libc::EACCES)) as i32),
    );
    return 0;
}
pub unsafe fn regexes_1() {
    let mut r: re_pattern_buffer = <re_pattern_buffer>::default();
    let mut m: [regmatch_t; 3] = [<regmatch_t>::default(); 3];
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (regcomp_foreign(
            (&mut r as *mut re_pattern_buffer),
            (c"([a-z]+)=([0-9]+)".as_ptr().cast_mut()).cast_const(),
            1,
        )),
    );
    libc::printf(
        (c"%zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r.re_nsub),
    );
    let mut s: *const libc::c_char = (c"  key=42; other=7".as_ptr().cast_mut()).cast_const();
    'loop_: while ((regexec_foreign(
        (&mut r as *mut re_pattern_buffer).cast_const(),
        s,
        3_usize,
        m.as_mut_ptr(),
        0,
    )) == (0))
    {
        libc::printf(
            (c"[%.*s|%.*s]\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (((m[(1) as usize].rm_eo) - (m[(1) as usize].rm_so)) as i32),
            (s.offset((m[(1) as usize].rm_so) as isize)),
            (((m[(2) as usize].rm_eo) - (m[(2) as usize].rm_so)) as i32),
            (s.offset((m[(2) as usize].rm_so) as isize)),
        );
        s = (s).wrapping_add(m[(0) as usize].rm_eo as usize);
    }
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((regexec_foreign(
            (&mut r as *mut re_pattern_buffer).cast_const(),
            (c"none".as_ptr().cast_mut()).cast_const(),
            0_usize,
            std::ptr::null_mut(),
            0,
        )) == (1_i32)) as i32),
    );
    regfree_foreign((&mut r as *mut re_pattern_buffer));
    let mut b: [libc::c_char; 64] = [(0 as libc::c_char); 64];
    let mut e: i32 = regcomp_foreign(
        (&mut r as *mut re_pattern_buffer),
        (c"(".as_ptr().cast_mut()).cast_const(),
        1,
    );
    let mut n: usize = ({
        let ___errbuf: *mut libc::c_char = b.as_mut_ptr();
        let ___errbuf_size: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
        regerror_foreign(
            e,
            (&mut r as *mut re_pattern_buffer).cast_const(),
            ___errbuf,
            ___errbuf_size,
        )
    });
    libc::printf(
        (c"%d %s %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((e) == (8_i32)) as i32),
        (b.as_mut_ptr()),
        (n),
    );
}
pub unsafe fn maps_2() {
    let mut name: [libc::c_char; 15] = std::mem::transmute(*b"/tmp/mapXXXXXX\0");
    let mut fd: i32 = libc::mkstemp((name.as_mut_ptr()));
    if ((libc::write(
        (fd),
        (c"hello world".as_ptr().cast_mut() as *const ::libc::c_void),
        (11_usize),
    )) != (11_isize))
    {
        return;
    }
    let mut p: *mut libc::c_char = (libc::mmap(
        (0 as *mut ::libc::c_void) as *mut ::libc::c_void,
        11_usize as usize,
        ((1) | (2)) as i32,
        1 as i32,
        fd as i32,
        (0 as ::libc::off_t) as i64,
    ) as *mut libc::c_char);
    libc::printf(
        (c"%d %.5s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((p) != ((-1_i32 as *mut ::libc::c_void) as *mut libc::c_char)) as i32),
        (p),
    );
    (*p.offset((0) as isize)) = (('J' as i32) as libc::c_char);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::msync(
            (p as *mut ::libc::c_void) as *mut ::libc::c_void,
            11_usize as usize,
            4 as i32,
        )),
    );
    let mut b: [libc::c_char; 12] = [(0 as libc::c_char); 12];
    libc::printf(
        (c"%zd %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::pread(
            fd as i32,
            (b.as_mut_ptr() as *mut ::libc::c_void) as *mut ::libc::c_void,
            11_usize as usize,
            (0 as ::libc::off_t) as i64,
        )),
        (b.as_mut_ptr()),
    );
    {
        let mut __tmp_0 = { (p.offset((6) as isize) as *mut ::libc::c_void) };
        if (5_usize) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (c"earth".as_ptr().cast_mut() as *const ::libc::c_void),
                (__tmp_0),
                (5_usize),
            )
        }
        (__tmp_0)
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::munmap(
            (p as *mut ::libc::c_void) as *mut ::libc::c_void,
            11_usize as usize,
        )),
    );
    libc::printf(
        (c"%zd %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::pread(
            fd as i32,
            (b.as_mut_ptr() as *mut ::libc::c_void) as *mut ::libc::c_void,
            11_usize as usize,
            (0 as ::libc::off_t) as i64,
        )),
        (b.as_mut_ptr()),
    );
    let mut q: *const libc::c_char = (libc::mmap(
        (0 as *mut ::libc::c_void) as *mut ::libc::c_void,
        5_usize as usize,
        1 as i32,
        2 as i32,
        fd as i32,
        (0 as ::libc::off_t) as i64,
    ) as *const libc::c_char);
    libc::printf(
        (c"%.5s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (q),
    );
    libc::munmap(
        (q as *mut ::libc::c_void) as *mut ::libc::c_void,
        5_usize as usize,
    );
    let mut a: *mut i32 = (libc::mmap(
        (0 as *mut ::libc::c_void) as *mut ::libc::c_void,
        (((4096) * (2)) as usize) as usize,
        ((1) | (2)) as i32,
        ((2) | (32)) as i32,
        -1_i32 as i32,
        (0 as ::libc::off_t) as i64,
    ) as *mut i32);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2048)) {
            'for_body: {
                (*a.offset((i) as isize)) += i;
            }
            i.postfix_inc();
        }
    }
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*a.offset((2047) as isize)),
        ((((a as u64) & (4095_u64)) == (0_u64)) as i32),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::mprotect(
            (a as *mut ::libc::c_void) as *mut ::libc::c_void,
            4096_usize as usize,
            1 as i32,
        )),
    );
    libc::munmap(
        (a as *mut ::libc::c_void) as *mut ::libc::c_void,
        8192_usize as usize,
    );
    let mut f: *mut ::libc::c_void = libc::mmap(
        (0 as *mut ::libc::c_void) as *mut ::libc::c_void,
        0_usize as usize,
        1 as i32,
        2 as i32,
        fd as i32,
        (0 as ::libc::off_t) as i64,
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((f) == (-1_i32 as *mut ::libc::c_void)) as i32),
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EINVAL)) as i32),
    );
    libc::close((fd));
    libc::unlink(((name.as_mut_ptr()).cast_const()));
}
pub unsafe fn processes_3() {
    let mut __literal0: [*mut libc::c_char; 2] = [std::ptr::null_mut(); 2];
    libc::fflush((c_stdout()));
    let mut st: i32 = 0_i32;
    let mut pid: i32 = fork_foreign();
    if ((pid) == (0)) {
        let mut args: [*mut libc::c_char; 5] = [
            c"sh".as_ptr().cast_mut(),
            c"-c".as_ptr().cast_mut(),
            c"echo $0 $X; exit 3".as_ptr().cast_mut(),
            c"zero".as_ptr().cast_mut(),
            std::ptr::null_mut(),
        ];
        libc::setenv(
            ((c"X".as_ptr().cast_mut()).cast_const()),
            ((c"env".as_ptr().cast_mut()).cast_const()),
            (1),
        );
        libc::execvp(
            ((c"sh".as_ptr().cast_mut()).cast_const()),
            ((args.as_mut_ptr()).cast_const()).cast(),
        );
        libcc2rs::cpp2rust_quick_exit((9));
    }
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libc::waitpid(pid as i32, (&mut st as *mut i32) as *mut i32, 0 as i32)) == (pid))
            as i32),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((((st) & (127)) == (0)) as i32),
        (((st) & (65280)) >> (8)),
    );
    libc::fflush((c_stdout()));
    let mut p: [i32; 2] = [0_i32; 2];
    if (libc::pipe2(p.as_mut_ptr() as *mut i32, ::libc::O_CLOEXEC as i32) != 0) {
        return;
    }
    if ((fork_foreign()) == (0)) {
        libc::dup2((p[(1) as usize]), (1));
        libcc2rs::unsafe_exec::execl(
            ((c"/bin/echo".as_ptr().cast_mut()).cast_const()),
            ((c"echo".as_ptr().cast_mut()).cast_const()),
            &Box::<[VaArg]>::from([
                (c"a".as_ptr().cast_mut()).into(),
                (c"b".as_ptr().cast_mut()).into(),
                ((0 as *mut ::libc::c_void) as *mut libc::c_char).into(),
            ]),
            false,
            false,
        );
        libcc2rs::cpp2rust_quick_exit((9));
    }
    libc::close((p[(1) as usize]));
    let mut b: [libc::c_char; 16] = [(0 as libc::c_char); 16];
    let mut n: isize = libc::read(
        (p[(0) as usize]),
        (b.as_mut_ptr() as *mut ::libc::c_void),
        (16_usize),
    );
    libc::printf(
        (c"%.*s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (n as i32),
        (b.as_mut_ptr()),
    );
    libc::wait((&mut st as *mut i32) as *mut i32);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (st),
    );
    libc::fflush((c_stdout()));
    libc::close((p[(0) as usize]));
    if ((fork_foreign()) == (0)) {
        let mut env: [*mut libc::c_char; 2] = [c"Y=why".as_ptr().cast_mut(), std::ptr::null_mut()];
        libcc2rs::unsafe_exec::execl(
            ((c"/bin/sh".as_ptr().cast_mut()).cast_const()),
            ((c"sh".as_ptr().cast_mut()).cast_const()),
            &Box::<[VaArg]>::from([
                (c"-c".as_ptr().cast_mut()).into(),
                (c"echo $Y$X".as_ptr().cast_mut()).into(),
                (0 as *mut ::libc::c_void).into(),
                (env.as_mut_ptr()).into(),
            ]),
            false,
            true,
        );
        libcc2rs::cpp2rust_quick_exit((9));
    }
    libc::wait(std::ptr::null_mut() as *mut i32);
    if ((fork_foreign()) == (0)) {
        libc::kill((libc::getpid()), (9));
    }
    libc::wait((&mut st as *mut i32) as *mut i32);
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((((((((st) & (127)) + (1)) as i8) as i32) >> (1)) > (0)) as i32),
        ((st) & (127)),
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::wait(std::ptr::null_mut() as *mut i32)),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ECHILD)) as i32),
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::execv(
            ((c"/nonexistent".as_ptr().cast_mut()).cast_const()),
            (((*{
                __literal0 = [c"x".as_ptr().cast_mut(), std::ptr::null_mut()];
                (&mut __literal0 as *mut [*mut libc::c_char; 2])
            })
            .as_mut_ptr())
            .cast_const())
            .cast(),
        )),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ENOENT)) as i32),
    );
}
pub unsafe fn globs_4() {
    let mut dir: [libc::c_char; 16] = std::mem::transmute(*b"/tmp/globXXXXXX\0");
    if !(!(libc::mkdtemp((dir.as_mut_ptr()))).is_null()) {
        return;
    }
    let mut d: i32 = libc::open(
        (dir.as_mut_ptr()).cast_const() as *const i8,
        ((::libc::O_RDONLY) | (65536)) as i32,
    );
    let mut names: [*const libc::c_char; 3] = [
        (c"b.c".as_ptr().cast_mut()).cast_const(),
        (c"a.c".as_ptr().cast_mut()).cast_const(),
        (c"x.h".as_ptr().cast_mut()).cast_const(),
    ];
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                libc::close(
                    (libc::openat(
                        (d),
                        (names[(i) as usize]),
                        ((::libc::O_CREAT) | (::libc::O_WRONLY)),
                        Box::<[VaArg]>::from([(420).into()])
                            .first()
                            .map_or(0, i32::get),
                    )),
                );
            }
            i.postfix_inc();
        }
    }
    let mut s: ::libc::stat = std::mem::zeroed();
    libc::printf(
        (c"%d %lld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::fstatat(
            d as i32,
            (c"a.c".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (&mut s as *mut ::libc::stat) as *mut ::libc::stat,
            0 as i32,
        )),
        (s.st_size as i64),
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::fstatat(
            d as i32,
            (c"zz".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (&mut s as *mut ::libc::stat) as *mut ::libc::stat,
            0 as i32,
        )),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ENOENT)) as i32),
    );
    let mut pat: [libc::c_char; 64] = [(0 as libc::c_char); 64];
    libc::snprintf(
        pat.as_mut_ptr() as *mut libc::c_char,
        64_usize as usize,
        (c"%s/*.c".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (dir.as_mut_ptr()),
    );
    let mut g: ::libc::glob_t = std::mem::zeroed();
    g.gl_offs = 1_usize;
    libc::printf(
        (c"%d %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::glob(
            ((pat.as_mut_ptr()).cast_const()),
            ((1) << (3)),
            std::mem::transmute::<
                Option<unsafe fn(*const libc::c_char, i32) -> i32>,
                Option<extern "C" fn(*const libc::c_char, i32) -> i32>,
            >((Some(on_error_0 as unsafe fn(*const libc::c_char, i32) -> i32))),
            (&mut g as *mut ::libc::glob_t),
        )),
        (g.gl_pathc),
    );
    libc::snprintf(
        pat.as_mut_ptr() as *mut libc::c_char,
        64_usize as usize,
        (c"%s/*.h".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (dir.as_mut_ptr()),
    );
    libc::printf(
        (c"%d %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::glob(
            ((pat.as_mut_ptr()).cast_const()),
            (((1) << (5)) | ((1) << (3))),
            std::mem::transmute::<
                Option<unsafe fn(*const libc::c_char, i32) -> i32>,
                Option<extern "C" fn(*const libc::c_char, i32) -> i32>,
            >((None)),
            (&mut g as *mut ::libc::glob_t),
        )),
        (g.gl_pathc),
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (g.gl_pathc)) {
            'for_body: {
                libc::printf(
                    (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    (libc::strrchr(
                        ((*g.gl_pathv.offset(((i).wrapping_add(1_usize)) as isize)).cast_const()),
                        ('/' as i32),
                    )),
                );
            }
            i.postfix_inc();
        }
    }
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((*g.gl_pathv.offset((0) as isize)).is_null()) as i32),
        (((*g.gl_pathv.offset((4) as isize)).is_null()) as i32),
    );
    libc::globfree((&mut g as *mut ::libc::glob_t));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libc::glob(
            ((c"/nonexistent*".as_ptr().cast_mut()).cast_const()),
            (0),
            std::mem::transmute::<
                Option<unsafe fn(*const libc::c_char, i32) -> i32>,
                Option<extern "C" fn(*const libc::c_char, i32) -> i32>,
            >((None)),
            (&mut g as *mut ::libc::glob_t),
        )) == (3)) as i32),
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                unlinkat_foreign(d, names[(i) as usize], 0);
            }
            i.postfix_inc();
        }
    }
    libc::close((d));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::rmdir(((dir.as_mut_ptr()).cast_const()))),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    regexes_1();
    maps_2();
    globs_4();
    processes_3();
    return 0;
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct re_dfa_t;
::libcc2rs::foreign_function_unsafe!(regcomp_foreign = regcomp(a0: *mut re_pattern_buffer , a1: *const libc::c_char , a2: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(regexec_foreign = regexec(a0: *const re_pattern_buffer , a1: *const libc::c_char , a2: usize , a3: *mut regmatch_t , a4: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(regfree_foreign = regfree(a0: *mut re_pattern_buffer , ) -> ());
::libcc2rs::foreign_function_unsafe!(regerror_foreign = regerror(a0: i32 , a1: *const re_pattern_buffer , a2: *mut libc::c_char , a3: usize , ) -> usize );
::libcc2rs::foreign_function_unsafe!(fork_foreign = fork() -> i32 );
::libcc2rs::foreign_function_unsafe!(unlinkat_foreign = unlinkat(a0: i32 , a1: *const libc::c_char , a2: i32 , ) -> i32 );
pub unsafe fn __cpp2rust_init_globals() {}
