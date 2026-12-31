extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(128)]
pub struct __sigset_t_struct {
    #[offset(0)]
    #[byte_size(128)]
    #[array_len(16)]
    pub __val: Box<[u64]>,
}
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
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
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_0 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_0 {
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
    pub __sigaction_handler: anon_0,
    #[offset(8)]
    #[byte_size(128)]
    pub sa_mask: __sigset_t_struct,
    #[offset(136)]
    pub sa_flags: i32,
    #[offset(144)]
    #[byte_size(8)]
    pub sa_restorer: FnPtr<fn()>,
}
thread_local!(
    pub static __cpp2rust_actions_1: Value<Box<[FnPtr<fn(i32, Ptr<siginfo_t_struct>, AnyPtr)>]>> =
        Rc::new(RefCell::new(
            (0..65)
                .map(|_| FnPtr::<fn(i32, Ptr<siginfo_t_struct>, AnyPtr)>::null())
                .collect::<Box<[FnPtr<fn(i32, Ptr<siginfo_t_struct>, AnyPtr)>]>>(),
        ));
);
pub fn __cpp2rust_set_info_2(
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
    if ((code > 0) && (sig == 29)) {
        field!(info, si_band).write(band);
        field!(info, si_fd).write(fd);
    } else if ((code > 0) && ((sig == 4) || (sig == 8) || (sig == 11) || (sig == 7) || (sig == 5)))
    {
        field!(info, si_addr).write(<AnyPtr>::from_int((value) as usize));
    } else {
        field!(info, si_pid).write(pid);
        field!(info, si_uid).write((uid as ::libc::uid_t));
        if (code < 0) {
            if ((value >> 32) != 0) {
                sigval::sival_ptr(field_ptr!(info, si_value))
                    .write(<AnyPtr>::from_int((value) as usize));
            } else {
                sigval::sival_int(field_ptr!(info, si_value)).write((value as i32));
            }
        } else {
            field!(info, si_status).write(status);
        }
    }
}
pub fn __cpp2rust_handle_info_3(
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
    ({
        __cpp2rust_set_info_2(
            (info.as_pointer()),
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
    });
    ({
        ({
            let __idx0 = (sig) as usize;
            __cpp2rust_actions_1.with(|rc| rc.borrow()[__idx0].clone())
        })
        .call(sig, (info.as_pointer()), AnyPtr::default())
    });
}
pub fn sigemptyset_4(mut set: Ptr<__sigset_t_struct>) -> i32 {
    {
        let mut i: u32 = 0_u32;
        'loop_: while ({ (i as usize) } < {
            (::std::mem::size_of::<[u64; 16]>() as usize)
                .wrapping_div((::std::mem::size_of::<u64>() as usize))
        }) {
            'for_body: {
                array_elem!(set, __val, i).write(0_u64);
            }
            i.prefix_inc();
        }
    }
    return 0;
}
pub fn sigaddset_5(mut set: Ptr<__sigset_t_struct>, mut sig: i32) -> i32 {
    if ((sig < 1) || (sig > 64) || (sig == 32) || (sig == 33)) {
        libcc2rs::cpp2rust_errno().write(libc::EINVAL);
        return -1_i32;
    }
    {
        array_elem!(set, __val, 0).with_mut(|__v| *__v = *__v | (1_u64 << (sig - 1)))
    };
    return 0;
}
pub fn sigismember_6(mut set: Ptr<__sigset_t_struct>, mut sig: i32) -> i32 {
    if ((sig < 1) || (sig > 64)) {
        libcc2rs::cpp2rust_errno().write(libc::EINVAL);
        return -1_i32;
    }
    return ((({ (array_elem!(set, __val, 0).read()) } >> { (sig - 1) }) & 1_u64) as i32);
}
pub fn pthread_sigmask_7(
    mut how: i32,
    mut set: Ptr<__sigset_t_struct>,
    mut old: Ptr<__sigset_t_struct>,
) -> i32 {
    let error: Value<i32> = Rc::new(RefCell::new(0));
    let mut mask: u64 = {
        let (__mask, __error) = libcc2rs::signal_mask(
            (if !(set).is_null() { how } else { -1_i32 }),
            (if !(set).is_null() {
                (array_elem!(set, __val, 0).read())
            } else {
                0_u64
            }),
        );
        (error.as_pointer()).write(__error);
        __mask
    };
    if ((!((*error.borrow()) != 0)) && (!(old).is_null())) {
        ({ sigemptyset_4((old).clone()) });
        array_elem!(old, __val, 0).write(mask);
    }
    return (*error.borrow());
}
pub fn sigprocmask_8(
    mut how: i32,
    mut set: Ptr<__sigset_t_struct>,
    mut old: Ptr<__sigset_t_struct>,
) -> i32 {
    let mut error: i32 = ({ pthread_sigmask_7(how, (set).clone(), (old).clone()) });
    if (error != 0) {
        libcc2rs::cpp2rust_errno().write(error);
        return -1_i32;
    }
    return 0;
}
pub fn sigaction_9(mut sig: i32, mut act: Ptr<sigaction>, mut old: Ptr<sigaction>) -> i32 {
    let flags: Value<i32> = Rc::new(RefCell::new(if !(act).is_null() {
        act.with(|__s| __s.sa_flags)
    } else {
        0
    }));
    let mask: Value<u64> = Rc::new(RefCell::new(if !(act).is_null() {
        (array_elem!(field_ptr!(act, sa_mask), __val, 0).read())
    } else {
        0_u64
    }));
    let error: Value<i32> = Rc::new(RefCell::new(0));
    let mut handler: FnPtr<fn(i32)> = FnPtr::<fn(i32)>::null();
    let mut previous: FnPtr<fn(i32, Ptr<siginfo_t_struct>, AnyPtr)> =
        FnPtr::<fn(i32, Ptr<siginfo_t_struct>, AnyPtr)>::null();
    if ((sig > 0) && (sig < 65)) {
        previous = ({
            let __idx0 = (sig) as usize;
            __cpp2rust_actions_1.with(|rc| rc.borrow()[__idx0].clone())
        });
    }
    if ((!(act).is_null()) && ((act.with(|__s| __s.sa_flags) & 4) != 0)) {
        if ((sig > 0) && (sig < 65)) {
            (*__cpp2rust_actions_1.with(Value::clone).borrow_mut())[(sig) as usize] =
                (anon_0::sa_sigaction(field_ptr!(act, __sigaction_handler)).read());
        }
        libcc2rs::set_siginfo_handler(
            (FnPtr::<fn(i32, i32, i32, i32, u32, i32, i64, i32, u64)>::new(
                __cpp2rust_handle_info_3,
            )),
        );
    } else if !(act).is_null() {
        handler = (anon_0::sa_handler(field_ptr!(act, __sigaction_handler)).read());
    }
    handler = libcc2rs::set_signal_action(
        (sig),
        ((!((act).is_null())) as i32),
        ((handler).clone()),
        (flags.as_pointer()),
        (mask.as_pointer()),
        (error.as_pointer()),
    );
    if ((*error.borrow()) != 0) {
        let __rhs = (*error.borrow());
        libcc2rs::cpp2rust_errno().write(__rhs);
        return -1_i32;
    }
    if !(old).is_null() {
        field!(old, sa_flags).write({ (*flags.borrow()) });
        ({ sigemptyset_4((field_ptr!(old, sa_mask))) });
        array_elem!(field_ptr!(old, sa_mask), __val, 0).write({ (*mask.borrow()) });
        if (((*flags.borrow()) & 4) != 0) {
            anon_0::sa_sigaction(field_ptr!(old, __sigaction_handler)).write((previous).clone());
            return 0;
        }
        anon_0::sa_handler(field_ptr!(old, __sigaction_handler)).write((handler).clone());
    }
    return 0;
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct sched_param {
    #[offset(0)]
    pub sched_priority: i32,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(272)]
pub struct posix_spawnattr_t_struct {
    #[offset(0)]
    pub __flags: i16,
    #[offset(4)]
    pub __pgrp: i32,
    #[offset(8)]
    #[byte_size(128)]
    pub __sd: __sigset_t_struct,
    #[offset(136)]
    #[byte_size(128)]
    pub __ss: __sigset_t_struct,
    #[offset(264)]
    #[byte_size(4)]
    pub __sp: sched_param,
    #[offset(268)]
    pub __policy: i32,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct __spawn_action {
    #[offset(0)]
    pub __kind: i8,
    #[offset(4)]
    pub __fd: i32,
    #[offset(8)]
    pub __new_fd: i32,
    #[offset(16)]
    #[byte_size(8)]
    pub __path: Ptr<i8>,
    #[offset(24)]
    pub __flags: i32,
    #[offset(28)]
    pub __mode: u32,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct posix_spawn_file_actions_t_struct {
    #[offset(0)]
    pub __allocated: i32,
    #[offset(4)]
    pub __used: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub __actions: Ptr<__spawn_action>,
}
pub fn posix_spawnattr_init_10(mut attr: Ptr<posix_spawnattr_t_struct>) -> i32 {
    field!(attr, __flags).write(0_i16);
    field!(attr, __pgrp).write(0);
    ({ sigemptyset_4((field_ptr!(attr, __sd))) });
    ({ sigemptyset_4((field_ptr!(attr, __ss))) });
    field!(field!(attr, __sp), sched_priority).write(0);
    field!(attr, __policy).write(0);
    return 0;
}
pub fn posix_spawnattr_destroy_11(mut attr: Ptr<posix_spawnattr_t_struct>) -> i32 {
    return 0;
}
pub fn posix_spawnattr_setsigdefault_12(
    mut attr: Ptr<posix_spawnattr_t_struct>,
    mut set: Ptr<__sigset_t_struct>,
) -> i32 {
    field!(attr, __sd).write({ (*set.upgrade().deref()).clone() });
    return 0;
}
pub fn posix_spawnattr_getflags_13(
    mut attr: Ptr<posix_spawnattr_t_struct>,
    mut flags: Ptr<i16>,
) -> i32 {
    flags.write(attr.with(|__s| __s.__flags));
    return 0;
}
pub fn posix_spawnattr_setflags_14(mut attr: Ptr<posix_spawnattr_t_struct>, mut flags: i16) -> i32 {
    if (((flags as i32) & !255) != 0) {
        return libc::EINVAL;
    }
    field!(attr, __flags).write(flags);
    return 0;
}
pub fn posix_spawnattr_setpgroup_15(
    mut attr: Ptr<posix_spawnattr_t_struct>,
    mut group: i32,
) -> i32 {
    field!(attr, __pgrp).write(group);
    return 0;
}
pub fn posix_spawn_file_actions_init_16(
    mut actions: Ptr<posix_spawn_file_actions_t_struct>,
) -> i32 {
    field!(actions, __allocated).write(0);
    field!(actions, __used).write(0);
    field!(actions, __actions).write(Ptr::<__spawn_action>::null());
    return 0;
}
pub fn posix_spawn_file_actions_destroy_17(
    mut actions: Ptr<posix_spawn_file_actions_t_struct>,
) -> i32 {
    {
        let mut i: i32 = 0;
        'loop_: while ({ i } < { actions.with(|__s| __s.__used) }) {
            'for_body: {
                libcc2rs::c_free(
                    ((elem!(actions.with(|__s| __s.__actions.clone()), i)
                        .with(|__s| __s.__path.clone()))
                    .to_any()),
                );
            }
            i.prefix_inc();
        }
    }
    libcc2rs::c_free(((actions.with(|__s| __s.__actions.clone())).to_any()));
    return 0;
}
pub fn __cpp2rust_add_action_18(
    mut actions: Ptr<posix_spawn_file_actions_t_struct>,
    mut kind: i8,
    mut fd: i32,
    mut new_fd: i32,
    mut path: Ptr<i8>,
    mut flags: i32,
    mut mode: u32,
) -> i32 {
    if ((fd < 0) || (new_fd < 0)) {
        return libc::EBADF;
    }
    if ({ actions.with(|__s| __s.__used) } == { actions.with(|__s| __s.__allocated) }) {
        let mut count: i32 = (actions.with(|__s| __s.__allocated) + 8);
        let mut larger: Ptr<__spawn_action> =
            libcc2rs::c_calloc((count as usize), (32usize)).reinterpret_cast::<__spawn_action>();
        if !(!(larger).is_null()) {
            return libc::ENOMEM;
        }
        {
            let mut i: i32 = 0;
            'loop_: while ({ i } < { actions.with(|__s| __s.__used) }) {
                'for_body: {
                    elem!(larger, i)
                        .write(elem!(actions.with(|__s| __s.__actions.clone()), i).read());
                }
                i.prefix_inc();
            }
        }
        libcc2rs::c_free(((actions.with(|__s| __s.__actions.clone())).to_any()));
        field!(actions, __actions).write((larger).clone());
        field!(actions, __allocated).write(count);
    }
    let mut copy: Ptr<i8> = Ptr::<i8>::null();
    if !(path).is_null() {
        copy = libcc2rs::c_strdup(((path).clone()));
        if !(!(copy).is_null()) {
            return libc::ENOMEM;
        }
    }
    let mut action: Ptr<__spawn_action> = (actions
        .with(|__s| __s.__actions.clone())
        .offset((field!(actions, __used).with_mut(|__v| __v.postfix_inc())) as isize));
    field!(action, __kind).write(kind);
    field!(action, __fd).write(fd);
    field!(action, __new_fd).write(new_fd);
    field!(action, __path).write((copy).clone());
    field!(action, __flags).write(flags);
    field!(action, __mode).write(mode);
    return 0;
}
pub fn posix_spawn_file_actions_addopen_19(
    mut actions: Ptr<posix_spawn_file_actions_t_struct>,
    mut fd: i32,
    mut path: Ptr<i8>,
    mut flags: i32,
    mut mode: u32,
) -> i32 {
    return ({ __cpp2rust_add_action_18(actions, (('o' as i32) as i8), fd, 0, path, flags, mode) });
}
pub fn posix_spawn_file_actions_addclose_20(
    mut actions: Ptr<posix_spawn_file_actions_t_struct>,
    mut fd: i32,
) -> i32 {
    return ({
        __cpp2rust_add_action_18(
            actions,
            (('c' as i32) as i8),
            fd,
            0,
            Ptr::<i8>::null(),
            0,
            0_u32,
        )
    });
}
pub fn posix_spawn_file_actions_adddup2_21(
    mut actions: Ptr<posix_spawn_file_actions_t_struct>,
    mut fd: i32,
    mut new_fd: i32,
) -> i32 {
    return ({
        __cpp2rust_add_action_18(
            actions,
            (('d' as i32) as i8),
            fd,
            new_fd,
            Ptr::<i8>::null(),
            0,
            0_u32,
        )
    });
}
pub fn posix_spawn_file_actions_addchdir_np_22(
    mut actions: Ptr<posix_spawn_file_actions_t_struct>,
    mut path: Ptr<i8>,
) -> i32 {
    return ({ __cpp2rust_add_action_18(actions, (('C' as i32) as i8), 0, 0, path, 0, 0_u32) });
}
pub fn __cpp2rust_do_action_23(mut action: Ptr<__spawn_action>, mut status_fd: Ptr<i32>) -> i32 {
    let mut used: i32 = if ((action.with(|__s| __s.__kind) as i32) == ('d' as i32)) {
        action.with(|__s| __s.__new_fd)
    } else {
        action.with(|__s| __s.__fd)
    };
    if (({ used } == { (status_fd.read()) })
        && ((action.with(|__s| __s.__kind) as i32) != ('f' as i32))
        && ((action.with(|__s| __s.__kind) as i32) != ('C' as i32)))
    {
        let mut moved: i32 = libcc2rs::c_fcntl(
            (status_fd.read()),
            (1030),
            &Box::<[VaArg]>::from([(used + 1).into()]),
        );
        if (moved < 0) {
            return 0;
        }
        FdRegistry::close((status_fd.read()));
        status_fd.write(moved);
    }
    'switch: {
        match { (action.with(|__s| __s.__kind) as i32) } {
            __v if __v == ('o' as i32) => {
                FdRegistry::close((action.with(|__s| __s.__fd)));
                let mut fd: i32 = libcc2rs::c_openat(
                    ::libc::AT_FDCWD,
                    (action.with(|__s| __s.__path.clone())),
                    (action.with(|__s| __s.__flags)),
                    &Box::<[VaArg]>::from([(action.with(|__s| __s.__mode)).into()]),
                );
                if (fd < 0) {
                    return 0;
                }
                if ({ fd } != { action.with(|__s| __s.__fd) }) {
                    if (libcc2rs::c_dup2((fd), (action.with(|__s| __s.__fd))) < 0) {
                        return 0;
                    }
                    FdRegistry::close((fd));
                }
                return 1;
            }
            __v if __v == ('c' as i32) => {
                FdRegistry::close((action.with(|__s| __s.__fd)));
                return 1;
            }
            __v if __v == ('d' as i32) => {
                if ({ action.with(|__s| __s.__fd) } == { action.with(|__s| __s.__new_fd) }) {
                    let mut flags: i32 = libcc2rs::c_fcntl(
                        (action.with(|__s| __s.__fd)),
                        (1),
                        &Box::<[VaArg]>::from([]),
                    );
                    return (((flags >= 0)
                        && (libcc2rs::c_fcntl(
                            (action.with(|__s| __s.__fd)),
                            (2),
                            &Box::<[VaArg]>::from([(flags & !1).into()]),
                        ) == 0)) as i32);
                }
                return ((libcc2rs::c_dup2(
                    (action.with(|__s| __s.__fd)),
                    (action.with(|__s| __s.__new_fd)),
                ) >= 0) as i32);
            }
            __v if __v == ('C' as i32) => {
                return ((libcc2rs::c_chdir((action.with(|__s| __s.__path.clone()))) == 0) as i32);
            }
            __v if __v == ('f' as i32) => {
                return ((({ fchdir_foreign(action.with(|__s| __s.__fd)) }) == 0) as i32);
            }
            _ => {
                let mut limit: i64 = libcc2rs::c_sysconf((4_i32));
                if ((limit < 0_i64) || (limit > 65536_i64)) {
                    limit = 65536_i64;
                }
                {
                    let mut fd: i32 = action.with(|__s| __s.__fd);
                    'loop_: while ((fd as i64) < limit) {
                        'for_body: {
                            if ({ fd } != { (status_fd.read()) }) {
                                FdRegistry::close((fd));
                            }
                        }
                        fd.prefix_inc();
                    }
                }
                return 1;
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_spawn_child_24(
    status_fd: i32,
    mut file: Ptr<i8>,
    mut actions: Ptr<posix_spawn_file_actions_t_struct>,
    mut attr: Ptr<posix_spawnattr_t_struct>,
    mut argv: Ptr<Ptr<i8>>,
    mut env: Ptr<Ptr<i8>>,
    mut search: i32,
) {
    let status_fd: Value<i32> = Rc::new(RefCell::new(status_fd));
    let mut flags: i32 = if !(attr).is_null() {
        (attr.with(|__s| __s.__flags) as i32)
    } else {
        0
    };
    let mut is_ready: i32 = 1;
    let mask: Value<__sigset_t_struct> = <Value<__sigset_t_struct>>::default();
    ({ sigprocmask_8(0, Ptr::<__sigset_t_struct>::null(), (mask.as_pointer())) });
    {
        let mut sig: i32 = 1;
        'loop_: while (sig < 65) {
            'for_body: {
                if ((sig == 9) || (sig == 19) || (sig == 32) || (sig == 33)) {
                    break 'for_body;
                }
                let action: Value<sigaction> = <Value<sigaction>>::default();
                if (((flags & 4) != 0) && (({ sigismember_6((field_ptr!(attr, __sd)), sig) }) != 0))
                {
                    libcc2rs::set_signal_handler((sig), (FnPtr::<fn(i32)>::null()));
                } else if ((({
                    sigaction_9(sig, Ptr::<sigaction>::null(), (action.as_pointer()))
                }) == 0)
                    && ((anon_0::sa_handler(field_ptr!(action.as_pointer(), __sigaction_handler))
                        .read())
                        != (<FnPtr<fn(i32)>>::from_int((1) as usize))))
                {
                    libcc2rs::set_signal_handler((sig), (FnPtr::<fn(i32)>::null()));
                }
            }
            sig.prefix_inc();
        }
    }
    if ((flags & 32) != 0) {
        is_ready = ((({
            sched_setscheduler_foreign(0, attr.with(|__s| __s.__policy), (field_ptr!(attr, __sp)))
        }) >= 0) as i32);
    } else if ((flags & 16) != 0) {
        is_ready = ((({ sched_setparam_foreign(0, (field_ptr!(attr, __sp))) }) == 0) as i32);
    }
    if ((is_ready != 0) && ((flags & 128) != 0)) {
        is_ready = ((({ setsid_foreign() }) >= 0) as i32);
    }
    if ((is_ready != 0) && ((flags & 2) != 0)) {
        is_ready = ((({ setpgid_foreign(0, attr.with(|__s| __s.__pgrp)) }) == 0) as i32);
    }
    if ((is_ready != 0) && ((flags & 1) != 0)) {
        is_ready = (((({ seteuid_foreign(nix::unistd::getuid().as_raw()) }) == 0)
            && (({ setegid_foreign(nix::unistd::getgid().as_raw()) }) == 0))
            as i32);
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((is_ready != 0)
            && (!(actions).is_null())
            && ({ i } < { actions.with(|__s| __s.__used) }))
        {
            'for_body: {
                is_ready = ({
                    __cpp2rust_do_action_23(
                        (actions
                            .with(|__s| __s.__actions.clone())
                            .offset((i) as isize)),
                        (status_fd.as_pointer()),
                    )
                });
            }
            i.prefix_inc();
        }
    }
    if (is_ready != 0) {
        if ((flags & 8) != 0) {
            (*mask.borrow_mut()) = attr.with(|__s| __s.__ss.clone());
        }
        ({ sigprocmask_8(2, (mask.as_pointer()), Ptr::<__sigset_t_struct>::null()) });
        if (search != 0) {
            libcc2rs::c_execve(
                ((file).clone()),
                ((argv).clone()),
                (if !(env).is_null() {
                    (env).clone()
                } else {
                    (libcc2rs::c_environ().read())
                }),
                true,
            );
        } else {
            libcc2rs::c_execve(
                ((file).clone()),
                ((argv).clone()),
                (if !(env).is_null() {
                    (env).clone()
                } else {
                    (libcc2rs::c_environ().read())
                }),
                false,
            );
        }
    }
    let error: Value<i32> = Rc::new(RefCell::new((libcc2rs::cpp2rust_errno().read())));
    if (libcc2rs::c_write(
        ({ (*status_fd.borrow()) }),
        ((error.as_pointer()).to_any()),
        (::std::mem::size_of::<i32>()),
    ) < 0_isize)
    {
        libcc2rs::cpp2rust_quick_exit((126));
    }
    libcc2rs::cpp2rust_quick_exit((127));
}
pub fn __cpp2rust_spawn_25(
    mut pid: Ptr<i32>,
    mut file: Ptr<i8>,
    mut actions: Ptr<posix_spawn_file_actions_t_struct>,
    mut attr: Ptr<posix_spawnattr_t_struct>,
    mut argv: Ptr<Ptr<i8>>,
    mut env: Ptr<Ptr<i8>>,
    mut search: i32,
) -> i32 {
    let mut saved: i32 = (libcc2rs::cpp2rust_errno().read());
    let status: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..2).map(|_| 0_i32).collect::<Box<[i32]>>()));
    if (libcc2rs::c_pipe2((status.decay()), (::libc::O_CLOEXEC)) != 0) {
        let mut error: i32 = (libcc2rs::cpp2rust_errno().read());
        libcc2rs::cpp2rust_errno().write(saved);
        return error;
    }
    let mut child: i32 = libcc2rs::c_fork();
    let error: Value<i32> = Rc::new(RefCell::new(0));
    if (child == 0) {
        FdRegistry::close(({ (*status.borrow())[(0) as usize] }));
        ({
            __cpp2rust_spawn_child_24(
                { (*status.borrow())[(1) as usize] },
                (file).clone(),
                (actions).clone(),
                (attr).clone(),
                (argv).clone(),
                (env).clone(),
                search,
            )
        });
    } else if (child < 0) {
        (*error.borrow_mut()) = (libcc2rs::cpp2rust_errno().read());
    }
    FdRegistry::close(({ (*status.borrow())[(1) as usize] }));
    if (child > 0) {
        let mut size: isize = 0_isize;
        let mut __do_while = true;
        'loop_: while __do_while
            || ((size < 0_isize) && ((libcc2rs::cpp2rust_errno().read()) == libc::EINTR))
        {
            __do_while = false;
            size = libcc2rs::c_read(
                ({ (*status.borrow())[(0) as usize] }),
                ((error.as_pointer()).to_any()),
                (::std::mem::size_of::<i32>()),
            );
        }
        if (size == (::std::mem::size_of::<i32>() as isize)) {
            'loop_: while ((libcc2rs::c_waitpid((child), (Ptr::<i32>::null()), (0)) < 0)
                && ((libcc2rs::cpp2rust_errno().read()) == libc::EINTR))
            {}
        } else {
            (*error.borrow_mut()) = 0;
            if !(pid).is_null() {
                pid.write(child);
            }
        }
    }
    FdRegistry::close(({ (*status.borrow())[(0) as usize] }));
    libcc2rs::cpp2rust_errno().write(saved);
    return (*error.borrow());
}
pub fn posix_spawn_26(
    mut pid: Ptr<i32>,
    mut path: Ptr<i8>,
    mut actions: Ptr<posix_spawn_file_actions_t_struct>,
    mut attr: Ptr<posix_spawnattr_t_struct>,
    mut argv: Ptr<Ptr<i8>>,
    mut env: Ptr<Ptr<i8>>,
) -> i32 {
    return ({ __cpp2rust_spawn_25(pid, path, actions, attr, argv, env, 0) });
}
pub fn posix_spawnp_27(
    mut pid: Ptr<i32>,
    mut file: Ptr<i8>,
    mut actions: Ptr<posix_spawn_file_actions_t_struct>,
    mut attr: Ptr<posix_spawnattr_t_struct>,
    mut argv: Ptr<Ptr<i8>>,
    mut env: Ptr<Ptr<i8>>,
) -> i32 {
    return ({ __cpp2rust_spawn_25(pid, file, actions, attr, argv, env, 1) });
}
pub fn finish_28(mut p: i32) -> i32 {
    let status: Value<i32> = Rc::new(RefCell::new(0_i32));
    libcc2rs::c_waitpid((p), (status.as_pointer()), (0));
    return if (((*status.borrow()) & 127) == 0) {
        (((*status.borrow()) & 65280) >> 8)
    } else {
        -((*status.borrow()) & 127)
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    0;
    let p: Value<i32> = Rc::new(RefCell::new(0_i32));
    let a1: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"sh"),
        Ptr::<i8>::from_string_literal(b"-c"),
        Ptr::<i8>::from_string_literal(b"echo hello $X; exit 3"),
        Ptr::<i8>::null(),
    ])));
    let env: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"X=from-env"),
        Ptr::<i8>::from_string_literal(b"PATH=/bin:/usr/bin"),
        Ptr::<i8>::null(),
    ])));
    let mut r: i32 = ({
        posix_spawn_26(
            (p.as_pointer()),
            Ptr::<i8>::from_string_literal(b"/bin/sh"),
            Ptr::<posix_spawn_file_actions_t_struct>::null(),
            Ptr::<posix_spawnattr_t_struct>::null(),
            a1.decay(),
            env.decay(),
        )
    });
    printf!(b"%d\n", r);
    printf!(b"%d\n", ({ finish_28({ (*p.borrow()) },) }));
    r = ({
        posix_spawn_26(
            (p.as_pointer()),
            Ptr::<i8>::from_string_literal(b"/nonexistent/file"),
            Ptr::<posix_spawn_file_actions_t_struct>::null(),
            Ptr::<posix_spawnattr_t_struct>::null(),
            a1.decay(),
            env.decay(),
        )
    });
    printf!(b"%d\n", ((r == libc::ENOENT) as i32));
    r = ({
        posix_spawnp_27(
            (p.as_pointer()),
            Ptr::<i8>::from_string_literal(b"no-such-command-here"),
            Ptr::<posix_spawn_file_actions_t_struct>::null(),
            Ptr::<posix_spawnattr_t_struct>::null(),
            a1.decay(),
            (libcc2rs::c_environ().read()),
        )
    });
    printf!(b"%d\n", ((r == libc::ENOENT) as i32));
    let a2: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"cat"),
        Ptr::<i8>::null(),
    ])));
    let in_: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..2).map(|_| 0_i32).collect::<Box<[i32]>>()));
    let out: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..2).map(|_| 0_i32).collect::<Box<[i32]>>()));
    libcc2rs::c_pipe2((in_.decay()), (::libc::O_CLOEXEC));
    libcc2rs::c_pipe2((out.decay()), (::libc::O_CLOEXEC));
    let f: Value<posix_spawn_file_actions_t_struct> =
        <Value<posix_spawn_file_actions_t_struct>>::default();
    ({ posix_spawn_file_actions_init_16((f.as_pointer())) });
    ({
        posix_spawn_file_actions_adddup2_21((f.as_pointer()), { (*in_.borrow())[(0) as usize] }, 0)
    });
    ({
        posix_spawn_file_actions_adddup2_21((f.as_pointer()), { (*out.borrow())[(1) as usize] }, 1)
    });
    ({ posix_spawn_file_actions_addclose_20((f.as_pointer()), { (*in_.borrow())[(1) as usize] }) });
    ({
        posix_spawn_file_actions_addopen_19(
            (f.as_pointer()),
            2,
            Ptr::<i8>::from_string_literal(b"/dev/null"),
            ::libc::O_WRONLY,
            0_u32,
        )
    });
    r = ({
        posix_spawnp_27(
            (p.as_pointer()),
            Ptr::<i8>::from_string_literal(b"cat"),
            (f.as_pointer()),
            Ptr::<posix_spawnattr_t_struct>::null(),
            a2.decay(),
            (libcc2rs::c_environ().read()),
        )
    });
    printf!(b"%d\n", r);
    FdRegistry::close(({ (*in_.borrow())[(0) as usize] }));
    FdRegistry::close(({ (*out.borrow())[(1) as usize] }));
    libcc2rs::c_write(
        ({ (*in_.borrow())[(1) as usize] }),
        ((Ptr::<i8>::from_string_literal(b"through cat")).to_any()),
        (11_usize),
    );
    FdRegistry::close(({ (*in_.borrow())[(1) as usize] }));
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 32])));
    let mut n: isize = libcc2rs::c_read(
        ({ (*out.borrow())[(0) as usize] }),
        ((b.decay()).to_any()),
        (::std::mem::size_of::<[i8; 32]>()),
    );
    printf!(b"%zd %s\n", n, b.decay());
    printf!(b"%d\n", ({ finish_28({ (*p.borrow()) },) }));
    FdRegistry::close(({ (*out.borrow())[(0) as usize] }));
    ({ posix_spawn_file_actions_destroy_17((f.as_pointer())) });
    let at: Value<posix_spawnattr_t_struct> = <Value<posix_spawnattr_t_struct>>::default();
    ({ posix_spawnattr_init_10((at.as_pointer())) });
    let set: Value<__sigset_t_struct> = <Value<__sigset_t_struct>>::default();
    ({ sigemptyset_4((set.as_pointer())) });
    ({ sigaddset_5((set.as_pointer()), 15) });
    libcc2rs::set_signal_handler((15), (<FnPtr<fn(i32)>>::from_int((1) as usize)));
    ({ posix_spawnattr_setsigdefault_12((at.as_pointer()), (set.as_pointer())) });
    ({ posix_spawnattr_setpgroup_15((at.as_pointer()), 0) });
    r = ({ posix_spawnattr_setflags_14((at.as_pointer()), ((4 | 2) as i16)) });
    let flags: Value<i16> = Rc::new(RefCell::new(0_i16));
    ({ posix_spawnattr_getflags_13((at.as_pointer()), (flags.as_pointer())) });
    printf!(b"%d %d\n", r, ((*flags.borrow()) as i32));
    let a3: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"sh"),
        Ptr::<i8>::from_string_literal(b"-c"),
        Ptr::<i8>::from_string_literal(b"kill -TERM $$; exit 4"),
        Ptr::<i8>::null(),
    ])));
    ({
        posix_spawn_26(
            (p.as_pointer()),
            Ptr::<i8>::from_string_literal(b"/bin/sh"),
            Ptr::<posix_spawn_file_actions_t_struct>::null(),
            (at.as_pointer()),
            a3.decay(),
            (libcc2rs::c_environ().read()),
        )
    });
    printf!(
        b"%d\n",
        ((({ finish_28({ (*p.borrow()) },) }) == -15_i32) as i32)
    );
    ({
        posix_spawn_26(
            (p.as_pointer()),
            Ptr::<i8>::from_string_literal(b"/bin/sh"),
            Ptr::<posix_spawn_file_actions_t_struct>::null(),
            Ptr::<posix_spawnattr_t_struct>::null(),
            a3.decay(),
            (libcc2rs::c_environ().read()),
        )
    });
    printf!(b"%d\n", ({ finish_28({ (*p.borrow()) },) }));
    ({ posix_spawnattr_destroy_11((at.as_pointer())) });
    ({ posix_spawn_file_actions_init_16((f.as_pointer())) });
    ({
        posix_spawn_file_actions_addchdir_np_22(
            (f.as_pointer()),
            Ptr::<i8>::from_string_literal(b"/"),
        )
    });
    let a4: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"pwd"),
        Ptr::<i8>::null(),
    ])));
    ({
        posix_spawnp_27(
            (p.as_pointer()),
            Ptr::<i8>::from_string_literal(b"pwd"),
            (f.as_pointer()),
            Ptr::<posix_spawnattr_t_struct>::null(),
            a4.decay(),
            (libcc2rs::c_environ().read()),
        )
    });
    printf!(b"%d\n", ({ finish_28({ (*p.borrow()) },) }));
    ({
        posix_spawn_file_actions_addopen_19(
            (f.as_pointer()),
            0,
            Ptr::<i8>::from_string_literal(b"/nonexistent"),
            ::libc::O_RDONLY,
            0_u32,
        )
    });
    r = ({
        posix_spawnp_27(
            (p.as_pointer()),
            Ptr::<i8>::from_string_literal(b"pwd"),
            (f.as_pointer()),
            Ptr::<posix_spawnattr_t_struct>::null(),
            a4.decay(),
            (libcc2rs::c_environ().read()),
        )
    });
    printf!(b"%d\n", ((r == libc::ENOENT) as i32));
    r = ({ posix_spawn_file_actions_addclose_20((f.as_pointer()), -1_i32) });
    printf!(b"%d\n", ((r == libc::EBADF) as i32));
    ({ posix_spawn_file_actions_destroy_17((f.as_pointer())) });
    return 0;
}
libcc2rs::foreign_struct!(sched_param);
::libcc2rs::foreign_function!(fchdir_foreign = fchdir(a0: i32 , ) -> i32 );
::libcc2rs::foreign_function!(sched_setscheduler_foreign = sched_setscheduler(a0: i32 , a1: i32 , a2: Ptr< sched_param > , ) -> i32 );
::libcc2rs::foreign_function!(sched_setparam_foreign = sched_setparam(a0: i32 , a1: Ptr< sched_param > , ) -> i32 );
::libcc2rs::foreign_function!(setsid_foreign = setsid() -> i32 );
::libcc2rs::foreign_function!(setpgid_foreign = setpgid(a0: i32 , a1: i32 , ) -> i32 );
::libcc2rs::foreign_function!(seteuid_foreign = seteuid(a0: ::libc::uid_t , ) -> i32 );
::libcc2rs::foreign_function!(setegid_foreign = setegid(a0: u32 , ) -> i32 );
pub fn __cpp2rust_init_globals() {
    let _ = __cpp2rust_actions_1.with(|_| ());
}
