#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn done_0(mut status: i32, mut arg: *mut ::libc::c_void) {
    libc::printf(
        (c"exit %d %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (status),
        (arg as *mut libc::c_char),
    );
    libc::fflush((c_stdout()));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut d: *mut ::libc::DIR = libc::opendir(((c"/".as_ptr().cast_mut()).cast_const()));
    let mut a: ::libc::stat = std::mem::zeroed();
    let mut b: ::libc::stat = std::mem::zeroed();
    libc::fstat((dirfd_foreign(d)), (&mut a as *mut ::libc::stat));
    libc::stat(
        ((c"/".as_ptr().cast_mut()).cast_const()),
        (&mut b as *mut ::libc::stat),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((a.st_ino) == (b.st_ino)) as i32),
    );
    libc::closedir((d));
    let mut page: usize = ((libc::sysconf((30_i32))) as usize);
    let mut m: *mut libc::c_char = (libc::mmap(
        std::ptr::null_mut() as *mut ::libc::c_void,
        page as usize,
        ((1) | (2)) as i32,
        ((2) | (32)) as i32,
        -1_i32 as i32,
        (0 as ::libc::off_t) as i64,
    ) as *mut libc::c_char);
    libc::strcpy((m), ((c"hello".as_ptr().cast_mut()).cast_const()));
    m = (libc::mremap(
        (m as *mut ::libc::c_void) as *mut ::libc::c_void,
        page as usize,
        (3_usize).wrapping_mul(page) as usize,
        1 as i32,
    ) as *mut libc::c_char);
    (*m.offset(((2_usize).wrapping_mul(page)) as isize)) = (('x' as i32) as libc::c_char);
    libc::printf(
        (c"%s %c\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (m),
        ((*m.offset(((2_usize).wrapping_mul(page)) as isize)) as i32),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (posix_madvise_foreign((m as *mut ::libc::c_void), page, 3)),
    );
    libc::munmap(
        (m as *mut ::libc::c_void) as *mut ::libc::c_void,
        (3_usize).wrapping_mul(page) as usize,
    );
    let mut state: [libc::c_char; 128] = [(0 as libc::c_char); 128];
    let mut old: *mut libc::c_char = ({
        let ___statebuf: *mut libc::c_char = state.as_mut_ptr();
        let ___statelen: usize = ::std::mem::size_of::<[libc::c_char; 128]>();
        initstate_foreign(1_u32, ___statebuf, ___statelen)
    });
    let mut r1: i64 = libcc2rs::c_api::random();
    let mut r2: i64 = libcc2rs::c_api::random();
    setstate_foreign(old);
    libcc2rs::c_api::random();
    setstate_foreign(state.as_mut_ptr());
    libcc2rs::c_api::srandom((1_u32));
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libcc2rs::c_api::random()) == (r1)) as i32),
        (((libcc2rs::c_api::random()) == (r2)) as i32),
    );
    let mut word: [libc::c_char; 7] = std::mem::transmute(*b"secret\0");
    memfrob_foreign((word.as_mut_ptr() as *mut ::libc::c_void), 6_usize);
    memfrob_foreign((word.as_mut_ptr() as *mut ::libc::c_void), 6_usize);
    libc::printf(
        (c"%s %td\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (word.as_mut_ptr()),
        ((((rawmemchr_foreign((word.as_mut_ptr() as *const ::libc::c_void), ('r' as i32))
            as *mut libc::c_char) as usize)
            .wrapping_sub(word.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64),
    );
    libc::fflush((c_stdout()));
    let mut pid: i32 = fork_foreign();
    if !(pid != 0) {
        let mut fd: i32 = libc::open(
            (c"/bin/echo".as_ptr().cast_mut()).cast_const() as *const i8,
            ::libc::O_RDONLY as i32,
        );
        let mut args: [*mut libc::c_char; 4] = [
            c"echo".as_ptr().cast_mut(),
            c"from".as_ptr().cast_mut(),
            c"fexecve".as_ptr().cast_mut(),
            std::ptr::null_mut(),
        ];
        let mut env: [*mut libc::c_char; 2] = [c"A=1".as_ptr().cast_mut(), std::ptr::null_mut()];
        fexecve_foreign(
            fd,
            (args.as_mut_ptr()).cast_const(),
            (env.as_mut_ptr()).cast_const(),
        );
        libcc2rs::cpp2rust_quick_exit((9));
    }
    let mut status: i32 = 0_i32;
    libc::waitpid(pid as i32, (&mut status as *mut i32) as *mut i32, 0 as i32);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((status) & (65280)) >> (8)),
    );
    libcc2rs::c_on_exit_unsafe(
        (Some(done_0 as unsafe fn(i32, *mut ::libc::c_void))),
        (c"bye".as_ptr().cast_mut() as *mut ::libc::c_void),
    );
    libcc2rs::cpp2rust_exit((0));
    0
}
::libcc2rs::foreign_function_unsafe!(dirfd_foreign = dirfd(a0: *mut ::libc::DIR , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(posix_madvise_foreign = posix_madvise(a0: *mut ::libc::c_void , a1: usize , a2: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(initstate_foreign = initstate(a0: u32 , a1: *mut libc::c_char , a2: usize , ) -> *mut libc::c_char );
::libcc2rs::foreign_function_unsafe!(setstate_foreign = setstate(a0: *mut libc::c_char , ) -> *mut libc::c_char );
::libcc2rs::foreign_function_unsafe!(memfrob_foreign = memfrob(a0: *mut ::libc::c_void , a1: usize , ) -> *mut ::libc::c_void );
::libcc2rs::foreign_function_unsafe!(rawmemchr_foreign = rawmemchr(a0: *const ::libc::c_void , a1: i32 , ) -> *mut ::libc::c_void );
::libcc2rs::foreign_function_unsafe!(fork_foreign = fork() -> i32 );
::libcc2rs::foreign_function_unsafe!(fexecve_foreign = fexecve(a0: i32 , a1: *const *mut libc::c_char , a2: *const *mut libc::c_char , ) -> i32 );
pub unsafe fn __cpp2rust_init_globals() {}
