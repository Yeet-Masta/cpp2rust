extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn __cpp2rust_scandirat_0(
    mut fd: i32,
    mut name: Ptr<i8>,
    mut list: Ptr<Ptr<Ptr<libcc2rs::Dirent>>>,
    mut filter: FnPtr<fn(Ptr<libcc2rs::Dirent>) -> i32>,
    mut compare: FnPtr<fn(Ptr<Ptr<libcc2rs::Dirent>>, Ptr<Ptr<libcc2rs::Dirent>>) -> i32>,
) -> i32 {
    let mut dir: i32 = libcc2rs::c_openat(fd, (name).clone(), 589824, Box::<[VaArg]>::from([]));
    if dir < 0 {
        return -1_i32;
    }
    let path: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(
        b"/proc/self/fd/\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    )));
    let mut end: i32 = 14;
    {
        let mut rest: i32 = dir;
        'loop_: while (rest != 0) || (end == 14) {
            'for_body: {
                end.prefix_inc();
            }
            rest /= 10;
        }
    }
    (*path.borrow_mut())[(end) as usize] = 0_i8;
    {
        let mut rest: i32 = dir;
        'loop_: while end > 14 {
            'for_body: {
                (*path.borrow_mut())[(*end.prefix_dec()) as usize] =
                    (('0' as i32) + (rest % 10)) as i8;
            }
            rest /= 10;
        }
    }
    let mut count: i32 = libcc2rs::c_scandir(
        path.decay(),
        (list).clone(),
        (filter).clone(),
        (compare).clone(),
    );
    FdRegistry::close(dir);
    return count;
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(128)]
pub struct __sigset_t_struct {
    #[offset(0)]
    #[byte_size(128)]
    #[array_len(16)]
    pub __val: Box<[u64]>,
}
libcc2rs::shared_static!(
    pub static __cpp2rust_error_print_progname_1: Value<FnPtr<fn()>> =
        Rc::new(RefCell::new(FnPtr::<fn()>::null()));
);
libcc2rs::shared_static!(
    pub static __cpp2rust_error_message_count_2: Value<u32> = Rc::new(RefCell::new(0_u32));
);
libcc2rs::shared_static!(
    pub static __cpp2rust_error_one_per_line_3: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn __cpp2rust_error_message_4(
    mut status: i32,
    mut error_number: i32,
    mut format: Ptr<i8>,
    args: Ptr<VaArg>,
) {
    let args: Value<Ptr<VaArg>> = Rc::new(RefCell::new(args));
    libcc2rs::c_vfprintf(libcc2rs::c_stderr(), (format).clone(), {
        (*args.borrow()).clone()
    });
    (*__cpp2rust_error_message_count_2
        .with(Value::clone)
        .borrow_mut())
    .prefix_inc();
    if error_number != 0 {
        fprintf!(
            libcc2rs::c_stderr(),
            b": %s",
            libcc2rs::c_strerror(error_number)
        );
    }
    match (libcc2rs::c_stderr()).write_stream(&[('\n' as i32) as u8]) {
        1 => ('\n' as i32) as u8 as i32,
        _ => -1,
    };
    libcc2rs::c_fflush(libcc2rs::c_stderr());
    if status != 0 {
        libcc2rs::cpp2rust_exit(status);
    }
}
pub fn error_5(mut status: i32, mut error_number: i32, format: Ptr<i8>, __args: Box<[VaArg]>) {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let format: Value<Ptr<i8>> = Rc::new(RefCell::new(format));
    libcc2rs::c_fflush(libcc2rs::c_stdout());
    if !((*__cpp2rust_error_print_progname_1
        .with(Value::clone)
        .borrow())
    .is_null())
    {
        {
            (*__cpp2rust_error_print_progname_1
                .with(Value::clone)
                .borrow())
            .call()
        };
    } else {
        fprintf!(
            libcc2rs::c_stderr(),
            b"%s: ",
            libcc2rs::c_program_name(false).read()
        );
    }
    let args: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*args.borrow_mut()) = __args.decay();
    {
        __cpp2rust_error_message_4(status, error_number, { (*format.borrow()).clone() }, {
            (*args.borrow()).clone()
        })
    };
}
pub fn error_at_line_6(
    mut status: i32,
    mut error_number: i32,
    mut file: Ptr<i8>,
    mut line: u32,
    format: Ptr<i8>,
    __args: Box<[VaArg]>,
) {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let format: Value<Ptr<i8>> = Rc::new(RefCell::new(format));
    if __cpp2rust_error_one_per_line_3.with(|rc| *rc.borrow()) != 0 {
        if (last_line_8.with(|rc| *rc.borrow()) == line)
            && (({ (file).clone() } == { (*last_file_7.with(Value::clone).borrow()).clone() })
                || ((!((file).is_null()))
                    && (!((*last_file_7.with(Value::clone).borrow()).is_null()))
                    && ({
                        let mut __it1 =
                            (*last_file_7.with(Value::clone).borrow()).to_c_string_iterator();
                        let mut __it2 = (file).to_c_string_iterator();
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
                    } == 0)))
        {
            return;
        }
        last_file_7.with(|rc| *rc.borrow_mut() = (file).clone());
        last_line_8.with(|rc| *rc.borrow_mut() = line);
    }
    libcc2rs::c_fflush(libcc2rs::c_stdout());
    if !((*__cpp2rust_error_print_progname_1
        .with(Value::clone)
        .borrow())
    .is_null())
    {
        {
            (*__cpp2rust_error_print_progname_1
                .with(Value::clone)
                .borrow())
            .call()
        };
    } else {
        fprintf!(
            libcc2rs::c_stderr(),
            b"%s:",
            libcc2rs::c_program_name(false).read()
        );
    }
    if !((file).is_null()) {
        fprintf!(libcc2rs::c_stderr(), b"%s:%u: ", (file).clone(), line);
    } else {
        {
            let __c = (' ' as i32) as u8;
            match (libcc2rs::c_stderr()).write_stream(&[__c]) {
                1 => __c as i32,
                _ => -1,
            }
        };
    }
    let args: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*args.borrow_mut()) = __args.decay();
    {
        __cpp2rust_error_message_4(status, error_number, { (*format.borrow()).clone() }, {
            (*args.borrow()).clone()
        })
    };
}
libcc2rs::shared_static!(
    static last_file_7: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
);
libcc2rs::shared_static!(
    static last_line_8: Value<u32> = Rc::new(RefCell::new(0_u32));
);
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(128)]
pub struct cpu_set_t {
    #[offset(0)]
    #[byte_size(128)]
    #[array_len(16)]
    pub __bits: Box<[u64]>,
}
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
pub fn pthread_attr_setaffinity_np_9(
    mut attr: Ptr<PthreadAttr>,
    mut size: usize,
    mut cpus: Ptr<cpu_set_t>,
) -> i32 {
    return libcc2rs::c_attr_affinity((attr).clone(), (1) != 0, size, (cpus).to_any());
}
pub fn pthread_attr_getaffinity_np_10(
    mut attr: Ptr<PthreadAttr>,
    mut size: usize,
    mut cpus: Ptr<cpu_set_t>,
) -> i32 {
    return libcc2rs::c_attr_affinity(
        attr.reinterpret_cast::<PthreadAttr>(),
        (0) != 0,
        size,
        (cpus).to_any(),
    );
}
pub fn pthread_attr_setsigmask_np_11(
    mut attr: Ptr<PthreadAttr>,
    mut mask: Ptr<__sigset_t_struct>,
) -> i32 {
    let bits: Value<u64> = Rc::new(RefCell::new(if !((mask).is_null()) {
        array_elem!(mask, __val, 0).read()
    } else {
        0_u64
    }));
    libcc2rs::c_attr_sigmask(
        (attr).clone(),
        (1) != 0,
        ((!((mask).is_null())) as i32) != 0,
        bits.as_pointer(),
    );
    return 0;
}
pub fn pthread_attr_getsigmask_np_12(
    mut attr: Ptr<PthreadAttr>,
    mut mask: Ptr<__sigset_t_struct>,
) -> i32 {
    let bits: Value<u64> = Rc::new(RefCell::new(0_u64));
    let mut error: i32 = if libcc2rs::c_attr_sigmask(
        attr.reinterpret_cast::<PthreadAttr>(),
        (0) != 0,
        (0) != 0,
        bits.as_pointer(),
    ) != 0
    {
        0
    } else {
        -1_i32
    };
    mask.write(<__sigset_t_struct>::default());
    array_elem!(mask, __val, 0).write({ *bits.borrow() });
    return error;
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(128)]
pub struct siginfo_t_struct {
    #[offset(0)]
    pub si_signo: i32,
    #[offset(4)]
    pub si_errno: i32,
    #[offset(8)]
    pub si_code: i32,
    #[offset(12)]
    pub si_pid: i32,
    #[offset(16)]
    pub si_uid: ::libc::uid_t,
    #[offset(20)]
    pub si_status: i32,
    #[offset(24)]
    #[byte_size(8)]
    pub si_addr: AnyPtr,
    #[offset(32)]
    #[byte_size(8)]
    pub si_value: sigval,
    #[offset(40)]
    pub si_band: i64,
    #[offset(48)]
    pub si_fd: i32,
    #[offset(52)]
    pub si_timerid: i32,
    #[offset(56)]
    pub si_overrun: i32,
    #[offset(60)]
    #[byte_size(68)]
    #[array_len(17)]
    pub __pad: Box<[i32]>,
}
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_13 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_13 {
    pub fn sa_handler(this: Ptr<Self>) -> Ptr<FnPtr<fn(i32)>> {
        this.reinterpret_cast()
    }
    pub fn sa_sigaction(this: Ptr<Self>) -> Ptr<FnPtr<fn(i32, Ptr<siginfo_t_struct>, AnyPtr)>> {
        this.reinterpret_cast()
    }
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(152)]
pub struct sigaction {
    #[offset(0)]
    #[byte_size(8)]
    pub __sigaction_handler: anon_13,
    #[offset(8)]
    #[byte_size(128)]
    pub sa_mask: __sigset_t_struct,
    #[offset(136)]
    pub sa_flags: i32,
    #[offset(144)]
    #[byte_size(8)]
    pub sa_restorer: FnPtr<fn()>,
}
libcc2rs::shared_static!(
    pub static __cpp2rust_actions_14: Value<Box<[FnPtr<fn(i32, Ptr<siginfo_t_struct>, AnyPtr)>]>> =
        Rc::new(RefCell::new(
            (0..65)
                .map(|_| FnPtr::<fn(i32, Ptr<siginfo_t_struct>, AnyPtr)>::null())
                .collect::<Box<[FnPtr<fn(i32, Ptr<siginfo_t_struct>, AnyPtr)>]>>(),
        ));
);
pub fn __cpp2rust_set_info_15(
    mut info: Ptr<siginfo_t_struct>,
    mut sig: i32,
    mut code: i32,
    mut error: i32,
    mut pid: i32,
    mut uid: u32,
    mut status: i32,
    mut band: i64,
    mut fd: i32,
    mut value: u64,
) {
    info.write(<siginfo_t_struct>::default());
    field!(info, si_signo).write(sig);
    field!(info, si_code).write(code);
    field!(info, si_errno).write(error);
    if (code > 0) && (sig == 29) {
        field!(info, si_band).write(band);
        field!(info, si_fd).write(fd);
    } else if (code > 0) && ((sig == 4) || (sig == 8) || (sig == 11) || (sig == 7) || (sig == 5)) {
        field!(info, si_addr).write(<AnyPtr>::from_int((value) as usize));
    } else {
        field!(info, si_pid).write(pid);
        field!(info, si_uid).write(uid as ::libc::uid_t);
        if code < 0 {
            if (value >> 32) != 0 {
                sigval::sival_ptr(field_ptr!(info, si_value))
                    .write(<AnyPtr>::from_int((value) as usize));
            } else {
                sigval::sival_int(field_ptr!(info, si_value)).write(value as i32);
            }
        } else {
            field!(info, si_status).write(status);
        }
    }
}
pub fn __cpp2rust_handle_info_16(
    mut sig: i32,
    mut code: i32,
    mut error: i32,
    mut pid: i32,
    mut uid: u32,
    mut status: i32,
    mut band: i64,
    mut fd: i32,
    mut value: u64,
) {
    let info: Value<siginfo_t_struct> = <Value<siginfo_t_struct>>::default();
    {
        __cpp2rust_set_info_15(
            info.as_pointer(),
            sig,
            code,
            error,
            pid,
            uid,
            status,
            band,
            fd,
            value,
        )
    };
    {
        ({
            let __idx0 = (sig) as usize;
            __cpp2rust_actions_14.with(|rc| rc.borrow()[__idx0].clone())
        })
        .call(sig, info.as_pointer(), AnyPtr::default())
    };
}
pub fn sigemptyset_17(mut set: Ptr<__sigset_t_struct>) -> i32 {
    {
        let mut i: u32 = 0_u32;
        'loop_: while { i as usize } < {
            (::std::mem::size_of::<[u64; 16]>() as usize)
                .wrapping_div(::std::mem::size_of::<u64>() as usize)
        } {
            'for_body: {
                array_elem!(set, __val, i).write(0_u64);
            }
            i.prefix_inc();
        }
    }
    return 0;
}
pub fn sigaddset_18(mut set: Ptr<__sigset_t_struct>, mut sig: i32) -> i32 {
    if (sig < 1) || (sig > 64) || (sig == 32) || (sig == 33) {
        libcc2rs::cpp2rust_errno().write(libc::EINVAL);
        return -1_i32;
    }
    {
        array_elem!(set, __val, 0).with_mut(|__v| *__v = *__v | (1_u64 << (sig - 1)))
    };
    return 0;
}
pub fn sigismember_19(mut set: Ptr<__sigset_t_struct>, mut sig: i32) -> i32 {
    if (sig < 1) || (sig > 64) {
        libcc2rs::cpp2rust_errno().write(libc::EINVAL);
        return -1_i32;
    }
    return (({ array_elem!(set, __val, 0).read() } >> { sig - 1 }) & 1_u64) as i32;
}
pub fn pthread_sigmask_20(
    mut how: i32,
    mut set: Ptr<__sigset_t_struct>,
    mut old: Ptr<__sigset_t_struct>,
) -> i32 {
    let error: Value<i32> = Rc::new(RefCell::new(0));
    let mut mask: u64 = {
        let (__mask, __error) = libcc2rs::signal_mask(
            if !(set).is_null() { how } else { -1_i32 },
            if !(set).is_null() {
                array_elem!(set, __val, 0).read()
            } else {
                0_u64
            },
        );
        (error.as_pointer()).write(__error);
        __mask
    };
    if (!((*error.borrow()) != 0)) && (!(old).is_null()) {
        {
            sigemptyset_17((old).clone())
        };
        array_elem!(old, __val, 0).write(mask);
    }
    return *error.borrow();
}
pub fn pthread_sigqueue_21(mut thread: u64, mut sig: i32, value: sigval) -> i32 {
    let value: Value<sigval> = Rc::new(RefCell::new(value));
    return libcc2rs::c_pthread_sigqueue(
        thread,
        sig,
        (sigval::sival_ptr(value.as_pointer()).read()).to_int() as u64,
    );
}
pub fn sigaction_22(mut sig: i32, mut act: Ptr<sigaction>, mut old: Ptr<sigaction>) -> i32 {
    let flags: Value<i32> = Rc::new(RefCell::new(if !(act).is_null() {
        field!(act, sa_flags).read()
    } else {
        0
    }));
    let mask: Value<u64> = Rc::new(RefCell::new(if !(act).is_null() {
        array_elem!(field_ptr!(act, sa_mask), __val, 0).read()
    } else {
        0_u64
    }));
    let error: Value<i32> = Rc::new(RefCell::new(0));
    let mut handler: FnPtr<fn(i32)> = FnPtr::<fn(i32)>::null();
    let mut previous: FnPtr<fn(i32, Ptr<siginfo_t_struct>, AnyPtr)> =
        FnPtr::<fn(i32, Ptr<siginfo_t_struct>, AnyPtr)>::null();
    if (sig > 0) && (sig < 65) {
        previous = {
            let __idx0 = (sig) as usize;
            __cpp2rust_actions_14.with(|rc| rc.borrow()[__idx0].clone())
        };
    }
    if (!(act).is_null()) && ((field!(act, sa_flags).read() & 4) != 0) {
        if (sig > 0) && (sig < 65) {
            (*__cpp2rust_actions_14.with(Value::clone).borrow_mut())[(sig) as usize] =
                anon_13::sa_sigaction(field_ptr!(act, __sigaction_handler)).read();
        }
        libcc2rs::set_siginfo_handler(
            FnPtr::<fn(i32, i32, i32, i32, u32, i32, i64, i32, u64)>::new(
                __cpp2rust_handle_info_16,
            ),
        );
    } else if !(act).is_null() {
        handler = anon_13::sa_handler(field_ptr!(act, __sigaction_handler)).read();
    }
    handler = libcc2rs::set_signal_action(
        sig,
        (!((act).is_null())) as i32,
        (handler).clone(),
        flags.as_pointer(),
        mask.as_pointer(),
        error.as_pointer(),
    );
    if (*error.borrow()) != 0 {
        let __rhs = *error.borrow();
        libcc2rs::cpp2rust_errno().write(__rhs);
        return -1_i32;
    }
    if !(old).is_null() {
        field!(old, sa_flags).write({ *flags.borrow() });
        {
            sigemptyset_17(field_ptr!(old, sa_mask))
        };
        array_elem!(field_ptr!(old, sa_mask), __val, 0).write({ *mask.borrow() });
        if ((*flags.borrow()) & 4) != 0 {
            anon_13::sa_sigaction(field_ptr!(old, __sigaction_handler)).write((previous).clone());
            return 0;
        }
        anon_13::sa_handler(field_ptr!(old, __sigaction_handler)).write((handler).clone());
    }
    return 0;
}
pub fn sysv_signal_23(mut sig: i32, mut handler: FnPtr<fn(i32)>) -> FnPtr<fn(i32)> {
    let action: Value<sigaction> = <Value<sigaction>>::default();
    let old: Value<sigaction> = <Value<sigaction>>::default();
    anon_13::sa_handler(field_ptr!(action.as_pointer(), __sigaction_handler))
        .write((handler).clone());
    (*action.borrow_mut()).sa_flags = (2147483648_u32 | 1073741824_u32) as i32;
    {
        sigemptyset_17(field_ptr!(action.as_pointer(), sa_mask))
    };
    return if ({ sigaction_22(sig, action.as_pointer(), old.as_pointer()) }) < 0 {
        <FnPtr<fn(i32)>>::from_int((-1_i32) as usize)
    } else {
        anon_13::sa_handler(field_ptr!(old.as_pointer(), __sigaction_handler)).read()
    };
}
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct epoll_data {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl epoll_data {
    pub fn ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
    pub fn fd(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn u32(this: Ptr<Self>) -> Ptr<u32> {
        this.reinterpret_cast()
    }
    pub fn u64(this: Ptr<Self>) -> Ptr<u64> {
        this.reinterpret_cast()
    }
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct epoll_event {
    #[offset(0)]
    pub events: u32,
    #[offset(4)]
    #[byte_size(8)]
    pub data: epoll_data,
}
pub fn epoll_pwait_24(
    mut fd: i32,
    mut events: Ptr<epoll_event>,
    mut size: i32,
    mut timeout: i32,
    mut set: Ptr<__sigset_t_struct>,
) -> i32 {
    return libcc2rs::c_epoll_pwait(
        fd,
        (events).to_any(),
        size,
        if timeout < 0 {
            -1_i32 as i64
        } else {
            (timeout as i64) * 1000000_i64
        },
        (((!((set).is_null())) as i32) != 0).then_some(if !((set).is_null()) {
            array_elem!(set, __val, 0).read()
        } else {
            0_u64
        }),
    );
}
pub fn epoll_pwait2_25(
    mut fd: i32,
    mut events: Ptr<epoll_event>,
    mut size: i32,
    mut time: Ptr<libcc2rs::Timespec>,
    mut set: Ptr<__sigset_t_struct>,
) -> i32 {
    return libcc2rs::c_epoll_pwait(
        fd,
        (events).to_any(),
        size,
        if !((time).is_null()) {
            ({ (field!(time, tv_sec).read() as i64) * 1000000000_i64 } + {
                field!(time, tv_nsec).read()
            })
        } else {
            -1_i32 as i64
        },
        (((!((set).is_null())) as i32) != 0).then_some(if !((set).is_null()) {
            array_elem!(set, __val, 0).read()
        } else {
            0_u64
        }),
    );
}
libcc2rs::shared_static!(
    pub static count_26: Value<i32> = Rc::new(RefCell::new(0_i32));
);
libcc2rs::shared_static!(
    pub static value_27: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn once_28(mut sig: i32) {
    {
        let __rhs = ::std::hint::black_box(sig);
        let __access = ::libcc2rs::VolatileAccess::new();
        count_26.with(|rc| *rc.borrow_mut() += __rhs)
    };
}
pub fn info_29(mut sig: i32, mut i: Ptr<siginfo_t_struct>, mut c: AnyPtr) {
    {
        let __rhs = ::std::hint::black_box(sigval::sival_int(field_ptr!(i, si_value)).read());
        let __access = ::libcc2rs::VolatileAccess::new();
        value_27.with(|rc| *rc.borrow_mut() = __rhs)
    };
}
pub fn name_30() {
    match (Ptr::<i8>::from_string_literal(b"prog: "))
        .with_c_bytes(|__bytes| (libcc2rs::c_stderr()).write_stream(__bytes) == __bytes.len())
    {
        true => 1,
        false => -1,
    };
}
pub fn dots_31(mut e: Ptr<libcc2rs::Dirent>) -> i32 {
    return ((array_elem!(e, d_name, 0).read() as i32) != ('.' as i32)) as i32;
}
pub fn masked_32(mut arg: AnyPtr) -> AnyPtr {
    let s: Value<__sigset_t_struct> = <Value<__sigset_t_struct>>::default();
    {
        pthread_sigmask_20(0, Ptr::<__sigset_t_struct>::null(), s.as_pointer())
    };
    let c: Value<cpu_set_t> = <Value<cpu_set_t>>::default();
    {
        sched_getaffinity_foreign(0, 128usize, c.as_pointer())
    };
    let __rhs = (({ sigismember_19(s.as_pointer(), 12) }) * 10)
        + ({ __sched_cpucount_foreign(128usize, c.as_pointer()) });
    arg.reinterpret_cast::<i32>().write(__rhs);
    return AnyPtr::default();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    libcc2rs::c_dup2(1, 2);
    __cpp2rust_error_print_progname_1.with(|rc| *rc.borrow_mut() = FnPtr::<fn()>::new(name_30));
    {
        error_5(
            0,
            0,
            Ptr::<i8>::from_string_literal(b"plain %d"),
            Box::new([(5).into()]),
        )
    };
    {
        error_5(
            0,
            libc::ENOENT,
            Ptr::<i8>::from_string_literal(b"with errno"),
            Box::new([]),
        )
    };
    {
        error_at_line_6(
            0,
            0,
            Ptr::<i8>::from_string_literal(b"file.c"),
            12_u32,
            Ptr::<i8>::from_string_literal(b"at %s"),
            Box::new([(Ptr::<i8>::from_string_literal(b"line")).into()]),
        )
    };
    __cpp2rust_error_one_per_line_3.with(|rc| *rc.borrow_mut() = 1);
    {
        error_at_line_6(
            0,
            0,
            Ptr::<i8>::from_string_literal(b"file.c"),
            12_u32,
            Ptr::<i8>::from_string_literal(b"once"),
            Box::new([]),
        )
    };
    {
        error_at_line_6(
            0,
            0,
            Ptr::<i8>::from_string_literal(b"file.c"),
            12_u32,
            Ptr::<i8>::from_string_literal(b"twice"),
            Box::new([]),
        )
    };
    printf!(
        b"%u\n",
        __cpp2rust_error_message_count_2.with(|rc| *rc.borrow())
    );
    libcc2rs::c_fflush(libcc2rs::c_stdout());
    let dir: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"/tmp/dgXXXXXX\0")));
    libcc2rs::c_mkdtemp(dir.decay());
    let path: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    {
        let mut __tmp_0 = { path.decay() };
        let __b = (Ptr::<i8>::from_string_literal(b"%s/a.txt")).with_c_bytes(|__fmt| {
            libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(dir.decay()).into()]))
        });
        if (64_usize) > 0 {
            let __n = ::std::cmp::min(__b.len(), (64_usize) - 1);
            (__tmp_0).write_c_bytes(&__b[..__n]);
            elem!(__tmp_0, __n).write(0);
        }
        __b.len() as i32
    };
    let mut f: Ptr<CFile> = match CFile::open(
        &(path.decay()).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"w")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    match (Ptr::<i8>::from_string_literal(b"hello"))
        .with_c_bytes(|__bytes| (f).write_stream(__bytes) == __bytes.len())
    {
        true => 1,
        false => -1,
    };
    match (f).with_mut(|__f| __f.seek(1_i64, ::libc::SEEK_SET)) {
        -1 => -1,
        _ => 0,
    };
    printf!(b"%ld\n", ((f).with(|__f| __f.tell())) as i64);
    let pos: Value<i64> = Rc::new(RefCell::new(0));
    {
        (pos.as_pointer()).write((f).with(|__f| __f.tell()));
        0
    };
    match (Ptr::<i8>::from_string_literal(b"E"))
        .with_c_bytes(|__bytes| (f).write_stream(__bytes) == __bytes.len())
    {
        true => 1,
        false => -1,
    };
    {
        let mut __tmp_1 = { pos.as_pointer() };
        match (f).with_mut(|__f| __f.seek((__tmp_1).read(), 0)) {
            -1 => -1,
            _ => 0,
        }
    };
    match (Ptr::<i8>::from_string_literal(b"e"))
        .with_c_bytes(|__bytes| (f).write_stream(__bytes) == __bytes.len())
    {
        true => 1,
        false => -1,
    };
    libcc2rs::c_fclose((f).clone());
    {
        let mut __tmp_2 = { path.decay() };
        let __b = (Ptr::<i8>::from_string_literal(b"%s/b.txt")).with_c_bytes(|__fmt| {
            libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(dir.decay()).into()]))
        });
        if (64_usize) > 0 {
            let __n = ::std::cmp::min(__b.len(), (64_usize) - 1);
            (__tmp_2).write_c_bytes(&__b[..__n]);
            elem!(__tmp_2, __n).write(0);
        }
        __b.len() as i32
    };
    let mut fd: i32 = libcc2rs::c_open(
        path.decay(),
        ::libc::O_RDWR | ::libc::O_CREAT,
        Box::<[VaArg]>::from([(384).into()]),
    );
    libcc2rs::c_pwrite(
        fd,
        (Ptr::<i8>::from_string_literal(b"xyz")).to_any(),
        3_usize,
        2_i64,
    );
    printf!(
        b"%ld\n",
        ({
            let __whence = match ::libc::SEEK_END {
                0 => nix::unistd::Whence::SeekSet,
                1 => nix::unistd::Whence::SeekCur,
                2 => nix::unistd::Whence::SeekEnd,
                __w => panic!("lseek: unsupported whence {__w}"),
            };
            match FdRegistry::with_fd(fd, |__fd| nix::unistd::lseek(__fd, 0_i64, __whence)) {
                Ok(__off) => __off,
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e as i32);
                    -1
                }
            }
        }) as i64
    );
    let st: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_3 = { st.as_pointer() };
        match FdRegistry::with_fd(fd, |__fd| nix::sys::stat::fstat(__fd)) {
            Ok(__s) => {
                (__tmp_3).with_mut(|__st| *__st = Stat::from_libc(&__s));
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    };
    printf!(
        b"%ld %d\n",
        { (*st.borrow()).st_size } as i64,
        libcc2rs::c_fcntl(fd, 1, Box::<[VaArg]>::from([]))
    );
    let one: Value<Box<[i8]>> = Rc::new(RefCell::new(vec![0i8; 3].into_boxed_slice()));
    let two: Value<Box<[i8]>> = Rc::new(RefCell::new(vec![0i8; 3].into_boxed_slice()));
    let v: Value<Box<[libcc2rs::Iovec]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        {
            let mut __record: libcc2rs::Iovec = Default::default();
            __record.iov_base = (one.decay()).to_any();
            __record.iov_len = 2_usize;
            __record
        },
        {
            let mut __record: libcc2rs::Iovec = Default::default();
            __record.iov_base = (two.decay()).to_any();
            __record.iov_len = 2_usize;
            __record
        },
    ])));
    printf!(
        b"%zd %d%d %.2s\n",
        libcc2rs::c_preadv2(fd, v.decay(), 2, 1 as ::libc::off_t, 0),
        (*one.borrow())[(0) as usize] as i32,
        (((*one.borrow())[(1) as usize] as i32) == ('x' as i32)) as i32,
        two.decay()
    );
    let w: Value<Box<[libcc2rs::Iovec]>> = Rc::new(RefCell::new(Box::<[_]>::from([{
        let mut __record: libcc2rs::Iovec = Default::default();
        __record.iov_base = (Ptr::<i8>::from_string_literal(b"!!")).to_any();
        __record.iov_len = 2_usize;
        __record
    }])));
    printf!(
        b"%zd\n",
        libcc2rs::c_pwritev2(fd, w.decay(), 1, 0 as ::libc::off_t, 0)
    );
    FdRegistry::close(fd);
    let mut d: Ptr<libcc2rs::CDir> = match (dir.decay()).with_c_bytes(|__path| {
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
    let mut n: i32 = 0;
    let mut e: Ptr<libcc2rs::Dirent> = Ptr::<libcc2rs::Dirent>::null();
    'loop_: while !({
        e = (d).with(|__d| {
            let __i = __d.pos.get();
            if __i >= __d.entries.len() {
                Ptr::null()
            } else {
                __d.pos.set(__i + 1);
                let __e = &__d.entries[__i];
                Ptr::alloc(Dirent::from_entry(__e.0, &__e.1, __e.2))
            }
        });
        (e).clone()
    })
    .is_null()
    {
        n.prefix_inc();
    }
    {
        (d).delete();
        0
    };
    printf!(b"%d\n", n);
    let list: Value<Ptr<Ptr<libcc2rs::Dirent>>> =
        Rc::new(RefCell::new(Ptr::<Ptr<libcc2rs::Dirent>>::null()));
    let mut root: i32 = libcc2rs::c_open(
        Ptr::<i8>::from_string_literal(b"/tmp"),
        ::libc::O_RDONLY | 65536,
        Box::<[VaArg]>::from([]),
    );
    n = {
        __cpp2rust_scandirat_0(
            root,
            dir.decay().offset((5) as isize),
            list.as_pointer(),
            FnPtr::<fn(Ptr<libcc2rs::Dirent>) -> i32>::new(dots_31),
            FnPtr::<fn(Ptr<Ptr<libcc2rs::Dirent>>, Ptr<Ptr<libcc2rs::Dirent>>) -> i32>::new(
                alphasort_pointer_33,
            ),
        )
    };
    {
        let mut i: i32 = 0;
        'loop_: while i < n {
            'for_body: {
                printf!(
                    b"%s ",
                    array_field_ptr!(elem!(*list.borrow(), i).read(), d_name)
                );
                libcc2rs::c_free({ (elem!(*list.borrow(), i).read()).to_any() });
            }
            i.prefix_inc();
        }
    }
    libcc2rs::c_free({ (*list.borrow()).to_any() });
    FdRegistry::close(root);
    {
        let mut __tmp_4 = { path.decay() };
        let __b = (Ptr::<i8>::from_string_literal(b"%s/*.txt")).with_c_bytes(|__fmt| {
            libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(dir.decay()).into()]))
        });
        if (64_usize) > 0 {
            let __n = ::std::cmp::min(__b.len(), (64_usize) - 1);
            (__tmp_4).write_c_bytes(&__b[..__n]);
            elem!(__tmp_4, __n).write(0);
        }
        __b.len() as i32
    };
    let g: Value<Glob> = Rc::new(RefCell::new(<Glob>::zero_init()));
    printf!(
        b"%d ",
        libcc2rs::c_glob(
            path.decay(),
            0,
            FnPtr::<fn(Ptr<i8>, i32) -> i32>::null(),
            g.as_pointer()
        )
    );
    printf!(b"%zu\n", { (*g.borrow()).gl_pathc });
    libcc2rs::c_globfree(g.as_pointer());
    {
        let mut __tmp_5 = { path.decay() };
        let __b = (Ptr::<i8>::from_string_literal(b"%s/a.txt")).with_c_bytes(|__fmt| {
            libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(dir.decay()).into()]))
        });
        if (64_usize) > 0 {
            let __n = ::std::cmp::min(__b.len(), (64_usize) - 1);
            (__tmp_5).write_c_bytes(&__b[..__n]);
            elem!(__tmp_5, __n).write(0);
        }
        __b.len() as i32
    };
    f = match CFile::open(
        &(path.decay()).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"r")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    let line: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..10).map(|_| 0_i8).collect::<Box<[i8]>>()));
    {
        let mut __bytes = ({
            let mut __tmp_6 = { line.decay() };
            if (10) <= 0 {
                Ptr::null()
            } else {
                let __max = ((10) - 1) as usize;
                let mut __dst = (__tmp_6).clone();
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
                    (__tmp_6).clone()
                }
            }
        })
        .to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    printf!(
        b"%d %d %d\n",
        (f).getc(),
        ((f).with(|__f| __f.eof) as i32 != 0) as i32,
        (f).with(|__f| __f.err) as i32
    );
    (f).with_mut(|__f| {
        __f.eof = false;
        __f.err = false;
    });
    printf!(b"%d\n", (f).with(|__f| __f.eof) as i32);
    libcc2rs::c_fclose((f).clone());
    match (path.decay()).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    {
        let mut __tmp_7 = { path.decay() };
        let __b = (Ptr::<i8>::from_string_literal(b"%s/b.txt")).with_c_bytes(|__fmt| {
            libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(dir.decay()).into()]))
        });
        if (64_usize) > 0 {
            let __n = ::std::cmp::min(__b.len(), (64_usize) - 1);
            (__tmp_7).write_c_bytes(&__b[..__n]);
            elem!(__tmp_7, __n).write(0);
        }
        __b.len() as i32
    };
    match (path.decay()).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    match (dir.decay()).with_c_os_str(|__path| ::std::fs::remove_dir(__path)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
            -1
        }
    };
    printf!(
        b"%d %d\n",
        (libcc2rs::c_syscall(39_i64, &Box::<[VaArg]>::from([]))
            == ((::std::process::id() as i32) as i64)) as i32,
        (libcc2rs::c_syscall(186_i64, &Box::<[VaArg]>::from([])) > 0_i64) as i32
    );
    let text: Value<Box<[i8]>> = Rc::new(RefCell::new(vec![0i8; 16].into_boxed_slice()));
    let p: Value<Box<[i32]>> = Rc::new(RefCell::new((0..2).map(|_| 0_i32).collect::<Box<[i32]>>()));
    {
        let mut __tmp_8 = { p.decay() };
        match nix::unistd::pipe() {
            Ok((__r, __w)) => {
                (__tmp_8).write(FdRegistry::register(__r));
                elem!(__tmp_8, 1).write(FdRegistry::register(__w));
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    };
    printf!(
        b"%ld ",
        libcc2rs::c_syscall(
            1_i64,
            &Box::<[VaArg]>::from([
                ((*p.borrow())[(1) as usize]).into(),
                (Ptr::<i8>::from_string_literal(b"data")).into(),
                (4).into(),
            ])
        )
    );
    printf!(
        b"%ld %s\n",
        libcc2rs::c_syscall(
            0_i64,
            &Box::<[VaArg]>::from([
                ((*p.borrow())[(0) as usize]).into(),
                (text.decay()).into(),
                (15).into(),
            ])
        ),
        text.decay()
    );
    printf!(
        b"%ld %d\n",
        libcc2rs::c_syscall(3_i64, &Box::<[VaArg]>::from([(999).into(),])),
        ((libcc2rs::cpp2rust_errno().read()) == libc::EBADF) as i32
    );
    let ev: Value<epoll_event> = Rc::new(RefCell::new(epoll_event {
        events: (1_u32),
        data: {
            let __u: Value<epoll_data> =
                Rc::new(RefCell::new(<epoll_data as ZeroInitialization>::zero_init()));
            epoll_data::fd(__u.as_pointer()).write((*p.borrow())[(0) as usize]);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        },
    }));
    let got: Value<Box<[epoll_event]>> = Rc::new(RefCell::new(
        (0..4)
            .map(|_| <epoll_event>::default())
            .collect::<Box<[epoll_event]>>(),
    ));
    let mut ep: i32 = libcc2rs::c_epoll_create1(0);
    {
        epoll_ctl_foreign(ep, 1, { (*p.borrow())[(0) as usize] }, ev.as_pointer())
    };
    let set: Value<__sigset_t_struct> = <Value<__sigset_t_struct>>::default();
    {
        sigemptyset_17(set.as_pointer())
    };
    {
        sigaddset_18(set.as_pointer(), 10)
    };
    printf!(b"%d ", {
        epoll_pwait_24(ep, got.decay(), 4, 0, set.as_pointer())
    });
    libcc2rs::c_write(
        { (*p.borrow())[(1) as usize] },
        (Ptr::<i8>::from_string_literal(b"x")).to_any(),
        1_usize,
    );
    printf!(
        b"%d %d\n",
        { epoll_pwait_24(ep, got.decay(), 4, -1_i32, set.as_pointer(),) },
        ((epoll_data::fd(field_ptr!(got.decay().offset(0), data)).read())
            == (*p.borrow())[(0) as usize]) as i32
    );
    let ts: Value<libcc2rs::Timespec> = Rc::new(RefCell::new({
        let mut __record: libcc2rs::Timespec = Default::default();
        __record.tv_nsec = 1000_i64;
        __record
    }));
    printf!(b"%d\n", {
        epoll_pwait2_25(
            ep,
            got.decay(),
            4,
            ts.as_pointer(),
            Ptr::<__sigset_t_struct>::null(),
        )
    });
    FdRegistry::close(ep);
    {
        sysv_signal_23(10, FnPtr::<fn(i32)>::new(once_28))
    };
    libcc2rs::raise_signal(10);
    printf!(
        b"%d %d\n",
        (::libcc2rs::VolatileAccess::new().get({ count_26.with(|rc| *rc.borrow()) }) == 10) as i32,
        ((libcc2rs::set_signal_handler(10, <FnPtr<fn(i32)>>::from_int((1) as usize))).is_null())
            as i32
    );
    libcc2rs::set_signal_handler(10, FnPtr::<fn(i32)>::null());
    let act: Value<sigaction> = Rc::new(RefCell::new(sigaction {
        __sigaction_handler: {
            let __u: Value<anon_13> =
                Rc::new(RefCell::new(<anon_13 as ZeroInitialization>::zero_init()));
            anon_13::sa_sigaction(__u.as_pointer()).write(FnPtr::<
                fn(i32, Ptr<siginfo_t_struct>, AnyPtr),
            >::new(info_29));
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        },
        sa_mask: <__sigset_t_struct>::default(),
        sa_flags: 4,
        sa_restorer: FnPtr::<fn()>::null(),
    }));
    {
        sigaction_22(12, act.as_pointer(), Ptr::<sigaction>::null())
    };
    let sv: Value<sigval> = Rc::new(RefCell::new({
        let __u: Value<sigval> = Rc::new(RefCell::new(<sigval as ZeroInitialization>::zero_init()));
        sigval::sival_int(__u.as_pointer()).write(42);
        Rc::try_unwrap(__u).ok().unwrap().into_inner()
    }));
    printf!(b"%d ", {
        pthread_sigqueue_21(libcc2rs::thread_id(), 12, { (*sv.borrow()).clone() })
    });
    printf!(
        b"%d\n",
        ::libcc2rs::VolatileAccess::new().get({ value_27.with(|rc| *rc.borrow()) })
    );
    let attr: Value<PthreadAttr> = Rc::new(RefCell::new(Default::default()));
    {
        (attr.as_pointer()).write(Default::default());
        0
    };
    let cpus: Value<cpu_set_t> = <Value<cpu_set_t>>::default();
    let back: Value<cpu_set_t> = <Value<cpu_set_t>>::default();
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        {
            let mut __tmp_9 = { (cpus.as_pointer()).to_any() };
            (__tmp_9).memset(('\0' as i32) as u8, 128usize);
            (__tmp_9).clone()
        };
    }
    ({ sched_getaffinity_foreign(0, 128usize, cpus.as_pointer()) });
    let mut cpu: i32 = 0;
    'loop_: while !(({
        let mut __cpu: usize = (cpu) as usize;
        if (__cpu).wrapping_div(8_usize) < (128usize) {
            (((elem!(
                (array_field_ptr!(cpus.as_pointer(), __bits)).reinterpret_cast::<u64>(),
                ((__cpu) as u64).wrapping_div(
                    ((8_usize).wrapping_mul(::std::mem::size_of::<u64>() as usize)) as u64
                )
            )
            .read())
                & ((1 as u64)
                    << (((__cpu) as u64).wrapping_rem(
                        ((8_usize).wrapping_mul(::std::mem::size_of::<u64>() as usize)) as u64,
                    ))))
                != 0_u64) as i32
        } else {
            0
        }
    }) != 0)
    {
        cpu.prefix_inc();
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        {
            let mut __tmp_10 = { (cpus.as_pointer()).to_any() };
            (__tmp_10).memset(('\0' as i32) as u8, 128usize);
            (__tmp_10).clone()
        };
    }
    ({
        let mut __cpu: usize = (cpu) as usize;
        if (__cpu).wrapping_div(8_usize) < (128usize) {
            {
                elem!(
                    (array_field_ptr!(cpus.as_pointer(), __bits)).reinterpret_cast::<u64>(),
                    ((__cpu) as u64).wrapping_div(
                        ((8_usize).wrapping_mul(::std::mem::size_of::<u64>() as usize)) as u64
                    )
                )
                .with_mut(|__v| {
                    *__v = *__v
                        | ((1 as u64)
                            << (((__cpu) as u64).wrapping_rem(
                                ((8_usize).wrapping_mul(::std::mem::size_of::<u64>() as usize))
                                    as u64,
                            )))
                })
            };
        } else {
        }
    });
    printf!(b"%d ", {
        pthread_attr_setaffinity_np_9(attr.as_pointer(), 128usize, cpus.as_pointer())
    });
    {
        pthread_attr_getaffinity_np_10(attr.as_pointer(), 128usize, back.as_pointer())
    };
    printf!(
        b"%d\n",
        (((cpus.as_pointer()).to_any()).memcmp(&((back.as_pointer()).to_any()), 128usize) == 0)
            as i32
    );
    {
        sigemptyset_17(set.as_pointer())
    };
    {
        sigaddset_18(set.as_pointer(), 12)
    };
    let mask: Value<__sigset_t_struct> = <Value<__sigset_t_struct>>::default();
    printf!(
        b"%d ",
        (({ pthread_attr_getsigmask_np_12(attr.as_pointer(), mask.as_pointer(),) }) == (-1_i32))
            as i32
    );
    {
        pthread_attr_setsigmask_np_11(attr.as_pointer(), set.as_pointer())
    };
    printf!(
        b"%d %d\n",
        { pthread_attr_getsigmask_np_12(attr.as_pointer(), mask.as_pointer(),) },
        { sigismember_19(mask.as_pointer(), 12,) }
    );
    let t: Value<u64> = Rc::new(RefCell::new(0_u64));
    let result: Value<i32> = Rc::new(RefCell::new(0));
    libcc2rs::c_pthread_create(
        t.as_pointer(),
        attr.as_pointer(),
        FnPtr::<fn(AnyPtr) -> AnyPtr>::new(masked_32),
        (result.as_pointer()).to_any(),
    );
    libcc2rs::c_pthread_join({ *t.borrow() }, Ptr::<AnyPtr>::null());
    printf!(b"%d\n", *result.borrow());
    0;
    let frames: Value<Box<[AnyPtr]>> = Rc::new(RefCell::new(
        (0..8).map(|_| AnyPtr::default()).collect::<Box<[AnyPtr]>>(),
    ));
    printf!(b"%d\n", (0 >= 0) as i32);
    let mut names: Ptr<Ptr<i8>> = Ptr::alloc_array(vec![Ptr::<i8>::null(); 1].into_boxed_slice());
    printf!(b"%d\n", (!((names).is_null())) as i32);
    libcc2rs::c_free((names).to_any());
    printf!(
        b"%d ",
        ((libcc2rs::c_dlopen(Ptr::<i8>::from_string_literal(b"libno-such.so"))).is_null()) as i32
    );
    let mut message: Ptr<i8> = libcc2rs::c_dlerror();
    printf!(
        b"%d %d\n",
        {
            let mut __it1 = (message).to_c_string_iterator().take(45_usize);
            let mut __it2 =
                (Ptr::<i8>::from_string_literal(b"libno-such.so: cannot open shared object file"))
                    .to_c_string_iterator()
                    .take(45_usize);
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
        },
        ((libcc2rs::c_dlerror()).is_null()) as i32
    );
    0
}
pub fn alphasort_pointer_33(
    mut arg0: Ptr<Ptr<libcc2rs::Dirent>>,
    mut arg1: Ptr<Ptr<libcc2rs::Dirent>>,
) -> i32 {
    return libcc2rs::c_alphasort((arg0).clone(), (arg1).clone());
}
libcc2rs::foreign_struct!(cpu_set_t);
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(epoll_event);
libcc2rs::foreign_struct!(epoll_data);
::libcc2rs::foreign_function!(sched_getaffinity_foreign = sched_getaffinity(a0: i32 , a1: usize , a2: Ptr< cpu_set_t > , ) -> i32 );
::libcc2rs::foreign_function!(__sched_cpucount_foreign = __sched_cpucount(a0: usize , a1: Ptr< cpu_set_t > , ) -> i32 );
::libcc2rs::foreign_function!(epoll_ctl_foreign = epoll_ctl(a0: i32 , a1: i32 , a2: i32 , a3: Ptr< epoll_event > , ) -> i32 );
pub fn __cpp2rust_init_globals() {
    let _ = __cpp2rust_error_print_progname_1.with(|_| ());
    let _ = __cpp2rust_error_message_count_2.with(|_| ());
    let _ = __cpp2rust_error_one_per_line_3.with(|_| ());
    let _ = __cpp2rust_actions_14.with(|_| ());
    let _ = count_26.with(|_| ());
    let _ = value_27.with(|_| ());
}
