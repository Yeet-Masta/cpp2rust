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
pub struct _ftsent {
    pub fts_cycle: *mut _ftsent,
    pub fts_parent: *mut _ftsent,
    pub fts_link: *mut _ftsent,
    pub fts_number: i64,
    pub fts_pointer: *mut ::libc::c_void,
    pub fts_accpath: *mut libc::c_char,
    pub fts_path: *mut libc::c_char,
    pub fts_errno: i32,
    pub fts_pathlen: u16,
    pub fts_namelen: u16,
    pub fts_ino: u64,
    pub fts_dev: u64,
    pub fts_nlink: u64,
    pub fts_level: i16,
    pub fts_info: u16,
    pub fts_instr: u16,
    pub fts_statp: *mut ::libc::stat,
    pub __stat: ::libc::stat,
    pub fts_name: [libc::c_char; 256],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct FTS_struct {
    pub fts_cur: *mut _ftsent,
    pub fts_child: *mut _ftsent,
    pub fts_dev: u64,
    pub fts_compar: Option<unsafe fn(*mut *const _ftsent, *mut *const _ftsent) -> i32>,
    pub fts_options: i32,
}
pub unsafe fn __cpp2rust_fts_entry_0(
    mut parent: *mut _ftsent,
    mut name: *const libc::c_char,
) -> *mut _ftsent {
    let mut entry: *mut _ftsent =
        (c_calloc(1_usize, ::std::mem::size_of::<_ftsent>())) as *mut _ftsent;
    let mut start: usize = 0_usize;
    if !((*parent).fts_path).is_null() {
        start = libc::strlen(((*parent).fts_path).cast_const());
        if ((start) > (0_usize))
            && (((*(*parent)
                .fts_path
                .offset(((start).wrapping_sub(1_usize)) as isize)) as i32)
                == ('/' as i32))
        {
            start.prefix_dec();
        }
    }
    (*entry).fts_path = (c_malloc(
        ((start as u64).wrapping_add(libc::strlen(name) as u64)).wrapping_add(2_u64) as usize,
    )) as *mut libc::c_char;
    if !((*parent).fts_path).is_null() {
        {
            let mut __tmp_0 = { (*entry).fts_path as *mut ::libc::c_void };
            let mut __tmp_1 = { (*parent).fts_path as *const ::libc::c_void };
            if (start) != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, start)
            }
            (__tmp_0)
        };
        (*(*entry).fts_path.offset((start.postfix_inc()) as isize)) = ('/' as i32) as libc::c_char;
    }
    libc::strcpy((*entry).fts_path.offset((start) as isize), name);
    libc::strncpy(
        (*entry).fts_name.as_mut_ptr(),
        name,
        (::std::mem::size_of::<[libc::c_char; 256]>() as usize).wrapping_sub(1_usize),
    );
    (*entry).fts_accpath = (*entry).fts_path;
    (*entry).fts_pathlen = (libc::strlen(((*entry).fts_path).cast_const())) as u16;
    (*entry).fts_namelen = (libc::strlen(((*entry).fts_name.as_mut_ptr()).cast_const())) as u16;
    (*entry).fts_parent = parent;
    (*entry).fts_level = (((*parent).fts_level as i32) + (1)) as i16;
    (*entry).fts_instr = 3_u16;
    (*entry).fts_statp = &mut (*entry).__stat as *mut ::libc::stat;
    return entry;
}
pub unsafe fn __cpp2rust_fts_free_1(mut entry: *mut _ftsent) {
    c_free((*entry).fts_path as *mut ::libc::c_void);
    c_free(entry as *mut ::libc::c_void);
}
pub unsafe fn __cpp2rust_fts_free_list_2(mut entry: *mut _ftsent) {
    'loop_: while !(entry).is_null() {
        let mut next: *mut _ftsent = (*entry).fts_link;
        __cpp2rust_fts_free_1(entry);
        entry = next;
    }
}
pub unsafe fn __cpp2rust_fts_stat_3(
    mut fts: *mut FTS_struct,
    mut entry: *mut _ftsent,
    mut follow: i32,
) -> u16 {
    let mut info: *mut ::libc::stat = (*entry).fts_statp;
    (*entry).fts_errno = 0;
    if ((((*fts).fts_options) & (2)) != 0) || (follow != 0) {
        if libc::stat(((*entry).fts_accpath).cast_const(), info) != 0 {
            let mut error: i32 = *libcc2rs::cpp2rust_errno_unsafe();
            if (libc::lstat(((*entry).fts_accpath).cast_const(), info)) == (0) {
                (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
                return 13_u16;
            }
            (*entry).fts_errno = error;
            (*info) = std::mem::zeroed();
            return 10_u16;
        }
    } else if libc::lstat(((*entry).fts_accpath).cast_const(), info) != 0 {
        (*entry).fts_errno = *libcc2rs::cpp2rust_errno_unsafe();
        (*info) = std::mem::zeroed();
        return 10_u16;
    }
    if (((*info).st_mode) & (61440_u32)) == ((16384) as u32) {
        (*entry).fts_dev = (*info).st_dev;
        (*entry).fts_ino = (*info).st_ino;
        (*entry).fts_nlink = (*info).st_nlink;
        if ((libc::strcmp(
            ((*entry).fts_name.as_mut_ptr()).cast_const(),
            (c".".as_ptr().cast_mut()).cast_const(),
        )) == (0))
            || ((libc::strcmp(
                ((*entry).fts_name.as_mut_ptr()).cast_const(),
                (c"..".as_ptr().cast_mut()).cast_const(),
            )) == (0))
        {
            return 5_u16;
        }
        {
            let mut dir: *mut _ftsent = (*entry).fts_parent;
            'loop_: while ((*dir).fts_level as i32) >= (0) {
                'for_body: {
                    if (((*dir).fts_ino) == ((*entry).fts_ino))
                        && (((*dir).fts_dev) == ((*entry).fts_dev))
                    {
                        (*entry).fts_cycle = dir;
                        return 2_u16;
                    }
                }
                dir = (*dir).fts_parent;
            }
        }
        return 1_u16;
    }
    if (((*info).st_mode) & (61440_u32)) == ((40960) as u32) {
        return 12_u16;
    }
    return if (((*info).st_mode) & (61440_u32)) == ((32768) as u32) {
        8
    } else {
        3
    } as u16;
}
pub unsafe fn __cpp2rust_fts_sort_4(
    mut fts: *mut FTS_struct,
    mut list: *mut _ftsent,
    mut count: usize,
) -> *mut _ftsent {
    if ((count) < (2_usize)) || (!(!((*fts).fts_compar).is_none())) {
        return list;
    }
    let mut last: *mut _ftsent = list;
    {
        let mut i: usize = 1_usize;
        'loop_: while (i) < ((count).wrapping_div(2_usize)) {
            'for_body: {
                last = (*last).fts_link;
            }
            i.prefix_inc();
        }
    }
    let mut b: *const _ftsent = ((*last).fts_link).cast_const();
    (*last).fts_link = std::ptr::null_mut();
    let mut a: *const _ftsent =
        (__cpp2rust_fts_sort_4(fts, list, (count).wrapping_div(2_usize))).cast_const();
    b = (__cpp2rust_fts_sort_4(
        fts,
        b as *mut _ftsent,
        (count).wrapping_sub((count).wrapping_div(2_usize)),
    ))
    .cast_const();
    let mut sorted: *mut _ftsent = std::ptr::null_mut();
    last = std::ptr::null_mut();
    'loop_: while (!(a).is_null()) && (!(b).is_null()) {
        let mut next: *mut _ftsent = std::ptr::null_mut();
        if (((*fts).fts_compar).unwrap()(
            &mut a as *mut *const _ftsent,
            &mut b as *mut *const _ftsent,
        )) <= (0)
        {
            next = a as *mut _ftsent;
            a = ((*a).fts_link).cast_const();
        } else {
            next = b as *mut _ftsent;
            b = ((*b).fts_link).cast_const();
        }
        if !(last).is_null() {
            (*last).fts_link = next;
        } else {
            sorted = next;
        }
        last = next;
    }
    (*last).fts_link = (if !(a).is_null() { a } else { b }) as *mut _ftsent;
    return sorted;
}
pub unsafe fn __cpp2rust_fts_build_5(
    mut fts: *mut FTS_struct,
    mut only_names: i32,
    mut read: i32,
) -> *mut _ftsent {
    let mut dir: *mut _ftsent = (*fts).fts_cur;
    let mut stream: *mut ::libc::DIR = libc::opendir(((*dir).fts_accpath).cast_const());
    if !(!(stream).is_null()) {
        if read != 0 {
            (*dir).fts_info = 4_u16;
            (*dir).fts_errno = *libcc2rs::cpp2rust_errno_unsafe();
        }
        return std::ptr::null_mut();
    }
    let mut no_stat: i32 =
        (((((*fts).fts_options) & (8)) != 0) && ((((*fts).fts_options) & (16)) != 0)) as i32;
    let mut head: *mut _ftsent = std::ptr::null_mut();
    let mut tail: *mut _ftsent = std::ptr::null_mut();
    let mut count: usize = 0_usize;
    {
        let mut file: *mut ::libc::dirent = std::ptr::null_mut();
        'loop_: while !({
            file = libc::readdir(stream);
            file
        })
        .is_null()
        {
            if (!((((*fts).fts_options) & (32)) != 0))
                && (((libc::strcmp(
                    ((*file).d_name.as_mut_ptr()).cast_const(),
                    (c".".as_ptr().cast_mut()).cast_const(),
                )) == (0))
                    || ((libc::strcmp(
                        ((*file).d_name.as_mut_ptr()).cast_const(),
                        (c"..".as_ptr().cast_mut()).cast_const(),
                    )) == (0)))
            {
                continue 'loop_;
            }
            let mut entry: *mut _ftsent =
                __cpp2rust_fts_entry_0(dir, ((*file).d_name.as_mut_ptr()).cast_const());
            if (only_names != 0)
                || ((no_stat != 0)
                    && (((*file).d_type as i32) != (0))
                    && (((*file).d_type as i32) != (4)))
            {
                (*entry).fts_info = 11_u16;
            } else {
                (*entry).fts_info = __cpp2rust_fts_stat_3(fts, entry, 0);
            }
            if !(tail).is_null() {
                (*tail).fts_link = entry;
            } else {
                head = entry;
            }
            tail = entry;
            count.prefix_inc();
        }
    }
    libc::closedir(stream);
    if (!(!(head).is_null())) && (read != 0) {
        (*dir).fts_info = 6_u16;
    }
    return __cpp2rust_fts_sort_4(fts, head, count);
}
pub unsafe fn fts_open_6(
    mut paths: *const *mut libc::c_char,
    mut options: i32,
    mut compare: Option<unsafe fn(*mut *const _ftsent, *mut *const _ftsent) -> i32>,
) -> *mut FTS_struct {
    if ((options) & (!255)) != 0 {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EINVAL;
        return std::ptr::null_mut();
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while !(*paths.offset((i) as isize)).is_null() {
            'for_body: {
                if !((*(*paths.offset((i) as isize))) != 0) {
                    (*libcc2rs::cpp2rust_errno_unsafe()) = libc::ENOENT;
                    return std::ptr::null_mut();
                }
            }
            i.prefix_inc();
        }
    }
    let mut fts: *mut FTS_struct =
        (c_calloc(1_usize, ::std::mem::size_of::<FTS_struct>())) as *mut FTS_struct;
    ((*fts).fts_compar) = compare;
    (*fts).fts_options = options;
    let mut parent: *mut _ftsent =
        (c_calloc(1_usize, ::std::mem::size_of::<_ftsent>())) as *mut _ftsent;
    (*parent).fts_level = -1_i32 as i16;
    let mut head: *mut _ftsent = std::ptr::null_mut();
    let mut tail: *mut _ftsent = std::ptr::null_mut();
    let mut count: usize = 0_usize;
    'loop_: while !(*paths.offset((count) as isize)).is_null() {
        'for_body: {
            let mut entry: *mut _ftsent =
                __cpp2rust_fts_entry_0(parent, (*paths.offset((count) as isize)).cast_const());
            (*entry).fts_info = __cpp2rust_fts_stat_3(fts, entry, (options) & (1));
            if ((*entry).fts_info as i32) == (5) {
                (*entry).fts_info = 1_u16;
            }
            if !(tail).is_null() {
                (*tail).fts_link = entry;
            } else {
                head = entry;
            }
            tail = entry;
        }
        count.prefix_inc();
    }
    (*fts).fts_cur = __cpp2rust_fts_entry_0(parent, (c"".as_ptr().cast_mut()).cast_const());
    (*(*fts).fts_cur).fts_info = 9_u16;
    (*(*fts).fts_cur).fts_link = __cpp2rust_fts_sort_4(fts, head, count);
    return fts;
}
pub unsafe fn fts_read_7(mut fts: *mut FTS_struct) -> *mut _ftsent {
    let mut entry: *mut _ftsent = (*fts).fts_cur;
    if (!(!(entry).is_null())) || ((((*fts).fts_options) & (512)) != 0) {
        return std::ptr::null_mut();
    }
    let mut instr: i32 = (*entry).fts_instr as i32;
    (*entry).fts_instr = 3_u16;
    if (instr) == (1) {
        (*entry).fts_info = __cpp2rust_fts_stat_3(fts, entry, 0);
        return entry;
    }
    if ((instr) == (2))
        && ((((*entry).fts_info as i32) == (12)) || (((*entry).fts_info as i32) == (13)))
    {
        (*entry).fts_info = __cpp2rust_fts_stat_3(fts, entry, 1);
        return entry;
    }
    if ((*entry).fts_info as i32) == (1) {
        if ((instr) == (4))
            || (((((*fts).fts_options) & (64)) != 0) && (((*entry).fts_dev) != ((*fts).fts_dev)))
        {
            __cpp2rust_fts_free_list_2((*fts).fts_child);
            (*fts).fts_child = std::ptr::null_mut();
            (*entry).fts_info = 6_u16;
            return entry;
        }
        if (!((*fts).fts_child).is_null()) && ((((*fts).fts_options) & (256)) != 0) {
            (*fts).fts_options &= !256;
            __cpp2rust_fts_free_list_2((*fts).fts_child);
            (*fts).fts_child = std::ptr::null_mut();
        }
        if !(!((*fts).fts_child).is_null()) {
            (*fts).fts_child = __cpp2rust_fts_build_5(fts, 0, 1);
            if !(!((*fts).fts_child).is_null()) {
                return entry;
            }
        }
        (*fts).fts_cur = (*fts).fts_child;
        (*fts).fts_child = std::ptr::null_mut();
        return (*fts).fts_cur;
    }
    'loop_: while true {
        let mut previous: *mut _ftsent = entry;
        entry = (*previous).fts_link;
        if !(!(entry).is_null()) {
            entry = (*previous).fts_parent;
            __cpp2rust_fts_free_1(previous);
            if ((*entry).fts_level as i32) == (-1_i32) {
                __cpp2rust_fts_free_1(entry);
                (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
                (*fts).fts_cur = std::ptr::null_mut();
                return std::ptr::null_mut();
            }
            (*entry).fts_info = if (*entry).fts_errno != 0 { 7 } else { 6 } as u16;
            break;
        }
        __cpp2rust_fts_free_1(previous);
        if ((*entry).fts_level as i32) == (0) {
            let mut last: *mut libc::c_char =
                libc::strrchr(((*entry).fts_name.as_mut_ptr()).cast_const(), '/' as i32);
            if (!(last).is_null())
                && (((last) != ((*entry).fts_name.as_mut_ptr()))
                    || (((*last.offset((1) as isize)) as i32) != 0))
            {
                let mut size: usize = libc::strlen((last.offset((1) as isize)).cast_const());
                {
                    let mut __tmp_2 = { (*entry).fts_name.as_mut_ptr() as *mut ::libc::c_void };
                    let mut __tmp_3 = { last.offset((1) as isize) as *const ::libc::c_void };
                    let mut __tmp_4 = { (size).wrapping_add(1_usize) };
                    if (__tmp_4) != 0 {
                        ::std::ptr::copy(__tmp_3, __tmp_2, __tmp_4)
                    }
                    (__tmp_2)
                };
                (*entry).fts_namelen = size as u16;
            }
            (*fts).fts_dev = (*entry).fts_dev;
            break;
        }
        if ((*entry).fts_instr as i32) == (4) {
            continue 'loop_;
        }
        if ((*entry).fts_instr as i32) == (2) {
            (*entry).fts_info = __cpp2rust_fts_stat_3(fts, entry, 1);
            (*entry).fts_instr = 3_u16;
        }
        break;
    }
    (*fts).fts_cur = entry;
    return entry;
}
pub unsafe fn fts_children_8(mut fts: *mut FTS_struct, mut instr: i32) -> *mut _ftsent {
    if ((instr) != (0)) && ((instr) != (256)) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EINVAL;
        return std::ptr::null_mut();
    }
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
    let mut entry: *mut _ftsent = (*fts).fts_cur;
    if (!(!(entry).is_null())) || ((((*fts).fts_options) & (512)) != 0) {
        return std::ptr::null_mut();
    }
    if ((*entry).fts_info as i32) == (9) {
        return (*entry).fts_link;
    }
    if ((*entry).fts_info as i32) != (1) {
        return std::ptr::null_mut();
    }
    __cpp2rust_fts_free_list_2((*fts).fts_child);
    if (instr) == (256) {
        (*fts).fts_options |= 256;
    }
    (*fts).fts_child = __cpp2rust_fts_build_5(fts, ((instr) == (256)) as i32, 0);
    return (*fts).fts_child;
}
pub unsafe fn fts_set_9(mut fts: *mut FTS_struct, mut entry: *mut _ftsent, mut instr: i32) -> i32 {
    if ((instr) < (0)) || ((instr) > (4)) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EINVAL;
        return 1;
    }
    (*entry).fts_instr = instr as u16;
    return 0;
}
pub unsafe fn fts_close_10(mut fts: *mut FTS_struct) -> i32 {
    let mut entry: *mut _ftsent = (*fts).fts_cur;
    'loop_: while !(entry).is_null() {
        let mut next: *mut _ftsent = if !((*entry).fts_link).is_null() {
            (*entry).fts_link
        } else {
            (*entry).fts_parent
        };
        __cpp2rust_fts_free_1(entry);
        entry = next;
    }
    __cpp2rust_fts_free_list_2((*fts).fts_child);
    c_free(fts as *mut ::libc::c_void);
    return 0;
}
pub unsafe fn by_name_11(mut a: *mut *const _ftsent, mut b: *mut *const _ftsent) -> i32 {
    return libc::strcmp((*(*a)).fts_name.as_ptr(), (*(*b)).fts_name.as_ptr());
}
pub unsafe fn walk_12(mut paths: *const *mut libc::c_char, mut options: i32, mut skip: i32) {
    let mut fts: *mut FTS_struct = fts_open_6(
        paths,
        options,
        Some(by_name_11 as unsafe fn(*mut *const _ftsent, *mut *const _ftsent) -> i32),
    );
    let mut e: *mut _ftsent = std::ptr::null_mut();
    'loop_: while !({
        e = fts_read_7(fts);
        e
    })
    .is_null()
    {
        libc::printf(
            (c"%d %d %s %s %s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (*e).fts_info as i32,
            (*e).fts_level as i32,
            (*e).fts_name.as_mut_ptr(),
            (*e).fts_path,
            (*e).fts_accpath,
        );
        if ((*e).fts_info as i32) == (8) {
            libc::printf(
                (c" %ld".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                (*(*e).fts_statp).st_size as i64,
            );
        }
        if ((*e).fts_info as i32) == (2) {
            libc::printf(
                (c" %s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                (*(*e).fts_cycle).fts_name.as_mut_ptr(),
            );
        }
        if ((*e).fts_info as i32) == (10) {
            libc::printf(
                (c" %s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                libc::strerror((*e).fts_errno),
            );
        }
        libc::puts((c"".as_ptr().cast_mut()).cast_const());
        if (skip != 0)
            && (((*e).fts_info as i32) == (1))
            && (!(libc::strcmp(
                ((*e).fts_name.as_mut_ptr()).cast_const(),
                (c"b".as_ptr().cast_mut()).cast_const(),
            ) != 0))
        {
            fts_set_9(fts, e, 4);
        }
        if (skip != 0) && (((*e).fts_info as i32) == (12)) {
            fts_set_9(fts, e, 2);
        }
        if (skip != 0)
            && (((*e).fts_info as i32) == (1))
            && (libc::strcmp(
                ((*e).fts_name.as_mut_ptr()).cast_const(),
                (c"b".as_ptr().cast_mut()).cast_const(),
            ) != 0)
        {
            {
                let mut c: *mut _ftsent = fts_children_8(fts, 0);
                'loop_: while !(c).is_null() {
                    'for_body: {
                        libc::printf(
                            (c"  child %s %d\n".as_ptr().cast_mut()).cast_const()
                                as *const libc::c_char,
                            (*c).fts_name.as_mut_ptr(),
                            (*c).fts_info as i32,
                        );
                    }
                    c = (*c).fts_link;
                }
            }
        }
        if ((*e).fts_info as i32) == (1) {
            (*e).fts_number = 7_i64;
        }
        if (((*e).fts_info as i32) == (6)) && (((*e).fts_number) != (7_i64)) {
            libc::puts((c"number".as_ptr().cast_mut()).cast_const());
        }
    }
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        fts_close_10(fts),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut dir: [libc::c_char; 25] = std::mem::transmute(*b"/tmp/cpp2rust-fts-XXXXXX\0");
    libc::mkdtemp(dir.as_mut_ptr());
    libc::chdir((dir.as_mut_ptr()).cast_const());
    libc::mkdir((c"t".as_ptr().cast_mut()).cast_const(), 448_u32);
    libc::mkdir((c"t/a".as_ptr().cast_mut()).cast_const(), 448_u32);
    libc::mkdir((c"t/b".as_ptr().cast_mut()).cast_const(), 448_u32);
    libc::mkdir((c"t/b/c".as_ptr().cast_mut()).cast_const(), 448_u32);
    libc::mkdir((c"t/a/empty".as_ptr().cast_mut()).cast_const(), 448_u32);
    let mut files: [*const libc::c_char; 4] = [
        (c"t/z".as_ptr().cast_mut()).cast_const(),
        (c"t/b/f1".as_ptr().cast_mut()).cast_const(),
        (c"t/b/c/f2".as_ptr().cast_mut()).cast_const(),
        (c"t/a/f3".as_ptr().cast_mut()).cast_const(),
    ];
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (4) {
            'for_body: {
                let mut fd: i32 = libc::open(
                    files[(i) as usize] as *const i8,
                    ((::libc::O_CREAT) | (::libc::O_WRONLY)) as i32,
                    384,
                );
                libc::write(
                    fd,
                    c"12345".as_ptr().cast_mut() as *const ::libc::c_void,
                    ((i) + (1)) as usize,
                );
                libc::close(fd);
            }
            i.prefix_inc();
        }
    }
    libc::symlink(
        (c"none".as_ptr().cast_mut()).cast_const(),
        (c"t/broken".as_ptr().cast_mut()).cast_const(),
    );
    libc::symlink(
        (c"z".as_ptr().cast_mut()).cast_const(),
        (c"t/link".as_ptr().cast_mut()).cast_const(),
    );
    libc::symlink(
        (c"..".as_ptr().cast_mut()).cast_const(),
        (c"t/b/up".as_ptr().cast_mut()).cast_const(),
    );
    let mut paths: [*mut libc::c_char; 2] = [c"t".as_ptr().cast_mut(), std::ptr::null_mut()];
    let mut two: [*mut libc::c_char; 4] = [
        c"t/b".as_ptr().cast_mut(),
        c"nothing".as_ptr().cast_mut(),
        c"t/z".as_ptr().cast_mut(),
        std::ptr::null_mut(),
    ];
    walk_12((paths.as_mut_ptr()).cast_const(), (16) | (4), 0);
    walk_12((paths.as_mut_ptr()).cast_const(), (2) | (4), 0);
    walk_12((two.as_mut_ptr()).cast_const(), (16) | (4), 1);
    walk_12((paths.as_mut_ptr()).cast_const(), (16) | (4), 1);
    walk_12(
        (paths.as_mut_ptr()).cast_const(),
        (((16) | (4)) | (8)) | (32),
        0,
    );
    let mut fts: *mut FTS_struct = fts_open_6((paths.as_mut_ptr()).cast_const(), 16, None);
    let mut e: *mut _ftsent = std::ptr::null_mut();
    let mut n: i32 = 0;
    'loop_: while !({
        e = fts_read_7(fts);
        e
    })
    .is_null()
    {
        if ((*e).fts_info as i32) == (1) {
            continue 'loop_;
        }
        n += ((libc::remove(((*e).fts_accpath).cast_const())) == (0)) as i32;
    }
    fts_close_10(fts);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        n,
    );
    libc::chdir((c"/".as_ptr().cast_mut()).cast_const());
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::rmdir((dir.as_mut_ptr()).cast_const()),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((fts_open_6((paths.as_mut_ptr()).cast_const(), 4096, None)).is_null()) as i32,
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
