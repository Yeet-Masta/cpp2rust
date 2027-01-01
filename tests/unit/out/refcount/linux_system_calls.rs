extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(80)]
pub struct mallinfo2 {
    #[offset(0)]
    pub arena: usize,
    #[offset(8)]
    pub ordblks: usize,
    #[offset(16)]
    pub smblks: usize,
    #[offset(24)]
    pub hblks: usize,
    #[offset(32)]
    pub hblkhd: usize,
    #[offset(40)]
    pub usmblks: usize,
    #[offset(48)]
    pub fsmblks: usize,
    #[offset(56)]
    pub uordblks: usize,
    #[offset(64)]
    pub fordblks: usize,
    #[offset(72)]
    pub keepcost: usize,
}
pub fn mallinfo2_0() -> mallinfo2 {
    let fields: Value<Box<[u64]>> =
        Rc::new(RefCell::new((0..10).map(|_| 0_u64).collect::<Box<[u64]>>()));
    {
        let mut __tmp_0 = { fields.decay() };
        for (__i, __field) in libcc2rs::allocation_statistics().into_iter().enumerate() {
            (__tmp_0).offset(__i).write(__field);
        }
    };
    let mut info: mallinfo2 = <mallinfo2>::default();
    info.arena = (*fields.borrow())[(0) as usize] as usize;
    info.ordblks = (*fields.borrow())[(1) as usize] as usize;
    info.smblks = (*fields.borrow())[(2) as usize] as usize;
    info.hblks = (*fields.borrow())[(3) as usize] as usize;
    info.hblkhd = (*fields.borrow())[(4) as usize] as usize;
    info.usmblks = (*fields.borrow())[(5) as usize] as usize;
    info.fsmblks = (*fields.borrow())[(6) as usize] as usize;
    info.uordblks = (*fields.borrow())[(7) as usize] as usize;
    info.fordblks = (*fields.borrow())[(8) as usize] as usize;
    info.keepcost = (*fields.borrow())[(9) as usize] as usize;
    return info;
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(72)]
pub struct spwd {
    #[offset(0)]
    #[byte_size(8)]
    pub sp_namp: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub sp_pwdp: Ptr<i8>,
    #[offset(16)]
    pub sp_lstchg: i64,
    #[offset(24)]
    pub sp_min: i64,
    #[offset(32)]
    pub sp_max: i64,
    #[offset(40)]
    pub sp_warn: i64,
    #[offset(48)]
    pub sp_inact: i64,
    #[offset(56)]
    pub sp_expire: i64,
    #[offset(64)]
    pub sp_flag: u64,
}
pub fn __cpp2rust_shadow_number_1(mut line: Ptr<Ptr<i8>>, mut number: Ptr<i64>) -> i32 {
    let end: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut value: i64 = libcc2rs::c_strtol(line.read(), end.as_pointer(), 10);
    number.write(if { (*end.borrow()).clone() } == { line.read() } {
        -1_i32 as i64
    } else {
        value
    });
    if (((*end.borrow()).read()) as i32) == (':' as i32) {
        line.write({ (*end.borrow()).offset((1) as isize) });
        return 1;
    }
    line.write({ (*end.borrow()).clone() });
    return ((((*end.borrow()).read()) as i32) == ('\0' as i32)) as i32;
}
pub fn __cpp2rust_parse_shadow_2(mut line: Ptr<i8>, mut entry: Ptr<spwd>) -> i32 {
    elem!(
        line,
        (line)
            .to_c_string_iterator()
            .take_while(|__c| !(Ptr::<i8>::from_string_literal(b"\n"))
                .to_c_string_iterator()
                .any(|__r| __r == *__c))
            .count()
    )
    .write(('\0' as i32) as i8);
    field!(entry, sp_namp).write((line).clone());
    let mut password: Ptr<i8> = {
        let mut __tmp_1 = { (line).clone() };
        let __t = (':' as i32) as i8;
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
    let __rhs = {
        let __rhs = {
            field!(entry, sp_max).write(-1_i32 as i64);
            field!(entry, sp_max).read()
        };
        field!(entry, sp_min).write(__rhs);
        field!(entry, sp_min).read()
    };
    field!(entry, sp_lstchg).write(__rhs);
    let __rhs = {
        let __rhs = {
            field!(entry, sp_expire).write(-1_i32 as i64);
            field!(entry, sp_expire).read()
        };
        field!(entry, sp_inact).write(__rhs);
        field!(entry, sp_inact).read()
    };
    field!(entry, sp_warn).write(__rhs);
    field!(entry, sp_flag).write(!0_u64);
    if (password).is_null() {
        field!(entry, sp_pwdp).write(Ptr::<i8>::null());
        return 0;
    }
    password.postfix_inc().write(('\0' as i32) as i8);
    field!(entry, sp_pwdp).write((password).clone());
    let rest: Value<Ptr<i8>> = Rc::new(RefCell::new({
        let mut __tmp_2 = { (password).clone() };
        let __t = (':' as i32) as i8;
        match (__tmp_2).to_c_string_iterator().position(|__c| __c == __t) {
            Some(__i) => (__tmp_2).offset(__i),
            None => {
                if __t == 0 {
                    (__tmp_2).offset((__tmp_2).to_c_string_iterator().count())
                } else {
                    Ptr::null()
                }
            }
        }
    }));
    if (*rest.borrow()).is_null() {
        return 0;
    }
    {
        let __place = (*rest.borrow_mut()).postfix_inc();
        __place.write(('\0' as i32) as i8)
    };
    let flag: Value<i64> = Rc::new(RefCell::new(0_i64));
    if (!(({ __cpp2rust_shadow_number_1(rest.as_pointer(), field_ptr!(entry, sp_lstchg)) }) != 0))
        || (!(({ __cpp2rust_shadow_number_1(rest.as_pointer(), field_ptr!(entry, sp_min)) }) != 0))
        || (!(({ __cpp2rust_shadow_number_1(rest.as_pointer(), field_ptr!(entry, sp_max)) }) != 0))
    {
        return 0;
    }
    if (((*rest.borrow()).read()) as i32) == ('\0' as i32) {
        return 1;
    }
    if (!(({ __cpp2rust_shadow_number_1(rest.as_pointer(), field_ptr!(entry, sp_warn)) }) != 0))
        || (!(({ __cpp2rust_shadow_number_1(rest.as_pointer(), field_ptr!(entry, sp_inact)) })
            != 0))
        || (!(({ __cpp2rust_shadow_number_1(rest.as_pointer(), field_ptr!(entry, sp_expire)) })
            != 0))
        || (!(({ __cpp2rust_shadow_number_1(rest.as_pointer(), flag.as_pointer()) }) != 0))
    {
        return 0;
    }
    field!(entry, sp_flag).write({
        if (*flag.borrow()) == (-1_i32 as i64) {
            !0_u64
        } else {
            (*flag.borrow()) as u64
        }
    });
    return ((((*rest.borrow()).read()) as i32) == ('\0' as i32)) as i32;
}
pub fn fgetspent_r_3(
    mut stream: Ptr<CFile>,
    mut entry: Ptr<spwd>,
    mut buffer: Ptr<i8>,
    mut size: usize,
    mut result: Ptr<Ptr<spwd>>,
) -> i32 {
    result.write(Ptr::<spwd>::null());
    if size < 3_usize {
        libcc2rs::cpp2rust_errno().write(libc::ERANGE);
        return libc::ERANGE;
    }
    'loop_: while true {
        let mut start: i64 = (stream).with(|__f| __f.tell());
        if ({
            let mut __tmp_3 = { size as i32 };
            if (__tmp_3) <= 0 {
                Ptr::null()
            } else {
                let __max = ((__tmp_3) - 1) as usize;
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
            }
        })
        .is_null()
        {
            libcc2rs::cpp2rust_errno().write(libc::ENOENT);
            return libc::ENOENT;
        }
        let mut length: usize = (buffer).to_c_string_iterator().count();
        if ((length).wrapping_add(1_usize) == size)
            && (((elem!(buffer, (length).wrapping_sub(1_usize)).read()) as i32) != ('\n' as i32))
        {
            match (stream).with_mut(|__f| __f.seek(start, ::libc::SEEK_SET)) {
                -1 => -1,
                _ => 0,
            };
            libcc2rs::cpp2rust_errno().write(libc::ERANGE);
            return libc::ERANGE;
        }
        let mut line: Ptr<i8> = buffer.offset(
            ((buffer)
                .to_c_string_iterator()
                .take_while(|__c| {
                    (Ptr::<i8>::from_string_literal(b" \t\n"))
                        .to_c_string_iterator()
                        .any(|__r| __r == *__c)
                })
                .count()) as isize,
        );
        if (((line.read()) as i32) != ('\0' as i32))
            && (((line.read()) as i32) != ('#' as i32))
            && (({ __cpp2rust_parse_shadow_2((line).clone(), (entry).clone()) }) != 0)
        {
            result.write((entry).clone());
            return 0;
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn sgetspent_4(mut string: Ptr<i8>) -> Ptr<spwd> {
    let mut size: usize = ((string).to_c_string_iterator().count()).wrapping_add(1_usize);
    if size > capacity_6.with(|rc| *rc.borrow()) {
        let mut larger: Ptr<i8> = libcc2rs::c_realloc(
            { (*buffer_5.with(Value::clone).borrow()).to_any() },
            if size < 1024_usize { 1024_usize } else { size },
        )
        .reinterpret_cast::<i8>();
        if (larger).is_null() {
            return Ptr::<spwd>::null();
        }
        buffer_5.with(|rc| *rc.borrow_mut() = (larger).clone());
        capacity_6.with(|rc| *rc.borrow_mut() = if size < 1024_usize { 1024_usize } else { size });
    }
    ({
        {
            let mut __s = (string).to_c_u8_bytes();
            __s.push(0);
            (*buffer_5.with(Value::clone).borrow()).write_c_bytes(&__s);
            { (*buffer_5.with(Value::clone).borrow()).clone() }
        }
    });
    return if ({
        __cpp2rust_parse_shadow_2(
            { (*buffer_5.with(Value::clone).borrow()).clone() },
            entry_7.with(|v| v.as_pointer()),
        )
    }) != 0
    {
        entry_7.with(|v| v.as_pointer())
    } else {
        Ptr::<spwd>::null()
    };
}
libcc2rs::shared_static!(
    static buffer_5: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
);
libcc2rs::shared_static!(
    static capacity_6: Value<usize> = Rc::new(RefCell::new(0_usize));
);
libcc2rs::shared_static!(
    static entry_7: Value<spwd> = <Value<spwd>>::default();
);
pub fn fgetspent_8(mut stream: Ptr<CFile>) -> Ptr<spwd> {
    let result: Value<Ptr<spwd>> = Rc::new(RefCell::new(Ptr::<spwd>::null()));
    {
        fgetspent_r_3(
            (stream).clone(),
            entry_10.with(|v| v.as_pointer()),
            buffer_9.with(|v| v.decay()),
            ::std::mem::size_of::<[i8; 1024]>(),
            result.as_pointer(),
        )
    };
    return (*result.borrow()).clone();
}
libcc2rs::shared_static!(
    static buffer_9: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..1024).map(|_| 0_i8).collect::<Box<[i8]>>()));
);
libcc2rs::shared_static!(
    static entry_10: Value<spwd> = <Value<spwd>>::default();
);
libcc2rs::shared_static!(
    pub static __cpp2rust_shadow_file_11: Value<Ptr<CFile>> = Rc::new(RefCell::new(Ptr::null()));
);
pub fn endspent_12() {
    if !(*__cpp2rust_shadow_file_11.with(Value::clone).borrow()).is_null() {
        libcc2rs::c_fclose({ (*__cpp2rust_shadow_file_11.with(Value::clone).borrow()).clone() });
        __cpp2rust_shadow_file_11.with(|rc| *rc.borrow_mut() = Ptr::null());
    }
}
pub fn setspent_13() {
    {
        endspent_12()
    };
    __cpp2rust_shadow_file_11.with(|rc| {
        *rc.borrow_mut() = match CFile::open(
            &(Ptr::<i8>::from_string_literal(b"/etc/shadow")).to_c_u8_bytes(),
            &(Ptr::<i8>::from_string_literal(b"re")).to_c_u8_bytes(),
        ) {
            Some(__f) => Ptr::alloc(__f),
            None => Ptr::null(),
        }
    });
}
pub fn getspent_r_14(
    mut entry: Ptr<spwd>,
    mut buffer: Ptr<i8>,
    mut size: usize,
    mut result: Ptr<Ptr<spwd>>,
) -> i32 {
    result.write(Ptr::<spwd>::null());
    if !(!(*__cpp2rust_shadow_file_11.with(Value::clone).borrow()).is_null()) {
        {
            setspent_13()
        };
        if !(!(*__cpp2rust_shadow_file_11.with(Value::clone).borrow()).is_null()) {
            return libcc2rs::cpp2rust_errno().read();
        }
    }
    return {
        fgetspent_r_3(
            { (*__cpp2rust_shadow_file_11.with(Value::clone).borrow()).clone() },
            entry,
            buffer,
            size,
            result,
        )
    };
}
pub fn getspent_15() -> Ptr<spwd> {
    let result: Value<Ptr<spwd>> = Rc::new(RefCell::new(Ptr::<spwd>::null()));
    {
        getspent_r_14(
            entry_17.with(|v| v.as_pointer()),
            buffer_16.with(|v| v.decay()),
            ::std::mem::size_of::<[i8; 1024]>(),
            result.as_pointer(),
        )
    };
    return (*result.borrow()).clone();
}
libcc2rs::shared_static!(
    static buffer_16: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..1024).map(|_| 0_i8).collect::<Box<[i8]>>()));
);
libcc2rs::shared_static!(
    static entry_17: Value<spwd> = <Value<spwd>>::default();
);
pub fn getspnam_r_18(
    mut name: Ptr<i8>,
    mut entry: Ptr<spwd>,
    mut buffer: Ptr<i8>,
    mut size: usize,
    mut result: Ptr<Ptr<spwd>>,
) -> i32 {
    result.write(Ptr::<spwd>::null());
    let mut stream: Ptr<CFile> = match CFile::open(
        &(Ptr::<i8>::from_string_literal(b"/etc/shadow")).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"re")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    if !(!(stream).is_null()) {
        return libcc2rs::cpp2rust_errno().read();
    }
    let mut old_errno: i32 = libcc2rs::cpp2rust_errno().read();
    let mut error: i32 = 0_i32;
    let mut __do_while = true;
    'loop_: while __do_while
        || ((error == 0)
            && ({
                let mut __it1 = (field!(entry, sp_namp).cloned()).to_c_string_iterator();
                let mut __it2 = (name).to_c_string_iterator();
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
        __do_while = false;
        error = {
            fgetspent_r_3(
                (stream).clone(),
                (entry).clone(),
                (buffer).clone(),
                size,
                (result).clone(),
            )
        };
    }
    libcc2rs::c_fclose((stream).clone());
    if error != 0 {
        result.write(Ptr::<spwd>::null());
    }
    if error == libc::ENOENT {
        libcc2rs::cpp2rust_errno().write(old_errno);
        return 0;
    }
    return error;
}
pub fn getspnam_19(mut name: Ptr<i8>) -> Ptr<spwd> {
    let result: Value<Ptr<spwd>> = Rc::new(RefCell::new(Ptr::<spwd>::null()));
    {
        getspnam_r_18(
            (name).clone(),
            entry_21.with(|v| v.as_pointer()),
            buffer_20.with(|v| v.decay()),
            ::std::mem::size_of::<[i8; 1024]>(),
            result.as_pointer(),
        )
    };
    return (*result.borrow()).clone();
}
libcc2rs::shared_static!(
    static buffer_20: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..1024).map(|_| 0_i8).collect::<Box<[i8]>>()));
);
libcc2rs::shared_static!(
    static entry_21: Value<spwd> = <Value<spwd>>::default();
);
pub fn putspent_22(mut entry: Ptr<spwd>, mut stream: Ptr<CFile>) -> i32 {
    let mut password: Ptr<i8> = if !(field!(entry, sp_pwdp).cloned()).is_null() {
        field!(entry, sp_pwdp).cloned()
    } else {
        Ptr::<i8>::from_string_literal(b"")
    };
    if (!(!(field!(entry, sp_namp).cloned()).is_null()))
        || (!({
            let mut __tmp_4 = { field!(entry, sp_namp).cloned() };
            match (__tmp_4).to_c_string_iterator().position(|__c| {
                (Ptr::<i8>::from_string_literal(b":\n"))
                    .to_c_string_iterator()
                    .any(|__r| __r == __c)
            }) {
                Some(__i) => (__tmp_4).offset(__i),
                None => Ptr::null(),
            }
        })
        .is_null())
        || (!(match (password).to_c_string_iterator().position(|__c| {
            (Ptr::<i8>::from_string_literal(b":\n"))
                .to_c_string_iterator()
                .any(|__r| __r == __c)
        }) {
            Some(__i) => (password).offset(__i),
            None => Ptr::null(),
        })
        .is_null())
    {
        libcc2rs::cpp2rust_errno().write(libc::EINVAL);
        return -1_i32;
    }
    fprintf!(
        (stream).clone(),
        b"%s:%s:",
        field!(entry, sp_namp).cloned(),
        (password).clone()
    );
    let mut numbers: [i64; 6] = [
        field!(entry, sp_lstchg).read(),
        field!(entry, sp_min).read(),
        field!(entry, sp_max).read(),
        field!(entry, sp_warn).read(),
        field!(entry, sp_inact).read(),
        field!(entry, sp_expire).read(),
    ];
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                if numbers[(i) as usize] != (-1_i32 as i64) {
                    fprintf!((stream).clone(), b"%ld", numbers[(i) as usize]);
                }
                {
                    let __c = (':' as i32) as u8;
                    match (stream).write_stream(&[__c]) {
                        1 => __c as i32,
                        _ => -1,
                    }
                };
            }
            i.prefix_inc();
        }
    }
    if field!(entry, sp_flag).read() != !0_u64 {
        fprintf!(
            (stream).clone(),
            b"%ld",
            field!(entry, sp_flag).read() as i64
        );
    }
    return if {
        let __c = ('\n' as i32) as u8;
        match (stream).write_stream(&[__c]) {
            1 => __c as i32,
            _ => -1,
        }
    } < 0
    {
        -1_i32
    } else {
        0
    };
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(48)]
pub struct ipc_perm {
    #[offset(0)]
    pub __key: i32,
    #[offset(4)]
    pub uid: ::libc::uid_t,
    #[offset(8)]
    pub gid: u32,
    #[offset(12)]
    pub cuid: ::libc::uid_t,
    #[offset(16)]
    pub cgid: u32,
    #[offset(20)]
    pub mode: u32,
    #[offset(24)]
    pub __seq: u16,
    #[offset(26)]
    pub __pad2: u16,
    #[offset(32)]
    pub __glibc_reserved1: u64,
    #[offset(40)]
    pub __glibc_reserved2: u64,
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(104)]
pub struct semid_ds {
    #[offset(0)]
    #[byte_size(48)]
    pub sem_perm: ipc_perm,
    #[offset(48)]
    pub sem_otime: ::libc::time_t,
    #[offset(56)]
    pub __sem_otime_high: u64,
    #[offset(64)]
    pub sem_ctime: ::libc::time_t,
    #[offset(72)]
    pub __sem_ctime_high: u64,
    #[offset(80)]
    pub sem_nsems: u64,
    #[offset(88)]
    pub __glibc_reserved3: u64,
    #[offset(96)]
    pub __glibc_reserved4: u64,
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct exit_status {
    #[offset(0)]
    pub e_termination: i16,
    #[offset(2)]
    pub e_exit: i16,
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct anon_23 {
    #[offset(0)]
    pub tv_sec: i32,
    #[offset(4)]
    pub tv_usec: i32,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(384)]
pub struct utmp {
    #[offset(0)]
    pub ut_type: i16,
    #[offset(4)]
    pub ut_pid: i32,
    #[offset(8)]
    #[byte_size(32)]
    #[array_len(32)]
    pub ut_line: Box<[i8]>,
    #[offset(40)]
    #[byte_size(4)]
    #[array_len(4)]
    pub ut_id: Box<[i8]>,
    #[offset(44)]
    #[byte_size(32)]
    #[array_len(32)]
    pub ut_user: Box<[i8]>,
    #[offset(76)]
    #[byte_size(256)]
    #[array_len(256)]
    pub ut_host: Box<[i8]>,
    #[offset(332)]
    #[byte_size(4)]
    pub ut_exit: exit_status,
    #[offset(336)]
    pub ut_session: i32,
    #[offset(340)]
    #[byte_size(8)]
    pub ut_tv: anon_23,
    #[offset(348)]
    #[byte_size(16)]
    #[array_len(4)]
    pub ut_addr_v6: Box<[i32]>,
    #[offset(364)]
    #[byte_size(20)]
    #[array_len(20)]
    pub __glibc_reserved: Box<[i8]>,
}
pub fn getutid_24(mut key: Ptr<utmp>) -> Ptr<utmp> {
    return if libcc2rs::c_utmp(
        1,
        (key).to_any(),
        (entry_25.with(|v| v.as_pointer())).to_any(),
    ) != 0
    {
        entry_25.with(|v| v.as_pointer())
    } else {
        Ptr::<utmp>::null()
    };
}
libcc2rs::shared_static!(
    static entry_25: Value<utmp> = <Value<utmp>>::default();
);
pub fn getutline_26(mut key: Ptr<utmp>) -> Ptr<utmp> {
    return if libcc2rs::c_utmp(
        2,
        (key).to_any(),
        (entry_27.with(|v| v.as_pointer())).to_any(),
    ) != 0
    {
        entry_27.with(|v| v.as_pointer())
    } else {
        Ptr::<utmp>::null()
    };
}
libcc2rs::shared_static!(
    static entry_27: Value<utmp> = <Value<utmp>>::default();
);
pub fn pututline_28(mut entry: Ptr<utmp>) -> Ptr<utmp> {
    return if libcc2rs::c_utmp(
        3,
        (entry).to_any(),
        (result_29.with(|v| v.as_pointer())).to_any(),
    ) != 0
    {
        result_29.with(|v| v.as_pointer())
    } else {
        Ptr::<utmp>::null()
    };
}
libcc2rs::shared_static!(
    static result_29: Value<utmp> = <Value<utmp>>::default();
);
pub fn getutent_r_30(mut entry: Ptr<utmp>, mut result: Ptr<Ptr<utmp>>) -> i32 {
    let __rhs = if libcc2rs::c_utmp(0, AnyPtr::default(), (entry).to_any()) != 0 {
        (entry).clone()
    } else {
        Ptr::<utmp>::null()
    };
    result.write(__rhs);
    return if !(result.read()).is_null() {
        0
    } else {
        -1_i32
    };
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct __exit_status {
    #[offset(0)]
    pub e_termination: i16,
    #[offset(2)]
    pub e_exit: i16,
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct anon_31 {
    #[offset(0)]
    pub tv_sec: i32,
    #[offset(4)]
    pub tv_usec: i32,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(384)]
pub struct utmpx {
    #[offset(0)]
    pub ut_type: i16,
    #[offset(4)]
    pub ut_pid: i32,
    #[offset(8)]
    #[byte_size(32)]
    #[array_len(32)]
    pub ut_line: Box<[i8]>,
    #[offset(40)]
    #[byte_size(4)]
    #[array_len(4)]
    pub ut_id: Box<[i8]>,
    #[offset(44)]
    #[byte_size(32)]
    #[array_len(32)]
    pub ut_user: Box<[i8]>,
    #[offset(76)]
    #[byte_size(256)]
    #[array_len(256)]
    pub ut_host: Box<[i8]>,
    #[offset(332)]
    #[byte_size(4)]
    pub ut_exit: __exit_status,
    #[offset(336)]
    pub ut_session: i32,
    #[offset(340)]
    #[byte_size(8)]
    pub ut_tv: anon_31,
    #[offset(348)]
    #[byte_size(16)]
    #[array_len(4)]
    pub ut_addr_v6: Box<[i32]>,
    #[offset(364)]
    #[byte_size(20)]
    #[array_len(20)]
    pub __glibc_reserved: Box<[i8]>,
}
pub fn getutxent_32() -> Ptr<utmpx> {
    return if libcc2rs::c_utmp(
        0,
        AnyPtr::default(),
        (entry_33.with(|v| v.as_pointer())).to_any(),
    ) != 0
    {
        entry_33.with(|v| v.as_pointer())
    } else {
        Ptr::<utmpx>::null()
    };
}
libcc2rs::shared_static!(
    static entry_33: Value<utmpx> = <Value<utmpx>>::default();
);
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct semun {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl semun {
    pub fn val(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn buf(this: Ptr<Self>) -> Ptr<Ptr<semid_ds>> {
        this.reinterpret_cast()
    }
    pub fn array(this: Ptr<Self>) -> Ptr<Ptr<u16>> {
        this.reinterpret_cast()
    }
}
pub fn semaphores_34() {
    let mut id: i32 = { semget_foreign(0 as i32, 3, 384) };
    let u: Value<semun> = <Value<semun>>::default();
    semun::val(u.as_pointer()).write(5);
    printf!(
        b"%d",
        libcc2rs::c_semctl(
            id,
            1,
            16,
            &Box::<[VaArg]>::from([((*u.borrow()).clone()).into(),])
        )
    );
    printf!(
        b" %d %d",
        libcc2rs::c_semctl(id, 1, 12, &Box::<[VaArg]>::from([])),
        libcc2rs::c_semctl(id, 0, 16, &Box::<[VaArg]>::from([(2).into(),]))
    );
    let v: Value<Box<[u16]>> = Rc::new(RefCell::new((0..3).map(|_| 0_u16).collect::<Box<[u16]>>()));
    semun::array(u.as_pointer()).write(v.decay());
    libcc2rs::c_semctl(
        id,
        0,
        13,
        &Box::<[VaArg]>::from([((*u.borrow()).clone()).into()]),
    );
    printf!(
        b" %d %d %d",
        (*v.borrow())[(0) as usize] as i32,
        (*v.borrow())[(1) as usize] as i32,
        (*v.borrow())[(2) as usize] as i32
    );
    (*v.borrow_mut())[(2) as usize] = 9_u16;
    libcc2rs::c_semctl(id, 0, 17, &Box::<[VaArg]>::from([(v.decay()).into()]));
    let d: Value<semid_ds> = <Value<semid_ds>>::default();
    semun::buf(u.as_pointer()).write(d.as_pointer());
    printf!(
        b" %d %lu %o",
        libcc2rs::c_semctl(
            id,
            0,
            2,
            &Box::<[VaArg]>::from([((*u.borrow()).clone()).into(),])
        ),
        { (*d.borrow()).sem_nsems } as u64,
        { (*d.borrow()).sem_perm.mode } & 511_u32
    );
    (*d.borrow_mut()).sem_perm.mode = 416_u32;
    libcc2rs::c_semctl(id, 0, 1, &Box::<[VaArg]>::from([(d.as_pointer()).into()]));
    libcc2rs::c_semctl(id, 0, 2, &Box::<[VaArg]>::from([(d.as_pointer()).into()]));
    printf!(
        b" %o %d",
        { (*d.borrow()).sem_perm.mode } & 511_u32,
        libcc2rs::c_semctl(id, 2, 12, &Box::<[VaArg]>::from([]))
    );
    printf!(
        b" %d",
        libcc2rs::c_semctl(id, 0, 0, &Box::<[VaArg]>::from([]))
    );
    printf!(
        b" %d %d\n",
        libcc2rs::c_semctl(id, 0, 12, &Box::<[VaArg]>::from([])),
        (((libcc2rs::cpp2rust_errno().read()) == libc::EINVAL)
            || ((libcc2rs::cpp2rust_errno().read()) == libc::EIDRM)) as i32
    );
}
pub fn names_35() {
    let n: Value<Box<[i8]>> = Rc::new(RefCell::new((0..16).map(|_| 0_i8).collect::<Box<[i8]>>()));
    printf!(
        b"%d",
        libcc2rs::c_prctl(
            15,
            &Box::<[VaArg]>::from([
                (Ptr::<i8>::from_string_literal(b"my-long-thread-name")).into(),
            ])
        )
    );
    libcc2rs::c_prctl(16, &Box::<[VaArg]>::from([(n.decay()).into()]));
    printf!(b" %s", n.decay());
    let s: Value<i32> = Rc::new(RefCell::new(-1_i32));
    libcc2rs::c_prctl(1, &Box::<[VaArg]>::from([(15).into()]));
    libcc2rs::c_prctl(2, &Box::<[VaArg]>::from([(s.as_pointer()).into()]));
    printf!(b" %d", *s.borrow());
    libcc2rs::c_prctl(1, &Box::<[VaArg]>::from([(0).into()]));
    printf!(b" %d", libcc2rs::c_prctl(3, &Box::<[VaArg]>::from([])));
    libcc2rs::c_prctl(
        4,
        &Box::<[VaArg]>::from([(0).into(), (0).into(), (0).into(), (0).into()]),
    );
    printf!(
        b" %d",
        libcc2rs::c_prctl(
            3,
            &Box::<[VaArg]>::from([(0).into(), (0).into(), (0).into(), (0).into(),])
        )
    );
    libcc2rs::c_prctl(4, &Box::<[VaArg]>::from([(1).into()]));
    printf!(
        b" %d %d\n",
        libcc2rs::c_prctl(9999, &Box::<[VaArg]>::from([(0).into(),])),
        ((libcc2rs::cpp2rust_errno().read()) == libc::EINVAL) as i32
    );
}
pub fn shadows_36() {
    let mut f: Ptr<CFile> = libcc2rs::c_tmpfile();
    let s: Value<spwd> = Rc::new(RefCell::new(spwd {
        sp_namp: Ptr::<i8>::from_string_literal(b"joe"),
        sp_pwdp: Ptr::<i8>::from_string_literal(b"$6$x"),
        sp_lstchg: 19000_i64,
        sp_min: 0_i64,
        sp_max: 99999_i64,
        sp_warn: 7_i64,
        sp_inact: (-1_i32 as i64),
        sp_expire: (-1_i32 as i64),
        sp_flag: !0_u64,
    }));
    printf!(b"%d\n", { putspent_22(s.as_pointer(), (f).clone(),) });
    (*s.borrow_mut()).sp_namp = Ptr::<i8>::from_string_literal(b"ann");
    (*s.borrow_mut()).sp_pwdp = Ptr::<i8>::null();
    (*s.borrow_mut()).sp_expire = 20000_i64;
    (*s.borrow_mut()).sp_flag = 3_u64;
    {
        putspent_22(s.as_pointer(), (f).clone())
    };
    match (Ptr::<i8>::from_string_literal(b"# c\n\nbad\nold:y:1:2:3\n"))
        .with_c_bytes(|__bytes| (f).write_stream(__bytes) == __bytes.len())
    {
        true => 0,
        false => -1,
    };
    (f).with_mut(|__f| __f.rewind());
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new((0..200).map(|_| 0_i8).collect::<Box<[i8]>>()));
    'loop_: while !({
        let mut __tmp_5 = { b.decay() };
        if (200) <= 0 {
            Ptr::null()
        } else {
            let __max = ((200) - 1) as usize;
            let mut __dst = (__tmp_5).clone();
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
                (__tmp_5).clone()
            }
        }
    })
    .is_null()
    {
        match (b.decay())
            .with_c_bytes(|__bytes| (libcc2rs::c_stdout()).write_stream(__bytes) == __bytes.len())
        {
            true => 0,
            false => -1,
        };
    }
    (f).with_mut(|__f| __f.rewind());
    let mut e: Ptr<spwd> = Ptr::<spwd>::null();
    'loop_: while !({
        e = { fgetspent_8((f).clone()) };
        (e).clone()
    })
    .is_null()
    {
        printf!(
            b"%s|%s|%ld %ld %ld %ld %ld %ld %lx\n",
            field!(e, sp_namp).cloned(),
            field!(e, sp_pwdp).cloned(),
            field!(e, sp_lstchg).read(),
            field!(e, sp_min).read(),
            field!(e, sp_max).read(),
            field!(e, sp_warn).read(),
            field!(e, sp_inact).read(),
            field!(e, sp_expire).read(),
            field!(e, sp_flag).read()
        );
    }
    e = { sgetspent_4(Ptr::<i8>::from_string_literal(b"x:*:::::::")) };
    printf!(
        b"%s %s %ld",
        field!(e, sp_namp).cloned(),
        field!(e, sp_pwdp).cloned(),
        field!(e, sp_max).read()
    );
    printf!(
        b" %d\n",
        (({ sgetspent_4(Ptr::<i8>::from_string_literal(b"x"),) }).is_null()) as i32
    );
    libcc2rs::c_fclose((f).clone());
    e = { getspnam_19(Ptr::<i8>::from_string_literal(b"root")) };
    printf!(
        b"%s %d\n",
        if !(e).is_null() {
            field!(e, sp_namp).cloned()
        } else {
            Ptr::<i8>::from_string_literal(b"-")
        },
        (({ getspnam_19(Ptr::<i8>::from_string_literal(b"nobody-here"),) }).is_null()) as i32
    );
    let mut n: i32 = 0;
    {
        setspent_13()
    };
    'loop_: while !({
        e = { getspent_15() };
        (e).clone()
    })
    .is_null()
    {
        n += ((field!(e, sp_namp).cloned()).to_c_string_iterator().count()) as i32;
    }
    ({ endspent_12() });
    printf!(b"%d\n", n);
}
pub fn logins_37() {
    let name: Value<Box<[i8]>> =
        Rc::new(RefCell::new(i8::array_from_literal(b"/tmp/utmpXXXXXX\0")));
    FdRegistry::close(libcc2rs::c_mkstemp(name.decay()));
    {
        utmpname_foreign(name.decay())
    };
    let u: Value<utmp> = Rc::new(RefCell::new(utmp {
        ut_type: 0_i16,
        ut_pid: 0_i32,
        ut_line: Box::<[_]>::from([0; 32]),
        ut_id: Box::<[_]>::from([0; 4]),
        ut_user: Box::<[_]>::from([0; 32]),
        ut_host: Box::<[_]>::from([0; 256]),
        ut_exit: <exit_status>::default(),
        ut_session: 0_i32,
        ut_tv: <anon_23>::default(),
        ut_addr_v6: Box::<[_]>::from([0; 4]),
        __glibc_reserved: Box::<[_]>::from([0; 20]),
    }));
    (*u.borrow_mut()).ut_type = 7_i16;
    (*u.borrow_mut()).ut_pid = 77;
    {
        let mut __tmp_6 = { array_field_ptr!(u.as_pointer(), ut_line) };
        let mut __s = (Ptr::<i8>::from_string_literal(b"tty1")).to_c_u8_bytes();
        __s.push(0);
        (__tmp_6).write_c_bytes(&__s);
        (__tmp_6).clone()
    };
    {
        let mut __tmp_7 = { array_field_ptr!(u.as_pointer(), ut_id) };
        let mut __s = (Ptr::<i8>::from_string_literal(b"1")).to_c_u8_bytes();
        __s.push(0);
        (__tmp_7).write_c_bytes(&__s);
        (__tmp_7).clone()
    };
    {
        let mut __tmp_8 = { array_field_ptr!(u.as_pointer(), ut_user) };
        let mut __s = (Ptr::<i8>::from_string_literal(b"joe")).to_c_u8_bytes();
        __s.push(0);
        (__tmp_8).write_c_bytes(&__s);
        (__tmp_8).clone()
    };
    (*u.borrow_mut()).ut_tv.tv_sec = 1000;
    {
        setutent_foreign()
    };
    let mut p: Ptr<utmp> = { pututline_28(u.as_pointer()) };
    printf!(
        b"%d %s",
        (!((p).is_null())) as i32,
        if !(p).is_null() {
            array_field_ptr!(p, ut_user)
        } else {
            Ptr::<i8>::from_string_literal(b"")
        }
    );
    (*u.borrow_mut()).ut_pid = 78;
    {
        let mut __tmp_9 = { array_field_ptr!(u.as_pointer(), ut_line) };
        let mut __s = (Ptr::<i8>::from_string_literal(b"tty2")).to_c_u8_bytes();
        __s.push(0);
        (__tmp_9).write_c_bytes(&__s);
        (__tmp_9).clone()
    };
    {
        let mut __tmp_10 = { array_field_ptr!(u.as_pointer(), ut_id) };
        let mut __s = (Ptr::<i8>::from_string_literal(b"2")).to_c_u8_bytes();
        __s.push(0);
        (__tmp_10).write_c_bytes(&__s);
        (__tmp_10).clone()
    };
    {
        let mut __tmp_11 = { array_field_ptr!(u.as_pointer(), ut_user) };
        let mut __s = (Ptr::<i8>::from_string_literal(b"ann")).to_c_u8_bytes();
        __s.push(0);
        (__tmp_11).write_c_bytes(&__s);
        (__tmp_11).clone()
    };
    {
        pututline_28(u.as_pointer())
    };
    let mut x: Ptr<utmpx> = Ptr::<utmpx>::null();
    {
        setutxent_foreign()
    };
    'loop_: while !({
        x = { getutxent_32() };
        (x).clone()
    })
    .is_null()
    {
        printf!(
            b" %s %s %d",
            array_field_ptr!(x, ut_user),
            array_field_ptr!(x, ut_line),
            field!(x, ut_pid).read()
        );
    }
    ({ setutent_foreign() });
    let k: Value<utmp> = Rc::new(RefCell::new(utmp {
        ut_type: 0_i16,
        ut_pid: 0_i32,
        ut_line: Box::<[_]>::from([0; 32]),
        ut_id: Box::<[_]>::from([0; 4]),
        ut_user: Box::<[_]>::from([0; 32]),
        ut_host: Box::<[_]>::from([0; 256]),
        ut_exit: <exit_status>::default(),
        ut_session: 0_i32,
        ut_tv: <anon_23>::default(),
        ut_addr_v6: Box::<[_]>::from([0; 4]),
        __glibc_reserved: Box::<[_]>::from([0; 20]),
    }));
    {
        let mut __tmp_12 = { array_field_ptr!(k.as_pointer(), ut_line) };
        let mut __s = (Ptr::<i8>::from_string_literal(b"tty2")).to_c_u8_bytes();
        __s.push(0);
        (__tmp_12).write_c_bytes(&__s);
        (__tmp_12).clone()
    };
    p = { getutline_26(k.as_pointer()) };
    printf!(
        b" %s",
        if !(p).is_null() {
            array_field_ptr!(p, ut_user)
        } else {
            Ptr::<i8>::from_string_literal(b"-")
        }
    );
    {
        setutent_foreign()
    };
    (*k.borrow_mut()).ut_type = 7_i16;
    {
        let mut __tmp_13 = { array_field_ptr!(k.as_pointer(), ut_id) };
        let mut __s = (Ptr::<i8>::from_string_literal(b"1")).to_c_u8_bytes();
        __s.push(0);
        (__tmp_13).write_c_bytes(&__s);
        (__tmp_13).clone()
    };
    p = { getutid_24(k.as_pointer()) };
    printf!(
        b" %s",
        if !(p).is_null() {
            array_field_ptr!(p, ut_user)
        } else {
            Ptr::<i8>::from_string_literal(b"-")
        }
    );
    let r: Value<utmp> = <Value<utmp>>::default();
    let q: Value<Ptr<utmp>> = Rc::new(RefCell::new(Ptr::<utmp>::null()));
    {
        setutent_foreign()
    };
    printf!(
        b" %d %s",
        { getutent_r_30(r.as_pointer(), q.as_pointer(),) },
        array_field_ptr!(*q.borrow(), ut_user)
    );
    printf!(b" %d", { getutent_r_30(r.as_pointer(), q.as_pointer(),) });
    printf!(
        b" %d %d\n",
        { getutent_r_30(r.as_pointer(), q.as_pointer(),) },
        ((*q.borrow()).is_null()) as i32
    );
    {
        endutent_foreign()
    };
    match (name.decay()).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
}
pub fn thread_38(mut a: AnyPtr) -> AnyPtr {
    let t: Value<PthreadAttr> = Rc::new(RefCell::new(Default::default()));
    let n: Value<usize> = Rc::new(RefCell::new(0_usize));
    let d: Value<i32> = Rc::new(RefCell::new(0_i32));
    libcc2rs::c_pthread_getattr_np(libcc2rs::thread_id(), t.as_pointer());
    libcc2rs::c_pthread_attr_getstacksize(t.as_pointer(), n.as_pointer());
    libcc2rs::c_pthread_attr_getdetachstate(t.as_pointer(), d.as_pointer());
    printf!(
        b"%d %d\n",
        ((*n.borrow()) > 60000_usize) as i32,
        ((*d.borrow()) == (0_i32)) as i32
    );
    0;
    return a;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        semaphores_34()
    };
    {
        names_35()
    };
    {
        shadows_36()
    };
    {
        logins_37()
    };
    let t: Value<u64> = Rc::new(RefCell::new(0_u64));
    libcc2rs::c_pthread_create(
        t.as_pointer(),
        Ptr::<PthreadAttr>::null(),
        FnPtr::<fn(AnyPtr) -> AnyPtr>::new(thread_38),
        AnyPtr::default(),
    );
    libcc2rs::c_pthread_join({ *t.borrow() }, Ptr::<AnyPtr>::null());
    let p: Value<Box<[i32]>> = Rc::new(RefCell::new((0..2).map(|_| 0_i32).collect::<Box<[i32]>>()));
    {
        let mut __tmp_14 = { p.decay() };
        match nix::unistd::pipe() {
            Ok((__r, __w)) => {
                (__tmp_14).write(FdRegistry::register(__r));
                elem!(__tmp_14, 1).write(FdRegistry::register(__w));
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    };
    let v: Value<Box<[libcc2rs::Iovec]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        {
            let mut __record: libcc2rs::Iovec = Default::default();
            __record.iov_base = (Ptr::<i8>::from_string_literal(b"abc")).to_any();
            __record.iov_len = 3_usize;
            __record
        },
        {
            let mut __record: libcc2rs::Iovec = Default::default();
            __record.iov_base = (Ptr::<i8>::from_string_literal(b"defg")).to_any();
            __record.iov_len = 4_usize;
            __record
        },
    ])));
    printf!(
        b"%zd",
        libcc2rs::c_vmsplice({ (*p.borrow())[(1) as usize] }, v.decay(), 2_usize, 0_u32)
    );
    let a: Value<Box<[i8]>> = Rc::new(RefCell::new((0..3).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new(vec![0i8; 9].into_boxed_slice()));
    let w: Value<Box<[libcc2rs::Iovec]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        {
            let mut __record: libcc2rs::Iovec = Default::default();
            __record.iov_base = (a.decay()).to_any();
            __record.iov_len = 3_usize;
            __record
        },
        {
            let mut __record: libcc2rs::Iovec = Default::default();
            __record.iov_base = (b.decay()).to_any();
            __record.iov_len = 8_usize;
            __record
        },
    ])));
    printf!(
        b" %zd",
        libcc2rs::c_vmsplice({ (*p.borrow())[(0) as usize] }, w.decay(), 2_usize, 0_u32)
    );
    printf!(b" %.3s %s", a.decay(), b.decay());
    printf!(
        b" %zd %d\n",
        libcc2rs::c_vmsplice({ (*p.borrow())[(0) as usize] }, w.decay(), 2_usize, 2_u32),
        ((libcc2rs::cpp2rust_errno().read()) == libc::EAGAIN) as i32
    );
    printf!(
        b"%d %d\n",
        libcc2rs::c_mount(
            Ptr::<i8>::from_string_literal(b"none"),
            Ptr::<i8>::from_string_literal(b"/nowhere/x"),
            Ptr::<i8>::from_string_literal(b"tmpfs"),
            0_u64,
            AnyPtr::default()
        ),
        ((libcc2rs::cpp2rust_errno().read()) == libc::ENOENT) as i32
    );
    let mut m: mallinfo2 = { mallinfo2_0() };
    printf!(b"%d\n", (m.arena > 0_usize) as i32);
    libcc2rs::c_fflush(libcc2rs::c_stdout());
    if libcc2rs::c_fork() == 0 {
        let args: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
            Ptr::<i8>::from_string_literal(b"echo"),
            Ptr::<i8>::from_string_literal(b"from"),
            Ptr::<i8>::from_string_literal(b"execveat"),
            Ptr::<i8>::null(),
        ])));
        let env: Value<Box<[Ptr<i8>]>> =
            Rc::new(RefCell::new(Box::<[_]>::from([Ptr::<i8>::null()])));
        libcc2rs::c_execveat(
            -100_i32,
            Ptr::<i8>::from_string_literal(b"/bin/echo"),
            (args.decay(), env.decay()),
            0,
        );
        libcc2rs::cpp2rust_quick_exit(1);
    }
    let s: Value<i32> = Rc::new(RefCell::new(0_i32));
    libcc2rs::c_waitpid(-1, s.as_pointer(), 0);
    let mut fd: i32 = libcc2rs::c_open(
        Ptr::<i8>::from_string_literal(b"/bin/echo"),
        2097152,
        Box::<[VaArg]>::from([]),
    );
    if libcc2rs::c_fork() == 0 {
        let args: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
            Ptr::<i8>::from_string_literal(b"echo"),
            Ptr::<i8>::from_string_literal(b"by"),
            Ptr::<i8>::from_string_literal(b"fd"),
            Ptr::<i8>::null(),
        ])));
        let env: Value<Box<[Ptr<i8>]>> =
            Rc::new(RefCell::new(Box::<[_]>::from([Ptr::<i8>::null()])));
        libcc2rs::c_execveat(
            fd,
            Ptr::<i8>::from_string_literal(b""),
            (args.decay(), env.decay()),
            4096,
        );
        libcc2rs::cpp2rust_quick_exit(1);
    }
    libcc2rs::c_waitpid(-1, s.as_pointer(), 0);
    printf!(b"%d\n", *s.borrow());
    return 0;
}
libcc2rs::foreign_struct!(mallinfo2);
libcc2rs::foreign_struct!(utmp);
libcc2rs::foreign_struct!(exit_status);
libcc2rs::foreign_struct!(anon_23);
libcc2rs::foreign_struct!(utmpx);
libcc2rs::foreign_struct!(__exit_status);
libcc2rs::foreign_struct!(anon_31);
libcc2rs::foreign_struct!(semid_ds);
libcc2rs::foreign_struct!(ipc_perm);
::libcc2rs::foreign_function!(semget_foreign = semget(a0: i32 , a1: i32 , a2: i32 , ) -> i32 );
::libcc2rs::foreign_function!(utmpname_foreign = utmpname(a0: Ptr< i8 > [libcc2rs::ForeignExtent::String], ) -> i32 );
::libcc2rs::foreign_function!(setutent_foreign = setutent() -> ());
::libcc2rs::foreign_function!(setutxent_foreign = setutxent() -> ());
::libcc2rs::foreign_function!(endutent_foreign = endutent() -> ());
pub fn __cpp2rust_init_globals() {
    let _ = __cpp2rust_shadow_file_11.with(|_| ());
}
