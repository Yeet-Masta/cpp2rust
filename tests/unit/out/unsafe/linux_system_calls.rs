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
pub struct mallinfo2 {
    pub arena: usize,
    pub ordblks: usize,
    pub smblks: usize,
    pub hblks: usize,
    pub hblkhd: usize,
    pub usmblks: usize,
    pub fsmblks: usize,
    pub uordblks: usize,
    pub fordblks: usize,
    pub keepcost: usize,
}
pub unsafe fn mallinfo2_0() -> mallinfo2 {
    let mut fields: [u64; 10] = [0_u64; 10];
    (fields.as_mut_ptr())
        .cast::<[u64; 10]>()
        .write(libcc2rs::allocation_statistics());
    let mut info: mallinfo2 = <mallinfo2>::default();
    info.arena = fields[(0) as usize] as usize;
    info.ordblks = fields[(1) as usize] as usize;
    info.smblks = fields[(2) as usize] as usize;
    info.hblks = fields[(3) as usize] as usize;
    info.hblkhd = fields[(4) as usize] as usize;
    info.usmblks = fields[(5) as usize] as usize;
    info.fsmblks = fields[(6) as usize] as usize;
    info.uordblks = fields[(7) as usize] as usize;
    info.fordblks = fields[(8) as usize] as usize;
    info.keepcost = fields[(9) as usize] as usize;
    return info;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct spwd {
    pub sp_namp: *mut libc::c_char,
    pub sp_pwdp: *mut libc::c_char,
    pub sp_lstchg: i64,
    pub sp_min: i64,
    pub sp_max: i64,
    pub sp_warn: i64,
    pub sp_inact: i64,
    pub sp_expire: i64,
    pub sp_flag: u64,
}
pub unsafe fn __cpp2rust_shadow_number_1(
    mut line: *mut *mut libc::c_char,
    mut number: *mut i64,
) -> i32 {
    let mut end: *mut libc::c_char = std::ptr::null_mut();
    let mut value: i64 = libc::strtol((*line).cast_const(), &mut end as *mut *mut libc::c_char, 10);
    (*number) = if (end) == (*line) {
        -1_i32 as i64
    } else {
        value
    };
    if ((*end) as i32) == (':' as i32) {
        (*line) = end.offset((1) as isize);
        return 1;
    }
    (*line) = end;
    return (((*end) as i32) == ('\0' as i32)) as i32;
}
pub unsafe fn __cpp2rust_parse_shadow_2(mut line: *mut libc::c_char, mut entry: *mut spwd) -> i32 {
    (*line.offset(
        (libc::strcspn(
            (line).cast_const(),
            (c"\n".as_ptr().cast_mut()).cast_const(),
        )) as isize,
    )) = ('\0' as i32) as libc::c_char;
    (*entry).sp_namp = line;
    let mut password: *mut libc::c_char = libc::strchr((line).cast_const(), ':' as i32);
    (*entry).sp_lstchg = {
        (*entry).sp_min = {
            (*entry).sp_max = -1_i32 as i64;
            (*entry).sp_max
        };
        (*entry).sp_min
    };
    (*entry).sp_warn = {
        (*entry).sp_inact = {
            (*entry).sp_expire = -1_i32 as i64;
            (*entry).sp_expire
        };
        (*entry).sp_inact
    };
    (*entry).sp_flag = !0_u64;
    if (password).is_null() {
        (*entry).sp_pwdp = std::ptr::null_mut();
        return 0;
    }
    (*password.postfix_inc()) = ('\0' as i32) as libc::c_char;
    (*entry).sp_pwdp = password;
    let mut rest: *mut libc::c_char = libc::strchr((password).cast_const(), ':' as i32);
    if (rest).is_null() {
        return 0;
    }
    (*rest.postfix_inc()) = ('\0' as i32) as libc::c_char;
    let mut flag: i64 = 0_i64;
    if (!(__cpp2rust_shadow_number_1(
        &mut rest as *mut *mut libc::c_char,
        &mut (*entry).sp_lstchg as *mut i64,
    ) != 0))
        || (!(__cpp2rust_shadow_number_1(
            &mut rest as *mut *mut libc::c_char,
            &mut (*entry).sp_min as *mut i64,
        ) != 0))
        || (!(__cpp2rust_shadow_number_1(
            &mut rest as *mut *mut libc::c_char,
            &mut (*entry).sp_max as *mut i64,
        ) != 0))
    {
        return 0;
    }
    if ((*rest) as i32) == ('\0' as i32) {
        return 1;
    }
    if (!(__cpp2rust_shadow_number_1(
        &mut rest as *mut *mut libc::c_char,
        &mut (*entry).sp_warn as *mut i64,
    ) != 0))
        || (!(__cpp2rust_shadow_number_1(
            &mut rest as *mut *mut libc::c_char,
            &mut (*entry).sp_inact as *mut i64,
        ) != 0))
        || (!(__cpp2rust_shadow_number_1(
            &mut rest as *mut *mut libc::c_char,
            &mut (*entry).sp_expire as *mut i64,
        ) != 0))
        || (!(__cpp2rust_shadow_number_1(
            &mut rest as *mut *mut libc::c_char,
            &mut flag as *mut i64,
        ) != 0))
    {
        return 0;
    }
    (*entry).sp_flag = if (flag) == (-1_i32 as i64) {
        !0_u64
    } else {
        flag as u64
    };
    return (((*rest) as i32) == ('\0' as i32)) as i32;
}
pub unsafe fn fgetspent_r_3(
    mut stream: *mut ::libc::FILE,
    mut entry: *mut spwd,
    mut buffer: *mut libc::c_char,
    mut size: usize,
    mut result: *mut *mut spwd,
) -> i32 {
    (*result) = std::ptr::null_mut();
    if (size) < (3_usize) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::ERANGE;
        return libc::ERANGE;
    }
    'loop_: while true {
        let mut start: i64 = libc::ftell(stream) as i64;
        if (libc::fgets(buffer, size as i32, stream)).is_null() {
            (*libcc2rs::cpp2rust_errno_unsafe()) = libc::ENOENT;
            return libc::ENOENT;
        }
        let mut length: usize = libc::strlen((buffer).cast_const());
        if (((length).wrapping_add(1_usize)) == (size))
            && (((*buffer.offset(((length).wrapping_sub(1_usize)) as isize)) as i32)
                != ('\n' as i32))
        {
            libc::fseek(stream, (start) as ::libc::c_long, ::libc::SEEK_SET);
            (*libcc2rs::cpp2rust_errno_unsafe()) = libc::ERANGE;
            return libc::ERANGE;
        }
        let mut line: *mut libc::c_char = buffer.offset(
            (libc::strspn(
                (buffer).cast_const(),
                (c" \t\n".as_ptr().cast_mut()).cast_const(),
            )) as isize,
        );
        if (((*line) as i32) != ('\0' as i32))
            && (((*line) as i32) != ('#' as i32))
            && (__cpp2rust_parse_shadow_2(line, entry) != 0)
        {
            (*result) = entry;
            return 0;
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn sgetspent_4(mut string: *const libc::c_char) -> *mut spwd {
    let mut size: usize = (libc::strlen(string)).wrapping_add(1_usize);
    if (size) > (*libcc2rs::LazyStatic::get(&raw mut capacity_6)) {
        let mut larger: *mut libc::c_char = (c_realloc(
            (*libcc2rs::LazyStatic::get(&raw mut buffer_5)) as *mut ::libc::c_void,
            if (size) < (1024_usize) {
                1024_usize
            } else {
                size
            },
        )) as *mut libc::c_char;
        if (larger).is_null() {
            return std::ptr::null_mut();
        }
        (*libcc2rs::LazyStatic::get(&raw mut buffer_5)) = larger;
        (*libcc2rs::LazyStatic::get(&raw mut capacity_6)) = if (size) < (1024_usize) {
            1024_usize
        } else {
            size
        };
    }
    libc::strcpy(*libcc2rs::LazyStatic::get(&raw mut buffer_5), string);
    return if __cpp2rust_parse_shadow_2(
        *libcc2rs::LazyStatic::get(&raw mut buffer_5),
        &raw mut (*libcc2rs::LazyStatic::get(&raw mut entry_7)) as *mut spwd,
    ) != 0
    {
        &raw mut (*libcc2rs::LazyStatic::get(&raw mut entry_7)) as *mut spwd
    } else {
        std::ptr::null_mut()
    };
}
static mut buffer_5: libcc2rs::LazyStatic<*mut libc::c_char> =
    libcc2rs::LazyStatic::new(|| unsafe { std::ptr::null_mut() });
static mut capacity_6: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { 0_usize });
static mut entry_7: libcc2rs::LazyStatic<spwd> =
    libcc2rs::LazyStatic::new(|| unsafe { <spwd>::default() });
pub unsafe fn fgetspent_8(mut stream: *mut ::libc::FILE) -> *mut spwd {
    let mut result: *mut spwd = std::ptr::null_mut();
    {
        let _buffer: *mut libc::c_char =
            (*libcc2rs::LazyStatic::get(&raw mut buffer_9)).as_mut_ptr();
        let _size: usize = ::std::mem::size_of::<[libc::c_char; 1024]>();
        fgetspent_r_3(
            stream,
            &raw mut (*libcc2rs::LazyStatic::get(&raw mut entry_10)) as *mut spwd,
            _buffer,
            _size,
            &mut result as *mut *mut spwd,
        )
    };
    return result;
}
static mut buffer_9: libcc2rs::LazyStatic<[libc::c_char; 1024]> =
    libcc2rs::LazyStatic::new(|| unsafe { [0 as libc::c_char; 1024] });
static mut entry_10: libcc2rs::LazyStatic<spwd> =
    libcc2rs::LazyStatic::new(|| unsafe { <spwd>::default() });
pub static mut __cpp2rust_shadow_file_11: libcc2rs::LazyStatic<*mut ::libc::FILE> =
    libcc2rs::LazyStatic::new(|| unsafe { std::ptr::null_mut() });
pub unsafe fn endspent_12() {
    if !(*libcc2rs::LazyStatic::get(&raw mut __cpp2rust_shadow_file_11)).is_null() {
        libc::fclose(*libcc2rs::LazyStatic::get(
            &raw mut __cpp2rust_shadow_file_11,
        ));
        (*libcc2rs::LazyStatic::get(&raw mut __cpp2rust_shadow_file_11)) = std::ptr::null_mut();
    }
}
pub unsafe fn setspent_13() {
    endspent_12();
    (*libcc2rs::LazyStatic::get(&raw mut __cpp2rust_shadow_file_11)) = libc::fopen(
        (c"/etc/shadow".as_ptr().cast_mut()).cast_const(),
        (c"re".as_ptr().cast_mut()).cast_const(),
    );
}
pub unsafe fn getspent_r_14(
    mut entry: *mut spwd,
    mut buffer: *mut libc::c_char,
    mut size: usize,
    mut result: *mut *mut spwd,
) -> i32 {
    (*result) = std::ptr::null_mut();
    if !(!(*libcc2rs::LazyStatic::get(&raw mut __cpp2rust_shadow_file_11)).is_null()) {
        setspent_13();
        if !(!(*libcc2rs::LazyStatic::get(&raw mut __cpp2rust_shadow_file_11)).is_null()) {
            return *libcc2rs::cpp2rust_errno_unsafe();
        }
    }
    return fgetspent_r_3(
        *libcc2rs::LazyStatic::get(&raw mut __cpp2rust_shadow_file_11),
        entry,
        buffer,
        size,
        result,
    );
}
pub unsafe fn getspent_15() -> *mut spwd {
    let mut result: *mut spwd = std::ptr::null_mut();
    {
        let _buffer: *mut libc::c_char =
            (*libcc2rs::LazyStatic::get(&raw mut buffer_16)).as_mut_ptr();
        let _size: usize = ::std::mem::size_of::<[libc::c_char; 1024]>();
        getspent_r_14(
            &raw mut (*libcc2rs::LazyStatic::get(&raw mut entry_17)) as *mut spwd,
            _buffer,
            _size,
            &mut result as *mut *mut spwd,
        )
    };
    return result;
}
static mut buffer_16: libcc2rs::LazyStatic<[libc::c_char; 1024]> =
    libcc2rs::LazyStatic::new(|| unsafe { [0 as libc::c_char; 1024] });
static mut entry_17: libcc2rs::LazyStatic<spwd> =
    libcc2rs::LazyStatic::new(|| unsafe { <spwd>::default() });
pub unsafe fn getspnam_r_18(
    mut name: *const libc::c_char,
    mut entry: *mut spwd,
    mut buffer: *mut libc::c_char,
    mut size: usize,
    mut result: *mut *mut spwd,
) -> i32 {
    (*result) = std::ptr::null_mut();
    let mut stream: *mut ::libc::FILE = libc::fopen(
        (c"/etc/shadow".as_ptr().cast_mut()).cast_const(),
        (c"re".as_ptr().cast_mut()).cast_const(),
    );
    if !(!(stream).is_null()) {
        return *libcc2rs::cpp2rust_errno_unsafe();
    }
    let mut old_errno: i32 = *libcc2rs::cpp2rust_errno_unsafe();
    let mut error: i32 = 0_i32;
    let mut __do_while = true;
    'loop_: while __do_while
        || (((error) == (0)) && ((libc::strcmp(((*entry).sp_namp).cast_const(), name)) != (0)))
    {
        __do_while = false;
        error = fgetspent_r_3(stream, entry, buffer, size, result);
    }
    libc::fclose(stream);
    if error != 0 {
        (*result) = std::ptr::null_mut();
    }
    if (error) == (libc::ENOENT) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = old_errno;
        return 0;
    }
    return error;
}
pub unsafe fn getspnam_19(mut name: *const libc::c_char) -> *mut spwd {
    let mut result: *mut spwd = std::ptr::null_mut();
    {
        let _buffer: *mut libc::c_char =
            (*libcc2rs::LazyStatic::get(&raw mut buffer_20)).as_mut_ptr();
        let _size: usize = ::std::mem::size_of::<[libc::c_char; 1024]>();
        getspnam_r_18(
            name,
            &raw mut (*libcc2rs::LazyStatic::get(&raw mut entry_21)) as *mut spwd,
            _buffer,
            _size,
            &mut result as *mut *mut spwd,
        )
    };
    return result;
}
static mut buffer_20: libcc2rs::LazyStatic<[libc::c_char; 1024]> =
    libcc2rs::LazyStatic::new(|| unsafe { [0 as libc::c_char; 1024] });
static mut entry_21: libcc2rs::LazyStatic<spwd> =
    libcc2rs::LazyStatic::new(|| unsafe { <spwd>::default() });
pub unsafe fn putspent_22(mut entry: *const spwd, mut stream: *mut ::libc::FILE) -> i32 {
    let mut password: *const libc::c_char = (if !((*entry).sp_pwdp).is_null() {
        (*entry).sp_pwdp
    } else {
        c"".as_ptr().cast_mut()
    })
    .cast_const();
    if (!(!((*entry).sp_namp).is_null()))
        || (!(libc::strpbrk(
            ((*entry).sp_namp).cast_const(),
            (c":\n".as_ptr().cast_mut()).cast_const(),
        ))
        .is_null())
        || (!(libc::strpbrk(password, (c":\n".as_ptr().cast_mut()).cast_const())).is_null())
    {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EINVAL;
        return -1_i32;
    }
    libc::fprintf(
        stream as *mut ::libc::FILE,
        (c"%s:%s:".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*entry).sp_namp,
        password,
    );
    let mut numbers: [i64; 6] = [
        (*entry).sp_lstchg,
        (*entry).sp_min,
        (*entry).sp_max,
        (*entry).sp_warn,
        (*entry).sp_inact,
        (*entry).sp_expire,
    ];
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                if (numbers[(i) as usize]) != (-1_i32 as i64) {
                    libc::fprintf(
                        stream as *mut ::libc::FILE,
                        (c"%ld".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                        numbers[(i) as usize],
                    );
                }
                libc::fputc(':' as i32, stream);
            }
            i.prefix_inc();
        }
    }
    if ((*entry).sp_flag) != (!0_u64) {
        libc::fprintf(
            stream as *mut ::libc::FILE,
            (c"%ld".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (*entry).sp_flag as i64,
        );
    }
    return if (libc::fputc('\n' as i32, stream)) < (0) {
        -1_i32
    } else {
        0
    };
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct ipc_perm {
    pub __key: i32,
    pub uid: ::libc::uid_t,
    pub gid: u32,
    pub cuid: ::libc::uid_t,
    pub cgid: u32,
    pub mode: u32,
    pub __seq: u16,
    pub __pad2: u16,
    pub __glibc_reserved1: u64,
    pub __glibc_reserved2: u64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct semid_ds {
    pub sem_perm: ipc_perm,
    pub sem_otime: ::libc::time_t,
    pub __sem_otime_high: u64,
    pub sem_ctime: ::libc::time_t,
    pub __sem_ctime_high: u64,
    pub sem_nsems: u64,
    pub __glibc_reserved3: u64,
    pub __glibc_reserved4: u64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct exit_status {
    pub e_termination: i16,
    pub e_exit: i16,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_23 {
    pub tv_sec: i32,
    pub tv_usec: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct utmp {
    pub ut_type: i16,
    pub ut_pid: i32,
    pub ut_line: [libc::c_char; 32],
    pub ut_id: [libc::c_char; 4],
    pub ut_user: [libc::c_char; 32],
    pub ut_host: [libc::c_char; 256],
    pub ut_exit: exit_status,
    pub ut_session: i32,
    pub ut_tv: anon_23,
    pub ut_addr_v6: [i32; 4],
    pub __glibc_reserved: [libc::c_char; 20],
}
pub unsafe fn getutid_24(mut key: *const utmp) -> *mut utmp {
    return if {
        let __entry = libcc2rs::find_login(1, key as *const ::libc::c_void);
        if !__entry.is_null() {
            ((&raw mut (*libcc2rs::LazyStatic::get(&raw mut entry_25)) as *mut utmp)
                as *mut ::libc::c_void)
                .cast::<::libc::utmpx>()
                .copy_from(__entry, 1);
        }
        !__entry.is_null() as i32
    } != 0
    {
        &raw mut (*libcc2rs::LazyStatic::get(&raw mut entry_25)) as *mut utmp
    } else {
        std::ptr::null_mut()
    };
}
static mut entry_25: libcc2rs::LazyStatic<utmp> =
    libcc2rs::LazyStatic::new(|| unsafe { <utmp>::default() });
pub unsafe fn getutline_26(mut key: *const utmp) -> *mut utmp {
    return if {
        let __entry = libcc2rs::find_login(2, key as *const ::libc::c_void);
        if !__entry.is_null() {
            ((&raw mut (*libcc2rs::LazyStatic::get(&raw mut entry_27)) as *mut utmp)
                as *mut ::libc::c_void)
                .cast::<::libc::utmpx>()
                .copy_from(__entry, 1);
        }
        !__entry.is_null() as i32
    } != 0
    {
        &raw mut (*libcc2rs::LazyStatic::get(&raw mut entry_27)) as *mut utmp
    } else {
        std::ptr::null_mut()
    };
}
static mut entry_27: libcc2rs::LazyStatic<utmp> =
    libcc2rs::LazyStatic::new(|| unsafe { <utmp>::default() });
pub unsafe fn pututline_28(mut entry: *const utmp) -> *mut utmp {
    return if {
        let __entry = libcc2rs::find_login(3, entry as *const ::libc::c_void);
        if !__entry.is_null() {
            ((&raw mut (*libcc2rs::LazyStatic::get(&raw mut result_29)) as *mut utmp)
                as *mut ::libc::c_void)
                .cast::<::libc::utmpx>()
                .copy_from(__entry, 1);
        }
        !__entry.is_null() as i32
    } != 0
    {
        &raw mut (*libcc2rs::LazyStatic::get(&raw mut result_29)) as *mut utmp
    } else {
        std::ptr::null_mut()
    };
}
static mut result_29: libcc2rs::LazyStatic<utmp> =
    libcc2rs::LazyStatic::new(|| unsafe { <utmp>::default() });
pub unsafe fn getutent_r_30(mut entry: *mut utmp, mut result: *mut *mut utmp) -> i32 {
    (*result) = if {
        let mut __tmp_0 = { entry as *mut ::libc::c_void };
        let __entry = libcc2rs::find_login(0, std::ptr::null());
        if !__entry.is_null() {
            (__tmp_0).cast::<::libc::utmpx>().copy_from(__entry, 1);
        }
        !__entry.is_null() as i32
    } != 0
    {
        entry
    } else {
        std::ptr::null_mut()
    };
    return if !(*result).is_null() { 0 } else { -1_i32 };
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __exit_status {
    pub e_termination: i16,
    pub e_exit: i16,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_31 {
    pub tv_sec: i32,
    pub tv_usec: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct utmpx {
    pub ut_type: i16,
    pub ut_pid: i32,
    pub ut_line: [libc::c_char; 32],
    pub ut_id: [libc::c_char; 4],
    pub ut_user: [libc::c_char; 32],
    pub ut_host: [libc::c_char; 256],
    pub ut_exit: __exit_status,
    pub ut_session: i32,
    pub ut_tv: anon_31,
    pub ut_addr_v6: [i32; 4],
    pub __glibc_reserved: [libc::c_char; 20],
}
pub unsafe fn getutxent_32() -> *mut utmpx {
    return if {
        let __entry = libcc2rs::find_login(0, std::ptr::null());
        if !__entry.is_null() {
            ((&raw mut (*libcc2rs::LazyStatic::get(&raw mut entry_33)) as *mut utmpx)
                as *mut ::libc::c_void)
                .cast::<::libc::utmpx>()
                .copy_from(__entry, 1);
        }
        !__entry.is_null() as i32
    } != 0
    {
        &raw mut (*libcc2rs::LazyStatic::get(&raw mut entry_33)) as *mut utmpx
    } else {
        std::ptr::null_mut()
    };
}
static mut entry_33: libcc2rs::LazyStatic<utmpx> =
    libcc2rs::LazyStatic::new(|| unsafe { <utmpx>::default() });
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union semun {
    pub val: i32,
    pub buf: *mut semid_ds,
    pub array: *mut u16,
}
pub unsafe fn semaphores_34() {
    let mut id: i32 = semget_foreign(0 as i32, 3, 384);
    let mut u: semun = <semun>::default();
    u.val = 5;
    libc::printf(
        (c"%d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::semctl(id as i32, 1 as i32, 16 as i32, u),
    );
    libc::printf(
        (c" %d %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::semctl(id as i32, 1 as i32, 12 as i32),
        libc::semctl(id as i32, 0 as i32, 16 as i32, 2),
    );
    let mut v: [u16; 3] = [0_u16; 3];
    u.array = v.as_mut_ptr();
    libc::semctl(id as i32, 0 as i32, 13 as i32, u);
    libc::printf(
        (c" %d %d %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        v[(0) as usize] as i32,
        v[(1) as usize] as i32,
        v[(2) as usize] as i32,
    );
    v[(2) as usize] = 9_u16;
    libc::semctl(id as i32, 0 as i32, 17 as i32, v.as_mut_ptr());
    let mut d: semid_ds = <semid_ds>::default();
    u.buf = &mut d as *mut semid_ds;
    libc::printf(
        (c" %d %lu %o".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::semctl(id as i32, 0 as i32, 2 as i32, u),
        d.sem_nsems as u64,
        (d.sem_perm.mode) & (511_u32),
    );
    d.sem_perm.mode = 416_u32;
    libc::semctl(id as i32, 0 as i32, 1 as i32, &mut d as *mut semid_ds);
    libc::semctl(id as i32, 0 as i32, 2 as i32, &mut d as *mut semid_ds);
    libc::printf(
        (c" %o %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (d.sem_perm.mode) & (511_u32),
        libc::semctl(id as i32, 2 as i32, 12 as i32),
    );
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::semctl(id as i32, 0 as i32, 0 as i32),
    );
    libc::printf(
        (c" %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::semctl(id as i32, 0 as i32, 12 as i32),
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EINVAL))
            || ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EIDRM))) as i32,
    );
}
pub unsafe fn names_35() {
    let mut n: [libc::c_char; 16] = [0 as libc::c_char; 16];
    libc::printf(
        (c"%d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::prctl(15 as i32, c"my-long-thread-name".as_ptr().cast_mut()),
    );
    libc::prctl(16 as i32, n.as_mut_ptr());
    libc::printf(
        (c" %s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        n.as_mut_ptr(),
    );
    let mut s: i32 = -1_i32;
    libc::prctl(1 as i32, 15);
    libc::prctl(2 as i32, &mut s as *mut i32);
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        s,
    );
    libc::prctl(1 as i32, 0);
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::prctl(3 as i32),
    );
    libc::prctl(4 as i32, 0, 0, 0, 0);
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::prctl(3 as i32, 0, 0, 0, 0),
    );
    libc::prctl(4 as i32, 1);
    libc::printf(
        (c" %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::prctl(9999 as i32, 0),
        ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EINVAL)) as i32,
    );
}
pub unsafe fn shadows_36() {
    let mut f: *mut ::libc::FILE = libc::tmpfile();
    let mut s: spwd = spwd {
        sp_namp: c"joe".as_ptr().cast_mut(),
        sp_pwdp: c"$6$x".as_ptr().cast_mut(),
        sp_lstchg: 19000_i64,
        sp_min: 0_i64,
        sp_max: 99999_i64,
        sp_warn: 7_i64,
        sp_inact: (-1_i32 as i64),
        sp_expire: (-1_i32 as i64),
        sp_flag: !0_u64,
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        putspent_22((&raw mut s as *mut spwd).cast_const(), f),
    );
    s.sp_namp = c"ann".as_ptr().cast_mut();
    s.sp_pwdp = std::ptr::null_mut();
    s.sp_expire = 20000_i64;
    s.sp_flag = 3_u64;
    putspent_22((&raw mut s as *mut spwd).cast_const(), f);
    libc::fputs(
        (c"# c\n\nbad\nold:y:1:2:3\n".as_ptr().cast_mut()).cast_const(),
        f,
    );
    libc::rewind(f);
    let mut b: [libc::c_char; 200] = [0 as libc::c_char; 200];
    'loop_: while !(libc::fgets(b.as_mut_ptr(), 200, f)).is_null() {
        libc::fputs((b.as_mut_ptr()).cast_const(), c_stdout());
    }
    libc::rewind(f);
    let mut e: *mut spwd = std::ptr::null_mut();
    'loop_: while !({
        e = fgetspent_8(f);
        e
    })
    .is_null()
    {
        libc::printf(
            (c"%s|%s|%ld %ld %ld %ld %ld %ld %lx\n".as_ptr().cast_mut()).cast_const()
                as *const libc::c_char,
            (*e).sp_namp,
            (*e).sp_pwdp,
            (*e).sp_lstchg,
            (*e).sp_min,
            (*e).sp_max,
            (*e).sp_warn,
            (*e).sp_inact,
            (*e).sp_expire,
            (*e).sp_flag,
        );
    }
    e = sgetspent_4((c"x:*:::::::".as_ptr().cast_mut()).cast_const());
    libc::printf(
        (c"%s %s %ld".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*e).sp_namp,
        (*e).sp_pwdp,
        (*e).sp_max,
    );
    libc::printf(
        (c" %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((sgetspent_4((c"x".as_ptr().cast_mut()).cast_const())).is_null()) as i32,
    );
    libc::fclose(f);
    e = getspnam_19((c"root".as_ptr().cast_mut()).cast_const());
    libc::printf(
        (c"%s %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        if !(e).is_null() {
            (*e).sp_namp
        } else {
            c"-".as_ptr().cast_mut()
        },
        ((getspnam_19((c"nobody-here".as_ptr().cast_mut()).cast_const())).is_null()) as i32,
    );
    let mut n: i32 = 0;
    setspent_13();
    'loop_: while !({
        e = getspent_15();
        e
    })
    .is_null()
    {
        n += (libc::strlen(((*e).sp_namp).cast_const())) as i32;
    }
    endspent_12();
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        n,
    );
}
pub unsafe fn logins_37() {
    let mut name: [libc::c_char; 16] = std::mem::transmute(*b"/tmp/utmpXXXXXX\0");
    libc::close(libc::mkstemp(name.as_mut_ptr()));
    utmpname_foreign((name.as_mut_ptr()).cast_const());
    let mut u: utmp = utmp {
        ut_type: 0_i16,
        ut_pid: 0_i32,
        ut_line: [0; 32],
        ut_id: [0; 4],
        ut_user: [0; 32],
        ut_host: [0; 256],
        ut_exit: <exit_status>::default(),
        ut_session: 0_i32,
        ut_tv: <anon_23>::default(),
        ut_addr_v6: [0; 4],
        __glibc_reserved: [0; 20],
    };
    u.ut_type = 7_i16;
    u.ut_pid = 77;
    libc::strcpy(
        u.ut_line.as_mut_ptr(),
        (c"tty1".as_ptr().cast_mut()).cast_const(),
    );
    libc::strcpy(
        u.ut_id.as_mut_ptr(),
        (c"1".as_ptr().cast_mut()).cast_const(),
    );
    libc::strcpy(
        u.ut_user.as_mut_ptr(),
        (c"joe".as_ptr().cast_mut()).cast_const(),
    );
    u.ut_tv.tv_sec = 1000;
    setutent_foreign();
    let mut p: *mut utmp = pututline_28((&raw mut u as *mut utmp).cast_const());
    libc::printf(
        (c"%d %s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (!((p).is_null())) as i32,
        if !(p).is_null() {
            (*p).ut_user.as_mut_ptr()
        } else {
            c"".as_ptr().cast_mut()
        },
    );
    u.ut_pid = 78;
    libc::strcpy(
        u.ut_line.as_mut_ptr(),
        (c"tty2".as_ptr().cast_mut()).cast_const(),
    );
    libc::strcpy(
        u.ut_id.as_mut_ptr(),
        (c"2".as_ptr().cast_mut()).cast_const(),
    );
    libc::strcpy(
        u.ut_user.as_mut_ptr(),
        (c"ann".as_ptr().cast_mut()).cast_const(),
    );
    pututline_28((&raw mut u as *mut utmp).cast_const());
    let mut x: *mut utmpx = std::ptr::null_mut();
    setutxent_foreign();
    'loop_: while !({
        x = getutxent_32();
        x
    })
    .is_null()
    {
        libc::printf(
            (c" %s %s %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (*x).ut_user.as_mut_ptr(),
            (*x).ut_line.as_mut_ptr(),
            (*x).ut_pid,
        );
    }
    setutent_foreign();
    let mut k: utmp = utmp {
        ut_type: 0_i16,
        ut_pid: 0_i32,
        ut_line: [0; 32],
        ut_id: [0; 4],
        ut_user: [0; 32],
        ut_host: [0; 256],
        ut_exit: <exit_status>::default(),
        ut_session: 0_i32,
        ut_tv: <anon_23>::default(),
        ut_addr_v6: [0; 4],
        __glibc_reserved: [0; 20],
    };
    libc::strcpy(
        k.ut_line.as_mut_ptr(),
        (c"tty2".as_ptr().cast_mut()).cast_const(),
    );
    p = getutline_26((&raw mut k as *mut utmp).cast_const());
    libc::printf(
        (c" %s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        if !(p).is_null() {
            (*p).ut_user.as_mut_ptr()
        } else {
            c"-".as_ptr().cast_mut()
        },
    );
    setutent_foreign();
    k.ut_type = 7_i16;
    libc::strcpy(
        k.ut_id.as_mut_ptr(),
        (c"1".as_ptr().cast_mut()).cast_const(),
    );
    p = getutid_24((&raw mut k as *mut utmp).cast_const());
    libc::printf(
        (c" %s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        if !(p).is_null() {
            (*p).ut_user.as_mut_ptr()
        } else {
            c"-".as_ptr().cast_mut()
        },
    );
    let mut r: utmp = <utmp>::default();
    let mut q: *mut utmp = std::ptr::null_mut();
    setutent_foreign();
    libc::printf(
        (c" %d %s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        getutent_r_30(&mut r as *mut utmp, &mut q as *mut *mut utmp),
        (*q).ut_user.as_mut_ptr(),
    );
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        getutent_r_30(&mut r as *mut utmp, &mut q as *mut *mut utmp),
    );
    libc::printf(
        (c" %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        getutent_r_30(&mut r as *mut utmp, &mut q as *mut *mut utmp),
        ((q).is_null()) as i32,
    );
    endutent_foreign();
    libc::unlink((name.as_mut_ptr()).cast_const());
}
pub unsafe fn thread_38(mut a: *mut ::libc::c_void) -> *mut ::libc::c_void {
    let mut t: ::libc::pthread_attr_t = std::mem::zeroed();
    let mut n: usize = 0_usize;
    let mut d: i32 = 0_i32;
    ::libc::pthread_getattr_np(libc::pthread_self(), &mut t as *mut ::libc::pthread_attr_t);
    pthread_attr_getstacksize_foreign(
        (&raw mut t as *mut ::libc::pthread_attr_t).cast_const(),
        &mut n as *mut usize,
    );
    pthread_attr_getdetachstate_foreign(
        (&raw mut t as *mut ::libc::pthread_attr_t).cast_const(),
        &mut d as *mut i32,
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((n) > (60000_usize)) as i32,
        ((d) == (0_i32)) as i32,
    );
    libc::pthread_attr_destroy(&mut t as *mut ::libc::pthread_attr_t);
    return a;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    semaphores_34();
    names_35();
    shadows_36();
    logins_37();
    let mut t: u64 = 0_u64;
    libcc2rs::c_pthread_create_unsafe(
        &mut t as *mut u64,
        std::ptr::null(),
        Some(thread_38 as unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void),
        0 as *mut ::libc::c_void,
    );
    libc::pthread_join(t, std::ptr::null_mut());
    let mut p: [i32; 2] = [0_i32; 2];
    libc::pipe(p.as_mut_ptr());
    let mut v: [::libc::iovec; 2] = [
        {
            let mut __record: ::libc::iovec = std::mem::zeroed();
            __record.iov_base = c"abc".as_ptr().cast_mut() as *mut ::libc::c_void;
            __record.iov_len = 3_usize;
            __record
        },
        {
            let mut __record: ::libc::iovec = std::mem::zeroed();
            __record.iov_base = c"defg".as_ptr().cast_mut() as *mut ::libc::c_void;
            __record.iov_len = 4_usize;
            __record
        },
    ];
    libc::printf(
        (c"%zd".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::vmsplice(
            p[(1) as usize],
            (v.as_mut_ptr()).cast_const(),
            2_usize,
            0_u32,
        ),
    );
    let mut a: [libc::c_char; 3] = [0 as libc::c_char; 3];
    let mut b: [libc::c_char; 9] = [0 as libc::c_char; 9];
    let mut w: [::libc::iovec; 2] = [
        {
            let mut __record: ::libc::iovec = std::mem::zeroed();
            __record.iov_base = a.as_mut_ptr() as *mut ::libc::c_void;
            __record.iov_len = 3_usize;
            __record
        },
        {
            let mut __record: ::libc::iovec = std::mem::zeroed();
            __record.iov_base = b.as_mut_ptr() as *mut ::libc::c_void;
            __record.iov_len = 8_usize;
            __record
        },
    ];
    libc::printf(
        (c" %zd".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::vmsplice(
            p[(0) as usize],
            (w.as_mut_ptr()).cast_const(),
            2_usize,
            0_u32,
        ),
    );
    libc::printf(
        (c" %.3s %s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        a.as_mut_ptr(),
        b.as_mut_ptr(),
    );
    libc::printf(
        (c" %zd %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::vmsplice(
            p[(0) as usize],
            (w.as_mut_ptr()).cast_const(),
            2_usize,
            2_u32,
        ),
        ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EAGAIN)) as i32,
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ::libc::mount(
            (c"none".as_ptr().cast_mut()).cast_const(),
            (c"/nowhere/x".as_ptr().cast_mut()).cast_const(),
            (c"tmpfs".as_ptr().cast_mut()).cast_const(),
            0_u64,
            std::ptr::null(),
        ),
        ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ENOENT)) as i32,
    );
    let mut m: mallinfo2 = mallinfo2_0();
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((m.arena) > (0_usize)) as i32,
    );
    libc::fflush(c_stdout());
    if (fork_foreign()) == (0) {
        let mut args: [*mut libc::c_char; 4] = [
            c"echo".as_ptr().cast_mut(),
            c"from".as_ptr().cast_mut(),
            c"execveat".as_ptr().cast_mut(),
            std::ptr::null_mut(),
        ];
        let mut env: [*mut libc::c_char; 1] = [std::ptr::null_mut()];
        libc::syscall(
            libc::SYS_execveat,
            -100_i32,
            (c"/bin/echo".as_ptr().cast_mut()).cast_const(),
            (args.as_mut_ptr()).cast_const(),
            (env.as_mut_ptr()).cast_const(),
            0,
        ) as i32;
        libcc2rs::cpp2rust_quick_exit(1);
    }
    let mut s: i32 = 0_i32;
    libc::wait((&mut s as *mut i32) as *mut i32);
    let mut fd: i32 = libc::open(
        (c"/bin/echo".as_ptr().cast_mut()).cast_const() as *const i8,
        2097152 as i32,
    );
    if (fork_foreign()) == (0) {
        let mut args: [*mut libc::c_char; 4] = [
            c"echo".as_ptr().cast_mut(),
            c"by".as_ptr().cast_mut(),
            c"fd".as_ptr().cast_mut(),
            std::ptr::null_mut(),
        ];
        let mut env: [*mut libc::c_char; 1] = [std::ptr::null_mut()];
        libc::syscall(
            libc::SYS_execveat,
            fd,
            (c"".as_ptr().cast_mut()).cast_const(),
            (args.as_mut_ptr()).cast_const(),
            (env.as_mut_ptr()).cast_const(),
            4096,
        ) as i32;
        libcc2rs::cpp2rust_quick_exit(1);
    }
    libc::wait((&mut s as *mut i32) as *mut i32);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        s,
    );
    return 0;
}
::libcc2rs::foreign_function_unsafe!(semget_foreign = semget(a0: i32 , a1: i32 , a2: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(utmpname_foreign = utmpname(a0: *const libc::c_char , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(setutent_foreign = setutent() -> ());
::libcc2rs::foreign_function_unsafe!(setutxent_foreign = setutxent() -> ());
::libcc2rs::foreign_function_unsafe!(endutent_foreign = endutent() -> ());
::libcc2rs::foreign_function_unsafe!(pthread_attr_getstacksize_foreign = pthread_attr_getstacksize(a0: *const ::libc::pthread_attr_t , a1: *mut usize , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_attr_getdetachstate_foreign = pthread_attr_getdetachstate(a0: *const ::libc::pthread_attr_t , a1: *mut i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(fork_foreign = fork() -> i32 );
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut __cpp2rust_shadow_file_11);
}
