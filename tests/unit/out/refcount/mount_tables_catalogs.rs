extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(40)]
pub struct mntent {
    #[offset(0)]
    #[byte_size(8)]
    pub mnt_fsname: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub mnt_dir: Ptr<i8>,
    #[offset(16)]
    #[byte_size(8)]
    pub mnt_type: Ptr<i8>,
    #[offset(24)]
    #[byte_size(8)]
    pub mnt_opts: Ptr<i8>,
    #[offset(32)]
    pub mnt_freq: i32,
    #[offset(36)]
    pub mnt_passno: i32,
}
pub fn __cpp2rust_mount_field_0(mut line: Ptr<Ptr<i8>>) -> Ptr<i8> {
    let mut from: Ptr<i8> = (line.read()).offset(
        ((line.read())
            .to_c_string_iterator()
            .take_while(|__c| {
                (Ptr::<i8>::from_string_literal(b" \t"))
                    .to_c_string_iterator()
                    .any(|__r| __r == *__c)
            })
            .count()) as isize,
    );
    let mut field: Ptr<i8> = (from).clone();
    let mut to: Ptr<i8> = (from).clone();
    'loop_: while (((from.read()) as i32) != 0)
        && (((from.read()) as i32) != (' ' as i32))
        && (((from.read()) as i32) != ('\t' as i32))
    {
        if (((elem!(from, 0).read()) as i32) == ('\\' as i32))
            && (((elem!(from, 1).read()) as i32) >= ('0' as i32))
            && (((elem!(from, 1).read()) as i32) <= ('3' as i32))
            && (((elem!(from, 2).read()) as i32) >= ('0' as i32))
            && (((elem!(from, 2).read()) as i32) <= ('7' as i32))
            && (((elem!(from, 3).read()) as i32) >= ('0' as i32))
            && (((elem!(from, 3).read()) as i32) <= ('7' as i32))
        {
            to.postfix_inc().write(
                (((((((elem!(from, 1).read()) as i32) - ('0' as i32)) * 64)
                    + ((((elem!(from, 2).read()) as i32) - ('0' as i32)) * 8))
                    + ((elem!(from, 3).read()) as i32))
                    - ('0' as i32)) as i8,
            );
            from += 4;
        } else if (((elem!(from, 0).read()) as i32) == ('\\' as i32))
            && (((elem!(from, 1).read()) as i32) == ('\\' as i32))
        {
            to.postfix_inc().write(('\\' as i32) as i8);
            from += 2;
        } else {
            let __rhs = from.postfix_inc().read();
            to.postfix_inc().write(__rhs);
        }
    }
    line.write(if ((from.read()) as i32) != 0 {
        from.offset((1) as isize)
    } else {
        (from).clone()
    });
    to.write(('\0' as i32) as i8);
    return field;
}
pub fn __cpp2rust_write_mount_field_1(mut stream: Ptr<CFile>, mut field: Ptr<i8>) {
    'loop_: while (field.read()) != 0 {
        'for_body: {
            if !({
                let __t = ((field.read()) as i32) as i8;
                match (Ptr::<i8>::from_string_literal(b" \t\n\\"))
                    .to_c_string_iterator()
                    .position(|__c| __c == __t)
                {
                    Some(__i) => (Ptr::<i8>::from_string_literal(b" \t\n\\")).offset(__i),
                    None => {
                        if __t == 0 {
                            (Ptr::<i8>::from_string_literal(b" \t\n\\")).offset(
                                (Ptr::<i8>::from_string_literal(b" \t\n\\"))
                                    .to_c_string_iterator()
                                    .count(),
                            )
                        } else {
                            Ptr::null()
                        }
                    }
                }
            })
            .is_null()
            {
                fprintf!((stream).clone(), b"\\%03o", ((field.read()) as u8) as i32);
            } else {
                {
                    let __c = ((field.read()) as i32) as u8;
                    match (stream).write_stream(&[__c]) {
                        1 => __c as i32,
                        _ => -1,
                    }
                };
            }
        }
        field.prefix_inc();
    }
}
pub fn setmntent_2(mut file: Ptr<i8>, mut mode: Ptr<i8>) -> Ptr<CFile> {
    return match CFile::open(&(file).to_c_u8_bytes(), &(mode).to_c_u8_bytes()) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
}
pub fn endmntent_3(mut stream: Ptr<CFile>) -> i32 {
    if !(stream).is_null() {
        libcc2rs::c_fclose((stream).clone());
    }
    return 1;
}
pub fn getmntent_r_4(
    mut stream: Ptr<CFile>,
    mut result: Ptr<mntent>,
    mut buffer: Ptr<i8>,
    mut size: i32,
) -> Ptr<mntent> {
    'loop_: while true {
        if !(!(if (size) <= 0 {
            Ptr::null()
        } else {
            let __max = ((size) - 1) as usize;
            let mut __dst = (buffer).clone();
            let mut __count: usize = 0;
            let __prev_err = (stream).with_mut(|__f| ::std::mem::take(&mut __f.err));
            while __count < __max {
                let __c = (stream).getc();
                if __c < 0 {
                    break;
                }
                __dst.write(__c as i8);
                __dst += 1;
                __count += 1;
                if __c as u8 == b'\n' {
                    break;
                }
            }
            let __failed = (stream).with_mut(|__f| {
                let __read_err = __f.err;
                __f.err |= __prev_err;
                __read_err
            });
            if __failed || (__max > 0 && __count == 0) {
                Ptr::null()
            } else {
                __dst.write(0);
                (buffer).clone()
            }
        })
        .is_null())
        {
            return Ptr::<mntent>::null();
        }
        let mut end: Ptr<i8> = {
            let mut __tmp_0 = { (buffer).clone() };
            let __t = ('\n' as i32) as i8;
            match (__tmp_0).to_c_string_iterator().position(|__c| __c == __t) {
                Some(__i) => (__tmp_0).offset(__i),
                None => {
                    if __t == 0 {
                        (__tmp_0).offset((__tmp_0).to_c_string_iterator().count())
                    } else {
                        Ptr::null()
                    }
                }
            }
        };
        if !(end).is_null() {
            end.write(('\0' as i32) as i8);
        } else {
            let mut c: i32 = 0_i32;
            'loop_: while (({
                c = (stream).getc();
                c
            }) != (-1_i32))
                && (c != ('\n' as i32))
            {}
        }
        let line: Value<Ptr<i8>> = Rc::new(RefCell::new(
            buffer.offset(
                ((buffer)
                    .to_c_string_iterator()
                    .take_while(|__c| {
                        (Ptr::<i8>::from_string_literal(b" \t"))
                            .to_c_string_iterator()
                            .any(|__r| __r == *__c)
                    })
                    .count()) as isize,
            ),
        ));
        if (!(((*line.borrow()).read()) != 0))
            || ((((*line.borrow()).read()) as i32) == ('#' as i32))
        {
            continue 'loop_;
        }
        let __rhs = { __cpp2rust_mount_field_0(line.as_pointer()) };
        field!(result, mnt_fsname).write(__rhs);
        let __rhs = { __cpp2rust_mount_field_0(line.as_pointer()) };
        field!(result, mnt_dir).write(__rhs);
        let __rhs = { __cpp2rust_mount_field_0(line.as_pointer()) };
        field!(result, mnt_type).write(__rhs);
        let __rhs = { __cpp2rust_mount_field_0(line.as_pointer()) };
        field!(result, mnt_opts).write(__rhs);
        field!(result, mnt_freq).write(libcc2rs::c_strtol(
            { (*line.borrow()).clone() },
            Ptr::null(),
            10,
        ) as i32);
        let __rhs = (*line.borrow())
            .to_c_string_iterator()
            .take_while(|__c| {
                (Ptr::<i8>::from_string_literal(b" \t"))
                    .to_c_string_iterator()
                    .any(|__r| __r == *__c)
            })
            .count();
        (*line.borrow_mut()) += __rhs;
        let __rhs = (*line.borrow())
            .to_c_string_iterator()
            .take_while(|__c| {
                !(Ptr::<i8>::from_string_literal(b" \t"))
                    .to_c_string_iterator()
                    .any(|__r| __r == *__c)
            })
            .count();
        (*line.borrow_mut()) += __rhs;
        field!(result, mnt_passno).write(libcc2rs::c_strtol(
            { (*line.borrow()).clone() },
            Ptr::null(),
            10,
        ) as i32);
        return result;
    }
    Ptr::<mntent>::null()
}
pub fn getmntent_5(mut stream: Ptr<CFile>) -> Ptr<mntent> {
    return {
        getmntent_r_4(
            stream,
            entry_6.with(|v| v.as_pointer()),
            buffer_7.with(|v| v.decay()),
            ::std::mem::size_of::<[i8; 4096]>() as i32,
        )
    };
}
thread_local!(
    static entry_6: Value<mntent> = <Value<mntent>>::default();
);
thread_local!(
    static buffer_7: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..4096).map(|_| 0_i8).collect::<Box<[i8]>>()));
);
pub fn addmntent_8(mut stream: Ptr<CFile>, mut entry: Ptr<mntent>) -> i32 {
    if match (stream).with_mut(|__f| __f.seek(0_i64, ::libc::SEEK_END)) {
        -1 => -1,
        _ => 0,
    } != 0
    {
        return 1;
    }
    ({ __cpp2rust_write_mount_field_1((stream).clone(), field!(entry, mnt_fsname).cloned()) });
    {
        let __c = (' ' as i32) as u8;
        match (stream).write_stream(&[__c]) {
            1 => __c as i32,
            _ => -1,
        }
    };
    {
        __cpp2rust_write_mount_field_1((stream).clone(), field!(entry, mnt_dir).cloned())
    };
    {
        let __c = (' ' as i32) as u8;
        match (stream).write_stream(&[__c]) {
            1 => __c as i32,
            _ => -1,
        }
    };
    {
        __cpp2rust_write_mount_field_1((stream).clone(), field!(entry, mnt_type).cloned())
    };
    {
        let __c = (' ' as i32) as u8;
        match (stream).write_stream(&[__c]) {
            1 => __c as i32,
            _ => -1,
        }
    };
    {
        __cpp2rust_write_mount_field_1((stream).clone(), field!(entry, mnt_opts).cloned())
    };
    fprintf!(
        (stream).clone(),
        b" %d %d\n",
        field!(entry, mnt_freq).read(),
        field!(entry, mnt_passno).read()
    );
    return if libcc2rs::c_fflush((stream).clone()) != 0 {
        1
    } else {
        0
    };
}
pub fn hasmntopt_9(mut entry: Ptr<mntent>, mut option: Ptr<i8>) -> Ptr<i8> {
    let mut size: usize = (option).to_c_string_iterator().count();
    {
        let mut rest: Ptr<i8> = field!(entry, mnt_opts).cloned();
        'loop_: while !({
            rest = {
                let mut __p = (rest).clone();
                loop {
                    let mut __h = __p.to_c_string_iterator();
                    if (option)
                        .to_c_string_iterator()
                        .all(|__c| __h.next() == Some(__c))
                    {
                        break __p;
                    }
                    if __p.read() == 0 {
                        break Ptr::null();
                    }
                    __p += 1;
                }
            };
            (rest).clone()
        })
        .is_null()
        {
            if (({ (rest).clone() } == { field!(entry, mnt_opts).cloned() })
                || (((elem!(rest, -1_i32).read()) as i32) == (',' as i32)))
                && ((((elem!(rest, size).read()) as i32) == ('\0' as i32))
                    || (((elem!(rest, size).read()) as i32) == ('=' as i32))
                    || (((elem!(rest, size).read()) as i32) == (',' as i32)))
            {
                return rest;
            }
            rest = {
                let mut __tmp_1 = { (rest).clone() };
                let __t = (',' as i32) as i8;
                match (__tmp_1).to_c_string_iterator().position(|__c| __c == __t) {
                    Some(__i) => (__tmp_1).offset(__i),
                    None => {
                        if __t == 0 {
                            (__tmp_1).offset((__tmp_1).to_c_string_iterator().count())
                        } else {
                            Ptr::null()
                        }
                    }
                }
            };
            if !(!(rest).is_null()) {
                break;
            }
            rest.prefix_inc();
        }
    }
    return Ptr::<i8>::null();
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(6)]
pub struct ether_addr {
    #[offset(0)]
    #[byte_size(6)]
    #[array_len(6)]
    pub ether_addr_octet: Box<[u8]>,
}
pub fn __cpp2rust_read_ether_10(mut from: Ptr<i8>, mut to: Ptr<ether_addr>) -> Ptr<i8> {
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                if !(libcc2rs::ctype::isxdigit(((from.read()) as u8) as i32) != 0) {
                    return Ptr::<i8>::null();
                }
                let mut number: i32 = 0;
                {
                    let mut j: i32 = 0;
                    'loop_: while (j < 2)
                        && (libcc2rs::ctype::isxdigit(((from.read()) as u8) as i32) != 0)
                    {
                        'for_body: {
                            let mut c: i32 = libcc2rs::ctype::tolower(((from.read()) as u8) as i32);
                            number = (number * 16)
                                + (if c <= ('9' as i32) {
                                    c - ('0' as i32)
                                } else {
                                    (c - ('a' as i32)) + 10
                                });
                        }
                        {
                            j.prefix_inc();
                            from.prefix_inc()
                        };
                    }
                }
                array_elem!(to, ether_addr_octet, i).write(number as u8);
                if (i < 5) && (((from.postfix_inc().read()) as i32) != (':' as i32)) {
                    return Ptr::<i8>::null();
                }
            }
            i.prefix_inc();
        }
    }
    return from;
}
pub fn ether_ntoa_r_11(mut addr: Ptr<ether_addr>, mut buf: Ptr<i8>) -> Ptr<i8> {
    let mut a: Ptr<u8> = array_field_ptr!(addr, ether_addr_octet);
    {
        let __b = (Ptr::<i8>::from_string_literal(b"%x:%x:%x:%x:%x:%x")).with_c_bytes(|__fmt| {
            libcc2rs::format_c(
                __fmt,
                &Box::<[VaArg]>::from([
                    ((elem!(a, 0).read()) as i32).into(),
                    ((elem!(a, 1).read()) as i32).into(),
                    ((elem!(a, 2).read()) as i32).into(),
                    ((elem!(a, 3).read()) as i32).into(),
                    ((elem!(a, 4).read()) as i32).into(),
                    ((elem!(a, 5).read()) as i32).into(),
                ]),
            )
        });
        (buf).write_c_bytes(&__b);
        elem!(buf, __b.len()).write(0);
        __b.len() as i32
    };
    return buf;
}
pub fn ether_ntoa_12(mut addr: Ptr<ether_addr>) -> Ptr<i8> {
    return { ether_ntoa_r_11(addr, buf_13.with(|v| v.decay())) };
}
thread_local!(
    static buf_13: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..18).map(|_| 0_i8).collect::<Box<[i8]>>()));
);
pub fn ether_aton_r_14(mut asc: Ptr<i8>, mut addr: Ptr<ether_addr>) -> Ptr<ether_addr> {
    return if !({ __cpp2rust_read_ether_10(asc, (addr).clone()) }).is_null() {
        (addr).clone()
    } else {
        Ptr::<ether_addr>::null()
    };
}
pub fn ether_aton_15(mut asc: Ptr<i8>) -> Ptr<ether_addr> {
    return { ether_aton_r_14(asc, addr_16.with(|v| v.as_pointer())) };
}
thread_local!(
    static addr_16: Value<ether_addr> = <Value<ether_addr>>::default();
);
pub fn ether_line_17(mut line: Ptr<i8>, mut addr: Ptr<ether_addr>, mut name: Ptr<i8>) -> i32 {
    line += (line)
        .to_c_string_iterator()
        .take_while(|__c| {
            (Ptr::<i8>::from_string_literal(b" \t"))
                .to_c_string_iterator()
                .any(|__r| __r == *__c)
        })
        .count();
    line = { __cpp2rust_read_ether_10((line).clone(), (addr).clone()) };
    if (!(!(line).is_null()))
        || ((((line.read()) as i32) != (' ' as i32)) && (((line.read()) as i32) != ('\t' as i32)))
    {
        return -1_i32;
    }
    line += (line)
        .to_c_string_iterator()
        .take_while(|__c| {
            (Ptr::<i8>::from_string_literal(b" \t"))
                .to_c_string_iterator()
                .any(|__r| __r == *__c)
        })
        .count();
    let mut size: usize = (line)
        .to_c_string_iterator()
        .take_while(|__c| {
            !(Ptr::<i8>::from_string_literal(b" \t\n#"))
                .to_c_string_iterator()
                .any(|__r| __r == *__c)
        })
        .count();
    if size == 0_usize {
        return -1_i32;
    }
    {
        let mut __tmp_2 = { (name).to_any() };
        (__tmp_2).memcpy(&((line).to_any()), size);
        (__tmp_2).clone()
    };
    elem!(name, size).write(('\0' as i32) as i8);
    return 0;
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct __cpp2rust_catalog {
    #[offset(0)]
    pub __width: u32,
    #[offset(4)]
    pub __depth: u32,
    #[offset(8)]
    #[byte_size(8)]
    pub __table: Ptr<u32>,
    #[offset(16)]
    #[byte_size(8)]
    pub __strings: Ptr<i8>,
}
pub fn __cpp2rust_read_catalog_18(mut path: Ptr<i8>) -> Ptr<__cpp2rust_catalog> {
    let mut file: Ptr<CFile> = match CFile::open(
        &(path).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"rb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    if !(!(file).is_null()) {
        return Ptr::<__cpp2rust_catalog>::null();
    }
    let mut catalog: Ptr<__cpp2rust_catalog> = Ptr::<__cpp2rust_catalog>::null();
    let header: Value<Box<[u32]>> =
        Rc::new(RefCell::new((0..3).map(|_| 0_u32).collect::<Box<[u32]>>()));
    if (libcc2rs::c_fread(
        (header.decay()).to_any(),
        ::std::mem::size_of::<u32>(),
        3_usize,
        (file).clone(),
    ) == 3_usize)
        && ((*header.borrow())[(0) as usize] == 2516846814_u32)
        && ((*header.borrow())[(1) as usize] > 0_u32)
        && ((*header.borrow())[(2) as usize] > 0_u32)
        && ((*header.borrow())[(1) as usize] < ((1 << 20) as u32))
        && ((*header.borrow())[(2) as usize] < ((1 << 10) as u32))
    {
        let mut count: usize = (((*header.borrow())[(1) as usize] as usize)
            .wrapping_mul((*header.borrow())[(2) as usize] as usize))
        .wrapping_mul(3_usize);
        let mut strings: i64 = 12_i64 + (((count as i64) * 4_i64) * 2_i64);
        match (file).with_mut(|__f| __f.seek(0_i64, ::libc::SEEK_END)) {
            -1 => -1,
            _ => 0,
        };
        let mut size: i64 = { (file).with(|__f| __f.tell()) } - { strings };
        match (file).with_mut(|__f| __f.seek(12_i64, ::libc::SEEK_SET)) {
            -1 => -1,
            _ => 0,
        };
        if size > 0_i64 {
            catalog = libcc2rs::c_malloc(24usize).reinterpret_cast::<__cpp2rust_catalog>();
            field!(catalog, __width).write({ (*header.borrow())[(1) as usize] });
            field!(catalog, __depth).write({ (*header.borrow())[(2) as usize] });
            let __rhs = libcc2rs::c_malloc(
                (count as u64).wrapping_mul(::std::mem::size_of::<u32>() as u64) as usize,
            )
            .reinterpret_cast::<u32>();
            field!(catalog, __table).write(__rhs);
            let __rhs = libcc2rs::c_malloc(size as usize).reinterpret_cast::<i8>();
            field!(catalog, __strings).write(__rhs);
            if ({
                libcc2rs::c_fread(
                    (field!(catalog, __table).cloned()).to_any(),
                    ::std::mem::size_of::<u32>(),
                    count,
                    (file).clone(),
                )
            } != { count })
                || (match (file).with_mut(|__f| __f.seek(strings, ::libc::SEEK_SET)) {
                    -1 => -1,
                    _ => 0,
                } != 0)
                || ({
                    libcc2rs::c_fread(
                        (field!(catalog, __strings).cloned()).to_any(),
                        1_usize,
                        size as usize,
                        (file).clone(),
                    )
                } != { size as usize })
            {
                libcc2rs::c_free((field!(catalog, __table).cloned()).to_any());
                libcc2rs::c_free((field!(catalog, __strings).cloned()).to_any());
                libcc2rs::c_free((catalog).to_any());
                catalog = Ptr::<__cpp2rust_catalog>::null();
            }
        }
    }
    libcc2rs::c_fclose((file).clone());
    if !(!(catalog).is_null()) {
        libcc2rs::cpp2rust_errno().write(libc::EINVAL);
    }
    return catalog;
}
pub fn __cpp2rust_catalog_path_19(
    mut path: Ptr<i8>,
    mut size: usize,
    mut pattern: Ptr<i8>,
    mut length: usize,
    mut name: Ptr<i8>,
    mut locale: Ptr<i8>,
) {
    let mut end: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < length) && ((end).wrapping_add(1_usize) < size) {
            'for_body: {
                let mut part: Ptr<i8> = Ptr::<i8>::null();
                let mut count: usize = 0_usize;
                if (((elem!(pattern, i).read()) as i32) == ('%' as i32))
                    && ((i).wrapping_add(1_usize) < length)
                {
                    i.prefix_inc();
                    if ((elem!(pattern, i).read()) as i32) == ('N' as i32) {
                        part = (name).clone();
                        count = (name).to_c_string_iterator().count();
                    } else if ((elem!(pattern, i).read()) as i32) == ('L' as i32) {
                        part = (locale).clone();
                        count = (locale).to_c_string_iterator().count();
                    } else if ((elem!(pattern, i).read()) as i32) == ('l' as i32) {
                        part = (locale).clone();
                        count = (locale)
                            .to_c_string_iterator()
                            .take_while(|__c| {
                                !(Ptr::<i8>::from_string_literal(b"_.@"))
                                    .to_c_string_iterator()
                                    .any(|__r| __r == *__c)
                            })
                            .count();
                    } else if ((elem!(pattern, i).read()) as i32) == ('t' as i32) {
                        part = {
                            let __t = ('_' as i32) as i8;
                            match (locale).to_c_string_iterator().position(|__c| __c == __t) {
                                Some(__i) => (locale).offset(__i),
                                None => {
                                    if __t == 0 {
                                        (locale).offset((locale).to_c_string_iterator().count())
                                    } else {
                                        Ptr::null()
                                    }
                                }
                            }
                        };
                        part = if !(part).is_null() {
                            part.offset((1) as isize)
                        } else {
                            Ptr::<i8>::from_string_literal(b"")
                        };
                        count = (part)
                            .to_c_string_iterator()
                            .take_while(|__c| {
                                !(Ptr::<i8>::from_string_literal(b".@"))
                                    .to_c_string_iterator()
                                    .any(|__r| __r == *__c)
                            })
                            .count();
                    } else if ((elem!(pattern, i).read()) as i32) == ('c' as i32) {
                        part = {
                            let __t = ('.' as i32) as i8;
                            match (locale).to_c_string_iterator().position(|__c| __c == __t) {
                                Some(__i) => (locale).offset(__i),
                                None => {
                                    if __t == 0 {
                                        (locale).offset((locale).to_c_string_iterator().count())
                                    } else {
                                        Ptr::null()
                                    }
                                }
                            }
                        };
                        part = if !(part).is_null() {
                            part.offset((1) as isize)
                        } else {
                            Ptr::<i8>::from_string_literal(b"")
                        };
                        count = (part)
                            .to_c_string_iterator()
                            .take_while(|__c| {
                                !(Ptr::<i8>::from_string_literal(b"@"))
                                    .to_c_string_iterator()
                                    .any(|__r| __r == *__c)
                            })
                            .count();
                    } else {
                        part = pattern.offset((i) as isize);
                        count = 1_usize;
                    }
                } else {
                    part = pattern.offset((i) as isize);
                    count = 1_usize;
                }
                if count > ((size).wrapping_sub(1_usize)).wrapping_sub(end) {
                    count = ((size).wrapping_sub(1_usize)).wrapping_sub(end);
                }
                {
                    let mut __tmp_3 = { (path.offset((end) as isize)).to_any() };
                    (__tmp_3).memcpy(&((part).to_any()), count);
                    (__tmp_3).clone()
                };
                end = { (end).wrapping_add(count) };
            }
            i.prefix_inc();
        }
    }
    elem!(path, end).write(('\0' as i32) as i8);
}
pub fn catopen_20(mut name: Ptr<i8>, mut flag: i32) -> AnyPtr {
    if !({
        let __t = ('/' as i32) as i8;
        match (name).to_c_string_iterator().position(|__c| __c == __t) {
            Some(__i) => (name).offset(__i),
            None => {
                if __t == 0 {
                    (name).offset((name).to_c_string_iterator().count())
                } else {
                    Ptr::null()
                }
            }
        }
    })
    .is_null()
    {
        let mut catalog: Ptr<__cpp2rust_catalog> = { __cpp2rust_read_catalog_18((name).clone()) };
        return if !(catalog).is_null() {
            (catalog).to_any()
        } else {
            <AnyPtr>::from_int((-1_i32) as usize)
        };
    }
    let mut locale: Ptr<i8> = if flag == 1 {
        libcc2rs::c_setlocale(5, Ptr::<i8>::null())
    } else {
        {
            use ::std::os::unix::ffi::OsStrExt;
            match (Ptr::<i8>::from_string_literal(b"LANG"))
                .with_c_bytes(|__name| ::std::env::var_os(::std::ffi::OsStr::from_bytes(__name)))
            {
                Some(__val) => Ptr::<i8>::alloc_c_str(__val.as_bytes()),
                None => Ptr::null(),
            }
        }
    };
    if (!(!(locale).is_null())) || (!((locale.read()) != 0)) {
        locale = Ptr::<i8>::from_string_literal(b"C");
    }
    let mut paths: Ptr<i8> = {
        use ::std::os::unix::ffi::OsStrExt;
        match (Ptr::<i8>::from_string_literal(b"NLSPATH"))
            .with_c_bytes(|__name| ::std::env::var_os(::std::ffi::OsStr::from_bytes(__name)))
        {
            Some(__val) => Ptr::<i8>::alloc_c_str(__val.as_bytes()),
            None => Ptr::null(),
        }
    };
    if !(!(paths).is_null()) {
        paths = Ptr::<i8 >::from_string_literal(b"/usr/share/locale/%L/%N:/usr/share/locale/%L/LC_MESSAGES/%N:/usr/share/locale/%l/%N:/usr/share/locale/%l/LC_MESSAGES/%N" ) ;
    }
    'loop_: while (paths.read()) != 0 {
        let mut length: usize = (paths)
            .to_c_string_iterator()
            .take_while(|__c| {
                !(Ptr::<i8>::from_string_literal(b":"))
                    .to_c_string_iterator()
                    .any(|__r| __r == *__c)
            })
            .count();
        let path: Value<Box<[i8]>> =
            Rc::new(RefCell::new((0..4096).map(|_| 0_i8).collect::<Box<[i8]>>()));
        {
            __cpp2rust_catalog_path_19(
                path.decay(),
                ::std::mem::size_of::<[i8; 4096]>(),
                if length != 0 {
                    (paths).clone()
                } else {
                    Ptr::<i8>::from_string_literal(b"%N")
                },
                if length != 0 { length } else { 2_usize },
                (name).clone(),
                (locale).clone(),
            )
        };
        let mut catalog: Ptr<__cpp2rust_catalog> = { __cpp2rust_read_catalog_18(path.decay()) };
        if !(catalog).is_null() {
            return (catalog).to_any();
        }
        paths += (length).wrapping_add(
            ((((elem!(paths, length).read()) as i32) == (':' as i32)) as i32) as usize,
        );
    }
    libcc2rs::cpp2rust_errno().write(libc::ENOENT);
    return <AnyPtr>::from_int((-1_i32) as usize);
}
pub fn catgets_21(
    mut descriptor: AnyPtr,
    mut set: i32,
    mut message: i32,
    mut string: Ptr<i8>,
) -> Ptr<i8> {
    if (!(!(descriptor).is_null()))
        || (descriptor == <AnyPtr>::from_int((-1_i32) as usize))
        || (set < 1)
        || (message < 0)
    {
        libcc2rs::cpp2rust_errno().write(libc::EBADF);
        return string.reinterpret_cast::<i8>();
    }
    let mut catalog: Ptr<__cpp2rust_catalog> = descriptor.reinterpret_cast::<__cpp2rust_catalog>();
    let mut key: u32 = (set as u32).wrapping_add(1_u32);
    let mut idx: usize = ((((key).wrapping_mul(message as u32))
        .wrapping_rem(field!(catalog, __width).read())) as usize)
        .wrapping_mul(3_usize);
    {
        let mut i: u32 = 0_u32;
        'loop_: while { i } < { field!(catalog, __depth).read() } {
            'for_body: {
                if ({ elem!(field!(catalog, __table).cloned(), idx).read() } == { key })
                    && ({
                        elem!(
                            field!(catalog, __table).cloned(),
                            (idx).wrapping_add(1_usize)
                        )
                        .read()
                    } == { message as u32 })
                {
                    return field!(catalog, __strings).cloned().offset(
                        (elem!(
                            field!(catalog, __table).cloned(),
                            (idx).wrapping_add(2_usize)
                        )
                        .read()) as isize,
                    );
                }
                idx = {
                    (idx).wrapping_add(
                        (field!(catalog, __width).read() as usize).wrapping_mul(3_usize),
                    )
                };
            }
            i.prefix_inc();
        }
    }
    libcc2rs::cpp2rust_errno().write(libc::ENOMSG);
    return string.reinterpret_cast::<i8>();
}
pub fn catclose_22(mut descriptor: AnyPtr) -> i32 {
    if (!(!(descriptor).is_null())) || (descriptor == <AnyPtr>::from_int((-1_i32) as usize)) {
        libcc2rs::cpp2rust_errno().write(libc::EBADF);
        return -1_i32;
    }
    let mut catalog: Ptr<__cpp2rust_catalog> = descriptor.reinterpret_cast::<__cpp2rust_catalog>();
    libcc2rs::c_free((field!(catalog, __table).cloned()).to_any());
    libcc2rs::c_free((field!(catalog, __strings).cloned()).to_any());
    libcc2rs::c_free((catalog).to_any());
    return 0;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let name: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(
        b"/tmp/cpp2rust-mnt-XXXXXX\0",
    )));
    FdRegistry::close(libcc2rs::c_mkstemp(name.decay()));
    let mut f: Ptr<CFile> = { setmntent_2(name.decay(), Ptr::<i8>::from_string_literal(b"w+")) };
    let e: Value<mntent> = Rc::new(RefCell::new(mntent {
        mnt_fsname: Ptr::<i8>::from_string_literal(b"/dev/a b"),
        mnt_dir: Ptr::<i8>::from_string_literal(b"/mnt\t1"),
        mnt_type: Ptr::<i8>::from_string_literal(b"ext4"),
        mnt_opts: Ptr::<i8>::from_string_literal(b"rw,uid=5,noauto"),
        mnt_freq: 1,
        mnt_passno: 2,
    }));
    printf!(b"%d\n", { addmntent_8((f).clone(), e.as_pointer(),) });
    (*e.borrow_mut()).mnt_fsname = Ptr::<i8>::from_string_literal(b"none\\");
    (*e.borrow_mut()).mnt_opts = Ptr::<i8>::from_string_literal(b"ro");
    {
        addmntent_8((f).clone(), e.as_pointer())
    };
    match (Ptr::<i8>::from_string_literal(b"# comment\n\n  x y z defaults\n"))
        .with_c_bytes(|__bytes| (f).write_stream(__bytes) == __bytes.len())
    {
        true => 1,
        false => -1,
    };
    (f).with_mut(|__f| __f.rewind());
    let line: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..100).map(|_| 0_i8).collect::<Box<[i8]>>()));
    'loop_: while !({
        let mut __tmp_4 = { line.decay() };
        if (::std::mem::size_of::<[i8; 100]>() as i32) <= 0 {
            Ptr::null()
        } else {
            let __max = ((::std::mem::size_of::<[i8; 100]>() as i32) - 1) as usize;
            let mut __dst = (__tmp_4).clone();
            let mut __count: usize = 0;
            let __prev_err = (f).with_mut(|__f| ::std::mem::take(&mut __f.err));
            while __count < __max {
                let __c = (f).getc();
                if __c < 0 {
                    break;
                }
                __dst.write(__c as i8);
                __dst += 1;
                __count += 1;
                if __c as u8 == b'\n' {
                    break;
                }
            }
            let __failed = (f).with_mut(|__f| {
                let __read_err = __f.err;
                __f.err |= __prev_err;
                __read_err
            });
            if __failed || (__max > 0 && __count == 0) {
                Ptr::null()
            } else {
                __dst.write(0);
                (__tmp_4).clone()
            }
        }
    })
    .is_null()
    {
        match (line.decay())
            .with_c_bytes(|__bytes| (libcc2rs::c_stdout()).write_stream(__bytes) == __bytes.len())
        {
            true => 1,
            false => -1,
        };
    }
    (f).with_mut(|__f| __f.rewind());
    let mut m: Ptr<mntent> = Ptr::<mntent>::null();
    'loop_: while !({
        m = { getmntent_5((f).clone()) };
        (m).clone()
    })
    .is_null()
    {
        printf!(
            b"[%s] [%s] [%s] [%s] %d %d\n",
            field!(m, mnt_fsname).cloned(),
            field!(m, mnt_dir).cloned(),
            field!(m, mnt_type).cloned(),
            field!(m, mnt_opts).cloned(),
            field!(m, mnt_freq).read(),
            field!(m, mnt_passno).read()
        );
        let mut o: Ptr<i8> = { hasmntopt_9((m).clone(), Ptr::<i8>::from_string_literal(b"uid")) };
        printf!(
            b"%s %d %d\n",
            if !(o).is_null() {
                (o).clone()
            } else {
                Ptr::<i8>::from_string_literal(b"-")
            },
            (({ hasmntopt_9((m).clone(), Ptr::<i8>::from_string_literal(b"auto"),) }).is_null())
                as i32,
            (!(({ hasmntopt_9((m).clone(), Ptr::<i8>::from_string_literal(b"rw"),) }).is_null()))
                as i32
        );
    }
    printf!(b"%d\n", { endmntent_3((f).clone(),) });
    match (name.decay()).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    let mut a: Ptr<ether_addr> = { ether_aton_15(Ptr::<i8>::from_string_literal(b"1:2:A:b:ff:0")) };
    {
        let mut __bytes = ({ ether_ntoa_12((a).clone()) }).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    printf!(
        b"%d\n",
        (({ ether_aton_15(Ptr::<i8>::from_string_literal(b"1:2:3"),) }).is_null()) as i32
    );
    let b: Value<ether_addr> = <Value<ether_addr>>::default();
    let host: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..50).map(|_| 0_i8).collect::<Box<[i8]>>()));
    printf!(b"%d ", {
        ether_line_17(
            Ptr::<i8>::from_string_literal(b"00:11:22:33:44:55 my-host # x"),
            b.as_pointer(),
            host.decay(),
        )
    });
    printf!(b"%s %s\n", host.decay(), { ether_ntoa_12(b.as_pointer(),) });
    printf!(
        b"%d\n",
        (({
            ether_line_17(
                Ptr::<i8>::from_string_literal(b"zz"),
                b.as_pointer(),
                host.decay(),
            )
        }) != 0) as i32
    );
    let mut none: AnyPtr = { catopen_20(Ptr::<i8>::from_string_literal(b"/nonexistent"), 0) };
    printf!(
        b"%d %s\n",
        (none == <AnyPtr>::from_int((-1_i32) as usize)) as i32,
        {
            catgets_21(
                (none).clone(),
                1,
                1,
                Ptr::<i8>::from_string_literal(b"default"),
            )
        }
    );
    let mut g: Ptr<CFile> = match CFile::open(
        &(Ptr::<i8>::from_string_literal(b"/tmp/cpp2rust.msg")).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"w")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    match (Ptr::<i8>::from_string_literal(
        b"$set 1\n1 hello\n2 world %d\n$set 3\n1 three\n7 seven\n",
    ))
    .with_c_bytes(|__bytes| (g).write_stream(__bytes) == __bytes.len())
    {
        true => 1,
        false => -1,
    };
    libcc2rs::c_fclose((g).clone());
    libcc2rs::c_system(Ptr::<i8>::from_string_literal(
        b"gencat /tmp/cpp2rust.cat /tmp/cpp2rust.msg",
    ));
    let mut c: AnyPtr = { catopen_20(Ptr::<i8>::from_string_literal(b"/tmp/cpp2rust.cat"), 1) };
    printf!(b"%s ", {
        catgets_21((c).clone(), 1, 1, Ptr::<i8>::from_string_literal(b"d"))
    });
    libcc2rs::fprintf(
        libcc2rs::c_stdout(),
        { catgets_21((c).clone(), 1, 2, Ptr::<i8>::from_string_literal(b"d")) },
        &Box::<[VaArg]>::from([(5).into()]),
    );
    printf!(
        b" %s %s %s %s\n",
        { catgets_21((c).clone(), 3, 1, Ptr::<i8>::from_string_literal(b"d"),) },
        { catgets_21((c).clone(), 3, 7, Ptr::<i8>::from_string_literal(b"d"),) },
        { catgets_21((c).clone(), 2, 1, Ptr::<i8>::from_string_literal(b"d"),) },
        { catgets_21((c).clone(), 1, 3, Ptr::<i8>::from_string_literal(b"d"),) }
    );
    printf!(b"%d\n", { catclose_22((c).clone(),) });
    libcc2rs::c_setenv(
        Ptr::<i8>::from_string_literal(b"NLSPATH"),
        Ptr::<i8>::from_string_literal(b"/none/%N:/tmp/%N.cat"),
        1,
    );
    c = { catopen_20(Ptr::<i8>::from_string_literal(b"cpp2rust"), 0) };
    {
        let mut __bytes = ({ catgets_21((c).clone(), 1, 1, Ptr::<i8>::from_string_literal(b"d")) })
            .to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    {
        catclose_22((c).clone())
    };
    match (Ptr::<i8>::from_string_literal(b"/tmp/cpp2rust.cat"))
        .with_c_bytes(|__path| nix::unistd::unlink(__path))
    {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    match (Ptr::<i8>::from_string_literal(b"/tmp/cpp2rust.msg"))
        .with_c_bytes(|__path| nix::unistd::unlink(__path))
    {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    0
}
libcc2rs::foreign_struct!(ether_addr);
pub fn __cpp2rust_init_globals() {}
