#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn size_of_0(mut name: *const libc::c_char) -> i64 {
    let mut f: *mut ::libc::FILE = libc::fopen(name, (c"r".as_ptr().cast_mut()).cast_const());
    libc::fseek(f, (0_i64) as ::libc::c_long, ::libc::SEEK_END);
    let mut size: i64 = libc::ftell(f) as i64;
    libc::fclose(f);
    return size;
}
pub unsafe fn at_exit_1() {
    libc::printf((c"handler\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut name: [libc::c_char; 24] = std::mem::transmute(*b"/tmp/cpp2rust_bufXXXXXX\0");
    let mut fd: i32 = libc::mkstemp(name.as_mut_ptr());
    let mut f: *mut ::libc::FILE = libc::fdopen(fd, (c"w+".as_ptr().cast_mut()).cast_const());
    libc::fputs((c"hello".as_ptr().cast_mut()).cast_const(), f);
    libc::printf(
        (c"%ld %ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        size_of_0((name.as_mut_ptr()).cast_const()),
        libc::ftell(f) as i64,
    );
    libc::fflush(f);
    libc::printf(
        (c"%ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        size_of_0((name.as_mut_ptr()).cast_const()),
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (5000) {
            'for_body: {
                libc::fputc(('a' as i32) + ((i) % (26)), f);
            }
            i.prefix_inc();
        }
    }
    libc::printf(
        (c"%ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        size_of_0((name.as_mut_ptr()).cast_const()),
    );
    libc::rewind(f);
    libc::printf(
        (c"%ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        size_of_0((name.as_mut_ptr()).cast_const()),
    );
    libc::printf(
        (c"%c%c %ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::fgetc(f),
        libc::fgetc(f),
        libc::ftell(f) as i64,
    );
    libc::fseek(f, (0_i64) as ::libc::c_long, ::libc::SEEK_CUR);
    libc::fputs((c"XY".as_ptr().cast_mut()).cast_const(), f);
    libc::fseek(f, (0_i64) as ::libc::c_long, ::libc::SEEK_SET);
    let mut line: [libc::c_char; 10] = [0 as libc::c_char; 10];
    libc::printf(
        (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::fgets(line.as_mut_ptr(), 8, f),
    );
    libc::ungetc('!' as i32, f);
    libc::printf(
        (c"%c%c\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::fgetc(f),
        libc::fgetc(f),
    );
    libc::fseek(f, (100_i64) as ::libc::c_long, ::libc::SEEK_SET);
    libc::printf(
        (c"%c %ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::fgetc(f),
        libc::ftell(f) as i64,
    );
    libc::fseek(f, (-1_i32 as i64) as ::libc::c_long, ::libc::SEEK_END);
    libc::printf(
        (c"%c %d %d %ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::fgetc(f),
        libc::fgetc(f),
        ((libc::feof(f)) != (0)) as i32,
        libc::ftell(f) as i64,
    );
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
    libc::printf(
        (c"%d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::fseek(f, (0_i64) as ::libc::c_long, 77),
    );
    libc::printf(
        (c" %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EINVAL)) as i32,
    );
    libc::fclose(f);
    f = libc::fopen(
        (name.as_mut_ptr()).cast_const(),
        (c"w".as_ptr().cast_mut()).cast_const(),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::setvbuf(f, std::ptr::null_mut(), 1, 0_usize),
    );
    libc::fputs((c"abc".as_ptr().cast_mut()).cast_const(), f);
    libc::printf(
        (c"%ld ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        size_of_0((name.as_mut_ptr()).cast_const()),
    );
    libc::fputs((c"d\ne".as_ptr().cast_mut()).cast_const(), f);
    libc::printf(
        (c"%ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        size_of_0((name.as_mut_ptr()).cast_const()),
    );
    libc::setvbuf(f, std::ptr::null_mut(), 2, 0_usize);
    libc::fputs((c"fgh".as_ptr().cast_mut()).cast_const(), f);
    libc::printf(
        (c"%ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        size_of_0((name.as_mut_ptr()).cast_const()),
    );
    libc::fclose(f);
    libc::printf(
        (c"%ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        size_of_0((name.as_mut_ptr()).cast_const()),
    );
    f = libc::fopen(
        (name.as_mut_ptr()).cast_const(),
        (c"rbe".as_ptr().cast_mut()).cast_const(),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libc::fcntl(libc::fileno(f) as i32, 1 as i32)) & (1)) != (0)) as i32,
    );
    let mut c: libc::c_char = 0 as libc::c_char;
    libc::fgetc(f);
    libc::printf(
        (c"%zd\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::read(
            libc::fileno(f),
            (&mut c as *mut libc::c_char) as *mut ::libc::c_void,
            1_usize,
        ),
    );
    libc::fflush(f);
    libc::printf(
        (c"%zd %c\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::read(
            libc::fileno(f),
            (&mut c as *mut libc::c_char) as *mut ::libc::c_void,
            1_usize,
        ),
        c as i32,
    );
    libc::fclose(f);
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((libc::fopen(
            (name.as_mut_ptr()).cast_const(),
            (c"q".as_ptr().cast_mut()).cast_const(),
        ))
        .is_null()) as i32,
        ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EINVAL)) as i32,
    );
    f = libc::fopen(
        (name.as_mut_ptr()).cast_const(),
        (c"r?".as_ptr().cast_mut()).cast_const(),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (!((f).is_null())) as i32,
    );
    f = libc::freopen(
        (name.as_mut_ptr()).cast_const(),
        (c"a".as_ptr().cast_mut()).cast_const(),
        f,
    );
    libc::fputs((c"end".as_ptr().cast_mut()).cast_const(), f);
    libc::fclose(f);
    libc::printf(
        (c"%ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        size_of_0((name.as_mut_ptr()).cast_const()),
    );
    f = libc::fopen(
        (c"/dev/full".as_ptr().cast_mut()).cast_const(),
        (c"w".as_ptr().cast_mut()).cast_const(),
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::fputs((c"x".as_ptr().cast_mut()).cast_const(), f),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::fflush(f),
        ((libc::ferror(f)) != (0)) as i32,
    );
    libc::fclose(f);
    f = libc::fopen(
        (c"/dev/full".as_ptr().cast_mut()).cast_const(),
        (c"w".as_ptr().cast_mut()).cast_const(),
    );
    libc::fputs((c"x".as_ptr().cast_mut()).cast_const(), f);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::fclose(f),
    );
    f = libc::fopen(
        (name.as_mut_ptr()).cast_const(),
        (c"r".as_ptr().cast_mut()).cast_const(),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::fputs((c"x".as_ptr().cast_mut()).cast_const(), f),
        ((libc::ferror(f)) != (0)) as i32,
    );
    libc::fclose(f);
    libc::printf((c"twice\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
    let mut child: i32 = fork_foreign();
    if (child) == (0) {
        libc::printf((c"child\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
        libcc2rs::cpp2rust_exit(0);
    }
    libc::waitpid(child as i32, std::ptr::null_mut() as *mut i32, 0 as i32);
    libc::fflush(c_stdout());
    child = fork_foreign();
    if (child) == (0) {
        libc::printf((c"lost\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
        libcc2rs::cpp2rust_quick_exit(0);
    }
    libc::waitpid(child as i32, std::ptr::null_mut() as *mut i32, 0 as i32);
    libc::write(
        1,
        c"first\n".as_ptr().cast_mut() as *const ::libc::c_void,
        6_usize,
    );
    libc::printf((c"second\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
    libc::write(
        1,
        c"before\n".as_ptr().cast_mut() as *const ::libc::c_void,
        7_usize,
    );
    libcc2rs::c_atexit_unsafe(Some(at_exit_1 as unsafe fn()));
    f = libc::fopen(
        (name.as_mut_ptr()).cast_const(),
        (c"w".as_ptr().cast_mut()).cast_const(),
    );
    libc::fputs((c"not closed".as_ptr().cast_mut()).cast_const(), f);
    libc::unlink((name.as_mut_ptr()).cast_const());
    return 0;
}
::libcc2rs::foreign_function_unsafe!(fork_foreign = fork() -> i32 );
pub unsafe fn __cpp2rust_init_globals() {}
