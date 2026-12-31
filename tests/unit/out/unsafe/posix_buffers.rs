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
pub struct msghdr {
    pub msg_name: *mut ::libc::c_void,
    pub msg_namelen: libc::socklen_t,
    pub msg_iov: *mut ::libc::iovec,
    pub msg_iovlen: usize,
    pub msg_control: *mut ::libc::c_void,
    pub msg_controllen: usize,
    pub msg_flags: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct cmsghdr {
    pub cmsg_len: usize,
    pub cmsg_level: i32,
    pub cmsg_type: i32,
    pub __cmsg_data: [u8; 0],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct mmsghdr {
    pub msg_hdr: msghdr,
    pub msg_len: u32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct hostent {
    pub h_name: *mut libc::c_char,
    pub h_aliases: *mut *mut libc::c_char,
    pub h_addrtype: i32,
    pub h_length: i32,
    pub h_addr_list: *mut *mut libc::c_char,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_0 {
    pub ru_maxrss: i64,
    pub __ru_maxrss_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_1 {
    pub ru_ixrss: i64,
    pub __ru_ixrss_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_2 {
    pub ru_idrss: i64,
    pub __ru_idrss_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_3 {
    pub ru_isrss: i64,
    pub __ru_isrss_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_4 {
    pub ru_minflt: i64,
    pub __ru_minflt_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_5 {
    pub ru_majflt: i64,
    pub __ru_majflt_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_6 {
    pub ru_nswap: i64,
    pub __ru_nswap_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_7 {
    pub ru_inblock: i64,
    pub __ru_inblock_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_8 {
    pub ru_oublock: i64,
    pub __ru_oublock_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_9 {
    pub ru_msgsnd: i64,
    pub __ru_msgsnd_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_10 {
    pub ru_msgrcv: i64,
    pub __ru_msgrcv_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_11 {
    pub ru_nsignals: i64,
    pub __ru_nsignals_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_12 {
    pub ru_nvcsw: i64,
    pub __ru_nvcsw_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_13 {
    pub ru_nivcsw: i64,
    pub __ru_nivcsw_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct rusage {
    pub ru_utime: ::libc::timeval,
    pub ru_stime: ::libc::timeval,
    pub anon_0: anon_0,
    pub anon_1: anon_1,
    pub anon_2: anon_2,
    pub anon_3: anon_3,
    pub anon_4: anon_4,
    pub anon_5: anon_5,
    pub anon_6: anon_6,
    pub anon_7: anon_7,
    pub anon_8: anon_8,
    pub anon_9: anon_9,
    pub anon_10: anon_10,
    pub anon_11: anon_11,
    pub anon_12: anon_12,
    pub anon_13: anon_13,
}
pub static mut files_14: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub static mut directories_15: libcc2rs::LazyStatic<i32> =
    libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub static mut deepest_16: libcc2rs::LazyStatic<i32> =
    libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub static mut sizes_17: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub unsafe fn visit_18(
    mut path: *const libc::c_char,
    mut st: *const ::libc::stat,
    mut kind: i32,
    mut at: *mut libcc2rs::Ftw,
) -> i32 {
    if ((kind) == (0_i32)) {
        (*libcc2rs::LazyStatic::get(&raw mut files_14)).postfix_inc();
        (*libcc2rs::LazyStatic::get(&raw mut sizes_17)) += (((*st).st_size as i32)
            * (if (((*path.offset(((*at).base) as isize)) as i32) == ('a' as i32)) {
                1
            } else {
                100
            }));
    } else {
        (*libcc2rs::LazyStatic::get(&raw mut directories_15)).postfix_inc();
    }
    if (((*at).level) > (*libcc2rs::LazyStatic::get(&raw mut deepest_16))) {
        (*libcc2rs::LazyStatic::get(&raw mut deepest_16)) = (*at).level;
    }
    return 0;
}
pub unsafe fn count_files_19(
    mut path: *const libc::c_char,
    mut st: *const ::libc::stat,
    mut kind: i32,
) -> i32 {
    return if (((kind) == (0_i32))
        && ((*(*libcc2rs::LazyStatic::get(&raw mut files_14)).prefix_inc()) == (2)))
    {
        7
    } else {
        0
    };
}
pub unsafe fn write_file_20(mut path: *const libc::c_char, mut text: *const libc::c_char) {
    let mut f: *mut ::libc::FILE = libc::fopen((path), ((c"w".as_ptr().cast_mut()).cast_const()));
    libc::fputs((text), (f));
    libc::fclose((f));
}
pub unsafe fn numbers_21() {
    let mut seed: [u16; 3] = [1_u16, 2_u16, 3_u16];
    let mut a: f64 = erand48_foreign(seed.as_mut_ptr());
    let mut b: i64 = nrand48_foreign(seed.as_mut_ptr());
    let mut c: i64 = jrand48_foreign(seed.as_mut_ptr());
    libc::printf(
        (c"%.6f %ld %ld %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (a),
        (b),
        (c),
        (seed[(0) as usize] as i32),
    );
    let mut params: [u16; 7] = [1_u16, 2_u16, 3_u16, 4_u16, 5_u16, 6_u16, 7_u16];
    lcong48_foreign(params.as_mut_ptr());
    libc::printf(
        (c"%ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libcc2rs::c_lrand48()),
    );
    let mut s: f64 = 0_f64;
    let mut k: f64 = 0_f64;
    sincos_foreign(0.5_f64, (&mut s as *mut f64), (&mut k as *mut f64));
    let mut sign: i32 = 0_i32;
    let mut g: f64 = lgamma_r_foreign(-0.5_f64, (&mut sign as *mut i32));
    libc::printf(
        (c"%.6f %.6f %.6f %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (s),
        (k),
        (g),
        (sign),
        (finite_foreign(1_f64)),
    );
    let mut load: [f64; 3] = [0_f64; 3];
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (getloadavg_foreign(load.as_mut_ptr(), 3)),
    );
    libc::printf(
        (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (l64a_foreign(123456_i64)),
    );
}
pub unsafe fn strings_22() {
    let mut text: [libc::c_char; 15] = std::mem::transmute(*b"swap-them-all!\0");
    let mut out: [libc::c_char; 16] = [(0 as libc::c_char); 16];
    swab_foreign(
        (text.as_mut_ptr() as *const ::libc::c_void),
        (out.as_mut_ptr() as *mut ::libc::c_void),
        14_isize,
    );
    libc::printf(
        (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (out.as_mut_ptr()),
    );
    libc::printf(
        (c"%s %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (index_foreign((text.as_mut_ptr()).cast_const(), ('-' as i32))),
        (rindex_foreign((text.as_mut_ptr()).cast_const(), ('-' as i32))),
    );
    (*index_foreign((text.as_mut_ptr()).cast_const(), ('-' as i32))) =
        (('+' as i32) as libc::c_char);
    libc::printf(
        (c"%s %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (text.as_mut_ptr()),
        (((index_foreign((text.as_mut_ptr()).cast_const(), ('?' as i32))).is_null()) as i32),
    );
    let mut cd: *mut ::libc::c_void = iconv_open_foreign(
        (c"UTF-16LE".as_ptr().cast_mut()).cast_const(),
        (c"UTF-8".as_ptr().cast_mut()).cast_const(),
    );
    let mut in_: [libc::c_char; 5] = std::mem::transmute(*b"h\xc3\xa9!\0");
    let mut wide: [libc::c_char; 16] = [(0 as libc::c_char); 16];
    let mut from: *mut libc::c_char = in_.as_mut_ptr();
    let mut to: *mut libc::c_char = wide.as_mut_ptr();
    let mut left: usize = libc::strlen(((in_.as_mut_ptr()).cast_const()));
    let mut room: usize = ::std::mem::size_of::<[libc::c_char; 16]>();
    let mut n: usize = iconv_foreign(
        cd,
        (&mut from as *mut *mut libc::c_char),
        (&mut left as *mut usize),
        (&mut to as *mut *mut libc::c_char),
        (&mut room as *mut usize),
    );
    libc::printf(
        (c"%zu %zu %zu %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (n),
        (left),
        (room),
        ((((from as usize)
            .wrapping_sub(in_.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as i32),
        ((((to as usize)
            .wrapping_sub(wide.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as i32),
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (6)) {
            'for_body: {
                libc::printf(
                    (c"%02x ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    ((wide[(i) as usize] as i32) & (255)),
                );
            }
            i.prefix_inc();
        }
    }
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (iconv_close_foreign(cd)),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((iconv_open_foreign(
            (c"no-such-set".as_ptr().cast_mut()).cast_const(),
            (c"UTF-8".as_ptr().cast_mut()).cast_const(),
        )) == (-1_i32 as *mut ::libc::c_void)) as i32),
    );
}
pub unsafe fn network_23() {
    let mut a: ::libc::in_addr = std::mem::zeroed();
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (inet_aton_foreign(
            (c"10.1.2.3".as_ptr().cast_mut()).cast_const(),
            (&mut a as *mut ::libc::in_addr),
        )),
    );
    libc::printf(
        (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (inet_ntoa_foreign(a)),
    );
    let mut name: [libc::c_char; 16] = [(0 as libc::c_char); 16];
    libc::printf(
        (c"%s %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (if_indextoname_foreign(1_u32, name.as_mut_ptr())),
        (name.as_mut_ptr()),
    );
    libc::printf(
        (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (gai_strerror_foreign(-2_i32)),
    );
    let mut sa: ::libc::sockaddr_in = std::mem::zeroed();
    {
        let mut __tmp_0 = { ((&mut sa as *mut ::libc::sockaddr_in) as *mut ::libc::c_void) };
        let byte_0 = (__tmp_0) as *mut u8;
        for offset in 0..(::std::mem::size_of::<::libc::sockaddr_in>()) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_0)
    };
    sa.sin_family = (2 as libc::sa_family_t);
    sa.sin_port = ((u16::to_be((8080_u16))) as ::libc::in_port_t);
    sa.sin_addr = a;
    let mut host: [libc::c_char; 64] = [(0 as libc::c_char); 64];
    let mut service: [libc::c_char; 16] = [(0 as libc::c_char); 16];
    let mut e: i32 = ({
        let ___sa: *const libc::sockaddr =
            ((&mut sa as *mut ::libc::sockaddr_in) as *mut libc::sockaddr).cast_const();
        let ___salen: libc::socklen_t =
            (::std::mem::size_of::<::libc::sockaddr_in>() as libc::socklen_t);
        let ___host: *mut libc::c_char = host.as_mut_ptr();
        let ___hostlen: libc::socklen_t =
            (::std::mem::size_of::<[libc::c_char; 64]>() as libc::socklen_t);
        let ___serv: *mut libc::c_char = service.as_mut_ptr();
        let ___servlen: libc::socklen_t =
            (::std::mem::size_of::<[libc::c_char; 16]>() as libc::socklen_t);
        getnameinfo_foreign(
            ___sa,
            ___salen,
            ___host,
            ___hostlen,
            ___serv,
            ___servlen,
            ((1) | (2)),
        )
    });
    libc::printf(
        (c"%d %s %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (e),
        (host.as_mut_ptr()),
        (service.as_mut_ptr()),
    );
    let mut h: *mut hostent =
        gethostbyname_foreign((c"127.0.0.1".as_ptr().cast_mut()).cast_const());
    libc::printf(
        (c"%s %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*h).h_name),
        ((*h).h_length),
        (((*(*h).h_addr_list.offset((1) as isize)).is_null()) as i32),
    );
    {
        let mut __tmp_1 = { ((&mut a as *mut ::libc::in_addr) as *mut ::libc::c_void) };
        let mut __tmp_2 = { ((*(*h).h_addr_list.offset((0) as isize)) as *const ::libc::c_void) };
        let mut __tmp_3 = { ((*h).h_length as usize) };
        if (__tmp_3) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_2), (__tmp_1), (__tmp_3))
        }
        (__tmp_1)
    };
    libc::printf(
        (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (inet_ntoa_foreign(a)),
    );
}
pub unsafe fn files_and_ids_24() {
    let mut dir: [libc::c_char; 16] = std::mem::transmute(*b"/tmp/gn1-XXXXXX\0");
    libc::mkdtemp((dir.as_mut_ptr()));
    let mut path: [libc::c_char; 64] = [(0 as libc::c_char); 64];
    let mut other: [libc::c_char; 64] = [(0 as libc::c_char); 64];
    let mut link: [libc::c_char; 64] = [(0 as libc::c_char); 64];
    let mut buf: [libc::c_char; 64] = [(0 as libc::c_char); 64];
    libc::snprintf(
        path.as_mut_ptr() as *mut libc::c_char,
        ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
        (c"%s/a".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (dir.as_mut_ptr()),
    );
    write_file_20(
        (path.as_mut_ptr()).cast_const(),
        (c"hello, world".as_ptr().cast_mut()).cast_const(),
    );
    libc::snprintf(
        other.as_mut_ptr() as *mut libc::c_char,
        ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
        (c"%s/d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (dir.as_mut_ptr()),
    );
    libc::mkdir(((other.as_mut_ptr()).cast_const()), (448_u32));
    libc::snprintf(
        other.as_mut_ptr() as *mut libc::c_char,
        ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
        (c"%s/d/b".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (dir.as_mut_ptr()),
    );
    write_file_20(
        (other.as_mut_ptr()).cast_const(),
        (c"bb".as_ptr().cast_mut()).cast_const(),
    );
    libcc2rs::unsafe_ftw::nftw(
        ((dir.as_mut_ptr()).cast_const()),
        (Some(
            visit_18
                as unsafe fn(
                    *const libc::c_char,
                    *const ::libc::stat,
                    i32,
                    *mut libcc2rs::Ftw,
                ) -> i32,
        )),
        (8),
        (1_i32),
    );
    libc::printf(
        (c"%d %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*libcc2rs::LazyStatic::get(&raw mut files_14)),
        (*libcc2rs::LazyStatic::get(&raw mut directories_15)),
        (*libcc2rs::LazyStatic::get(&raw mut deepest_16)),
        (*libcc2rs::LazyStatic::get(&raw mut sizes_17)),
    );
    (*libcc2rs::LazyStatic::get(&raw mut files_14)) = 0;
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libcc2rs::unsafe_ftw::ftw(
            ((dir.as_mut_ptr()).cast_const()),
            (Some(
                count_files_19 as unsafe fn(*const libc::c_char, *const ::libc::stat, i32) -> i32,
            )),
            (8),
        )),
    );
    let mut from: i32 = libc::open(
        (path.as_mut_ptr()).cast_const() as *const i8,
        ::libc::O_RDONLY as i32,
    );
    let mut to: i32 = libc::open(
        (other.as_mut_ptr()).cast_const() as *const i8,
        ((::libc::O_RDWR) | (::libc::O_TRUNC)) as i32,
    );
    let mut at: ::libc::off_t = (7 as ::libc::off_t);
    libc::printf(
        (c"%zd %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (sendfile_foreign(to, from, (&mut at as *mut ::libc::off_t), 100_usize)),
        (at as i32),
    );
    let mut in_: i64 = 0_i64;
    libc::printf(
        (c"%zd %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (copy_file_range_foreign(
            from,
            (&mut in_ as *mut i64),
            to,
            std::ptr::null_mut(),
            5_usize,
            0_u32,
        )),
        (in_ as i32),
    );
    libc::printf(
        (c"%.*s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((libc::pread(
            to as i32,
            (buf.as_mut_ptr() as *mut ::libc::c_void) as *mut ::libc::c_void,
            ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
            (0 as ::libc::off_t) as i64,
        )) as i32),
        (buf.as_mut_ptr()),
    );
    libc::close((from));
    libc::close((to));
    libc::snprintf(
        link.as_mut_ptr() as *mut libc::c_char,
        ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
        (c"%s/l".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (dir.as_mut_ptr()),
    );
    libc::symlink(
        ((c"target".as_ptr().cast_mut()).cast_const()),
        ((link.as_mut_ptr()).cast_const()),
    );
    let mut n: isize = ({
        let ___buf: *mut libc::c_char = buf.as_mut_ptr();
        let ___len: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
        readlinkat_foreign(-100_i32, (link.as_mut_ptr()).cast_const(), ___buf, ___len)
    });
    libc::printf(
        (c"%.*s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (n as i32),
        (buf.as_mut_ptr()),
    );
    let mut f: *mut ::libc::FILE = libc::fopen(
        ((path.as_mut_ptr()).cast_const()),
        ((c"r+".as_ptr().cast_mut()).cast_const()),
    );
    flockfile_foreign(f);
    let mut c: i32 = getc_unlocked_foreign(f);
    putc_unlocked_foreign(('!' as i32), c_stdout());
    putchar_unlocked_foreign(c);
    funlockfile_foreign(f);
    let mut m: usize = fread_unlocked_foreign(
        (buf.as_mut_ptr() as *mut ::libc::c_void),
        1_usize,
        4_usize,
        f,
    );
    libc::printf(
        (c" %zu %.4s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (m),
        (buf.as_mut_ptr()),
    );
    libc::fclose((f));
    f = libc::fopen(
        ((path.as_mut_ptr()).cast_const()),
        ((c"w+".as_ptr().cast_mut()).cast_const()),
    );
    setlinebuf_foreign(f);
    putw_foreign(123456789, f);
    libc::rewind((f));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (getw_foreign(f)),
    );
    libc::fclose((f));
    libc::unlink(((path.as_mut_ptr()).cast_const()));
    libc::unlink(((other.as_mut_ptr()).cast_const()));
    libc::unlink(((link.as_mut_ptr()).cast_const()));
    libc::snprintf(
        other.as_mut_ptr() as *mut libc::c_char,
        ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
        (c"%s/d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (dir.as_mut_ptr()),
    );
    libc::rmdir(((other.as_mut_ptr()).cast_const()));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::rmdir(((dir.as_mut_ptr()).cast_const()))),
    );
    let mut r: ::libc::uid_t = 0 as ::libc::uid_t;
    let mut e: ::libc::uid_t = 0 as ::libc::uid_t;
    let mut s: ::libc::uid_t = 0 as ::libc::uid_t;
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (getresuid_foreign(
            (&mut r as *mut ::libc::uid_t),
            (&mut e as *mut ::libc::uid_t),
            (&mut s as *mut ::libc::uid_t),
        )),
        ((((r) == (libc::getuid())) && ((e) == (libc::geteuid()))) as i32),
    );
    let mut pw: ::libc::passwd = std::mem::zeroed();
    let mut found: *mut ::libc::passwd = std::ptr::null_mut();
    let mut big: [libc::c_char; 1024] = [(0 as libc::c_char); 1024];
    libc::printf(
        (c"%d %s %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ({
            let ___buffer: *mut libc::c_char = big.as_mut_ptr();
            let ___buflen: usize = ::std::mem::size_of::<[libc::c_char; 1024]>();
            getpwnam_r_foreign(
                (c"root".as_ptr().cast_mut()).cast_const(),
                (&mut pw as *mut ::libc::passwd),
                ___buffer,
                ___buflen,
                (&mut found as *mut *mut ::libc::passwd),
            )
        }),
        ((*found).pw_name),
        (pw.pw_uid as i32),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (getpwnam_r_foreign(
            (c"root".as_ptr().cast_mut()).cast_const(),
            (&mut pw as *mut ::libc::passwd),
            big.as_mut_ptr(),
            3_usize,
            (&mut found as *mut *mut ::libc::passwd),
        )),
        (((found).is_null()) as i32),
    );
    let mut gr: ::libc::group = std::mem::zeroed();
    let mut g: *mut ::libc::group = std::ptr::null_mut();
    libc::printf(
        (c"%d %s %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ({
            let ___buffer: *mut libc::c_char = big.as_mut_ptr();
            let ___buflen: usize = ::std::mem::size_of::<[libc::c_char; 1024]>();
            getgrgid_r_foreign(
                0_u32,
                (&mut gr as *mut ::libc::group),
                ___buffer,
                ___buflen,
                (&mut g as *mut *mut ::libc::group),
            )
        }),
        ((*g).gr_name),
        ((!((gr.gr_mem).is_null())) as i32),
    );
    let mut users: i32 = 0;
    setpwent_foreign();
    'loop_: while !(getpwent_foreign()).is_null() {
        users.postfix_inc();
    }
    endpwent_foreign();
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((users) > (0)) as i32),
    );
}
pub unsafe fn processes_25() {
    let mut child: i32 = libc::fork();
    if ((child) == (0)) {
        libcc2rs::cpp2rust_quick_exit((3));
    }
    let mut status: i32 = 0_i32;
    let mut use_: rusage = <rusage>::default();
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((wait4_foreign(
            child,
            (&mut status as *mut i32),
            0,
            (&mut use_ as *mut rusage),
        )) == (child)) as i32),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((status) & (65280)) >> (8)),
        (((use_.anon_0.ru_maxrss) > (0_i64)) as i32),
    );
    let mut t: ::libc::time_t = (86400 as ::libc::time_t);
    let mut text: [libc::c_char; 32] = [(0 as libc::c_char); 32];
    let mut tm: ::libc::tm = std::mem::zeroed();
    libc::printf(
        (c"%s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (asctime_r_foreign(
            (libc::gmtime_r(
                ((&mut t as *mut ::libc::time_t).cast_const()),
                (&mut tm as *mut ::libc::tm),
            ))
            .cast_const(),
            text.as_mut_ptr(),
        )),
    );
    libc::setenv(
        ((c"TZ".as_ptr().cast_mut()).cast_const()),
        ((c"UTC".as_ptr().cast_mut()).cast_const()),
        (1),
    );
    tzset_foreign();
    libc::printf(
        (c"%s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (ctime_r_foreign(
            (&mut t as *mut ::libc::time_t).cast_const(),
            text.as_mut_ptr(),
        )),
    );
    libc::pthread_setname_np(
        (libc::pthread_self()),
        ((c"worker".as_ptr().cast_mut()).cast_const()),
    );
    let mut name: [libc::c_char; 16] = [(0 as libc::c_char); 16];
    libc::printf(
        (c"%d %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ({
            let ___buf: *mut libc::c_char = name.as_mut_ptr();
            let ___buflen: usize = ::std::mem::size_of::<[libc::c_char; 16]>();
            pthread_getname_np_foreign(libc::pthread_self(), ___buf, ___buflen)
        }),
        (name.as_mut_ptr()),
    );
    let mut tio: ::libc::termios = std::mem::zeroed();
    {
        let mut __tmp_4 = { ((&mut tio as *mut ::libc::termios) as *mut ::libc::c_void) };
        let byte_0 = (__tmp_4) as *mut u8;
        for offset in 0..(::std::mem::size_of::<::libc::termios>()) {
            *byte_0.offset(offset as isize) = (255) as u8;
        }
        (__tmp_4)
    };
    cfmakeraw_foreign((&mut tio as *mut ::libc::termios));
    cfsetispeed_foreign((&mut tio as *mut ::libc::termios), 13_u32);
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((((tio.c_lflag) & (8_u32)) != (0_u32)) as i32),
        (((cfgetispeed_foreign((&mut tio as *mut ::libc::termios).cast_const())) == (13_u32))
            as i32),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    numbers_21();
    strings_22();
    network_23();
    files_and_ids_24();
    processes_25();
    return 0;
}
::libcc2rs::foreign_function_unsafe!(erand48_foreign = erand48(a0: *mut u16 , ) -> f64 );
::libcc2rs::foreign_function_unsafe!(nrand48_foreign = nrand48(a0: *mut u16 , ) -> i64 );
::libcc2rs::foreign_function_unsafe!(jrand48_foreign = jrand48(a0: *mut u16 , ) -> i64 );
::libcc2rs::foreign_function_unsafe!(lcong48_foreign = lcong48(a0: *mut u16 , ) -> ());
::libcc2rs::foreign_function_unsafe!(sincos_foreign = sincos(a0: f64 , a1: *mut f64 , a2: *mut f64 , ) -> ());
::libcc2rs::foreign_function_unsafe!(lgamma_r_foreign = lgamma_r(a0: f64 , a1: *mut i32 , ) -> f64 );
::libcc2rs::foreign_function_unsafe!(finite_foreign = finite(a0: f64 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(getloadavg_foreign = getloadavg(a0: *mut f64 , a1: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(l64a_foreign = l64a(a0: i64 , ) -> *mut libc::c_char );
::libcc2rs::foreign_function_unsafe!(swab_foreign = swab(a0: *const ::libc::c_void , a1: *mut ::libc::c_void , a2: isize , ) -> ());
::libcc2rs::foreign_function_unsafe!(index_foreign = index(a0: *const libc::c_char , a1: i32 , ) -> *mut libc::c_char );
::libcc2rs::foreign_function_unsafe!(rindex_foreign = rindex(a0: *const libc::c_char , a1: i32 , ) -> *mut libc::c_char );
::libcc2rs::foreign_function_unsafe!(iconv_open_foreign = iconv_open(a0: *const libc::c_char , a1: *const libc::c_char , ) -> *mut ::libc::c_void );
::libcc2rs::foreign_function_unsafe!(iconv_foreign = iconv(a0: *mut ::libc::c_void , a1: *mut *mut libc::c_char , a2: *mut usize , a3: *mut *mut libc::c_char , a4: *mut usize , ) -> usize );
::libcc2rs::foreign_function_unsafe!(iconv_close_foreign = iconv_close(a0: *mut ::libc::c_void , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(inet_aton_foreign = inet_aton(a0: *const libc::c_char , a1: *mut ::libc::in_addr , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(inet_ntoa_foreign = inet_ntoa(a0: ::libc::in_addr , ) -> *mut libc::c_char );
::libcc2rs::foreign_function_unsafe!(if_indextoname_foreign = if_indextoname(a0: u32 , a1: *mut libc::c_char , ) -> *mut libc::c_char );
::libcc2rs::foreign_function_unsafe!(gai_strerror_foreign = gai_strerror(a0: i32 , ) -> *const libc::c_char );
::libcc2rs::foreign_function_unsafe!(getnameinfo_foreign = getnameinfo(a0: *const libc::sockaddr , a1: libc::socklen_t , a2: *mut libc::c_char , a3: libc::socklen_t , a4: *mut libc::c_char , a5: libc::socklen_t , a6: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(gethostbyname_foreign = gethostbyname(a0: *const libc::c_char , ) -> *mut hostent );
::libcc2rs::foreign_function_unsafe!(sendfile_foreign = sendfile(a0: i32 , a1: i32 , a2: *mut ::libc::off_t , a3: usize , ) -> isize );
::libcc2rs::foreign_function_unsafe!(copy_file_range_foreign = copy_file_range(a0: i32 , a1: *mut i64 , a2: i32 , a3: *mut i64 , a4: usize , a5: u32 , ) -> isize );
::libcc2rs::foreign_function_unsafe!(readlinkat_foreign = readlinkat(a0: i32 , a1: *const libc::c_char , a2: *mut libc::c_char , a3: usize , ) -> isize );
::libcc2rs::foreign_function_unsafe!(flockfile_foreign = flockfile(a0: *mut ::libc::FILE , ) -> ());
::libcc2rs::foreign_function_unsafe!(getc_unlocked_foreign = getc_unlocked(a0: *mut ::libc::FILE , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(putc_unlocked_foreign = putc_unlocked(a0: i32 , a1: *mut ::libc::FILE , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(putchar_unlocked_foreign = putchar_unlocked(a0: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(funlockfile_foreign = funlockfile(a0: *mut ::libc::FILE , ) -> ());
::libcc2rs::foreign_function_unsafe!(fread_unlocked_foreign = fread_unlocked(a0: *mut ::libc::c_void , a1: usize , a2: usize , a3: *mut ::libc::FILE , ) -> usize );
::libcc2rs::foreign_function_unsafe!(setlinebuf_foreign = setlinebuf(a0: *mut ::libc::FILE , ) -> ());
::libcc2rs::foreign_function_unsafe!(putw_foreign = putw(a0: i32 , a1: *mut ::libc::FILE , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(getw_foreign = getw(a0: *mut ::libc::FILE , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(getresuid_foreign = getresuid(a0: *mut ::libc::uid_t , a1: *mut ::libc::uid_t , a2: *mut ::libc::uid_t , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(getpwnam_r_foreign = getpwnam_r(a0: *const libc::c_char , a1: *mut ::libc::passwd , a2: *mut libc::c_char , a3: usize , a4: *mut *mut ::libc::passwd , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(getgrgid_r_foreign = getgrgid_r(a0: u32 , a1: *mut ::libc::group , a2: *mut libc::c_char , a3: usize , a4: *mut *mut ::libc::group , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(setpwent_foreign = setpwent() -> ());
::libcc2rs::foreign_function_unsafe!(getpwent_foreign = getpwent() -> *mut ::libc::passwd );
::libcc2rs::foreign_function_unsafe!(endpwent_foreign = endpwent() -> ());
::libcc2rs::foreign_function_unsafe!(wait4_foreign = wait4(a0: i32 , a1: *mut i32 , a2: i32 , a3: *mut rusage , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(asctime_r_foreign = asctime_r(a0: *const ::libc::tm , a1: *mut libc::c_char , ) -> *mut libc::c_char );
::libcc2rs::foreign_function_unsafe!(tzset_foreign = tzset() -> ());
::libcc2rs::foreign_function_unsafe!(ctime_r_foreign = ctime_r(a0: *const ::libc::time_t , a1: *mut libc::c_char , ) -> *mut libc::c_char );
::libcc2rs::foreign_function_unsafe!(pthread_getname_np_foreign = pthread_getname_np(a0: u64 , a1: *mut libc::c_char , a2: usize , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(cfmakeraw_foreign = cfmakeraw(a0: *mut ::libc::termios , ) -> ());
::libcc2rs::foreign_function_unsafe!(cfsetispeed_foreign = cfsetispeed(a0: *mut ::libc::termios , a1: u32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(cfgetispeed_foreign = cfgetispeed(a0: *const ::libc::termios , ) -> u32 );
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut files_14);
    libcc2rs::LazyStatic::get(&raw mut directories_15);
    libcc2rs::LazyStatic::get(&raw mut deepest_16);
    libcc2rs::LazyStatic::get(&raw mut sizes_17);
}
