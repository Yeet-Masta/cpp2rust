#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn argz_append_0(
    mut argz: *mut *mut libc::c_char,
    mut argz_len: *mut usize,
    mut buf: *const libc::c_char,
    mut buf_len: usize,
) -> i32 {
    if (buf_len) == (0_usize) {
        return 0;
    }
    let mut grown: *mut libc::c_char = (c_realloc(
        (*argz) as *mut ::libc::c_void,
        (*argz_len).wrapping_add(buf_len),
    )) as *mut libc::c_char;
    if !(!(grown).is_null()) {
        return libc::ENOMEM;
    }
    {
        let mut __tmp_0 = { grown.offset((*argz_len) as isize) as *mut ::libc::c_void };
        let mut __tmp_1 = { buf as *const ::libc::c_void };
        if (buf_len) != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, buf_len)
        }
        (__tmp_0)
    };
    (*argz) = grown;
    (*argz_len) = (*argz_len).wrapping_add(buf_len);
    return 0;
}
pub unsafe fn argz_add_1(
    mut argz: *mut *mut libc::c_char,
    mut argz_len: *mut usize,
    mut str: *const libc::c_char,
) -> i32 {
    return {
        let _buf: *const libc::c_char = str;
        let _buf_len: usize = (libc::strlen(str)).wrapping_add(1_usize);
        argz_append_0(argz, argz_len, _buf, _buf_len)
    };
}
pub unsafe fn argz_create_2(
    mut argv: *const *mut libc::c_char,
    mut argz: *mut *mut libc::c_char,
    mut argz_len: *mut usize,
) -> i32 {
    (*argz) = std::ptr::null_mut();
    (*argz_len) = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while !(*argv.offset((i) as isize)).is_null() {
            'for_body: {
                let mut error: i32 =
                    argz_add_1(argz, argz_len, (*argv.offset((i) as isize)).cast_const());
                if error != 0 {
                    return error;
                }
            }
            i.prefix_inc();
        }
    }
    return 0;
}
pub unsafe fn argz_add_sep_3(
    mut argz: *mut *mut libc::c_char,
    mut argz_len: *mut usize,
    mut string: *const libc::c_char,
    mut sep: i32,
) -> i32 {
    let mut size: usize = (libc::strlen(string)).wrapping_add(1_usize);
    if (size) == (1_usize) {
        return 0;
    }
    let mut grown: *mut libc::c_char = (c_realloc(
        (*argz) as *mut ::libc::c_void,
        (*argz_len).wrapping_add(size),
    )) as *mut libc::c_char;
    if !(!(grown).is_null()) {
        return libc::ENOMEM;
    }
    (*argz) = grown;
    let mut len: usize = *argz_len;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < (size) {
            'for_body: {
                if ((*string.offset((i) as isize)) as i32) != ((sep as libc::c_char) as i32) {
                    (*grown.offset((len.postfix_inc()) as isize)) = *string.offset((i) as isize);
                } else if ((len) > (*argz_len))
                    && (((*grown.offset(((len).wrapping_sub(1_usize)) as isize)) as i32)
                        != ('\0' as i32))
                {
                    (*grown.offset((len.postfix_inc()) as isize)) = ('\0' as i32) as libc::c_char;
                }
            }
            i.prefix_inc();
        }
    }
    (*argz_len) = len;
    return 0;
}
pub unsafe fn argz_create_sep_4(
    mut string: *const libc::c_char,
    mut sep: i32,
    mut argz: *mut *mut libc::c_char,
    mut argz_len: *mut usize,
) -> i32 {
    (*argz) = std::ptr::null_mut();
    (*argz_len) = 0_usize;
    let mut size: usize = (libc::strlen(string)).wrapping_add(1_usize);
    if (size) == (1_usize) {
        return 0;
    }
    let mut created: *mut libc::c_char = (c_malloc(size)) as *mut libc::c_char;
    if !(!(created).is_null()) {
        return libc::ENOMEM;
    }
    let mut len: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < (size) {
            'for_body: {
                if ((*string.offset((i) as isize)) as i32) != ((sep as libc::c_char) as i32) {
                    (*created.offset((len.postfix_inc()) as isize)) = *string.offset((i) as isize);
                } else if ((len) > (0_usize))
                    && (((*created.offset(((len).wrapping_sub(1_usize)) as isize)) as i32)
                        != ('\0' as i32))
                {
                    (*created.offset((len.postfix_inc()) as isize)) = ('\0' as i32) as libc::c_char;
                }
            }
            i.prefix_inc();
        }
    }
    if (len) == (0_usize) {
        c_free(created as *mut ::libc::c_void);
        created = std::ptr::null_mut();
    }
    (*argz) = created;
    (*argz_len) = len;
    return 0;
}
pub unsafe fn argz_next_5(
    mut argz: *const libc::c_char,
    mut argz_len: usize,
    mut entry: *const libc::c_char,
) -> *mut libc::c_char {
    if !(!(entry).is_null()) {
        return if (argz_len) > (0_usize) {
            argz as *mut libc::c_char
        } else {
            std::ptr::null_mut()
        };
    }
    if (entry) < (argz.offset((argz_len) as isize)) {
        entry = (entry).wrapping_add((libc::strlen(entry)).wrapping_add(1_usize) as usize);
    }
    return if (entry) >= (argz.offset((argz_len) as isize)) {
        std::ptr::null_mut()
    } else {
        entry as *mut libc::c_char
    };
}
pub unsafe fn argz_count_6(mut argz: *const libc::c_char, mut argz_len: usize) -> usize {
    let mut count: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < (argz_len) {
            'for_body: {
                count.prefix_inc();
            }
            i = ((i as u64).wrapping_add(
                (libc::strlen(argz.offset((i) as isize))).wrapping_add(1_usize) as u64,
            )) as usize;
        }
    }
    return count;
}
pub unsafe fn argz_extract_7(
    mut argz: *const libc::c_char,
    mut argz_len: usize,
    mut argv: *mut *mut libc::c_char,
) {
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < (argz_len) {
            'for_body: {
                (*argv.postfix_inc()) = (argz as *mut libc::c_char).offset((i) as isize);
            }
            i = ((i as u64).wrapping_add(
                (libc::strlen(argz.offset((i) as isize))).wrapping_add(1_usize) as u64,
            )) as usize;
        }
    }
    (*argv) = std::ptr::null_mut();
}
pub unsafe fn argz_stringify_8(mut argz: *mut libc::c_char, mut argz_len: usize, mut sep: i32) {
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i).wrapping_add(1_usize)) < (argz_len) {
            'for_body: {
                if ((*argz.offset((i) as isize)) as i32) == ('\0' as i32) {
                    (*argz.offset((i) as isize)) = sep as libc::c_char;
                }
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn argz_delete_9(
    mut argz: *mut *mut libc::c_char,
    mut argz_len: *mut usize,
    mut entry: *mut libc::c_char,
) {
    if !(!(entry).is_null()) {
        return;
    }
    let mut size: usize = (libc::strlen((entry).cast_const())).wrapping_add(1_usize);
    let mut start: usize = (((entry as usize)
        .wrapping_sub((*argz) as usize)
        .cast_signed()
        / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
        as usize;
    (*argz_len) = (*argz_len).wrapping_sub(size);
    {
        let mut __tmp_2 = { entry as *mut ::libc::c_void };
        let mut __tmp_3 = { entry.offset((size) as isize) as *const ::libc::c_void };
        let mut __tmp_4 = { (*argz_len).wrapping_sub(start) };
        if (__tmp_4) != 0 {
            ::std::ptr::copy(__tmp_3, __tmp_2, __tmp_4)
        }
        (__tmp_2)
    };
    if (*argz_len) == (0_usize) {
        c_free((*argz) as *mut ::libc::c_void);
        (*argz) = std::ptr::null_mut();
    }
}
pub unsafe fn argz_insert_10(
    mut argz: *mut *mut libc::c_char,
    mut argz_len: *mut usize,
    mut before: *mut libc::c_char,
    mut entry: *const libc::c_char,
) -> i32 {
    if !(!(before).is_null()) {
        return argz_add_1(argz, argz_len, entry);
    }
    if ((before) < (*argz)) || ((before) >= ((*argz).offset((*argz_len) as isize))) {
        return libc::EINVAL;
    }
    let mut start: usize = (((before as usize)
        .wrapping_sub((*argz) as usize)
        .cast_signed()
        / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
        as usize;
    'loop_: while ((start) > (0_usize))
        && (((*(*argz).offset(((start).wrapping_sub(1_usize)) as isize)) as i32) != 0)
    {
        start.prefix_dec();
    }
    let mut size: usize = (libc::strlen(entry)).wrapping_add(1_usize);
    let mut grown: *mut libc::c_char = (c_realloc(
        (*argz) as *mut ::libc::c_void,
        (*argz_len).wrapping_add(size),
    )) as *mut libc::c_char;
    if !(!(grown).is_null()) {
        return libc::ENOMEM;
    }
    {
        let mut __tmp_5 =
            { grown.offset((start) as isize).offset((size) as isize) as *mut ::libc::c_void };
        let mut __tmp_6 = { grown.offset((start) as isize) as *const ::libc::c_void };
        let mut __tmp_7 = { (*argz_len).wrapping_sub(start) };
        if (__tmp_7) != 0 {
            ::std::ptr::copy(__tmp_6, __tmp_5, __tmp_7)
        }
        (__tmp_5)
    };
    {
        let mut __tmp_8 = { grown.offset((start) as isize) as *mut ::libc::c_void };
        let mut __tmp_9 = { entry as *const ::libc::c_void };
        if (size) != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_9, __tmp_8, size)
        }
        (__tmp_8)
    };
    (*argz) = grown;
    (*argz_len) = (*argz_len).wrapping_add(size);
    return 0;
}
pub unsafe fn argz_replace_11(
    mut argz: *mut *mut libc::c_char,
    mut argz_len: *mut usize,
    mut str: *const libc::c_char,
    mut with: *const libc::c_char,
    mut replace_count: *mut u32,
) -> i32 {
    let mut str_len: usize = libc::strlen(str);
    if (str_len) == (0_usize) {
        return 0;
    }
    let mut with_len: usize = libc::strlen(with);
    let mut replaced: *mut libc::c_char = std::ptr::null_mut();
    let mut replaced_len: usize = 0_usize;
    let mut count: u32 = 0_u32;
    {
        let mut entry: *mut libc::c_char = std::ptr::null_mut();
        'loop_: while !({
            entry = argz_next_5((*argz).cast_const(), *argz_len, (entry).cast_const());
            entry
        })
        .is_null()
        {
            let mut from: *mut libc::c_char = entry;
            {
                let mut match_: *mut libc::c_char = std::ptr::null_mut();
                'loop_: while !({
                    match_ = libc::strstr((from).cast_const(), str);
                    match_
                })
                .is_null()
                {
                    if (({
                        let _buf: *const libc::c_char = (from).cast_const();
                        let _buf_len: usize =
                            (((match_ as usize).wrapping_sub(from as usize).cast_signed()
                                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                                as i64) as usize;
                        argz_append_0(
                            &mut replaced as *mut *mut libc::c_char,
                            &mut replaced_len as *mut usize,
                            _buf,
                            _buf_len,
                        )
                    }) != 0)
                        || (argz_append_0(
                            &mut replaced as *mut *mut libc::c_char,
                            &mut replaced_len as *mut usize,
                            with,
                            with_len,
                        ) != 0)
                    {
                        c_free(replaced as *mut ::libc::c_void);
                        return libc::ENOMEM;
                    }
                    from = match_.offset((str_len) as isize);
                    count.prefix_inc();
                }
            }
            if argz_add_1(
                &mut replaced as *mut *mut libc::c_char,
                &mut replaced_len as *mut usize,
                (from).cast_const(),
            ) != 0
            {
                c_free(replaced as *mut ::libc::c_void);
                return libc::ENOMEM;
            };
        }
    }
    if (count) == (0_u32) {
        c_free(replaced as *mut ::libc::c_void);
        return 0;
    }
    c_free((*argz) as *mut ::libc::c_void);
    (*argz) = replaced;
    (*argz_len) = replaced_len;
    if !(replace_count).is_null() {
        (*replace_count) = (*replace_count).wrapping_add(count);
    }
    return 0;
}
pub unsafe fn envz_entry_12(
    mut envz: *const libc::c_char,
    mut envz_len: usize,
    mut name: *const libc::c_char,
) -> *mut libc::c_char {
    let mut size: usize = libc::strcspn(name, (c"=".as_ptr().cast_mut()).cast_const());
    {
        let mut entry: *mut libc::c_char = std::ptr::null_mut();
        'loop_: while !({
            entry = argz_next_5(envz, envz_len, (entry).cast_const());
            entry
        })
        .is_null()
        {
            if ((libc::strcspn(
                (entry).cast_const(),
                (c"=".as_ptr().cast_mut()).cast_const(),
            )) == (size))
                && (({
                    let sa = core::slice::from_raw_parts(
                        (entry as *const ::libc::c_void) as *const u8,
                        size,
                    );
                    let sb = core::slice::from_raw_parts(
                        (name as *const ::libc::c_void) as *const u8,
                        size,
                    );
                    let mut diff = 0_i32;
                    for (x, y) in sa.iter().zip(sb.iter()) {
                        if x != y {
                            diff = (*x as i32) - (*y as i32);
                            break;
                        }
                    }
                    diff
                }) == (0))
            {
                return entry;
            };
        }
    }
    return std::ptr::null_mut();
}
pub unsafe fn envz_get_13(
    mut envz: *const libc::c_char,
    mut envz_len: usize,
    mut name: *const libc::c_char,
) -> *mut libc::c_char {
    let mut entry: *mut libc::c_char = envz_entry_12(envz, envz_len, name);
    let mut value: *mut libc::c_char = if !(entry).is_null() {
        libc::strchr((entry).cast_const(), '=' as i32)
    } else {
        std::ptr::null_mut()
    };
    return if !(value).is_null() {
        value.offset((1) as isize)
    } else {
        std::ptr::null_mut()
    };
}
pub unsafe fn envz_remove_14(
    mut envz: *mut *mut libc::c_char,
    mut envz_len: *mut usize,
    mut name: *const libc::c_char,
) {
    {
        let _argz: *mut *mut libc::c_char = envz;
        let _argz_len: *mut usize = envz_len;
        let _entry: *mut libc::c_char = envz_entry_12((*envz).cast_const(), *envz_len, name);
        argz_delete_9(_argz, _argz_len, _entry)
    };
}
pub unsafe fn envz_add_15(
    mut envz: *mut *mut libc::c_char,
    mut envz_len: *mut usize,
    mut name: *const libc::c_char,
    mut value: *const libc::c_char,
) -> i32 {
    envz_remove_14(envz, envz_len, name);
    if !(!(value).is_null()) {
        return argz_add_1(envz, envz_len, name);
    }
    let mut start: usize = *envz_len;
    let mut error: i32 = {
        let _buf: *const libc::c_char = name;
        let _buf_len: usize = libc::strlen(name);
        argz_append_0(envz, envz_len, _buf, _buf_len)
    };
    if !(error != 0) {
        error = argz_append_0(
            envz,
            envz_len,
            (c"=".as_ptr().cast_mut()).cast_const(),
            1_usize,
        );
    }
    if !(error != 0) {
        error = argz_add_1(envz, envz_len, value);
    }
    if error != 0 {
        (*envz_len) = start;
    }
    return error;
}
pub unsafe fn envz_merge_16(
    mut envz: *mut *mut libc::c_char,
    mut envz_len: *mut usize,
    mut envz2: *const libc::c_char,
    mut envz2_len: usize,
    mut override_: i32,
) -> i32 {
    {
        let mut entry: *mut libc::c_char = std::ptr::null_mut();
        'loop_: while !({
            entry = argz_next_5(envz2, envz2_len, (entry).cast_const());
            entry
        })
        .is_null()
        {
            let mut old: *mut libc::c_char =
                envz_entry_12((*envz).cast_const(), *envz_len, (entry).cast_const());
            if (!(old).is_null()) && (!(override_ != 0)) {
                continue 'loop_;
            }
            argz_delete_9(envz, envz_len, old);
            let mut error: i32 = argz_add_1(envz, envz_len, (entry).cast_const());
            if error != 0 {
                return error;
            };
        }
    }
    return 0;
}
pub unsafe fn envz_strip_17(mut envz: *mut *mut libc::c_char, mut envz_len: *mut usize) {
    let mut entry: *mut libc::c_char = std::ptr::null_mut();
    let mut i: usize = 0_usize;
    'loop_: while (i) < (*envz_len) {
        entry = (*envz).offset((i) as isize);
        if !(libc::strchr((entry).cast_const(), '=' as i32)).is_null() {
            i = ((i as u64)
                .wrapping_add((libc::strlen((entry).cast_const())).wrapping_add(1_usize) as u64))
                as usize;
        } else {
            argz_delete_9(envz, envz_len, entry);
        }
    }
}
pub unsafe fn show_18(mut z: *const libc::c_char, mut n: usize) {
    libc::printf(
        (c"%zu %zu:".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        n,
        argz_count_6(z, n),
    );
    {
        let mut e: *mut libc::c_char = std::ptr::null_mut();
        'loop_: while !({
            e = argz_next_5(z, n, (e).cast_const());
            e
        })
        .is_null()
        {
            libc::printf(
                (c" [%s]".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                e,
            );
        }
    }
    libc::puts((c"".as_ptr().cast_mut()).cast_const());
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut args: [*mut libc::c_char; 4] = [
        c"one".as_ptr().cast_mut(),
        c"".as_ptr().cast_mut(),
        c"three".as_ptr().cast_mut(),
        std::ptr::null_mut(),
    ];
    let mut z: *mut libc::c_char = std::ptr::null_mut();
    let mut n: usize = 0_usize;
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        argz_create_2(
            (args.as_mut_ptr()).cast_const(),
            &mut z as *mut *mut libc::c_char,
            &mut n as *mut usize,
        ),
    );
    show_18((z).cast_const(), n);
    argz_add_1(
        &mut z as *mut *mut libc::c_char,
        &mut n as *mut usize,
        (c"four".as_ptr().cast_mut()).cast_const(),
    );
    show_18((z).cast_const(), n);
    argz_add_sep_3(
        &mut z as *mut *mut libc::c_char,
        &mut n as *mut usize,
        (c":a::b:".as_ptr().cast_mut()).cast_const(),
        ':' as i32,
    );
    show_18((z).cast_const(), n);
    argz_append_0(
        &mut z as *mut *mut libc::c_char,
        &mut n as *mut usize,
        ((&[
            120 as libc::c_char,
            0 as libc::c_char,
            121 as libc::c_char,
            0 as libc::c_char,
        ])
            .as_ptr()
            .cast_mut())
        .cast_const(),
        4_usize,
    );
    show_18((z).cast_const(), n);
    {
        let _argz: *mut *mut libc::c_char = &mut z as *mut *mut libc::c_char;
        let _before: *mut libc::c_char = z;
        argz_insert_10(
            _argz,
            &mut n as *mut usize,
            _before,
            (c"zero".as_ptr().cast_mut()).cast_const(),
        )
    };
    show_18((z).cast_const(), n);
    {
        let _argz: *mut *mut libc::c_char = &mut z as *mut *mut libc::c_char;
        let _before: *mut libc::c_char = z.offset((7) as isize);
        argz_insert_10(
            _argz,
            &mut n as *mut usize,
            _before,
            (c"mid".as_ptr().cast_mut()).cast_const(),
        )
    };
    show_18((z).cast_const(), n);
    argz_insert_10(
        &mut z as *mut *mut libc::c_char,
        &mut n as *mut usize,
        std::ptr::null_mut(),
        (c"end".as_ptr().cast_mut()).cast_const(),
    );
    show_18((z).cast_const(), n);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        {
            let _argz: *mut *mut libc::c_char = &mut z as *mut *mut libc::c_char;
            let _argz_len: *mut usize = &mut n as *mut usize;
            let _before: *mut libc::c_char = z.offset((n) as isize);
            argz_insert_10(
                _argz,
                _argz_len,
                _before,
                (c"no".as_ptr().cast_mut()).cast_const(),
            )
        },
    );
    {
        let _argz: *mut *mut libc::c_char = &mut z as *mut *mut libc::c_char;
        let _argz_len: *mut usize = &mut n as *mut usize;
        let _entry: *mut libc::c_char = {
            let _argz: *const libc::c_char = (z).cast_const();
            let _entry: *const libc::c_char = (z).cast_const();
            argz_next_5(_argz, n, _entry)
        };
        argz_delete_9(_argz, _argz_len, _entry)
    };
    show_18((z).cast_const(), n);
    let mut count: u32 = 1_u32;
    argz_replace_11(
        &mut z as *mut *mut libc::c_char,
        &mut n as *mut usize,
        (c"r".as_ptr().cast_mut()).cast_const(),
        (c"RR".as_ptr().cast_mut()).cast_const(),
        &mut count as *mut u32,
    );
    show_18((z).cast_const(), n);
    libc::printf(
        (c"%u\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        count,
    );
    let mut v: *mut *mut libc::c_char = c_malloc(
        (((argz_count_6((z).cast_const(), n)).wrapping_add(1_usize)) as u64)
            .wrapping_mul(::std::mem::size_of::<*mut libc::c_char>() as u64) as usize,
    ) as *mut *mut libc::c_char;
    argz_extract_7((z).cast_const(), n, v);
    {
        let mut i: i32 = 0;
        'loop_: while !(*v.offset((i) as isize)).is_null() {
            'for_body: {
                libc::printf(
                    (c"%s,".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    *v.offset((i) as isize),
                );
            }
            i.prefix_inc();
        }
    }
    libc::puts((c"".as_ptr().cast_mut()).cast_const());
    argz_stringify_8(z, n, '|' as i32);
    libc::puts((z).cast_const());
    c_free(v as *mut ::libc::c_void);
    c_free(z as *mut ::libc::c_void);
    argz_create_sep_4(
        (c"::a:b::c".as_ptr().cast_mut()).cast_const(),
        ':' as i32,
        &mut z as *mut *mut libc::c_char,
        &mut n as *mut usize,
    );
    show_18((z).cast_const(), n);
    c_free(z as *mut ::libc::c_void);
    argz_create_sep_4(
        (c"".as_ptr().cast_mut()).cast_const(),
        ':' as i32,
        &mut z as *mut *mut libc::c_char,
        &mut n as *mut usize,
    );
    show_18((z).cast_const(), n);
    argz_create_sep_4(
        (c"::".as_ptr().cast_mut()).cast_const(),
        ':' as i32,
        &mut z as *mut *mut libc::c_char,
        &mut n as *mut usize,
    );
    show_18((z).cast_const(), n);
    c_free(z as *mut ::libc::c_void);
    z = std::ptr::null_mut();
    n = 0_usize;
    envz_add_15(
        &mut z as *mut *mut libc::c_char,
        &mut n as *mut usize,
        (c"A".as_ptr().cast_mut()).cast_const(),
        (c"1".as_ptr().cast_mut()).cast_const(),
    );
    envz_add_15(
        &mut z as *mut *mut libc::c_char,
        &mut n as *mut usize,
        (c"B".as_ptr().cast_mut()).cast_const(),
        std::ptr::null(),
    );
    envz_add_15(
        &mut z as *mut *mut libc::c_char,
        &mut n as *mut usize,
        (c"C".as_ptr().cast_mut()).cast_const(),
        (c"3=4".as_ptr().cast_mut()).cast_const(),
    );
    show_18((z).cast_const(), n);
    libc::printf(
        (c"%s %d %s %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        envz_get_13((z).cast_const(), n, (c"A".as_ptr().cast_mut()).cast_const()),
        ((envz_get_13((z).cast_const(), n, (c"B".as_ptr().cast_mut()).cast_const())).is_null())
            as i32,
        envz_get_13((z).cast_const(), n, (c"C".as_ptr().cast_mut()).cast_const()),
        ((envz_entry_12((z).cast_const(), n, (c"D".as_ptr().cast_mut()).cast_const())).is_null())
            as i32,
    );
    envz_add_15(
        &mut z as *mut *mut libc::c_char,
        &mut n as *mut usize,
        (c"A".as_ptr().cast_mut()).cast_const(),
        (c"new".as_ptr().cast_mut()).cast_const(),
    );
    show_18((z).cast_const(), n);
    let mut y: *mut libc::c_char = std::ptr::null_mut();
    let mut m: usize = 0_usize;
    envz_add_15(
        &mut y as *mut *mut libc::c_char,
        &mut m as *mut usize,
        (c"A".as_ptr().cast_mut()).cast_const(),
        (c"other".as_ptr().cast_mut()).cast_const(),
    );
    envz_add_15(
        &mut y as *mut *mut libc::c_char,
        &mut m as *mut usize,
        (c"E".as_ptr().cast_mut()).cast_const(),
        (c"5".as_ptr().cast_mut()).cast_const(),
    );
    envz_merge_16(
        &mut z as *mut *mut libc::c_char,
        &mut n as *mut usize,
        (y).cast_const(),
        m,
        0,
    );
    show_18((z).cast_const(), n);
    envz_merge_16(
        &mut z as *mut *mut libc::c_char,
        &mut n as *mut usize,
        (y).cast_const(),
        m,
        1,
    );
    show_18((z).cast_const(), n);
    envz_strip_17(&mut z as *mut *mut libc::c_char, &mut n as *mut usize);
    show_18((z).cast_const(), n);
    envz_remove_14(
        &mut z as *mut *mut libc::c_char,
        &mut n as *mut usize,
        (c"C".as_ptr().cast_mut()).cast_const(),
    );
    show_18((z).cast_const(), n);
    c_free(z as *mut ::libc::c_void);
    c_free(y as *mut ::libc::c_void);
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
