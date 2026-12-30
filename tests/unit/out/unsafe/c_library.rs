#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn first_0() {
    libc::printf((c"exit 1\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
}
pub unsafe fn second_1() {
    libc::printf((c"exit 2\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
}
pub unsafe fn strings_2() {
    let mut text: [libc::c_char; 20] = std::mem::transmute(*b"  one, two,,three  \0");
    {
        let mut t: *mut libc::c_char = libc::strtok(
            (text.as_mut_ptr()),
            ((c" ,".as_ptr().cast_mut()).cast_const()),
        );
        'loop_: while !(t).is_null() {
            'for_body: {
                libc::printf(
                    (c"[%s]".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    (t),
                );
            }
            t = libc::strtok(
                (std::ptr::null_mut()),
                ((c" ,".as_ptr().cast_mut()).cast_const()),
            );
        }
    }
    libc::printf((c"\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
    let mut line: [libc::c_char; 13] = std::mem::transmute(*b"a=1;b=2;;c=3\0");
    let mut rest: *mut libc::c_char = std::ptr::null_mut();
    {
        let mut t: *mut libc::c_char = libc::strtok_r(
            (line.as_mut_ptr()),
            ((c";".as_ptr().cast_mut()).cast_const()),
            (&mut rest as *mut *mut libc::c_char),
        );
        'loop_: while !(t).is_null() {
            'for_body: {
                libc::printf(
                    (c"<%s>".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    (t),
                );
            }
            t = libc::strtok_r(
                (std::ptr::null_mut()),
                ((c";".as_ptr().cast_mut()).cast_const()),
                (&mut rest as *mut *mut libc::c_char),
            );
        }
    }
    libc::printf((c"\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
    let mut sep: [libc::c_char; 5] = std::mem::transmute(*b"x,,y\0");
    let mut p: *mut libc::c_char = sep.as_mut_ptr();
    let mut t: *mut libc::c_char = std::ptr::null_mut();
    'loop_: while (!(({
        t = libcc2rs::c_api::strsep(
            (&mut p as *mut *mut libc::c_char),
            ((c",".as_ptr().cast_mut()).cast_const()),
        );
        t
    })
    .is_null()))
    {
        libc::printf(
            (c"(%s)".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (t),
        );
    }
    libc::printf((c"\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
    let mut buf: [libc::c_char; 32] = [(0 as libc::c_char); 32];
    let mut end: *mut libc::c_char = libc::stpcpy(
        (buf.as_mut_ptr()),
        ((c"hello".as_ptr().cast_mut()).cast_const()),
    );
    libc::stpcpy((end), ((c" world".as_ptr().cast_mut()).cast_const()));
    libc::printf(
        (c"%s %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (buf.as_mut_ptr()),
        ((((end as usize)
            .wrapping_sub(buf.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as i32),
    );
    end = libcc2rs::c_api::stpncpy(
        (buf.as_mut_ptr()),
        ((c"abc".as_ptr().cast_mut()).cast_const()),
        (6_usize),
    );
    libc::printf(
        (c"%s %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (buf.as_mut_ptr()),
        ((((end as usize)
            .wrapping_sub(buf.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as i32),
        (buf[(5) as usize] as i32),
    );
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((libc::strnlen(((c"abcdef".as_ptr().cast_mut()).cast_const()), (3_usize))) as i32),
        ((libc::strnlen(((c"ab".as_ptr().cast_mut()).cast_const()), (9_usize))) as i32),
        (((libc::strcoll(
            ((c"a".as_ptr().cast_mut()).cast_const()),
            ((c"b".as_ptr().cast_mut()).cast_const()),
        )) < (0)) as i32),
    );
    libc::printf(
        (c"%s %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::strcasestr(
            ((c"Hello World".as_ptr().cast_mut()).cast_const()),
            ((c"WORLD".as_ptr().cast_mut()).cast_const()),
        )),
        (if (((*libc::strchrnul(((c"abc".as_ptr().cast_mut()).cast_const()), ('x' as i32))
            .offset((0) as isize)) as i32)
            != 0)
        {
            c"?".as_ptr().cast_mut()
        } else {
            c"end".as_ptr().cast_mut()
        }),
    );
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::strncasecmp(
            ((c"ABC".as_ptr().cast_mut()).cast_const()),
            ((c"abd".as_ptr().cast_mut()).cast_const()),
            (2_usize),
        )),
        (((libc::strncasecmp(
            ((c"ABC".as_ptr().cast_mut()).cast_const()),
            ((c"abd".as_ptr().cast_mut()).cast_const()),
            (3_usize),
        )) < (0)) as i32),
        (libc::strncasecmp(
            ((c"a".as_ptr().cast_mut()).cast_const()),
            ((c"A".as_ptr().cast_mut()).cast_const()),
            (9_usize),
        )),
    );
    let mut dup: *mut libc::c_char =
        libc::strndup(((c"duplicate".as_ptr().cast_mut()).cast_const()), (3_usize));
    libc::printf(
        (c"%s %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (dup),
        (libc::strerror((2))),
    );
    c_free((dup as *mut ::libc::c_void));
    {
        let mut __tmp_0 = { (buf.as_mut_ptr() as *mut ::libc::c_void) };
        let byte_0 = (__tmp_0) as *mut u8;
        for offset in 0..(::std::mem::size_of::<[libc::c_char; 32]>()) {
            *byte_0.offset(offset as isize) = ('z' as i32) as u8;
        }
        (__tmp_0)
    };
    libc::memset((buf.as_mut_ptr() as *mut ::libc::c_void), 0, (3_usize));
    libc::printf(
        (c"%d %c %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (buf[(2) as usize] as i32),
        (buf[(3) as usize] as i32),
        (libc::memcmp(
            (c"ab".as_ptr().cast_mut() as *const ::libc::c_void),
            (c"ab".as_ptr().cast_mut() as *const ::libc::c_void),
            (2_usize),
        )),
    );
    end = (libc::memcpy(
        (buf.as_mut_ptr() as *mut ::libc::c_void),
        (c"1234".as_ptr().cast_mut() as *const ::libc::c_void),
        (4_usize),
    )
    .add((4_usize)) as *mut libc::c_char);
    (*end) = (0 as libc::c_char);
    libc::printf(
        (c"%s %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (buf.as_mut_ptr()),
        ((libc::memmem(
            (buf.as_mut_ptr() as *const ::libc::c_void),
            (4_usize),
            (c"23".as_ptr().cast_mut() as *const ::libc::c_void),
            (2_usize),
        )) as *mut libc::c_char),
    );
    end = (libc::memccpy(
        (buf.as_mut_ptr() as *mut ::libc::c_void),
        (c"k=v".as_ptr().cast_mut() as *const ::libc::c_void),
        ('=' as i32),
        (3_usize),
    ) as *mut libc::c_char);
    (*end) = (0 as libc::c_char);
    libc::printf(
        (c"%s %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (buf.as_mut_ptr()),
        ((libc::strxfrm(
            (buf.as_mut_ptr()),
            ((c"xyz".as_ptr().cast_mut()).cast_const()),
            (::std::mem::size_of::<[libc::c_char; 32]>()),
        )) as i32),
    );
}
pub unsafe fn numbers_3() {
    libc::printf(
        (c"%d %ld %lld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((-5_i32).wrapping_abs()),
        ((-6_i64).wrapping_abs()),
        ((-7_i64).wrapping_abs()),
    );
    libc::printf(
        (c"%g %g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::atof(((c"2.5e3x".as_ptr().cast_mut()).cast_const()))),
        ((libc::strtod(
            ((c"0.125".as_ptr().cast_mut()).cast_const()),
            (std::ptr::null_mut()),
        )) as f64),
    );
    libcc2rs::c_srand((42_u32));
    let mut a: i32 = libcc2rs::c_rand();
    let mut b: i32 = libcc2rs::c_rand();
    libcc2rs::c_srand((42_u32));
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((a) == (libcc2rs::c_rand())) as i32),
        (((b) == (libcc2rs::c_rand())) as i32),
        (a),
    );
    libcc2rs::c_api::srandom((7_u32));
    libc::printf(
        (c"%ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libcc2rs::c_api::random()),
    );
    libcc2rs::c_srand48((3_i64));
    libc::printf(
        (c"%g %ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libcc2rs::c_drand48()),
        (libcc2rs::c_lrand48()),
    );
    let mut seed: u32 = 9_u32;
    let mut r: i32 = libcc2rs::c_api::rand_r((&mut seed as *mut u32));
    libc::printf(
        (c"%d %u\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
        (seed),
    );
    let mut m: *mut ::libc::c_void = (0 as *mut ::libc::c_void);
    if ((libc::posix_memalign(
        (&mut m as *mut *mut ::libc::c_void),
        (64_usize),
        (128_usize),
    )) == (0))
    {
        {
            let byte_0 = (m) as *mut u8;
            for offset in 0..(128_usize) {
                *byte_0.offset(offset as isize) = (1) as u8;
            }
            (m)
        };
        c_free((m));
    }
    let mut q: *mut i32 = (libc::aligned_alloc(
        (16_usize),
        ((16_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize))),
    ) as *mut i32);
    (*q.offset((3) as isize)) = 4;
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*q.offset((3) as isize)),
    );
    c_free((q as *mut ::libc::c_void));
    let mut d: libcc2rs::DivResult<i32> = libcc2rs::DivResult {
        quot: (17) / (5),
        rem: (17) % (5),
    };
    let mut l: libcc2rs::DivResult<i64> = libcc2rs::DivResult {
        quot: (-17_i32 as i64) / (5_i64),
        rem: (-17_i32 as i64) % (5_i64),
    };
    libc::printf(
        (c"%d %d %ld %ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (d.quot),
        (d.rem),
        (l.quot),
        (l.rem),
    );
}
pub unsafe fn characters_4() {
    let mut s: *const libc::c_char = (c"aZ5 _\t".as_ptr().cast_mut()).cast_const();
    {
        let mut p: *const libc::c_char = s;
        'loop_: while ((*p) != 0) {
            'for_body: {
                libc::printf(
                    (c"%d%d%d%d%d%d%d%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    (!(!(libcc2rs::ctype::isalpha((((*p) as u8) as i32)) != 0)) as i32),
                    (!(!(libcc2rs::ctype::isdigit(((*p) as i32)) != 0)) as i32),
                    (!(!(libcc2rs::ctype::isspace(((*p) as i32)) != 0)) as i32),
                    (!(!(libcc2rs::ctype::isupper(((*p) as i32)) != 0)) as i32),
                    (!(!(libcc2rs::ctype::islower(((*p) as i32)) != 0)) as i32),
                    (!(!(libcc2rs::ctype::ispunct(((*p) as i32)) != 0)) as i32),
                    (!(!(libcc2rs::ctype::isxdigit(((*p) as i32)) != 0)) as i32),
                    (!(!(libcc2rs::ctype::isprint(((*p) as i32)) != 0)) as i32),
                );
            }
            p.postfix_inc();
        }
    }
    libc::printf(
        (c"%c%c %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libcc2rs::ctype::tolower(('Q' as i32))),
        (if (0..=255).contains(&('q' as i32)) {
            (('q' as i32) as u8).to_ascii_uppercase() as i32
        } else {
            ('q' as i32)
        }),
        (libcc2rs::ctype::isalpha(('a' as i32))),
    );
}
pub unsafe fn scanning_5() {
    let mut i: i32 = 0_i32;
    let mut n: i32 = 0;
    let mut u: u32 = 0_u32;
    let mut l: i64 = 0_i64;
    let mut h: i16 = 0_i16;
    let mut f: f32 = 0_f32;
    let mut d: f64 = 0_f64;
    let mut w: [libc::c_char; 16] = [(0 as libc::c_char); 16];
    let mut c: libc::c_char = (0 as libc::c_char);
    let mut set: [libc::c_char; 16] = [(0 as libc::c_char); 16];
    let mut count: i32 = libc::sscanf(
        (c"12 0x1f -7 3 2.5 1e-3 word x".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c"%d %x %ld %hd %f %lf %15s %c".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (&mut i as *mut i32),
        (&mut u as *mut u32),
        (&mut l as *mut i64),
        (&mut h as *mut i16),
        (&mut f as *mut f32),
        (&mut d as *mut f64),
        (w.as_mut_ptr()),
        (&mut c as *mut libc::c_char),
    );
    libc::printf(
        (c"%d: %d %u %ld %d %g %g %s %c\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (count),
        (i),
        (u),
        (l),
        (h as i32),
        (f as f64),
        (d),
        (w.as_mut_ptr()),
        (c as i32),
    );
    count = libc::sscanf(
        (c"key=value;123abc".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c"%15[^=]=%*[a-z];%3d%n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (set.as_mut_ptr()),
        (&mut i as *mut i32),
        (&mut n as *mut i32),
    );
    libc::printf(
        (c"%d: %s %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (count),
        (set.as_mut_ptr()),
        (i),
        (n),
    );
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::sscanf(
            (c"".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"%d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (&mut i as *mut i32),
        )),
        (libc::sscanf(
            (c"abc".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"%d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (&mut i as *mut i32),
        )),
        (libc::sscanf(
            (c"5,6".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"%d,%d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (&mut i as *mut i32),
            (&mut n as *mut i32),
        )),
    );
    count = libc::sscanf(
        (c"077 0x10 9".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c"%i %i %i".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (&mut i as *mut i32),
        (&mut n as *mut i32),
        ((&mut u as *mut u32) as *mut i32),
    );
    libc::printf(
        (c"%d: %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (count),
        (i),
        (n),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::sscanf(
            (c"10:20:30".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"%d:%d:%*d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (&mut i as *mut i32),
            (&mut n as *mut i32),
        )),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::sscanf(
            (c"100%".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"%d%%".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (&mut i as *mut i32),
        )),
        (i),
    );
}
pub unsafe fn files_6() {
    let mut f: *mut ::libc::FILE = libc::tmpfile();
    libc::fputs(
        ((c"first line\nsecond 42 3.5\n\nlast".as_ptr().cast_mut()).cast_const()),
        (f),
    );
    libc::rewind((f));
    let mut line: *mut libc::c_char = std::ptr::null_mut();
    let mut cap: usize = 0_usize;
    let mut len: isize = 0_isize;
    'loop_: while (({
        len = ((libc::getline(
            (&mut line as *mut *mut libc::c_char),
            (&mut cap as *mut usize),
            (f),
        )) as isize);
        len
    }) != (-1_i32 as isize))
    {
        libc::printf(
            (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (len as i32),
        );
    }
    libc::printf(
        (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (line),
    );
    c_free((line as *mut ::libc::c_void));
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::feof((f))),
    );
    libc::clearerr((f));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::feof((f))),
    );
    libc::rewind((f));
    let mut c: i32 = libc::fgetc((f));
    libc::ungetc(('F' as i32), (f));
    libc::printf(
        (c"%c %ld ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c),
        (libc::ftell((f)) as i64),
    );
    let mut word: [libc::c_char; 16] = [(0 as libc::c_char); 16];
    let mut i: i32 = 0_i32;
    let mut d: f64 = 0_f64;
    let mut count: i32 = libc::fscanf(
        f as *mut ::libc::FILE,
        (c"%15s %*s %15s %d %lf".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (word.as_mut_ptr()),
        (word.as_mut_ptr()),
        (&mut i as *mut i32),
        (&mut d as *mut f64),
    );
    libc::printf(
        (c"%d %s %d %g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (count),
        (word.as_mut_ptr()),
        (i),
        (d),
    );
    let mut pos: ::libc::fpos_t = std::mem::zeroed();
    libc::fgetpos((f), (&mut pos as *mut ::libc::fpos_t));
    c = libc::fgetc((f));
    c = libc::fgetc((f));
    c = libc::fgetc((f));
    libc::putchar((c));
    libc::fsetpos((f), ((&mut pos as *mut ::libc::fpos_t).cast_const()));
    libc::printf(
        (c" %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::fgetc((f))),
    );
    libc::fputc(('!' as i32), (f));
    libc::fclose((f));
    let mut p: *mut ::libc::FILE = libc::popen(
        ((c"echo from shell; exit 3".as_ptr().cast_mut()).cast_const()),
        ((c"r".as_ptr().cast_mut()).cast_const()),
    );
    let mut buf: [libc::c_char; 32] = [(0 as libc::c_char); 32];
    libc::fgets(
        (buf.as_mut_ptr()),
        (::std::mem::size_of::<[libc::c_char; 32]>() as i32),
        (p),
    );
    let mut status: i32 = libc::pclose((p));
    libc::printf(
        (c"%s%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (buf.as_mut_ptr()),
        (status),
    );
    libc::fflush((c_stdout()));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::system(((c"exit 2".as_ptr().cast_mut()).cast_const()))),
    );
    libc::setenv(
        ((c"CPP2RUST_X".as_ptr().cast_mut()).cast_const()),
        ((c"one".as_ptr().cast_mut()).cast_const()),
        (1),
    );
    libc::setenv(
        ((c"CPP2RUST_X".as_ptr().cast_mut()).cast_const()),
        ((c"two".as_ptr().cast_mut()).cast_const()),
        (0),
    );
    libc::printf(
        (c"%s ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::getenv(((c"CPP2RUST_X".as_ptr().cast_mut()).cast_const()))),
    );
    libc::unsetenv(((c"CPP2RUST_X".as_ptr().cast_mut()).cast_const()));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libc::getenv(((c"CPP2RUST_X".as_ptr().cast_mut()).cast_const()))).is_null()) as i32),
    );
    libc::fflush((c_stdout()));
    libcc2rs::c_api::dprintf(
        1 as i32,
        (c"direct %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (5),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libcc2rs::c_atexit_unsafe((Some(first_0 as unsafe fn())));
    libcc2rs::c_atexit_unsafe((Some(second_1 as unsafe fn())));
    strings_2();
    numbers_3();
    characters_4();
    scanning_5();
    files_6();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
