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
pub struct mntent {
    pub mnt_fsname: *mut libc::c_char,
    pub mnt_dir: *mut libc::c_char,
    pub mnt_type: *mut libc::c_char,
    pub mnt_opts: *mut libc::c_char,
    pub mnt_freq: i32,
    pub mnt_passno: i32,
}
pub unsafe fn __cpp2rust_mount_field_0(mut line: *mut *mut libc::c_char) -> *mut libc::c_char {
    let mut from: *mut libc::c_char = (*line).offset(
        (libc::strspn(
            (*line).cast_const(),
            (c" \t".as_ptr().cast_mut()).cast_const(),
        )) as isize,
    );
    let mut field: *mut libc::c_char = from;
    let mut to: *mut libc::c_char = from;
    'loop_: while (((*from) as i32) != 0)
        && (((*from) as i32) != (' ' as i32))
        && (((*from) as i32) != ('\t' as i32))
    {
        if (((*from.offset((0) as isize)) as i32) == ('\\' as i32))
            && (((*from.offset((1) as isize)) as i32) >= ('0' as i32))
            && (((*from.offset((1) as isize)) as i32) <= ('3' as i32))
            && (((*from.offset((2) as isize)) as i32) >= ('0' as i32))
            && (((*from.offset((2) as isize)) as i32) <= ('7' as i32))
            && (((*from.offset((3) as isize)) as i32) >= ('0' as i32))
            && (((*from.offset((3) as isize)) as i32) <= ('7' as i32))
        {
            (*to.postfix_inc()) = (((((((*from.offset((1) as isize)) as i32) - ('0' as i32))
                * (64))
                + ((((*from.offset((2) as isize)) as i32) - ('0' as i32)) * (8)))
                + ((*from.offset((3) as isize)) as i32))
                - ('0' as i32)) as libc::c_char;
            from = (from).wrapping_add((4 as i32) as usize);
        } else if (((*from.offset((0) as isize)) as i32) == ('\\' as i32))
            && (((*from.offset((1) as isize)) as i32) == ('\\' as i32))
        {
            (*to.postfix_inc()) = ('\\' as i32) as libc::c_char;
            from = (from).wrapping_add((2 as i32) as usize);
        } else {
            (*to.postfix_inc()) = *from.postfix_inc();
        }
    }
    (*line) = if ((*from) as i32) != 0 {
        from.offset((1) as isize)
    } else {
        from
    };
    (*to) = ('\0' as i32) as libc::c_char;
    return field;
}
pub unsafe fn __cpp2rust_write_mount_field_1(
    mut stream: *mut ::libc::FILE,
    mut field: *const libc::c_char,
) {
    'loop_: while (*field) != 0 {
        'for_body: {
            if !(libc::strchr(
                (c" \t\n\\".as_ptr().cast_mut()).cast_const(),
                (*field) as i32,
            ))
            .is_null()
            {
                libc::fprintf(
                    stream as *mut ::libc::FILE,
                    (c"\\%03o".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    ((*field) as u8) as i32,
                );
            } else {
                libc::fputc((*field) as i32, stream);
            }
        }
        field.prefix_inc();
    }
}
pub unsafe fn setmntent_2(
    mut file: *const libc::c_char,
    mut mode: *const libc::c_char,
) -> *mut ::libc::FILE {
    return libc::fopen(file, mode);
}
pub unsafe fn endmntent_3(mut stream: *mut ::libc::FILE) -> i32 {
    if !(stream).is_null() {
        libc::fclose(stream);
    }
    return 1;
}
pub unsafe fn getmntent_r_4(
    mut stream: *mut ::libc::FILE,
    mut result: *mut mntent,
    mut buffer: *mut libc::c_char,
    mut size: i32,
) -> *mut mntent {
    'loop_: while true {
        if !(!(libc::fgets(buffer, size, stream)).is_null()) {
            return std::ptr::null_mut();
        }
        let mut end: *mut libc::c_char = libc::strchr((buffer).cast_const(), '\n' as i32);
        if !(end).is_null() {
            (*end) = ('\0' as i32) as libc::c_char;
        } else {
            let mut c: i32 = 0_i32;
            'loop_: while (({
                c = libc::fgetc(stream);
                c
            }) != (-1_i32))
                && ((c) != ('\n' as i32))
            {}
        }
        let mut line: *mut libc::c_char = buffer.offset(
            (libc::strspn(
                (buffer).cast_const(),
                (c" \t".as_ptr().cast_mut()).cast_const(),
            )) as isize,
        );
        if (!((*line) != 0)) || (((*line) as i32) == ('#' as i32)) {
            continue 'loop_;
        }
        (*result).mnt_fsname = __cpp2rust_mount_field_0(&mut line as *mut *mut libc::c_char);
        (*result).mnt_dir = __cpp2rust_mount_field_0(&mut line as *mut *mut libc::c_char);
        (*result).mnt_type = __cpp2rust_mount_field_0(&mut line as *mut *mut libc::c_char);
        (*result).mnt_opts = __cpp2rust_mount_field_0(&mut line as *mut *mut libc::c_char);
        (*result).mnt_freq = libc::atoi((line).cast_const());
        line = (line).wrapping_add(libc::strspn(
            (line).cast_const(),
            (c" \t".as_ptr().cast_mut()).cast_const(),
        ) as usize);
        line = (line).wrapping_add(libc::strcspn(
            (line).cast_const(),
            (c" \t".as_ptr().cast_mut()).cast_const(),
        ) as usize);
        (*result).mnt_passno = libc::atoi((line).cast_const());
        return result;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn getmntent_5(mut stream: *mut ::libc::FILE) -> *mut mntent {
    return {
        let _buffer: *mut libc::c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_7)).as_mut_ptr();
        let _size: i32 = ::std::mem::size_of::<[libc::c_char; 4096]>() as i32;
        getmntent_r_4(
            stream,
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut entry_6)) as *mut mntent,
            _buffer,
            _size,
        )
    };
}
static mut entry_6: std::cell::LazyCell<mntent> =
    std::cell::LazyCell::new(|| unsafe { <mntent>::default() });
static mut buffer_7: std::cell::LazyCell<[libc::c_char; 4096]> =
    std::cell::LazyCell::new(|| unsafe { [0 as libc::c_char; 4096] });
pub unsafe fn addmntent_8(mut stream: *mut ::libc::FILE, mut entry: *const mntent) -> i32 {
    if libc::fseek(stream, (0_i64) as ::libc::c_long, ::libc::SEEK_END) != 0 {
        return 1;
    }
    __cpp2rust_write_mount_field_1(stream, ((*entry).mnt_fsname).cast_const());
    libc::fputc(' ' as i32, stream);
    __cpp2rust_write_mount_field_1(stream, ((*entry).mnt_dir).cast_const());
    libc::fputc(' ' as i32, stream);
    __cpp2rust_write_mount_field_1(stream, ((*entry).mnt_type).cast_const());
    libc::fputc(' ' as i32, stream);
    __cpp2rust_write_mount_field_1(stream, ((*entry).mnt_opts).cast_const());
    libc::fprintf(
        stream as *mut ::libc::FILE,
        (c" %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*entry).mnt_freq,
        (*entry).mnt_passno,
    );
    return if libc::fflush(stream) != 0 { 1 } else { 0 };
}
pub unsafe fn hasmntopt_9(
    mut entry: *const mntent,
    mut option: *const libc::c_char,
) -> *mut libc::c_char {
    let mut size: usize = libc::strlen(option);
    {
        let mut rest: *mut libc::c_char = (*entry).mnt_opts;
        'loop_: while !({
            rest = libc::strstr((rest).cast_const(), option);
            rest
        })
        .is_null()
        {
            if (((rest) == ((*entry).mnt_opts))
                || (((*rest.offset((-1_i32) as isize)) as i32) == (',' as i32)))
                && ((((*rest.offset((size) as isize)) as i32) == ('\0' as i32))
                    || (((*rest.offset((size) as isize)) as i32) == ('=' as i32))
                    || (((*rest.offset((size) as isize)) as i32) == (',' as i32)))
            {
                return rest;
            }
            rest = libc::strchr((rest).cast_const(), ',' as i32);
            if !(!(rest).is_null()) {
                break;
            }
            rest.prefix_inc();
        }
    }
    return std::ptr::null_mut();
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct ether_addr {
    pub ether_addr_octet: [u8; 6],
}
pub unsafe fn __cpp2rust_read_ether_10(
    mut from: *const libc::c_char,
    mut to: *mut ether_addr,
) -> *const libc::c_char {
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                if !(libcc2rs::ctype::isxdigit(((*from) as u8) as i32) != 0) {
                    return std::ptr::null();
                }
                let mut number: i32 = 0;
                {
                    let mut j: i32 = 0;
                    'loop_: while ((j) < (2))
                        && (libcc2rs::ctype::isxdigit(((*from) as u8) as i32) != 0)
                    {
                        'for_body: {
                            let mut c: i32 = libcc2rs::ctype::tolower(((*from) as u8) as i32);
                            number = ((number) * (16))
                                + (if (c) <= ('9' as i32) {
                                    (c) - ('0' as i32)
                                } else {
                                    ((c) - ('a' as i32)) + (10)
                                });
                        }
                        {
                            j.prefix_inc();
                            from.prefix_inc()
                        };
                    }
                }
                (*to).ether_addr_octet[(i) as usize] = number as u8;
                if ((i) < (5)) && (((*from.postfix_inc()) as i32) != (':' as i32)) {
                    return std::ptr::null();
                }
            }
            i.prefix_inc();
        }
    }
    return from;
}
pub unsafe fn ether_ntoa_r_11(
    mut addr: *const ether_addr,
    mut buf: *mut libc::c_char,
) -> *mut libc::c_char {
    let mut a: *const u8 = (*addr).ether_addr_octet.as_ptr();
    libc::sprintf(
        buf as *mut libc::c_char,
        (c"%x:%x:%x:%x:%x:%x".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*a.offset((0) as isize)) as i32,
        (*a.offset((1) as isize)) as i32,
        (*a.offset((2) as isize)) as i32,
        (*a.offset((3) as isize)) as i32,
        (*a.offset((4) as isize)) as i32,
        (*a.offset((5) as isize)) as i32,
    );
    return buf;
}
pub unsafe fn ether_ntoa_12(mut addr: *const ether_addr) -> *mut libc::c_char {
    return ether_ntoa_r_11(
        addr,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut buf_13)).as_mut_ptr(),
    );
}
static mut buf_13: std::cell::LazyCell<[libc::c_char; 18]> =
    std::cell::LazyCell::new(|| unsafe { [0 as libc::c_char; 18] });
pub unsafe fn ether_aton_r_14(
    mut asc: *const libc::c_char,
    mut addr: *mut ether_addr,
) -> *mut ether_addr {
    return if !(__cpp2rust_read_ether_10(asc, addr)).is_null() {
        addr
    } else {
        std::ptr::null_mut()
    };
}
pub unsafe fn ether_aton_15(mut asc: *const libc::c_char) -> *mut ether_addr {
    return ether_aton_r_14(
        asc,
        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut addr_16)) as *mut ether_addr,
    );
}
static mut addr_16: std::cell::LazyCell<ether_addr> =
    std::cell::LazyCell::new(|| unsafe { <ether_addr>::default() });
pub unsafe fn ether_line_17(
    mut line: *const libc::c_char,
    mut addr: *mut ether_addr,
    mut name: *mut libc::c_char,
) -> i32 {
    line =
        (line).wrapping_add(libc::strspn(line, (c" \t".as_ptr().cast_mut()).cast_const()) as usize);
    line = __cpp2rust_read_ether_10(line, addr);
    if (!(!(line).is_null()))
        || ((((*line) as i32) != (' ' as i32)) && (((*line) as i32) != ('\t' as i32)))
    {
        return -1_i32;
    }
    line =
        (line).wrapping_add(libc::strspn(line, (c" \t".as_ptr().cast_mut()).cast_const()) as usize);
    let mut size: usize = libc::strcspn(line, (c" \t\n#".as_ptr().cast_mut()).cast_const());
    if (size) == (0_usize) {
        return -1_i32;
    }
    {
        let mut __tmp_0 = { name as *mut ::libc::c_void };
        let mut __tmp_1 = { line as *const ::libc::c_void };
        if (size) != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, size)
        }
        (__tmp_0)
    };
    (*name.offset((size) as isize)) = ('\0' as i32) as libc::c_char;
    return 0;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __cpp2rust_catalog {
    pub __width: u32,
    pub __depth: u32,
    pub __table: *mut u32,
    pub __strings: *mut libc::c_char,
}
pub unsafe fn __cpp2rust_read_catalog_18(mut path: *const libc::c_char) -> *mut __cpp2rust_catalog {
    let mut file: *mut ::libc::FILE = libc::fopen(path, (c"rb".as_ptr().cast_mut()).cast_const());
    if !(!(file).is_null()) {
        return std::ptr::null_mut();
    }
    let mut catalog: *mut __cpp2rust_catalog = std::ptr::null_mut();
    let mut header: [u32; 3] = [0_u32; 3];
    if ((c_fread(
        header.as_mut_ptr() as *mut ::libc::c_void,
        ::std::mem::size_of::<u32>(),
        3_usize,
        file,
    )) == (3_usize))
        && ((header[(0) as usize]) == (2516846814_u32))
        && ((header[(1) as usize]) > (0_u32))
        && ((header[(2) as usize]) > (0_u32))
        && ((header[(1) as usize]) < (((1) << (20)) as u32))
        && ((header[(2) as usize]) < (((1) << (10)) as u32))
    {
        let mut count: usize = ((header[(1) as usize] as usize)
            .wrapping_mul(header[(2) as usize] as usize))
        .wrapping_mul(3_usize);
        let mut strings: i64 = (12_i64) + (((count as i64) * (4_i64)) * (2_i64));
        libc::fseek(file, (0_i64) as ::libc::c_long, ::libc::SEEK_END);
        let mut size: i64 = (libc::ftell(file) as i64) - (strings);
        libc::fseek(file, (12_i64) as ::libc::c_long, ::libc::SEEK_SET);
        if (size) > (0_i64) {
            catalog =
                (c_malloc(::std::mem::size_of::<__cpp2rust_catalog>())) as *mut __cpp2rust_catalog;
            (*catalog).__width = header[(1) as usize];
            (*catalog).__depth = header[(2) as usize];
            (*catalog).__table = (c_malloc(
                (count as u64).wrapping_mul(::std::mem::size_of::<u32>() as u64) as usize,
            )) as *mut u32;
            (*catalog).__strings = (c_malloc(size as usize)) as *mut libc::c_char;
            if ((c_fread(
                (*catalog).__table as *mut ::libc::c_void,
                ::std::mem::size_of::<u32>(),
                count,
                file,
            )) != (count))
                || (libc::fseek(file, (strings) as ::libc::c_long, ::libc::SEEK_SET) != 0)
                || ((c_fread(
                    (*catalog).__strings as *mut ::libc::c_void,
                    1_usize,
                    size as usize,
                    file,
                )) != (size as usize))
            {
                c_free((*catalog).__table as *mut ::libc::c_void);
                c_free((*catalog).__strings as *mut ::libc::c_void);
                c_free(catalog as *mut ::libc::c_void);
                catalog = std::ptr::null_mut();
            }
        }
    }
    libc::fclose(file);
    if !(!(catalog).is_null()) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EINVAL;
    }
    return catalog;
}
pub unsafe fn __cpp2rust_catalog_path_19(
    mut path: *mut libc::c_char,
    mut size: usize,
    mut pattern: *const libc::c_char,
    mut length: usize,
    mut name: *const libc::c_char,
    mut locale: *const libc::c_char,
) {
    let mut end: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (length)) && (((end).wrapping_add(1_usize)) < (size)) {
            'for_body: {
                let mut part: *const libc::c_char = std::ptr::null();
                let mut count: usize = 0_usize;
                if (((*pattern.offset((i) as isize)) as i32) == ('%' as i32))
                    && (((i).wrapping_add(1_usize)) < (length))
                {
                    i.prefix_inc();
                    if ((*pattern.offset((i) as isize)) as i32) == ('N' as i32) {
                        part = name;
                        count = libc::strlen(name);
                    } else if ((*pattern.offset((i) as isize)) as i32) == ('L' as i32) {
                        part = locale;
                        count = libc::strlen(locale);
                    } else if ((*pattern.offset((i) as isize)) as i32) == ('l' as i32) {
                        part = locale;
                        count = libc::strcspn(locale, (c"_.@".as_ptr().cast_mut()).cast_const());
                    } else if ((*pattern.offset((i) as isize)) as i32) == ('t' as i32) {
                        part = (libc::strchr(locale, '_' as i32)).cast_const();
                        part = if !(part).is_null() {
                            part.offset((1) as isize)
                        } else {
                            c"".as_ptr().cast_mut() as *const libc::c_char
                        };
                        count = libc::strcspn(part, (c".@".as_ptr().cast_mut()).cast_const());
                    } else if ((*pattern.offset((i) as isize)) as i32) == ('c' as i32) {
                        part = (libc::strchr(locale, '.' as i32)).cast_const();
                        part = if !(part).is_null() {
                            part.offset((1) as isize)
                        } else {
                            c"".as_ptr().cast_mut() as *const libc::c_char
                        };
                        count = libc::strcspn(part, (c"@".as_ptr().cast_mut()).cast_const());
                    } else {
                        part = pattern.offset((i) as isize);
                        count = 1_usize;
                    }
                } else {
                    part = pattern.offset((i) as isize);
                    count = 1_usize;
                }
                if (count) > (((size).wrapping_sub(1_usize)).wrapping_sub(end)) {
                    count = ((size).wrapping_sub(1_usize)).wrapping_sub(end);
                }
                {
                    let mut __tmp_2 = { path.offset((end) as isize) as *mut ::libc::c_void };
                    let mut __tmp_3 = { part as *const ::libc::c_void };
                    if (count) != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, count)
                    }
                    (__tmp_2)
                };
                end = (end).wrapping_add(count);
            }
            i.prefix_inc();
        }
    }
    (*path.offset((end) as isize)) = ('\0' as i32) as libc::c_char;
}
pub unsafe fn catopen_20(mut name: *const libc::c_char, mut flag: i32) -> *mut ::libc::c_void {
    if !(libc::strchr(name, '/' as i32)).is_null() {
        let mut catalog: *mut __cpp2rust_catalog = __cpp2rust_read_catalog_18(name);
        return if !(catalog).is_null() {
            catalog as *mut ::libc::c_void
        } else {
            -1_i32 as *mut ::libc::c_void
        };
    }
    let mut locale: *const libc::c_char = (if (flag) == (1) {
        libc::setlocale(5, std::ptr::null())
    } else {
        libc::getenv((c"LANG".as_ptr().cast_mut()).cast_const())
    })
    .cast_const();
    if (!(!(locale).is_null())) || (!((*locale) != 0)) {
        locale = (c"C".as_ptr().cast_mut()).cast_const();
    }
    let mut paths: *const libc::c_char =
        (libc::getenv((c"NLSPATH".as_ptr().cast_mut()).cast_const())).cast_const();
    if !(!(paths).is_null()) {
        paths = ( c"/usr/share/locale/%L/%N:/usr/share/locale/%L/LC_MESSAGES/%N:/usr/share/locale/%l/%N:/usr/share/locale/%l/LC_MESSAGES/%N" .as_ptr() .cast_mut() ) .cast_const() ;
    }
    'loop_: while (*paths) != 0 {
        let mut length: usize = libc::strcspn(paths, (c":".as_ptr().cast_mut()).cast_const());
        let mut path: [libc::c_char; 4096] = [0 as libc::c_char; 4096];
        {
            let _path: *mut libc::c_char = path.as_mut_ptr();
            let _size: usize = ::std::mem::size_of::<[libc::c_char; 4096]>();
            let _pattern: *const libc::c_char = if length != 0 {
                paths
            } else {
                c"%N".as_ptr().cast_mut() as *const libc::c_char
            };
            let _length: usize = if length != 0 { length } else { 2_usize };
            __cpp2rust_catalog_path_19(_path, _size, _pattern, _length, name, locale)
        };
        let mut catalog: *mut __cpp2rust_catalog =
            __cpp2rust_read_catalog_18((path.as_mut_ptr()).cast_const());
        if !(catalog).is_null() {
            return catalog as *mut ::libc::c_void;
        }
        paths = (paths).wrapping_add((length).wrapping_add(
            ((((*paths.offset((length) as isize)) as i32) == (':' as i32)) as i32) as usize,
        ) as usize);
    }
    (*libcc2rs::cpp2rust_errno_unsafe()) = libc::ENOENT;
    return -1_i32 as *mut ::libc::c_void;
}
pub unsafe fn catgets_21(
    mut descriptor: *mut ::libc::c_void,
    mut set: i32,
    mut message: i32,
    mut string: *const libc::c_char,
) -> *mut libc::c_char {
    if (!(!(descriptor).is_null()))
        || ((descriptor) == (-1_i32 as *mut ::libc::c_void))
        || ((set) < (1))
        || ((message) < (0))
    {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EBADF;
        return string as *mut libc::c_char;
    }
    let mut catalog: *mut __cpp2rust_catalog = descriptor as *mut __cpp2rust_catalog;
    let mut key: u32 = (set as u32).wrapping_add(1_u32);
    let mut idx: usize = ((((key).wrapping_mul(message as u32)).wrapping_rem((*catalog).__width))
        as usize)
        .wrapping_mul(3_usize);
    {
        let mut i: u32 = 0_u32;
        'loop_: while (i) < ((*catalog).__depth) {
            'for_body: {
                if ((*(*catalog).__table.offset((idx) as isize)) == (key))
                    && ((*(*catalog)
                        .__table
                        .offset(((idx).wrapping_add(1_usize)) as isize))
                        == (message as u32))
                {
                    return (*catalog).__strings.offset(
                        (*(*catalog)
                            .__table
                            .offset(((idx).wrapping_add(2_usize)) as isize))
                            as isize,
                    );
                }
                idx = (idx).wrapping_add(((*catalog).__width as usize).wrapping_mul(3_usize));
            }
            i.prefix_inc();
        }
    }
    (*libcc2rs::cpp2rust_errno_unsafe()) = libc::ENOMSG;
    return string as *mut libc::c_char;
}
pub unsafe fn catclose_22(mut descriptor: *mut ::libc::c_void) -> i32 {
    if (!(!(descriptor).is_null())) || ((descriptor) == (-1_i32 as *mut ::libc::c_void)) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EBADF;
        return -1_i32;
    }
    let mut catalog: *mut __cpp2rust_catalog = descriptor as *mut __cpp2rust_catalog;
    c_free((*catalog).__table as *mut ::libc::c_void);
    c_free((*catalog).__strings as *mut ::libc::c_void);
    c_free(catalog as *mut ::libc::c_void);
    return 0;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut name: [libc::c_char; 25] = std::mem::transmute(*b"/tmp/cpp2rust-mnt-XXXXXX\0");
    libc::close(libc::mkstemp(name.as_mut_ptr()));
    let mut f: *mut ::libc::FILE = setmntent_2(
        (name.as_mut_ptr()).cast_const(),
        (c"w+".as_ptr().cast_mut()).cast_const(),
    );
    let mut e: mntent = mntent {
        mnt_fsname: c"/dev/a b".as_ptr().cast_mut(),
        mnt_dir: c"/mnt\t1".as_ptr().cast_mut(),
        mnt_type: c"ext4".as_ptr().cast_mut(),
        mnt_opts: c"rw,uid=5,noauto".as_ptr().cast_mut(),
        mnt_freq: 1,
        mnt_passno: 2,
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        addmntent_8(f, (&raw mut e as *mut mntent).cast_const()),
    );
    e.mnt_fsname = c"none\\".as_ptr().cast_mut();
    e.mnt_opts = c"ro".as_ptr().cast_mut();
    addmntent_8(f, (&raw mut e as *mut mntent).cast_const());
    libc::fputs(
        (c"# comment\n\n  x y z defaults\n".as_ptr().cast_mut()).cast_const(),
        f,
    );
    libc::rewind(f);
    let mut line: [libc::c_char; 100] = [0 as libc::c_char; 100];
    'loop_: while !(libc::fgets(
        line.as_mut_ptr(),
        ::std::mem::size_of::<[libc::c_char; 100]>() as i32,
        f,
    ))
    .is_null()
    {
        libc::fputs((line.as_mut_ptr()).cast_const(), c_stdout());
    }
    libc::rewind(f);
    let mut m: *mut mntent = std::ptr::null_mut();
    'loop_: while !({
        m = getmntent_5(f);
        m
    })
    .is_null()
    {
        libc::printf(
            (c"[%s] [%s] [%s] [%s] %d %d\n".as_ptr().cast_mut()).cast_const()
                as *const libc::c_char,
            (*m).mnt_fsname,
            (*m).mnt_dir,
            (*m).mnt_type,
            (*m).mnt_opts,
            (*m).mnt_freq,
            (*m).mnt_passno,
        );
        let mut o: *mut libc::c_char =
            hasmntopt_9((m).cast_const(), (c"uid".as_ptr().cast_mut()).cast_const());
        libc::printf(
            (c"%s %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            if !(o).is_null() {
                o
            } else {
                c"-".as_ptr().cast_mut()
            },
            ((hasmntopt_9((m).cast_const(), (c"auto".as_ptr().cast_mut()).cast_const())).is_null())
                as i32,
            (!((hasmntopt_9((m).cast_const(), (c"rw".as_ptr().cast_mut()).cast_const())).is_null()))
                as i32,
        );
    }
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        endmntent_3(f),
    );
    libc::unlink((name.as_mut_ptr()).cast_const());
    let mut a: *mut ether_addr = ether_aton_15((c"1:2:A:b:ff:0".as_ptr().cast_mut()).cast_const());
    libc::puts((ether_ntoa_12((a).cast_const())).cast_const());
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((ether_aton_15((c"1:2:3".as_ptr().cast_mut()).cast_const())).is_null()) as i32,
    );
    let mut b: ether_addr = <ether_addr>::default();
    let mut host: [libc::c_char; 50] = [0 as libc::c_char; 50];
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ether_line_17(
            (c"00:11:22:33:44:55 my-host # x".as_ptr().cast_mut()).cast_const(),
            &mut b as *mut ether_addr,
            host.as_mut_ptr(),
        ),
    );
    libc::printf(
        (c"%s %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        host.as_mut_ptr(),
        ether_ntoa_12((&raw mut b as *mut ether_addr).cast_const()),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((ether_line_17(
            (c"zz".as_ptr().cast_mut()).cast_const(),
            &mut b as *mut ether_addr,
            host.as_mut_ptr(),
        )) != (0)) as i32,
    );
    let mut none: *mut ::libc::c_void =
        catopen_20((c"/nonexistent".as_ptr().cast_mut()).cast_const(), 0);
    libc::printf(
        (c"%d %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((none) == (-1_i32 as *mut ::libc::c_void)) as i32,
        catgets_21(none, 1, 1, (c"default".as_ptr().cast_mut()).cast_const()),
    );
    let mut g: *mut ::libc::FILE = libc::fopen(
        (c"/tmp/cpp2rust.msg".as_ptr().cast_mut()).cast_const(),
        (c"w".as_ptr().cast_mut()).cast_const(),
    );
    libc::fputs(
        (c"$set 1\n1 hello\n2 world %d\n$set 3\n1 three\n7 seven\n"
            .as_ptr()
            .cast_mut())
        .cast_const(),
        g,
    );
    libc::fclose(g);
    libc::system(
        (c"gencat /tmp/cpp2rust.cat /tmp/cpp2rust.msg"
            .as_ptr()
            .cast_mut())
        .cast_const(),
    );
    let mut c: *mut ::libc::c_void =
        catopen_20((c"/tmp/cpp2rust.cat".as_ptr().cast_mut()).cast_const(), 1);
    libc::printf(
        (c"%s ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        catgets_21(c, 1, 1, (c"d".as_ptr().cast_mut()).cast_const()),
    );
    libc::printf(
        (catgets_21(c, 1, 2, (c"d".as_ptr().cast_mut()).cast_const())).cast_const()
            as *const libc::c_char,
        5,
    );
    libc::printf(
        (c" %s %s %s %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        catgets_21(c, 3, 1, (c"d".as_ptr().cast_mut()).cast_const()),
        catgets_21(c, 3, 7, (c"d".as_ptr().cast_mut()).cast_const()),
        catgets_21(c, 2, 1, (c"d".as_ptr().cast_mut()).cast_const()),
        catgets_21(c, 1, 3, (c"d".as_ptr().cast_mut()).cast_const()),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        catclose_22(c),
    );
    libc::setenv(
        (c"NLSPATH".as_ptr().cast_mut()).cast_const(),
        (c"/none/%N:/tmp/%N.cat".as_ptr().cast_mut()).cast_const(),
        1,
    );
    c = catopen_20((c"cpp2rust".as_ptr().cast_mut()).cast_const(), 0);
    libc::puts((catgets_21(c, 1, 1, (c"d".as_ptr().cast_mut()).cast_const())).cast_const());
    catclose_22(c);
    libc::unlink((c"/tmp/cpp2rust.cat".as_ptr().cast_mut()).cast_const());
    libc::unlink((c"/tmp/cpp2rust.msg".as_ptr().cast_mut()).cast_const());
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
