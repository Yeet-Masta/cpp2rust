extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn argz_append_0(
    mut argz: Ptr<Ptr<i8>>,
    mut argz_len: Ptr<usize>,
    mut buf: Ptr<i8>,
    mut buf_len: usize,
) -> i32 {
    if buf_len == 0_usize {
        return 0;
    }
    let mut grown: Ptr<i8> = libcc2rs::c_realloc(
        (argz.read()).to_any(),
        (argz_len.read()).wrapping_add(buf_len),
    )
    .reinterpret_cast::<i8>();
    if !(!(grown).is_null()) {
        return libc::ENOMEM;
    }
    {
        let mut __tmp_0 = { (grown.offset((argz_len.read()) as isize)).to_any() };
        (__tmp_0).memcpy(&((buf).to_any()), buf_len);
        (__tmp_0).clone()
    };
    argz.write((grown).clone());
    argz_len.write({ (argz_len.read()).wrapping_add(buf_len) });
    return 0;
}
pub fn argz_add_1(mut argz: Ptr<Ptr<i8>>, mut argz_len: Ptr<usize>, mut str: Ptr<i8>) -> i32 {
    return {
        argz_append_0(
            argz,
            argz_len,
            (str).clone(),
            ((str).to_c_string_iterator().count()).wrapping_add(1_usize),
        )
    };
}
pub fn argz_create_2(
    mut argv: Ptr<Ptr<i8>>,
    mut argz: Ptr<Ptr<i8>>,
    mut argz_len: Ptr<usize>,
) -> i32 {
    argz.write(Ptr::<i8>::null());
    argz_len.write(0_usize);
    {
        let mut i: usize = 0_usize;
        'loop_: while !(elem!(argv, i).read()).is_null() {
            'for_body: {
                let mut error: i32 =
                    { argz_add_1((argz).clone(), (argz_len).clone(), elem!(argv, i).read()) };
                if error != 0 {
                    return error;
                }
            }
            i.prefix_inc();
        }
    }
    return 0;
}
pub fn argz_add_sep_3(
    mut argz: Ptr<Ptr<i8>>,
    mut argz_len: Ptr<usize>,
    mut string: Ptr<i8>,
    mut sep: i32,
) -> i32 {
    let mut size: usize = ((string).to_c_string_iterator().count()).wrapping_add(1_usize);
    if size == 1_usize {
        return 0;
    }
    let mut grown: Ptr<i8> =
        libcc2rs::c_realloc((argz.read()).to_any(), (argz_len.read()).wrapping_add(size))
            .reinterpret_cast::<i8>();
    if !(!(grown).is_null()) {
        return libc::ENOMEM;
    }
    argz.write((grown).clone());
    let mut len: usize = argz_len.read();
    {
        let mut i: usize = 0_usize;
        'loop_: while i < size {
            'for_body: {
                if { (elem!(string, i).read()) as i32 } != { (sep as i8) as i32 } {
                    elem!(grown, len.postfix_inc()).write(elem!(string, i).read());
                } else if ({ len } > { argz_len.read() })
                    && (((elem!(grown, (len).wrapping_sub(1_usize)).read()) as i32)
                        != ('\0' as i32))
                {
                    elem!(grown, len.postfix_inc()).write(('\0' as i32) as i8);
                }
            }
            i.prefix_inc();
        }
    }
    argz_len.write(len);
    return 0;
}
pub fn argz_create_sep_4(
    mut string: Ptr<i8>,
    mut sep: i32,
    mut argz: Ptr<Ptr<i8>>,
    mut argz_len: Ptr<usize>,
) -> i32 {
    argz.write(Ptr::<i8>::null());
    argz_len.write(0_usize);
    let mut size: usize = ((string).to_c_string_iterator().count()).wrapping_add(1_usize);
    if size == 1_usize {
        return 0;
    }
    let mut created: Ptr<i8> = libcc2rs::c_malloc(size).reinterpret_cast::<i8>();
    if !(!(created).is_null()) {
        return libc::ENOMEM;
    }
    let mut len: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while i < size {
            'for_body: {
                if { (elem!(string, i).read()) as i32 } != { (sep as i8) as i32 } {
                    elem!(created, len.postfix_inc()).write(elem!(string, i).read());
                } else if (len > 0_usize)
                    && (((elem!(created, (len).wrapping_sub(1_usize)).read()) as i32)
                        != ('\0' as i32))
                {
                    elem!(created, len.postfix_inc()).write(('\0' as i32) as i8);
                }
            }
            i.prefix_inc();
        }
    }
    if len == 0_usize {
        libcc2rs::c_free((created).to_any());
        created = Ptr::<i8>::null();
    }
    argz.write((created).clone());
    argz_len.write(len);
    return 0;
}
pub fn argz_next_5(mut argz: Ptr<i8>, mut argz_len: usize, mut entry: Ptr<i8>) -> Ptr<i8> {
    if !(!(entry).is_null()) {
        return if argz_len > 0_usize {
            argz.reinterpret_cast::<i8>()
        } else {
            Ptr::<i8>::null()
        };
    }
    if { (entry).clone() } < { argz.offset((argz_len) as isize) } {
        entry += ((entry).to_c_string_iterator().count()).wrapping_add(1_usize);
    }
    return if { (entry).clone() } >= { argz.offset((argz_len) as isize) } {
        Ptr::<i8>::null()
    } else {
        entry.reinterpret_cast::<i8>()
    };
}
pub fn argz_count_6(mut argz: Ptr<i8>, mut argz_len: usize) -> usize {
    let mut count: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while i < argz_len {
            'for_body: {
                count.prefix_inc();
            }
            i = {
                ((i as u64).wrapping_add(
                    ((argz.offset((i) as isize)).to_c_string_iterator().count())
                        .wrapping_add(1_usize) as u64,
                )) as usize
            };
        }
    }
    return count;
}
pub fn argz_extract_7(mut argz: Ptr<i8>, mut argz_len: usize, mut argv: Ptr<Ptr<i8>>) {
    {
        let mut i: usize = 0_usize;
        'loop_: while i < argz_len {
            'for_body: {
                argv.postfix_inc()
                    .write(argz.reinterpret_cast::<i8>().offset((i) as isize));
            }
            i = {
                ((i as u64).wrapping_add(
                    ((argz.offset((i) as isize)).to_c_string_iterator().count())
                        .wrapping_add(1_usize) as u64,
                )) as usize
            };
        }
    }
    argv.write(Ptr::<i8>::null());
}
pub fn argz_stringify_8(mut argz: Ptr<i8>, mut argz_len: usize, mut sep: i32) {
    {
        let mut i: usize = 0_usize;
        'loop_: while (i).wrapping_add(1_usize) < argz_len {
            'for_body: {
                if ((elem!(argz, i).read()) as i32) == ('\0' as i32) {
                    elem!(argz, i).write(sep as i8);
                }
            }
            i.prefix_inc();
        }
    }
}
pub fn argz_delete_9(mut argz: Ptr<Ptr<i8>>, mut argz_len: Ptr<usize>, mut entry: Ptr<i8>) {
    if !(!(entry).is_null()) {
        return;
    }
    let mut size: usize = ((entry).to_c_string_iterator().count()).wrapping_add(1_usize);
    let mut start: usize = (((entry).clone() - (argz.read())) as i64) as usize;
    argz_len.write({ (argz_len.read()).wrapping_sub(size) });
    {
        let mut __tmp_1 = { (entry).to_any() };
        (__tmp_1).memcpy(
            &((entry.offset((size) as isize)).to_any()),
            (argz_len.read()).wrapping_sub(start),
        );
        (__tmp_1).clone()
    };
    if (argz_len.read()) == 0_usize {
        libcc2rs::c_free((argz.read()).to_any());
        argz.write(Ptr::<i8>::null());
    }
}
pub fn argz_insert_10(
    mut argz: Ptr<Ptr<i8>>,
    mut argz_len: Ptr<usize>,
    mut before: Ptr<i8>,
    mut entry: Ptr<i8>,
) -> i32 {
    if !(!(before).is_null()) {
        return { argz_add_1(argz, argz_len, entry) };
    }
    if ({ (before).clone() } < { argz.read() })
        || ({ (before).clone() } >= { (argz.read()).offset((argz_len.read()) as isize) })
    {
        return libc::EINVAL;
    }
    let mut start: usize = (((before).clone() - (argz.read())) as i64) as usize;
    'loop_: while (start > 0_usize)
        && (((elem!(argz.read(), (start).wrapping_sub(1_usize)).read()) as i32) != 0)
    {
        start.prefix_dec();
    }
    let mut size: usize = ((entry).to_c_string_iterator().count()).wrapping_add(1_usize);
    let mut grown: Ptr<i8> =
        libcc2rs::c_realloc((argz.read()).to_any(), (argz_len.read()).wrapping_add(size))
            .reinterpret_cast::<i8>();
    if !(!(grown).is_null()) {
        return libc::ENOMEM;
    }
    {
        let mut __tmp_2 = { (grown.offset((start) as isize).offset((size) as isize)).to_any() };
        (__tmp_2).memcpy(
            &((grown.offset((start) as isize)).to_any()),
            (argz_len.read()).wrapping_sub(start),
        );
        (__tmp_2).clone()
    };
    {
        let mut __tmp_3 = { (grown.offset((start) as isize)).to_any() };
        (__tmp_3).memcpy(&((entry).to_any()), size);
        (__tmp_3).clone()
    };
    argz.write((grown).clone());
    argz_len.write({ (argz_len.read()).wrapping_add(size) });
    return 0;
}
pub fn argz_replace_11(
    mut argz: Ptr<Ptr<i8>>,
    mut argz_len: Ptr<usize>,
    mut str: Ptr<i8>,
    mut with: Ptr<i8>,
    mut replace_count: Ptr<u32>,
) -> i32 {
    let mut str_len: usize = (str).to_c_string_iterator().count();
    if str_len == 0_usize {
        return 0;
    }
    let mut with_len: usize = (with).to_c_string_iterator().count();
    let replaced: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let replaced_len: Value<usize> = Rc::new(RefCell::new(0_usize));
    let mut count: u32 = 0_u32;
    {
        let mut entry: Ptr<i8> = Ptr::<i8>::null();
        'loop_: while !({
            entry = { argz_next_5(argz.read(), argz_len.read(), (entry).clone()) };
            (entry).clone()
        })
        .is_null()
        {
            let mut from: Ptr<i8> = (entry).clone();
            {
                let mut match_: Ptr<i8> = Ptr::<i8>::null();
                'loop_: while !({
                    match_ = {
                        let mut __p = (from).clone();
                        loop {
                            let mut __h = __p.to_c_string_iterator();
                            if (str)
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
                    (match_).clone()
                })
                .is_null()
                {
                    if (({
                        argz_append_0(
                            replaced.as_pointer(),
                            replaced_len.as_pointer(),
                            (from).clone(),
                            (((match_).clone() - (from).clone()) as i64) as usize,
                        )
                    }) != 0)
                        || (({
                            argz_append_0(
                                replaced.as_pointer(),
                                replaced_len.as_pointer(),
                                (with).clone(),
                                with_len,
                            )
                        }) != 0)
                    {
                        libcc2rs::c_free({ (*replaced.borrow()).to_any() });
                        return libc::ENOMEM;
                    }
                    from = match_.offset((str_len) as isize);
                    count.prefix_inc();
                }
            }
            if ({
                argz_add_1(
                    replaced.as_pointer(),
                    replaced_len.as_pointer(),
                    (from).clone(),
                )
            }) != 0
            {
                libcc2rs::c_free({ (*replaced.borrow()).to_any() });
                return libc::ENOMEM;
            };
        }
    }
    if count == 0_u32 {
        libcc2rs::c_free({ (*replaced.borrow()).to_any() });
        return 0;
    }
    libcc2rs::c_free((argz.read()).to_any());
    argz.write({ (*replaced.borrow()).clone() });
    argz_len.write({ *replaced_len.borrow() });
    if !(replace_count).is_null() {
        replace_count.write({ (replace_count.read()).wrapping_add(count) });
    }
    return 0;
}
pub fn envz_entry_12(mut envz: Ptr<i8>, mut envz_len: usize, mut name: Ptr<i8>) -> Ptr<i8> {
    let mut size: usize = (name)
        .to_c_string_iterator()
        .take_while(|__c| {
            !(Ptr::<i8>::from_string_literal(b"="))
                .to_c_string_iterator()
                .any(|__r| __r == *__c)
        })
        .count();
    {
        let mut entry: Ptr<i8> = Ptr::<i8>::null();
        'loop_: while !({
            entry = { argz_next_5((envz).clone(), envz_len, (entry).clone()) };
            (entry).clone()
        })
        .is_null()
        {
            if ({
                (entry)
                    .to_c_string_iterator()
                    .take_while(|__c| {
                        !(Ptr::<i8>::from_string_literal(b"="))
                            .to_c_string_iterator()
                            .any(|__r| __r == *__c)
                    })
                    .count()
            } == { size })
                && (((entry).to_any()).memcmp(&((name).to_any()), size) == 0)
            {
                return entry;
            };
        }
    }
    return Ptr::<i8>::null();
}
pub fn envz_get_13(mut envz: Ptr<i8>, mut envz_len: usize, mut name: Ptr<i8>) -> Ptr<i8> {
    let mut entry: Ptr<i8> = { envz_entry_12((envz).clone(), envz_len, (name).clone()) };
    let mut value: Ptr<i8> = if !(entry).is_null() {
        {
            let mut __tmp_4 = { (entry).clone() };
            let __t = ('=' as i32) as i8;
            match (__tmp_4).to_c_string_iterator().position(|__c| __c == __t) {
                Some(__i) => (__tmp_4).offset(__i),
                None => {
                    if __t == 0 {
                        (__tmp_4).offset((__tmp_4).to_c_string_iterator().count())
                    } else {
                        Ptr::null()
                    }
                }
            }
        }
    } else {
        Ptr::<i8>::null()
    };
    return if !(value).is_null() {
        value.offset((1) as isize)
    } else {
        Ptr::<i8>::null()
    };
}
pub fn envz_remove_14(mut envz: Ptr<Ptr<i8>>, mut envz_len: Ptr<usize>, mut name: Ptr<i8>) {
    {
        argz_delete_9((envz).clone(), (envz_len).clone(), {
            envz_entry_12(envz.read(), envz_len.read(), (name).clone())
        })
    };
}
pub fn envz_add_15(
    mut envz: Ptr<Ptr<i8>>,
    mut envz_len: Ptr<usize>,
    mut name: Ptr<i8>,
    mut value: Ptr<i8>,
) -> i32 {
    {
        envz_remove_14((envz).clone(), (envz_len).clone(), (name).clone())
    };
    if !(!(value).is_null()) {
        return { argz_add_1(envz, envz_len, name) };
    }
    let mut start: usize = envz_len.read();
    let mut error: i32 = {
        argz_append_0(
            (envz).clone(),
            (envz_len).clone(),
            (name).clone(),
            (name).to_c_string_iterator().count(),
        )
    };
    if !(error != 0) {
        error = {
            argz_append_0(
                (envz).clone(),
                (envz_len).clone(),
                Ptr::<i8>::from_string_literal(b"="),
                1_usize,
            )
        };
    }
    if !(error != 0) {
        error = { argz_add_1((envz).clone(), (envz_len).clone(), (value).clone()) };
    }
    if error != 0 {
        envz_len.write(start);
    }
    return error;
}
pub fn envz_merge_16(
    mut envz: Ptr<Ptr<i8>>,
    mut envz_len: Ptr<usize>,
    mut envz2: Ptr<i8>,
    mut envz2_len: usize,
    mut override_: i32,
) -> i32 {
    {
        let mut entry: Ptr<i8> = Ptr::<i8>::null();
        'loop_: while !({
            entry = { argz_next_5((envz2).clone(), envz2_len, (entry).clone()) };
            (entry).clone()
        })
        .is_null()
        {
            let mut old: Ptr<i8> = { envz_entry_12(envz.read(), envz_len.read(), (entry).clone()) };
            if (!(old).is_null()) && (!(override_ != 0)) {
                continue 'loop_;
            }
            ({ argz_delete_9((envz).clone(), (envz_len).clone(), (old).clone()) });
            let mut error: i32 =
                { argz_add_1((envz).clone(), (envz_len).clone(), (entry).clone()) };
            if error != 0 {
                return error;
            };
        }
    }
    return 0;
}
pub fn envz_strip_17(mut envz: Ptr<Ptr<i8>>, mut envz_len: Ptr<usize>) {
    let mut entry: Ptr<i8> = Ptr::<i8>::null();
    let mut i: usize = 0_usize;
    'loop_: while { i } < { envz_len.read() } {
        entry = (envz.read()).offset((i) as isize);
        if !({
            let mut __tmp_5 = { (entry).clone() };
            let __t = ('=' as i32) as i8;
            match (__tmp_5).to_c_string_iterator().position(|__c| __c == __t) {
                Some(__i) => (__tmp_5).offset(__i),
                None => {
                    if __t == 0 {
                        (__tmp_5).offset((__tmp_5).to_c_string_iterator().count())
                    } else {
                        Ptr::null()
                    }
                }
            }
        })
        .is_null()
        {
            i = {
                ((i as u64).wrapping_add(
                    ((entry).to_c_string_iterator().count()).wrapping_add(1_usize) as u64,
                )) as usize
            };
        } else {
            {
                argz_delete_9((envz).clone(), (envz_len).clone(), (entry).clone())
            };
        }
    }
}
pub fn show_18(mut z: Ptr<i8>, mut n: usize) {
    printf!(b"%zu %zu:", n, { argz_count_6((z).clone(), n,) });
    {
        let mut e: Ptr<i8> = Ptr::<i8>::null();
        'loop_: while !({
            e = { argz_next_5((z).clone(), n, (e).clone()) };
            (e).clone()
        })
        .is_null()
        {
            printf!(b" [%s]", (e).clone());
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let args: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"one"),
        Ptr::<i8>::from_string_literal(b""),
        Ptr::<i8>::from_string_literal(b"three"),
        Ptr::<i8>::null(),
    ])));
    let z: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let n: Value<usize> = Rc::new(RefCell::new(0_usize));
    printf!(b"%d\n", {
        argz_create_2(args.decay(), z.as_pointer(), n.as_pointer())
    });
    {
        show_18({ (*z.borrow()).clone() }, { *n.borrow() })
    };
    {
        argz_add_1(
            z.as_pointer(),
            n.as_pointer(),
            Ptr::<i8>::from_string_literal(b"four"),
        )
    };
    {
        show_18({ (*z.borrow()).clone() }, { *n.borrow() })
    };
    {
        argz_add_sep_3(
            z.as_pointer(),
            n.as_pointer(),
            Ptr::<i8>::from_string_literal(b":a::b:"),
            ':' as i32,
        )
    };
    {
        show_18({ (*z.borrow()).clone() }, { *n.borrow() })
    };
    {
        argz_append_0(
            z.as_pointer(),
            n.as_pointer(),
            Ptr::<i8>::from_string_literal(b"x\0y"),
            4_usize,
        )
    };
    {
        show_18({ (*z.borrow()).clone() }, { *n.borrow() })
    };
    {
        argz_insert_10(
            z.as_pointer(),
            n.as_pointer(),
            { (*z.borrow()).clone() },
            Ptr::<i8>::from_string_literal(b"zero"),
        )
    };
    {
        show_18({ (*z.borrow()).clone() }, { *n.borrow() })
    };
    {
        argz_insert_10(
            z.as_pointer(),
            n.as_pointer(),
            { (*z.borrow()).offset((7) as isize) },
            Ptr::<i8>::from_string_literal(b"mid"),
        )
    };
    {
        show_18({ (*z.borrow()).clone() }, { *n.borrow() })
    };
    {
        argz_insert_10(
            z.as_pointer(),
            n.as_pointer(),
            Ptr::<i8>::null(),
            Ptr::<i8>::from_string_literal(b"end"),
        )
    };
    {
        show_18({ (*z.borrow()).clone() }, { *n.borrow() })
    };
    printf!(b"%d\n", {
        argz_insert_10(
            z.as_pointer(),
            n.as_pointer(),
            { (*z.borrow()).offset((*n.borrow()) as isize) },
            Ptr::<i8>::from_string_literal(b"no"),
        )
    });
    {
        argz_delete_9(z.as_pointer(), n.as_pointer(), {
            argz_next_5({ (*z.borrow()).clone() }, { *n.borrow() }, {
                (*z.borrow()).clone()
            })
        })
    };
    {
        show_18({ (*z.borrow()).clone() }, { *n.borrow() })
    };
    let count: Value<u32> = Rc::new(RefCell::new(1_u32));
    {
        argz_replace_11(
            z.as_pointer(),
            n.as_pointer(),
            Ptr::<i8>::from_string_literal(b"r"),
            Ptr::<i8>::from_string_literal(b"RR"),
            count.as_pointer(),
        )
    };
    {
        show_18({ (*z.borrow()).clone() }, { *n.borrow() })
    };
    printf!(b"%u\n", *count.borrow());
    let mut v: Ptr<Ptr<i8>> = libcc2rs::c_malloc(
        ((({ argz_count_6({ (*z.borrow()).clone() }, { *n.borrow() }) }).wrapping_add(1_usize))
            as u64)
            .wrapping_mul(8usize as u64) as usize,
    )
    .reinterpret_cast::<Ptr<i8>>();
    {
        argz_extract_7({ (*z.borrow()).clone() }, { *n.borrow() }, (v).clone())
    };
    {
        let mut i: i32 = 0;
        'loop_: while !(elem!(v, i).read()).is_null() {
            'for_body: {
                printf!(b"%s,", elem!(v, i).read());
            }
            i.prefix_inc();
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    {
        argz_stringify_8({ (*z.borrow()).clone() }, { *n.borrow() }, '|' as i32)
    };
    {
        let mut __bytes = (*z.borrow()).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    libcc2rs::c_free((v).to_any());
    libcc2rs::c_free({ (*z.borrow()).to_any() });
    {
        argz_create_sep_4(
            Ptr::<i8>::from_string_literal(b"::a:b::c"),
            ':' as i32,
            z.as_pointer(),
            n.as_pointer(),
        )
    };
    {
        show_18({ (*z.borrow()).clone() }, { *n.borrow() })
    };
    libcc2rs::c_free({ (*z.borrow()).to_any() });
    {
        argz_create_sep_4(
            Ptr::<i8>::from_string_literal(b""),
            ':' as i32,
            z.as_pointer(),
            n.as_pointer(),
        )
    };
    {
        show_18({ (*z.borrow()).clone() }, { *n.borrow() })
    };
    {
        argz_create_sep_4(
            Ptr::<i8>::from_string_literal(b"::"),
            ':' as i32,
            z.as_pointer(),
            n.as_pointer(),
        )
    };
    {
        show_18({ (*z.borrow()).clone() }, { *n.borrow() })
    };
    libcc2rs::c_free({ (*z.borrow()).to_any() });
    (*z.borrow_mut()) = Ptr::<i8>::null();
    (*n.borrow_mut()) = 0_usize;
    {
        envz_add_15(
            z.as_pointer(),
            n.as_pointer(),
            Ptr::<i8>::from_string_literal(b"A"),
            Ptr::<i8>::from_string_literal(b"1"),
        )
    };
    {
        envz_add_15(
            z.as_pointer(),
            n.as_pointer(),
            Ptr::<i8>::from_string_literal(b"B"),
            Ptr::<i8>::null(),
        )
    };
    {
        envz_add_15(
            z.as_pointer(),
            n.as_pointer(),
            Ptr::<i8>::from_string_literal(b"C"),
            Ptr::<i8>::from_string_literal(b"3=4"),
        )
    };
    {
        show_18({ (*z.borrow()).clone() }, { *n.borrow() })
    };
    printf!(
        b"%s %d %s %d\n",
        {
            envz_get_13(
                { (*z.borrow()).clone() },
                { *n.borrow() },
                Ptr::<i8>::from_string_literal(b"A"),
            )
        },
        (({
            envz_get_13(
                { (*z.borrow()).clone() },
                { *n.borrow() },
                Ptr::<i8>::from_string_literal(b"B"),
            )
        })
        .is_null()) as i32,
        {
            envz_get_13(
                { (*z.borrow()).clone() },
                { *n.borrow() },
                Ptr::<i8>::from_string_literal(b"C"),
            )
        },
        (({
            envz_entry_12(
                { (*z.borrow()).clone() },
                { *n.borrow() },
                Ptr::<i8>::from_string_literal(b"D"),
            )
        })
        .is_null()) as i32
    );
    {
        envz_add_15(
            z.as_pointer(),
            n.as_pointer(),
            Ptr::<i8>::from_string_literal(b"A"),
            Ptr::<i8>::from_string_literal(b"new"),
        )
    };
    {
        show_18({ (*z.borrow()).clone() }, { *n.borrow() })
    };
    let y: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let m: Value<usize> = Rc::new(RefCell::new(0_usize));
    {
        envz_add_15(
            y.as_pointer(),
            m.as_pointer(),
            Ptr::<i8>::from_string_literal(b"A"),
            Ptr::<i8>::from_string_literal(b"other"),
        )
    };
    {
        envz_add_15(
            y.as_pointer(),
            m.as_pointer(),
            Ptr::<i8>::from_string_literal(b"E"),
            Ptr::<i8>::from_string_literal(b"5"),
        )
    };
    {
        envz_merge_16(
            z.as_pointer(),
            n.as_pointer(),
            { (*y.borrow()).clone() },
            { *m.borrow() },
            0,
        )
    };
    {
        show_18({ (*z.borrow()).clone() }, { *n.borrow() })
    };
    {
        envz_merge_16(
            z.as_pointer(),
            n.as_pointer(),
            { (*y.borrow()).clone() },
            { *m.borrow() },
            1,
        )
    };
    {
        show_18({ (*z.borrow()).clone() }, { *n.borrow() })
    };
    {
        envz_strip_17(z.as_pointer(), n.as_pointer())
    };
    {
        show_18({ (*z.borrow()).clone() }, { *n.borrow() })
    };
    {
        envz_remove_14(
            z.as_pointer(),
            n.as_pointer(),
            Ptr::<i8>::from_string_literal(b"C"),
        )
    };
    {
        show_18({ (*z.borrow()).clone() }, { *n.borrow() })
    };
    libcc2rs::c_free({ (*z.borrow()).to_any() });
    libcc2rs::c_free({ (*y.borrow()).to_any() });
    0
}
pub fn __cpp2rust_init_globals() {}
