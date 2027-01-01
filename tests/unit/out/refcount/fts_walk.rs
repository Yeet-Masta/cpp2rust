extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(504)]
pub struct _ftsent {
    #[offset(0)]
    #[byte_size(8)]
    pub fts_cycle: Ptr<_ftsent>,
    #[offset(8)]
    #[byte_size(8)]
    pub fts_parent: Ptr<_ftsent>,
    #[offset(16)]
    #[byte_size(8)]
    pub fts_link: Ptr<_ftsent>,
    #[offset(24)]
    pub fts_number: i64,
    #[offset(32)]
    #[byte_size(8)]
    pub fts_pointer: AnyPtr,
    #[offset(40)]
    #[byte_size(8)]
    pub fts_accpath: Ptr<i8>,
    #[offset(48)]
    #[byte_size(8)]
    pub fts_path: Ptr<i8>,
    #[offset(56)]
    pub fts_errno: i32,
    #[offset(60)]
    pub fts_pathlen: u16,
    #[offset(62)]
    pub fts_namelen: u16,
    #[offset(64)]
    pub fts_ino: u64,
    #[offset(72)]
    pub fts_dev: u64,
    #[offset(80)]
    pub fts_nlink: u64,
    #[offset(88)]
    pub fts_level: i16,
    #[offset(90)]
    pub fts_info: u16,
    #[offset(92)]
    pub fts_instr: u16,
    #[offset(96)]
    #[byte_size(8)]
    pub fts_statp: Ptr<libcc2rs::Stat>,
    #[offset(104)]
    #[byte_size(144)]
    pub __stat: libcc2rs::Stat,
    #[offset(248)]
    #[byte_size(256)]
    #[array_len(256)]
    pub fts_name: Box<[i8]>,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(40)]
pub struct FTS_struct {
    #[offset(0)]
    #[byte_size(8)]
    pub fts_cur: Ptr<_ftsent>,
    #[offset(8)]
    #[byte_size(8)]
    pub fts_child: Ptr<_ftsent>,
    #[offset(16)]
    pub fts_dev: u64,
    #[offset(24)]
    #[byte_size(8)]
    pub fts_compar: FnPtr<fn(Ptr<Ptr<_ftsent>>, Ptr<Ptr<_ftsent>>) -> i32>,
    #[offset(32)]
    pub fts_options: i32,
}
pub fn __cpp2rust_fts_entry_0(mut parent: Ptr<_ftsent>, mut name: Ptr<i8>) -> Ptr<_ftsent> {
    let mut entry: Ptr<_ftsent> =
        libcc2rs::c_calloc(1_usize, 504usize).reinterpret_cast::<_ftsent>();
    let mut start: usize = 0_usize;
    if !(field!(parent, fts_path).cloned()).is_null() {
        start = (field!(parent, fts_path).cloned())
            .to_c_string_iterator()
            .count();
        if (start > 0_usize)
            && (((elem!(
                field!(parent, fts_path).cloned(),
                (start).wrapping_sub(1_usize)
            )
            .read()) as i32)
                == ('/' as i32))
        {
            start.prefix_dec();
        }
    }
    let __rhs = libcc2rs::c_malloc(
        ((start as u64).wrapping_add((name).to_c_string_iterator().count() as u64))
            .wrapping_add(2_u64) as usize,
    )
    .reinterpret_cast::<i8>();
    field!(entry, fts_path).write(__rhs);
    if !(field!(parent, fts_path).cloned()).is_null() {
        {
            let mut __tmp_0 = { (field!(entry, fts_path).cloned()).to_any() };
            (__tmp_0).memcpy(&((field!(parent, fts_path).cloned()).to_any()), start);
            (__tmp_0).clone()
        };
        elem!(field!(entry, fts_path).cloned(), start.postfix_inc()).write(('/' as i32) as i8);
    }
    {
        let mut __tmp_1 = { field!(entry, fts_path).cloned().offset((start) as isize) };
        let mut __s = (name).to_c_u8_bytes();
        __s.push(0);
        (__tmp_1).write_c_bytes(&__s);
        (__tmp_1).clone()
    };
    {
        let mut __tmp_2 = { array_field_ptr!(entry, fts_name) };
        let mut __s = (name)
            .to_c_string_iterator()
            .take((::std::mem::size_of::<[i8; 256]>() as usize).wrapping_sub(1_usize))
            .map(|__c| __c as u8)
            .collect::<Vec<_>>();
        __s.resize(
            (::std::mem::size_of::<[i8; 256]>() as usize).wrapping_sub(1_usize),
            0,
        );
        (__tmp_2).write_c_bytes(&__s);
        (__tmp_2).clone()
    };
    field!(entry, fts_accpath).write(field!(entry, fts_path).cloned());
    field!(entry, fts_pathlen).write(
        ((field!(entry, fts_path).cloned())
            .to_c_string_iterator()
            .count()) as u16,
    );
    field!(entry, fts_namelen).write(
        ((array_field_ptr!(entry, fts_name))
            .to_c_string_iterator()
            .count()) as u16,
    );
    field!(entry, fts_parent).write((parent).clone());
    field!(entry, fts_level).write(((field!(parent, fts_level).read() as i32) + 1) as i16);
    field!(entry, fts_instr).write(3_u16);
    field!(entry, fts_statp).write(field_ptr!(entry, __stat));
    return entry;
}
pub fn __cpp2rust_fts_free_1(mut entry: Ptr<_ftsent>) {
    libcc2rs::c_free((field!(entry, fts_path).cloned()).to_any());
    libcc2rs::c_free((entry).to_any());
}
pub fn __cpp2rust_fts_free_list_2(mut entry: Ptr<_ftsent>) {
    'loop_: while !(entry).is_null() {
        let mut next: Ptr<_ftsent> = field!(entry, fts_link).cloned();
        {
            __cpp2rust_fts_free_1((entry).clone())
        };
        entry = (next).clone();
    }
}
pub fn __cpp2rust_fts_stat_3(
    mut fts: Ptr<FTS_struct>,
    mut entry: Ptr<_ftsent>,
    mut follow: i32,
) -> u16 {
    let mut info: Ptr<libcc2rs::Stat> = field!(entry, fts_statp).cloned();
    field!(entry, fts_errno).write(0);
    if ((field!(fts, fts_options).read() & 2) != 0) || (follow != 0) {
        if match (field!(entry, fts_accpath).cloned()).with_c_bytes(nix::sys::stat::stat) {
            Ok(__s) => {
                (info).with_mut(|__st| *__st = Stat::from_libc(&__s));
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        } != 0
        {
            let mut error: i32 = libcc2rs::cpp2rust_errno().read();
            if libcc2rs::c_lstat(field!(entry, fts_accpath).cloned(), (info).clone()) == 0 {
                libcc2rs::cpp2rust_errno().write(0);
                return 13_u16;
            }
            field!(entry, fts_errno).write(error);
            info.write(Default::default());
            return 10_u16;
        }
    } else if libcc2rs::c_lstat(field!(entry, fts_accpath).cloned(), (info).clone()) != 0 {
        let __rhs = libcc2rs::cpp2rust_errno().read();
        field!(entry, fts_errno).write(__rhs);
        info.write(Default::default());
        return 10_u16;
    }
    if ((field!(info, st_mode).read()) & 61440_u32) == ((16384) as u32) {
        field!(entry, fts_dev).write(field!(info, st_dev).read());
        field!(entry, fts_ino).write(field!(info, st_ino).read());
        field!(entry, fts_nlink).write(field!(info, st_nlink).read());
        if ({
            let mut __it1 = (array_field_ptr!(entry, fts_name)).to_c_string_iterator();
            let mut __it2 = (Ptr::<i8>::from_string_literal(b".")).to_c_string_iterator();
            loop {
                let __c1 = __it1.next();
                let __c2 = __it2.next();
                if __c1 != __c2 {
                    break (__c1.unwrap_or(0) as u8 as i32) - (__c2.unwrap_or(0) as u8 as i32);
                }
                if __c1.is_none() {
                    break 0;
                }
            }
        } == 0)
            || ({
                let mut __it1 = (array_field_ptr!(entry, fts_name)).to_c_string_iterator();
                let mut __it2 = (Ptr::<i8>::from_string_literal(b"..")).to_c_string_iterator();
                loop {
                    let __c1 = __it1.next();
                    let __c2 = __it2.next();
                    if __c1 != __c2 {
                        break (__c1.unwrap_or(0) as u8 as i32) - (__c2.unwrap_or(0) as u8 as i32);
                    }
                    if __c1.is_none() {
                        break 0;
                    }
                }
            } == 0)
        {
            return 5_u16;
        }
        {
            let mut dir: Ptr<_ftsent> = field!(entry, fts_parent).cloned();
            'loop_: while (field!(dir, fts_level).read() as i32) >= 0 {
                'for_body: {
                    if ({ field!(dir, fts_ino).read() } == { field!(entry, fts_ino).read() })
                        && ({ field!(dir, fts_dev).read() } == { field!(entry, fts_dev).read() })
                    {
                        field!(entry, fts_cycle).write((dir).clone());
                        return 2_u16;
                    }
                }
                dir = field!(dir, fts_parent).cloned();
            }
        }
        return 1_u16;
    }
    if ((field!(info, st_mode).read()) & 61440_u32) == ((40960) as u32) {
        return 12_u16;
    }
    return if ((field!(info, st_mode).read()) & 61440_u32) == ((32768) as u32) {
        8
    } else {
        3
    } as u16;
}
pub fn __cpp2rust_fts_sort_4(
    mut fts: Ptr<FTS_struct>,
    mut list: Ptr<_ftsent>,
    mut count: usize,
) -> Ptr<_ftsent> {
    if (count < 2_usize) || (!(!(field!(fts, fts_compar).cloned()).is_null())) {
        return list;
    }
    let mut last: Ptr<_ftsent> = (list).clone();
    {
        let mut i: usize = 1_usize;
        'loop_: while i < (count).wrapping_div(2_usize) {
            'for_body: {
                last = field!(last, fts_link).cloned();
            }
            i.prefix_inc();
        }
    }
    let b: Value<Ptr<_ftsent>> = Rc::new(RefCell::new(field!(last, fts_link).cloned()));
    field!(last, fts_link).write(Ptr::<_ftsent>::null());
    let a: Value<Ptr<_ftsent>> = Rc::new(RefCell::new({
        __cpp2rust_fts_sort_4((fts).clone(), (list).clone(), (count).wrapping_div(2_usize))
    }));
    let __rhs = {
        __cpp2rust_fts_sort_4(
            (fts).clone(),
            { (*b.borrow()).reinterpret_cast::<_ftsent>() },
            (count).wrapping_sub((count).wrapping_div(2_usize)),
        )
    };
    (*b.borrow_mut()) = __rhs;
    let mut sorted: Ptr<_ftsent> = Ptr::<_ftsent>::null();
    last = Ptr::<_ftsent>::null();
    'loop_: while (!(*a.borrow()).is_null()) && (!(*b.borrow()).is_null()) {
        let mut next: Ptr<_ftsent> = Ptr::<_ftsent>::null();
        if ({
            field!(fts, fts_compar)
                .cloned()
                .call(a.as_pointer(), b.as_pointer())
        }) <= 0
        {
            next = (*a.borrow()).reinterpret_cast::<_ftsent>();
            (*a.borrow_mut()) = { field!(*a.borrow(), fts_link).cloned() };
        } else {
            next = (*b.borrow()).reinterpret_cast::<_ftsent>();
            (*b.borrow_mut()) = { field!(*b.borrow(), fts_link).cloned() };
        }
        if !(last).is_null() {
            field!(last, fts_link).write((next).clone());
        } else {
            sorted = (next).clone();
        }
        last = (next).clone();
    }
    field!(last, fts_link).write({
        (if !(*a.borrow()).is_null() {
            (*a.borrow()).clone()
        } else {
            (*b.borrow()).clone()
        })
        .reinterpret_cast::<_ftsent>()
    });
    return sorted;
}
pub fn __cpp2rust_fts_build_5(
    mut fts: Ptr<FTS_struct>,
    mut only_names: i32,
    mut read: i32,
) -> Ptr<_ftsent> {
    let mut dir: Ptr<_ftsent> = field!(fts, fts_cur).cloned();
    let mut stream: Ptr<libcc2rs::CDir> =
        match (field!(dir, fts_accpath).cloned()).with_c_bytes(|__path| {
            nix::dir::Dir::open(
                __path,
                nix::fcntl::OFlag::O_RDONLY,
                nix::sys::stat::Mode::empty(),
            )
        }) {
            Ok(__dir) => Ptr::alloc(CDir::from_dir(__dir)),
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                Ptr::null()
            }
        };
    if !(!(stream).is_null()) {
        if read != 0 {
            field!(dir, fts_info).write(4_u16);
            let __rhs = libcc2rs::cpp2rust_errno().read();
            field!(dir, fts_errno).write(__rhs);
        }
        return Ptr::<_ftsent>::null();
    }
    let mut no_stat: i32 = (((field!(fts, fts_options).read() & 8) != 0)
        && ((field!(fts, fts_options).read() & 16) != 0)) as i32;
    let mut head: Ptr<_ftsent> = Ptr::<_ftsent>::null();
    let mut tail: Ptr<_ftsent> = Ptr::<_ftsent>::null();
    let mut count: usize = 0_usize;
    {
        let mut file: Ptr<libcc2rs::Dirent> = Ptr::<libcc2rs::Dirent>::null();
        'loop_: while !({
            file = (stream).with(|__d| {
                let __i = __d.pos.get();
                if __i >= __d.entries.len() {
                    Ptr::null()
                } else {
                    __d.pos.set(__i + 1);
                    let __e = &__d.entries[__i];
                    Ptr::alloc(Dirent::from_entry(__e.0, &__e.1, __e.2))
                }
            });
            (file).clone()
        })
        .is_null()
        {
            if (!((field!(fts, fts_options).read() & 32) != 0))
                && (({
                    let mut __it1 = (array_field_ptr!(file, d_name)).to_c_string_iterator();
                    let mut __it2 = (Ptr::<i8>::from_string_literal(b".")).to_c_string_iterator();
                    loop {
                        let __c1 = __it1.next();
                        let __c2 = __it2.next();
                        if __c1 != __c2 {
                            break (__c1.unwrap_or(0) as u8 as i32)
                                - (__c2.unwrap_or(0) as u8 as i32);
                        }
                        if __c1.is_none() {
                            break 0;
                        }
                    }
                } == 0)
                    || ({
                        let mut __it1 = (array_field_ptr!(file, d_name)).to_c_string_iterator();
                        let mut __it2 =
                            (Ptr::<i8>::from_string_literal(b"..")).to_c_string_iterator();
                        loop {
                            let __c1 = __it1.next();
                            let __c2 = __it2.next();
                            if __c1 != __c2 {
                                break (__c1.unwrap_or(0) as u8 as i32)
                                    - (__c2.unwrap_or(0) as u8 as i32);
                            }
                            if __c1.is_none() {
                                break 0;
                            }
                        }
                    } == 0))
            {
                continue 'loop_;
            }
            let mut entry: Ptr<_ftsent> =
                { __cpp2rust_fts_entry_0((dir).clone(), array_field_ptr!(file, d_name)) };
            if (only_names != 0)
                || ((no_stat != 0)
                    && ((field!(file, d_type).read() as i32) != 0)
                    && ((field!(file, d_type).read() as i32) != 4))
            {
                field!(entry, fts_info).write(11_u16);
            } else {
                let __rhs = { __cpp2rust_fts_stat_3((fts).clone(), (entry).clone(), 0) };
                field!(entry, fts_info).write(__rhs);
            }
            if !(tail).is_null() {
                field!(tail, fts_link).write((entry).clone());
            } else {
                head = (entry).clone();
            }
            tail = (entry).clone();
            count.prefix_inc();
        }
    }
    {
        (stream).delete();
        0
    };
    if (!(!(head).is_null())) && (read != 0) {
        field!(dir, fts_info).write(6_u16);
    }
    return { __cpp2rust_fts_sort_4(fts, head, count) };
}
pub fn fts_open_6(
    mut paths: Ptr<Ptr<i8>>,
    mut options: i32,
    mut compare: FnPtr<fn(Ptr<Ptr<_ftsent>>, Ptr<Ptr<_ftsent>>) -> i32>,
) -> Ptr<FTS_struct> {
    if (options & !255) != 0 {
        libcc2rs::cpp2rust_errno().write(libc::EINVAL);
        return Ptr::<FTS_struct>::null();
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while !(elem!(paths, i).read()).is_null() {
            'for_body: {
                if !(((elem!(paths, i).read()).read()) != 0) {
                    libcc2rs::cpp2rust_errno().write(libc::ENOENT);
                    return Ptr::<FTS_struct>::null();
                }
            }
            i.prefix_inc();
        }
    }
    let mut fts: Ptr<FTS_struct> =
        libcc2rs::c_calloc(1_usize, 40usize).reinterpret_cast::<FTS_struct>();
    field!(fts, fts_compar).write((compare).clone());
    field!(fts, fts_options).write(options);
    let mut parent: Ptr<_ftsent> =
        libcc2rs::c_calloc(1_usize, 504usize).reinterpret_cast::<_ftsent>();
    field!(parent, fts_level).write(-1_i32 as i16);
    let mut head: Ptr<_ftsent> = Ptr::<_ftsent>::null();
    let mut tail: Ptr<_ftsent> = Ptr::<_ftsent>::null();
    let mut count: usize = 0_usize;
    'loop_: while !(elem!(paths, count).read()).is_null() {
        'for_body: {
            let mut entry: Ptr<_ftsent> =
                { __cpp2rust_fts_entry_0((parent).clone(), elem!(paths, count).read()) };
            let __rhs = { __cpp2rust_fts_stat_3((fts).clone(), (entry).clone(), options & 1) };
            field!(entry, fts_info).write(__rhs);
            if (field!(entry, fts_info).read() as i32) == 5 {
                field!(entry, fts_info).write(1_u16);
            }
            if !(tail).is_null() {
                field!(tail, fts_link).write((entry).clone());
            } else {
                head = (entry).clone();
            }
            tail = (entry).clone();
        }
        count.prefix_inc();
    }
    let __rhs = { __cpp2rust_fts_entry_0((parent).clone(), Ptr::<i8>::from_string_literal(b"")) };
    field!(fts, fts_cur).write(__rhs);
    field!(field!(fts, fts_cur).cloned(), fts_info).write(9_u16);
    let __rhs = { __cpp2rust_fts_sort_4((fts).clone(), (head).clone(), count) };
    field!(field!(fts, fts_cur).cloned(), fts_link).write(__rhs);
    return fts;
}
pub fn fts_read_7(mut fts: Ptr<FTS_struct>) -> Ptr<_ftsent> {
    let mut entry: Ptr<_ftsent> = field!(fts, fts_cur).cloned();
    if (!(!(entry).is_null())) || ((field!(fts, fts_options).read() & 512) != 0) {
        return Ptr::<_ftsent>::null();
    }
    let mut instr: i32 = field!(entry, fts_instr).read() as i32;
    field!(entry, fts_instr).write(3_u16);
    if instr == 1 {
        let __rhs = { __cpp2rust_fts_stat_3((fts).clone(), (entry).clone(), 0) };
        field!(entry, fts_info).write(__rhs);
        return entry;
    }
    if (instr == 2)
        && (((field!(entry, fts_info).read() as i32) == 12)
            || ((field!(entry, fts_info).read() as i32) == 13))
    {
        let __rhs = { __cpp2rust_fts_stat_3((fts).clone(), (entry).clone(), 1) };
        field!(entry, fts_info).write(__rhs);
        return entry;
    }
    if (field!(entry, fts_info).read() as i32) == 1 {
        if (instr == 4)
            || (((field!(fts, fts_options).read() & 64) != 0)
                && ({ field!(entry, fts_dev).read() } != { field!(fts, fts_dev).read() }))
        {
            {
                __cpp2rust_fts_free_list_2(field!(fts, fts_child).cloned())
            };
            field!(fts, fts_child).write(Ptr::<_ftsent>::null());
            field!(entry, fts_info).write(6_u16);
            return entry;
        }
        if (!(field!(fts, fts_child).cloned()).is_null())
            && ((field!(fts, fts_options).read() & 256) != 0)
        {
            {
                field!(fts, fts_options).with_mut(|__v| *__v = *__v & !256)
            };
            {
                __cpp2rust_fts_free_list_2(field!(fts, fts_child).cloned())
            };
            field!(fts, fts_child).write(Ptr::<_ftsent>::null());
        }
        if !(!(field!(fts, fts_child).cloned()).is_null()) {
            let __rhs = { __cpp2rust_fts_build_5((fts).clone(), 0, 1) };
            field!(fts, fts_child).write(__rhs);
            if !(!(field!(fts, fts_child).cloned()).is_null()) {
                return entry;
            }
        }
        field!(fts, fts_cur).write(field!(fts, fts_child).cloned());
        field!(fts, fts_child).write(Ptr::<_ftsent>::null());
        return field!(fts, fts_cur).cloned();
    }
    'loop_: while true {
        let mut previous: Ptr<_ftsent> = (entry).clone();
        entry = field!(previous, fts_link).cloned();
        if !(!(entry).is_null()) {
            entry = field!(previous, fts_parent).cloned();
            {
                __cpp2rust_fts_free_1((previous).clone())
            };
            if (field!(entry, fts_level).read() as i32) == -1_i32 {
                {
                    __cpp2rust_fts_free_1((entry).clone())
                };
                libcc2rs::cpp2rust_errno().write(0);
                field!(fts, fts_cur).write(Ptr::<_ftsent>::null());
                return Ptr::<_ftsent>::null();
            }
            field!(entry, fts_info).write(if field!(entry, fts_errno).read() != 0 {
                7
            } else {
                6
            } as u16);
            break;
        }
        ({ __cpp2rust_fts_free_1((previous).clone()) });
        if (field!(entry, fts_level).read() as i32) == 0 {
            let mut last: Ptr<i8> = {
                let mut __tmp_3 = { array_field_ptr!(entry, fts_name) };
                let __t = ('/' as i32) as i8;
                match (__tmp_3)
                    .to_c_string_iterator()
                    .enumerate()
                    .filter(|__e| __e.1 == __t)
                    .last()
                {
                    Some((__i, _)) => (__tmp_3).offset(__i),
                    None => {
                        if __t == 0 {
                            (__tmp_3).offset((__tmp_3).to_c_string_iterator().count())
                        } else {
                            Ptr::null()
                        }
                    }
                }
            };
            if (!(last).is_null())
                && (({ (last).clone() } != { array_field_ptr!(entry, fts_name) })
                    || (((elem!(last, 1).read()) as i32) != 0))
            {
                let mut size: usize = (last.offset((1) as isize)).to_c_string_iterator().count();
                {
                    let mut __tmp_4 = { (array_field_ptr!(entry, fts_name)).to_any() };
                    (__tmp_4).memcpy(
                        &((last.offset((1) as isize)).to_any()),
                        (size).wrapping_add(1_usize),
                    );
                    (__tmp_4).clone()
                };
                field!(entry, fts_namelen).write(size as u16);
            }
            field!(fts, fts_dev).write(field!(entry, fts_dev).read());
            break;
        }
        if (field!(entry, fts_instr).read() as i32) == 4 {
            continue 'loop_;
        }
        if (field!(entry, fts_instr).read() as i32) == 2 {
            let __rhs = { __cpp2rust_fts_stat_3((fts).clone(), (entry).clone(), 1) };
            field!(entry, fts_info).write(__rhs);
            field!(entry, fts_instr).write(3_u16);
        }
        break;
    }
    field!(fts, fts_cur).write((entry).clone());
    return entry;
}
pub fn fts_children_8(mut fts: Ptr<FTS_struct>, mut instr: i32) -> Ptr<_ftsent> {
    if (instr != 0) && (instr != 256) {
        libcc2rs::cpp2rust_errno().write(libc::EINVAL);
        return Ptr::<_ftsent>::null();
    }
    libcc2rs::cpp2rust_errno().write(0);
    let mut entry: Ptr<_ftsent> = field!(fts, fts_cur).cloned();
    if (!(!(entry).is_null())) || ((field!(fts, fts_options).read() & 512) != 0) {
        return Ptr::<_ftsent>::null();
    }
    if (field!(entry, fts_info).read() as i32) == 9 {
        return field!(entry, fts_link).cloned();
    }
    if (field!(entry, fts_info).read() as i32) != 1 {
        return Ptr::<_ftsent>::null();
    }
    ({ __cpp2rust_fts_free_list_2(field!(fts, fts_child).cloned()) });
    if instr == 256 {
        {
            field!(fts, fts_options).with_mut(|__v| *__v = *__v | 256)
        };
    }
    let __rhs = { __cpp2rust_fts_build_5((fts).clone(), (instr == 256) as i32, 0) };
    field!(fts, fts_child).write(__rhs);
    return field!(fts, fts_child).cloned();
}
pub fn fts_set_9(mut fts: Ptr<FTS_struct>, mut entry: Ptr<_ftsent>, mut instr: i32) -> i32 {
    if (instr < 0) || (instr > 4) {
        libcc2rs::cpp2rust_errno().write(libc::EINVAL);
        return 1;
    }
    field!(entry, fts_instr).write(instr as u16);
    return 0;
}
pub fn fts_close_10(mut fts: Ptr<FTS_struct>) -> i32 {
    let mut entry: Ptr<_ftsent> = field!(fts, fts_cur).cloned();
    'loop_: while !(entry).is_null() {
        let mut next: Ptr<_ftsent> = if !(field!(entry, fts_link).cloned()).is_null() {
            field!(entry, fts_link).cloned()
        } else {
            field!(entry, fts_parent).cloned()
        };
        {
            __cpp2rust_fts_free_1((entry).clone())
        };
        entry = (next).clone();
    }
    ({ __cpp2rust_fts_free_list_2(field!(fts, fts_child).cloned()) });
    libcc2rs::c_free((fts).to_any());
    return 0;
}
pub fn by_name_11(mut a: Ptr<Ptr<_ftsent>>, mut b: Ptr<Ptr<_ftsent>>) -> i32 {
    return {
        let mut __it1 = (array_field_ptr!(a.read(), fts_name)).to_c_string_iterator();
        let mut __it2 = (array_field_ptr!(b.read(), fts_name)).to_c_string_iterator();
        loop {
            let __c1 = __it1.next();
            let __c2 = __it2.next();
            if __c1 != __c2 {
                break (__c1.unwrap_or(0) as u8 as i32) - (__c2.unwrap_or(0) as u8 as i32);
            }
            if __c1.is_none() {
                break 0;
            }
        }
    };
}
pub fn walk_12(mut paths: Ptr<Ptr<i8>>, mut options: i32, mut skip: i32) {
    let mut fts: Ptr<FTS_struct> = {
        fts_open_6(
            (paths).clone(),
            options,
            FnPtr::<fn(Ptr<Ptr<_ftsent>>, Ptr<Ptr<_ftsent>>) -> i32>::new(by_name_11),
        )
    };
    let mut e: Ptr<_ftsent> = Ptr::<_ftsent>::null();
    'loop_: while !({
        e = { fts_read_7((fts).clone()) };
        (e).clone()
    })
    .is_null()
    {
        printf!(
            b"%d %d %s %s %s",
            field!(e, fts_info).read() as i32,
            field!(e, fts_level).read() as i32,
            array_field_ptr!(e, fts_name),
            field!(e, fts_path).cloned(),
            field!(e, fts_accpath).cloned()
        );
        if (field!(e, fts_info).read() as i32) == 8 {
            printf!(
                b" %ld",
                field!(field!(e, fts_statp).cloned(), st_size).read() as i64
            );
        }
        if (field!(e, fts_info).read() as i32) == 2 {
            printf!(
                b" %s",
                array_field_ptr!(field!(e, fts_cycle).cloned(), fts_name)
            );
        }
        if (field!(e, fts_info).read() as i32) == 10 {
            printf!(b" %s", libcc2rs::c_strerror(field!(e, fts_errno).read()));
        }
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
        if (skip != 0)
            && ((field!(e, fts_info).read() as i32) == 1)
            && (!({
                let mut __it1 = (array_field_ptr!(e, fts_name)).to_c_string_iterator();
                let mut __it2 = (Ptr::<i8>::from_string_literal(b"b")).to_c_string_iterator();
                loop {
                    let __c1 = __it1.next();
                    let __c2 = __it2.next();
                    if __c1 != __c2 {
                        break (__c1.unwrap_or(0) as u8 as i32) - (__c2.unwrap_or(0) as u8 as i32);
                    }
                    if __c1.is_none() {
                        break 0;
                    }
                }
            } != 0))
        {
            {
                fts_set_9((fts).clone(), (e).clone(), 4)
            };
        }
        if (skip != 0) && ((field!(e, fts_info).read() as i32) == 12) {
            {
                fts_set_9((fts).clone(), (e).clone(), 2)
            };
        }
        if (skip != 0)
            && ((field!(e, fts_info).read() as i32) == 1)
            && ({
                let mut __it1 = (array_field_ptr!(e, fts_name)).to_c_string_iterator();
                let mut __it2 = (Ptr::<i8>::from_string_literal(b"b")).to_c_string_iterator();
                loop {
                    let __c1 = __it1.next();
                    let __c2 = __it2.next();
                    if __c1 != __c2 {
                        break (__c1.unwrap_or(0) as u8 as i32) - (__c2.unwrap_or(0) as u8 as i32);
                    }
                    if __c1.is_none() {
                        break 0;
                    }
                }
            } != 0)
        {
            {
                let mut c: Ptr<_ftsent> = { fts_children_8((fts).clone(), 0) };
                'loop_: while !(c).is_null() {
                    'for_body: {
                        printf!(
                            b"  child %s %d\n",
                            array_field_ptr!(c, fts_name),
                            field!(c, fts_info).read() as i32
                        );
                    }
                    c = field!(c, fts_link).cloned();
                }
            }
        }
        if (field!(e, fts_info).read() as i32) == 1 {
            field!(e, fts_number).write(7_i64);
        }
        if ((field!(e, fts_info).read() as i32) == 6) && (field!(e, fts_number).read() != 7_i64) {
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"number")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => __bytes.len() as i32,
                    false => -1,
                }
            };
        }
    }
    printf!(b"%d\n", { fts_close_10((fts).clone(),) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let dir: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(
        b"/tmp/cpp2rust-fts-XXXXXX\0",
    )));
    libcc2rs::c_mkdtemp(dir.decay());
    libcc2rs::c_chdir(dir.decay());
    match (Ptr::<i8>::from_string_literal(b"t")).with_c_bytes(|__path| {
        nix::unistd::mkdir(__path, nix::sys::stat::Mode::from_bits_truncate(448_u32))
    }) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    match (Ptr::<i8>::from_string_literal(b"t/a")).with_c_bytes(|__path| {
        nix::unistd::mkdir(__path, nix::sys::stat::Mode::from_bits_truncate(448_u32))
    }) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    match (Ptr::<i8>::from_string_literal(b"t/b")).with_c_bytes(|__path| {
        nix::unistd::mkdir(__path, nix::sys::stat::Mode::from_bits_truncate(448_u32))
    }) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    match (Ptr::<i8>::from_string_literal(b"t/b/c")).with_c_bytes(|__path| {
        nix::unistd::mkdir(__path, nix::sys::stat::Mode::from_bits_truncate(448_u32))
    }) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    match (Ptr::<i8>::from_string_literal(b"t/a/empty")).with_c_bytes(|__path| {
        nix::unistd::mkdir(__path, nix::sys::stat::Mode::from_bits_truncate(448_u32))
    }) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    let mut files: [Ptr<i8>; 4] = [
        Ptr::<i8>::from_string_literal(b"t/z"),
        Ptr::<i8>::from_string_literal(b"t/b/f1"),
        Ptr::<i8>::from_string_literal(b"t/b/c/f2"),
        Ptr::<i8>::from_string_literal(b"t/a/f3"),
    ];
    {
        let mut i: i32 = 0;
        'loop_: while i < 4 {
            'for_body: {
                let mut fd: i32 = libcc2rs::c_open(
                    (files[(i) as usize]).clone(),
                    ::libc::O_CREAT | ::libc::O_WRONLY,
                    Box::<[VaArg]>::from([(384).into()]),
                );
                libcc2rs::c_write(
                    fd,
                    (Ptr::<i8>::from_string_literal(b"12345")).to_any(),
                    (i + 1) as usize,
                );
                FdRegistry::close(fd);
            }
            i.prefix_inc();
        }
    }
    libcc2rs::c_symlink(
        Ptr::<i8>::from_string_literal(b"none"),
        Ptr::<i8>::from_string_literal(b"t/broken"),
    );
    libcc2rs::c_symlink(
        Ptr::<i8>::from_string_literal(b"z"),
        Ptr::<i8>::from_string_literal(b"t/link"),
    );
    libcc2rs::c_symlink(
        Ptr::<i8>::from_string_literal(b".."),
        Ptr::<i8>::from_string_literal(b"t/b/up"),
    );
    let paths: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"t"),
        Ptr::<i8>::null(),
    ])));
    let two: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"t/b"),
        Ptr::<i8>::from_string_literal(b"nothing"),
        Ptr::<i8>::from_string_literal(b"t/z"),
        Ptr::<i8>::null(),
    ])));
    {
        walk_12(paths.decay(), 16 | 4, 0)
    };
    {
        walk_12(paths.decay(), 2 | 4, 0)
    };
    {
        walk_12(two.decay(), 16 | 4, 1)
    };
    {
        walk_12(paths.decay(), 16 | 4, 1)
    };
    {
        walk_12(paths.decay(), ((16 | 4) | 8) | 32, 0)
    };
    let mut fts: Ptr<FTS_struct> = {
        fts_open_6(
            paths.decay(),
            16,
            FnPtr::<fn(Ptr<Ptr<_ftsent>>, Ptr<Ptr<_ftsent>>) -> i32>::null(),
        )
    };
    let mut e: Ptr<_ftsent> = Ptr::<_ftsent>::null();
    let mut n: i32 = 0;
    'loop_: while !({
        e = { fts_read_7((fts).clone()) };
        (e).clone()
    })
    .is_null()
    {
        if (field!(e, fts_info).read() as i32) == 1 {
            continue 'loop_;
        }
        n += (match (field!(e, fts_accpath).cloned()).with_c_os_str(|__path| {
            ::std::fs::remove_file(__path).or_else(|_| ::std::fs::remove_dir(__path))
        }) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
                -1
            }
        } == 0) as i32;
    }
    ({ fts_close_10((fts).clone()) });
    printf!(b"%d\n", n);
    libcc2rs::c_chdir(Ptr::<i8>::from_string_literal(b"/"));
    printf!(
        b"%d\n",
        match (dir.decay()).with_c_os_str(|__path| ::std::fs::remove_dir(__path)) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
                -1
            }
        }
    );
    printf!(
        b"%d\n",
        (({
            fts_open_6(
                paths.decay(),
                4096,
                FnPtr::<fn(Ptr<Ptr<_ftsent>>, Ptr<Ptr<_ftsent>>) -> i32>::null(),
            )
        })
        .is_null()) as i32
    );
    0
}
pub fn __cpp2rust_init_globals() {}
